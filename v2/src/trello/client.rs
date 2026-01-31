// SPDX-License-Identifier: GPL-3.0-or-later
//
// TrelloFS - A FUSE filesystem for Trello
// Copyright (C) 2026 Joao Eduardo Luis <joao@abysmo.tech>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Trello API client implementation
//!
//! This module provides an async HTTP client for interacting with the Trello REST API.

use reqwest::header::{ACCEPT, CONTENT_TYPE, HeaderMap, HeaderValue};
use secrecy::{ExposeSecret, SecretString};
use serde::de::DeserializeOwned;
use tracing::{debug, instrument, warn};

use super::models::*;
use crate::error::{Error, Result};

const TRELLO_API_BASE: &str = "https://api.trello.com/1";

/// Trello API client
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    api_key: SecretString,
    token: SecretString,
}

impl Client {
    /// Create a new Trello API client
    pub fn new(api_key: SecretString, token: SecretString) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .user_agent("trellofs/2.0")
            .build()
            .expect("failed to build HTTP client");

        Self {
            http,
            api_key,
            token,
        }
    }

    /// Build the authentication query parameters
    fn auth_params(&self) -> Vec<(&str, String)> {
        vec![
            ("key", self.api_key.expose_secret().to_string().clone()),
            ("token", self.token.expose_secret().to_string().clone()),
        ]
    }

    /// Make a GET request to the Trello API
    #[instrument(skip(self), fields(endpoint = %endpoint))]
    async fn get<T: DeserializeOwned>(&self, endpoint: &str) -> Result<T> {
        self.get_with_params(endpoint, &[]).await
    }

    /// Make a GET request with additional query parameters
    // NOTE: The `params = tracing::field::Empty` pattern declares a span field that starts
    // empty and can be conditionally recorded later. This allows us to only capture parameter
    // values at TRACE level, avoiding the overhead of formatting them when trace logging is
    // disabled, while still including them in the span's structured data when enabled.
    #[instrument(skip(self, params), fields(endpoint = %endpoint, params = tracing::field::Empty))]
    async fn get_with_params<T: DeserializeOwned>(
        &self,
        endpoint: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        if tracing::enabled!(tracing::Level::TRACE) {
            tracing::Span::current().record("params", tracing::field::debug(params));
        }

        let url = format!("{TRELLO_API_BASE}{endpoint}");
        debug!("GET {url}");

        let mut all_params: Vec<(&str, String)> = self.auth_params();
        all_params.extend(params.iter().map(|(k, v)| (*k, (*v).to_string())));

        let response = self.http.get(&url).query(&all_params).send().await?;

        self.handle_response(response).await
    }

    /// Handle the API response, checking for errors
    async fn handle_response<T: DeserializeOwned>(&self, response: reqwest::Response) -> Result<T> {
        let status = response.status();

        if status.is_success() {
            let body = response.json::<T>().await?;
            Ok(body)
        } else if status == reqwest::StatusCode::NOT_FOUND {
            Err(Error::NotFound("resource not found".to_string()))
        } else if status == reqwest::StatusCode::UNAUTHORIZED {
            Err(Error::Auth("invalid token".to_string()))
        } else if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("Retry-After")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(60);
            warn!("rate limited, retry after {retry_after} seconds");
            Err(Error::RateLimited(retry_after))
        } else {
            let error_text = response
                .text()
                .await
                .unwrap_or_else(|_| "unknown error".to_string());
            Err(Error::TrelloApi(format!("HTTP {status}: {error_text}")))
        }
    }

    /// Get the current authenticated member
    #[instrument(skip(self))]
    pub async fn get_me(&self) -> Result<Member> {
        self.get("/members/me").await
    }

    /// Get a member by ID or username
    #[instrument(skip(self))]
    pub async fn get_member(&self, id: &str) -> Result<Member> {
        self.get(&format!("/members/{id}")).await
    }

    /// Get all workspaces for the current member
    #[instrument(skip(self))]
    pub async fn get_workspaces(&self) -> Result<Vec<Workspace>> {
        self.get("/members/me/organizations").await
    }

    /// Get a specific workspace by ID
    #[instrument(skip(self))]
    pub async fn get_workspace(&self, id: &str) -> Result<Workspace> {
        self.get(&format!("/organizations/{id}")).await
    }

    /// Get all boards for the current member
    #[instrument(skip(self))]
    pub async fn get_boards(&self) -> Result<Vec<Board>> {
        self.get_with_params(
            "/members/me/boards",
            &[("filter", "open"), ("fields", "all")],
        )
        .await
    }

    /// Get all boards in a workspace
    #[instrument(skip(self))]
    pub async fn get_workspace_boards(&self, workspace_id: &str) -> Result<Vec<Board>> {
        self.get_with_params(
            &format!("/organizations/{workspace_id}/boards"),
            &[("filter", "open"), ("fields", "all")],
        )
        .await
    }

    /// Get a specific board by ID
    #[instrument(skip(self))]
    pub async fn get_board(&self, id: &str) -> Result<Board> {
        self.get(&format!("/boards/{id}")).await
    }

    /// Get all lists on a board
    #[instrument(skip(self))]
    pub async fn get_lists(&self, board_id: &str) -> Result<Vec<List>> {
        self.get_with_params(&format!("/boards/{board_id}/lists"), &[("filter", "open")])
            .await
    }

    /// Get a specific list by ID
    #[instrument(skip(self))]
    pub async fn get_list(&self, id: &str) -> Result<List> {
        self.get(&format!("/lists/{id}")).await
    }

    /// Get all cards on a board
    #[instrument(skip(self))]
    pub async fn get_board_cards(&self, board_id: &str) -> Result<Vec<Card>> {
        self.get_with_params(
            &format!("/boards/{board_id}/cards"),
            &[("filter", "open"), ("fields", "all")],
        )
        .await
    }

    /// Get all cards in a list
    #[instrument(skip(self))]
    pub async fn get_list_cards(&self, list_id: &str) -> Result<Vec<Card>> {
        self.get_with_params(
            &format!("/lists/{list_id}/cards"),
            &[("filter", "open"), ("fields", "all")],
        )
        .await
    }

    /// Get a specific card by ID
    #[instrument(skip(self))]
    pub async fn get_card(&self, id: &str) -> Result<Card> {
        self.get(&format!("/cards/{id}")).await
    }

    /// Get comments on a card
    #[instrument(skip(self))]
    pub async fn get_card_comments(&self, card_id: &str) -> Result<Vec<Comment>> {
        self.get_with_params(
            &format!("/cards/{card_id}/actions"),
            &[("filter", "commentCard")],
        )
        .await
    }

    /// Get attachments on a card
    #[instrument(skip(self))]
    pub async fn get_card_attachments(&self, card_id: &str) -> Result<Vec<Attachment>> {
        self.get(&format!("/cards/{card_id}/attachments")).await
    }

    /// Get a specific attachment
    #[instrument(skip(self))]
    pub async fn get_attachment(&self, card_id: &str, attachment_id: &str) -> Result<Attachment> {
        self.get(&format!("/cards/{card_id}/attachments/{attachment_id}"))
            .await
    }

    /// Get all labels on a board
    #[instrument(skip(self))]
    pub async fn get_board_labels(&self, board_id: &str) -> Result<Vec<Label>> {
        self.get(&format!("/boards/{board_id}/labels")).await
    }

    /// Get checklists on a card
    #[instrument(skip(self))]
    pub async fn get_card_checklists(&self, card_id: &str) -> Result<Vec<Checklist>> {
        self.get(&format!("/cards/{card_id}/checklists")).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_client_creation() {
        let client = Client::new(
            SecretString::from("test_key"),
            SecretString::from("test_token"),
        );
        assert_eq!(client.api_key.expose_secret(), "test_key");
        assert_eq!(client.token.expose_secret(), "test_token");
    }

    #[test]
    fn test_auth_params() {
        let client = Client::new(SecretString::from("my_key"), SecretString::from("my_token"));
        let params = client.auth_params();
        assert_eq!(params.len(), 2);
        assert!(params.contains(&("key", "my_key".to_string())));
        assert!(params.contains(&("token", "my_token".to_string())));
    }

    #[test]
    fn test_token_not_leaked_in_debug() {
        let client = Client::new(
            SecretString::from("super_secret_key"),
            SecretString::from("super_secret_token"),
        );
        let debug_output = format!("{:?}", client);
        assert!(!debug_output.contains("super_secret_key"));
        assert!(!debug_output.contains("super_secret_token"));
        assert!(debug_output.contains("Secret"));
    }
}
