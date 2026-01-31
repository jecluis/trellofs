// SPDX-License-Identifier: GPL-3.0-or-later
#![allow(dead_code)]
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

//! `TrelloFS` - A FUSE filesystem for Trello
//!
//! This crate provides a POSIX filesystem interface to Trello, mapping
//! Trello concepts (workspaces, boards, lists, cards) to a filesystem hierarchy.

pub mod config;
pub mod error;
pub mod fs;
pub mod trello;

pub use config::Config;
pub use error::{Error, Result};
