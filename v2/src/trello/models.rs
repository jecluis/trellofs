// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(clippy::struct_field_names)]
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

//! Trello data models
//!
//! These structs represent the data structures returned by the Trello REST API.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A Trello Member (user)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Member {
    /// Unique identifier
    pub id: String,

    /// Username
    pub username: String,

    /// Full name
    pub full_name: String,

    /// Member type (e.g., "normal", "admin")
    #[serde(default)]
    pub member_type: Option<String>,

    /// URL to avatar image
    #[serde(default)]
    pub avatar_url: Option<String>,

    /// Email address (may not always be available)
    #[serde(default)]
    pub email: Option<String>,

    /// Bio/description
    #[serde(default)]
    pub bio: Option<String>,

    /// List of organization IDs the member belongs to
    #[serde(default)]
    pub id_organizations: Vec<String>,
}

/// A Trello Workspace (formerly called Organization)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    /// Unique identifier
    pub id: String,

    /// Name of the workspace
    pub name: String,

    /// Display name
    #[serde(default)]
    pub display_name: String,

    /// Description of the workspace
    #[serde(default)]
    pub desc: Option<String>,

    /// URL-friendly name
    #[serde(default)]
    pub url: Option<String>,

    /// Website URL
    #[serde(default)]
    pub website: Option<String>,

    /// List of board IDs in this workspace
    #[serde(default)]
    pub id_boards: Vec<String>,
}

/// A Trello Board
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Board {
    /// Unique identifier
    pub id: String,

    /// Name of the board
    pub name: String,

    /// Description of the board
    #[serde(default)]
    pub desc: Option<String>,

    /// Whether the board is closed (archived)
    #[serde(default)]
    pub closed: bool,

    /// ID of the workspace this board belongs to
    #[serde(default)]
    pub id_organization: Option<String>,

    /// Whether the board is pinned
    #[serde(default)]
    pub pinned: bool,

    /// Whether the board is starred by the current user
    #[serde(default)]
    pub starred: bool,

    /// URL of the board
    #[serde(default)]
    pub url: Option<String>,

    /// Short URL of the board
    #[serde(default)]
    pub short_url: Option<String>,

    /// Board preferences
    #[serde(default)]
    pub prefs: Option<BoardPrefs>,

    /// Label names configured on this board
    #[serde(default)]
    pub label_names: Option<LabelNames>,

    /// Date of last activity
    #[serde(default)]
    pub date_last_activity: Option<DateTime<Utc>>,

    /// Date of last view
    #[serde(default)]
    pub date_last_view: Option<DateTime<Utc>>,
}

/// Board preferences
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardPrefs {
    /// Permission level for the board
    #[serde(default)]
    pub permission_level: Option<String>,

    /// Background color
    #[serde(default)]
    pub background: Option<String>,

    /// Background image URL
    #[serde(default)]
    pub background_image: Option<String>,

    /// Whether voting is enabled
    #[serde(default)]
    pub voting: Option<String>,

    /// Whether comments are enabled
    #[serde(default)]
    pub comments: Option<String>,
}

/// Label names for a board
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LabelNames {
    #[serde(default)]
    pub green: Option<String>,
    #[serde(default)]
    pub yellow: Option<String>,
    #[serde(default)]
    pub orange: Option<String>,
    #[serde(default)]
    pub red: Option<String>,
    #[serde(default)]
    pub purple: Option<String>,
    #[serde(default)]
    pub blue: Option<String>,
    #[serde(default)]
    pub sky: Option<String>,
    #[serde(default)]
    pub lime: Option<String>,
    #[serde(default)]
    pub pink: Option<String>,
    #[serde(default)]
    pub black: Option<String>,
}

/// A Trello List
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct List {
    /// Unique identifier
    pub id: String,

    /// Name of the list
    pub name: String,

    /// Whether the list is closed (archived)
    #[serde(default)]
    pub closed: bool,

    /// ID of the board this list belongs to
    pub id_board: String,

    /// Position of the list on the board
    #[serde(default)]
    pub pos: f64,

    /// Subscription status
    #[serde(default)]
    pub subscribed: bool,

    /// Soft limit for cards in this list
    #[serde(default)]
    pub soft_limit: Option<i32>,
}

/// A Trello Card
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    /// Unique identifier
    pub id: String,

    /// Name/title of the card
    pub name: String,

    /// Description of the card (Markdown)
    #[serde(default)]
    pub desc: Option<String>,

    /// Whether the card is closed (archived)
    #[serde(default)]
    pub closed: bool,

    /// ID of the board this card belongs to
    pub id_board: String,

    /// ID of the list this card belongs to
    pub id_list: String,

    /// Position of the card in the list
    #[serde(default)]
    pub pos: f64,

    /// Short ID (human-readable number)
    #[serde(default)]
    pub id_short: i64,

    /// Due date
    #[serde(default)]
    pub due: Option<DateTime<Utc>>,

    /// Whether the due date is complete
    #[serde(default)]
    pub due_complete: bool,

    /// Date of last activity
    #[serde(default)]
    pub date_last_activity: Option<DateTime<Utc>>,

    /// URL of the card
    #[serde(default)]
    pub url: Option<String>,

    /// Short URL of the card
    #[serde(default)]
    pub short_url: Option<String>,

    /// List of label IDs
    #[serde(default)]
    pub id_labels: Vec<String>,

    /// List of member IDs assigned to this card
    #[serde(default)]
    pub id_members: Vec<String>,

    /// List of member IDs who voted on this card
    #[serde(default)]
    pub id_members_voted: Vec<String>,

    /// Labels attached to this card
    #[serde(default)]
    pub labels: Vec<Label>,

    /// Attachment cover information
    #[serde(default)]
    pub cover: Option<CardCover>,

    /// Checklist IDs
    #[serde(default)]
    pub id_checklists: Vec<String>,

    /// Badge information (counts)
    #[serde(default)]
    pub badges: Option<CardBadges>,

    /// Whether the current user is subscribed
    #[serde(default)]
    pub subscribed: bool,
}

