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

//! Error types for `TrelloFS`

use std::io;
use thiserror::Error;

/// The main error type for `TrelloFS`
#[derive(Error, Debug)]
pub enum Error {
    /// Configuration errors
    #[error("configuration error: {0}")]
    Config(String),

    /// IO errors
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    /// Trello API errors
    #[error("trello API error: {0}")]
    TrelloApi(String),

    /// HTTP request errors
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),

    /// JSON serialization/deserialization errors
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// YAML serialization/deserialization errors
    #[error("YAML error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    /// Resource not found
    #[error("not found: {0}")]
    NotFound(String),

    /// Authentication errors
    #[error("authentication failed: {0}")]
    Auth(String),

    /// Rate limiting
    #[error("rate limited: retry after {0} seconds")]
    RateLimited(u64),

    /// Invalid path
    #[error("invalid path: {0}")]
    InvalidPath(String),

    /// Cache errors
    #[error("cache error: {0}")]
    Cache(String),

    /// Filesystem operation not supported
    #[error("operation not supported: {0}")]
    NotSupported(String),
}

/// A type alias for Results with our Error type
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    /// Convert to a libc error code for FUSE operations
    pub fn to_errno(&self) -> i32 {
        match self {
            Error::NotFound(_) => libc::ENOENT,
            Error::Auth(_) => libc::EACCES,
            Error::NotSupported(_) => libc::ENOSYS,
            Error::Io(e) => e.raw_os_error().unwrap_or(libc::EIO),
            Error::RateLimited(_) => libc::EAGAIN,
            Error::InvalidPath(_) => libc::EINVAL,
            _ => libc::EIO,
        }
    }
}