/// Card cover image information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardCover {
    /// Attachment ID if the cover is from an attachment
    #[serde(default)]
    pub id_attachment: Option<String>,

    /// Cover color
    #[serde(default)]
    pub color: Option<String>,

    /// Cover image URL
    #[serde(default)]
    pub url: Option<String>,

    /// Cover size
    #[serde(default)]
    pub size: Option<String>,

    /// Cover brightness
    #[serde(default)]
    pub brightness: Option<String>,
}

/// Card badges (counts for various items)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardBadges {
    /// Number of attachments
    #[serde(default)]
    pub attachments: i32,

    /// Number of checklists
    #[serde(default)]
    pub checkitems: i32,

    /// Number of checked items
    #[serde(default)]
    pub checkitems_checked: i32,

    /// Number of comments
    #[serde(default)]
    pub comments: i32,

    /// Has a description
    #[serde(default)]
    pub description: bool,

    /// Due date (if any)
    #[serde(default)]
    pub due: Option<DateTime<Utc>>,

    /// Whether the due date is complete
    #[serde(default)]
    pub due_complete: bool,

    /// Number of votes
    #[serde(default)]
    pub votes: i32,

    /// Whether the current user is subscribed
    #[serde(default)]
    pub subscribed: bool,
}

/// A Trello Label
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Label {
    /// Unique identifier
    pub id: String,

    /// ID of the board this label belongs to
    pub id_board: String,

    /// Name of the label
    #[serde(default)]
    pub name: Option<String>,

    /// Color of the label
    #[serde(default)]
    pub color: Option<String>,
}

/// A Trello Checklist
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Checklist {
    /// Unique identifier
    pub id: String,

    /// Name of the checklist
    pub name: String,

    /// ID of the board
    pub id_board: String,

    /// ID of the card this checklist belongs to
    pub id_card: String,

    /// Position
    #[serde(default)]
    pub pos: f64,

    /// Checklist items
    #[serde(default)]
    pub check_items: Vec<CheckItem>,
}

/// A Checklist item
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CheckItem {
    /// Unique identifier
    pub id: String,

    /// Name of the item
    pub name: String,

    /// State ("complete" or "incomplete")
    #[serde(default)]
    pub state: String,

    /// Position
    #[serde(default)]
    pub pos: f64,

    /// ID of the checklist this item belongs to
    #[serde(default)]
    pub id_checklist: String,

    /// Due date
    #[serde(default)]
    pub due: Option<DateTime<Utc>>,
}

/// A Trello Comment (Action)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Comment {
    /// Unique identifier
    pub id: String,

    /// Type of action (usually "commentCard")
    #[serde(rename = "type")]
    pub action_type: String,

    /// Date the comment was created
    pub date: DateTime<Utc>,

    /// ID of the member who created the comment
    pub id_member_creator: String,

    /// Comment data
    pub data: CommentData,

    /// Member who created the comment
    #[serde(default)]
    pub member_creator: Option<MemberSummary>,
}

/// Comment data
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommentData {
    /// The comment text
    #[serde(default)]
    pub text: Option<String>,

    /// Card info
    #[serde(default)]
    pub card: Option<CardSummary>,

    /// Board info
    #[serde(default)]
    pub board: Option<BoardSummary>,

    /// List info
    #[serde(default)]
    pub list: Option<ListSummary>,
}

/// Summary of a card (used in nested responses)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CardSummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub id_short: Option<i64>,
    #[serde(default)]
    pub short_link: Option<String>,
}

/// Summary of a board (used in nested responses)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSummary {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub short_link: Option<String>,
}

/// Summary of a list (used in nested responses)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListSummary {
    pub id: String,
    pub name: String,
}

/// Summary of a member (used in nested responses)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MemberSummary {
    pub id: String,
    pub username: String,
    #[serde(default)]
    pub full_name: Option<String>,
    #[serde(default)]
    pub avatar_url: Option<String>,
}

/// A Trello Attachment
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Attachment {
    /// Unique identifier
    pub id: String,

    /// Filename
    pub name: String,

    /// Original filename
    #[serde(default)]
    pub file_name: Option<String>,

    /// MIME type
    #[serde(default)]
    pub mime_type: Option<String>,

    /// File size in bytes
    #[serde(default)]
    pub bytes: Option<i64>,

    /// URL to the attachment
    #[serde(default)]
    pub url: Option<String>,

    /// Date the attachment was added
    #[serde(default)]
    pub date: Option<DateTime<Utc>>,

    /// ID of the member who added the attachment
    #[serde(default)]
    pub id_member: Option<String>,

    /// Whether this is an upload (vs a link)
    #[serde(default)]
    pub is_upload: bool,

    /// Position
    #[serde(default)]
    pub pos: f64,
}
