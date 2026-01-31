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

//! `TrelloFS` FUSE filesystem implementation
//!
//! This module implements the FUSE filesystem trait to map Trello's data model
//! to a POSIX filesystem hierarchy.

use std::ffi::OsStr;
use std::sync::Arc;
use std::time::Duration;

use fuser::{
    FileAttr, FileType, Filesystem, ReplyAttr, ReplyData, ReplyDirectory, ReplyEntry, Request,
};
use tokio::runtime::Runtime;
use tracing::{debug, error, instrument, warn};

use super::inode::{InodeEntry, InodeKind, InodeTable, ROOT_INODE};
use crate::config::Config;
use crate::trello::{Board, Card, Client, List, Workspace};

/// TTL for FUSE attribute caching
const TTL: Duration = Duration::from_secs(1);

/// Block size for the filesystem
const BLOCK_SIZE: u32 = 4096;

/// Sanitize a string for use as a filename
fn sanitize_filename(name: &str) -> String {
    name.chars()
        .map(|c| match c {
            '/' | '\\' | '\0' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect::<String>()
        .trim()
        .to_string()
}

/// Create file attributes from an inode entry
#[allow(unsafe_code)]
fn make_attr(entry: &InodeEntry) -> FileAttr {
    // TODO: allow specifying "not world readable" in FS options.
    // TODO: reasoning being that we may not want to mount the fs as readable to other users.
    let perm = match entry.file_type() {
        FileType::Directory => 0o755,
        _ => 0o644,
    };

    let nlink = match entry.file_type() {
        // NOTE: directory hard links should be 2 (itself and '.') + number of immediate children
        // NOTE: directories. however, for simplicity's sake, and being a FUSE fs, we will ignore
        // NOTE: this until someone actually complains with a valid use-case.
        FileType::Directory => 2,
        // NOTE: everything else just has 1 hard link by default, unless further hard linked.
        _ => 1,
    };

    FileAttr {
        ino: entry.ino,
        size: entry.size,
        blocks: entry.size.div_ceil(u64::from(BLOCK_SIZE)),
        atime: entry.atime,
        mtime: entry.mtime,
        ctime: entry.ctime,
        crtime: entry.ctime,
        kind: entry.file_type(),
        perm,
        nlink,
        uid: unsafe { libc::getuid() },
        gid: unsafe { libc::getgid() },
        rdev: 0,
        blksize: BLOCK_SIZE,
        flags: 0,
    }
}

/// The main `TrelloFS` filesystem structure
pub struct TrelloFs {
    /// Trello API client
    client: Client,

    /// Configuration
    config: Config,

    /// Tokio runtime for async operations
    runtime: Runtime,

    /// Unified inode table (all filesystem state under a single lock)
    inodes: Arc<InodeTable>,
}

impl TrelloFs {
    /// Create a new `TrelloFS` instance
    pub fn new(client: Client, config: Config) -> Self {
        let runtime = Runtime::new().expect("failed to create tokio runtime");

        Self {
            client,
            config,
            runtime,
            inodes: Arc::new(InodeTable::new()),
        }
    }

    /// Register a workspace in the filesystem
    fn register_workspace(&self, workspace: &Workspace) -> u64 {
        let kind = InodeKind::Workspace {
            id: workspace.id.clone(),
        };
        let name = sanitize_filename(&workspace.display_name);
        self.inodes.insert(kind, ROOT_INODE, name)
    }

    /// Register a board in the filesystem
    fn register_board(&self, parent_ino: u64, board: &Board) -> u64 {
        let kind = InodeKind::Board {
            id: board.id.clone(),
        };
        let name = sanitize_filename(&board.name);
        self.inodes.insert(kind, parent_ino, name)
    }

    /// Register a list in the filesystem
    fn register_list(&self, parent_ino: u64, list: &List) -> u64 {
        let kind = InodeKind::List {
            id: list.id.clone(),
        };
        let name = sanitize_filename(&list.name);
        self.inodes.insert(kind, parent_ino, name)
    }

    /// Register a card in the filesystem
    fn register_card(&self, parent_ino: u64, card: &Card) -> u64 {
        let kind = InodeKind::Card {
            id: card.id.clone(),
        };
        let name = sanitize_filename(&card.name);
        self.inodes.insert(kind, parent_ino, name)
    }

    /// Register card files (description, metadata)
    fn register_card_files(&self, parent_ino: u64, card: &Card) -> Vec<u64> {
        let mut inos = Vec::new();

        // Description file
        let desc_kind = InodeKind::CardDescription {
            card_id: card.id.clone(),
        };
        let desc_content = card.desc.clone().unwrap_or_default();
        let desc_ino = self.inodes.insert_with_content(
            desc_kind,
            parent_ino,
            "description.md".to_string(),
            desc_content,
        );
        inos.push(desc_ino);

        // Metadata file
        if self.config.filesystem.show_metadata_files {
            let meta_kind = InodeKind::CardMetadata {
                card_id: card.id.clone(),
            };
            let metadata = serde_json::to_string_pretty(card).unwrap_or_else(|_| "{}".to_string());
            let meta_ino = self.inodes.insert_with_content(
                meta_kind,
                parent_ino,
                ".metadata".to_string(),
                metadata,
            );
            inos.push(meta_ino);
        }

        inos
    }

    /// Load workspaces from Trello
    fn load_workspaces(&self) -> Vec<u64> {
        debug!("loading workspaces from Trello");

        let result = self
            .runtime
            .block_on(async { self.client.get_workspaces().await });

        match result {
            Ok(workspaces) => {
                let mut inos = Vec::new();
                for workspace in workspaces {
                    let ino = self.register_workspace(&workspace);
                    inos.push(ino);
                }
                inos
            }
            Err(e) => {
                error!("failed to load workspaces: {}", e);
                Vec::new()
            }
        }
    }

    /// Load boards for a workspace
    fn load_boards(&self, parent_ino: u64, workspace_id: &str) -> Vec<u64> {
        debug!("loading boards for workspace {}", workspace_id);

        let result = self
            .runtime
            .block_on(async { self.client.get_workspace_boards(workspace_id).await });

        match result {
            Ok(boards) => {
                let mut inos = Vec::new();
                for board in boards {
                    let ino = self.register_board(parent_ino, &board);
                    inos.push(ino);
                }
                inos
            }
            Err(e) => {
                error!("failed to load boards: {}", e);
                Vec::new()
            }
        }
    }

    /// Load lists for a board
    fn load_lists(&self, parent_ino: u64, board_id: &str) -> Vec<u64> {
        debug!("loading lists for board {}", board_id);

        let result = self
            .runtime
            .block_on(async { self.client.get_lists(board_id).await });

        match result {
            Ok(lists) => {
                let mut inos = Vec::new();
                for list in lists {
                    let ino = self.register_list(parent_ino, &list);
                    inos.push(ino);
                }
                inos
            }
            Err(e) => {
                error!("failed to load lists: {}", e);
                Vec::new()
            }
        }
    }

    /// Load cards for a list
    fn load_cards(&self, parent_ino: u64, list_id: &str) -> Vec<u64> {
        debug!("loading cards for list {}", list_id);

        let result = self
            .runtime
            .block_on(async { self.client.get_list_cards(list_id).await });

        match result {
            Ok(cards) => {
                let mut inos = Vec::new();
                for card in cards {
                    let ino = self.register_card(parent_ino, &card);
                    inos.push(ino);
                }
                inos
            }
            Err(e) => {
                error!("failed to load cards: {}", e);
                Vec::new()
            }
        }
    }

    /// Load card files (description, metadata) for a card
    fn load_card_files(&self, parent_ino: u64) -> Vec<u64> {
        // Get the card data from the entry
        let entry = match self.inodes.get(parent_ino) {
            Some(e) => e,
            None => return Vec::new(),
        };

        let card_id = match &entry.kind {
            InodeKind::Card { id } => id.clone(),
            _ => return Vec::new(),
        };

        // We need to fetch the card data to get description
        let result = self
            .runtime
            .block_on(async { self.client.get_card(&card_id).await });

        match result {
            Ok(card) => self.register_card_files(parent_ino, &card),
            Err(e) => {
                error!("failed to load card {}: {}", card_id, e);
                Vec::new()
            }
        }
    }

    /// Get children for a directory, loading from Trello if needed
    fn get_or_load_children(&self, ino: u64) -> Vec<u64> {
        // Check if we already have children
        if self.inodes.has_children(ino) {
            return self.inodes.get_child_inos(ino);
        }

        // Need to load children based on node type
        let entry = match self.inodes.get(ino) {
            Some(e) => e,
            None => return Vec::new(),
        };

        match &entry.kind {
            InodeKind::Root => self.load_workspaces(),
            InodeKind::Workspace { id } => self.load_boards(ino, id),
            InodeKind::Board { id } => self.load_lists(ino, id),
            InodeKind::List { id } => self.load_cards(ino, id),
            InodeKind::Card { .. } => self.load_card_files(ino),
            _ => Vec::new(),
        }
    }
}

impl Filesystem for TrelloFs {
    /// Obtain an inode's attributes.
    ///
    /// The file handle `fh` is ignored -- it doesn't matter for TrelloFS.
    #[instrument(skip(self, _req, reply), fields(ino = ino))]
    fn getattr(&mut self, _req: &Request<'_>, ino: u64, _fh: Option<u64>, reply: ReplyAttr) {
        debug!("getattr(ino={ino})");

        if let Some(entry) = self.inodes.get(ino) {
            reply.attr(&TTL, &make_attr(&entry));
        } else {
            warn!("getattr: inode {ino} not found");
            reply.error(libc::ENOENT);
        }
    }

    #[instrument(skip(self, _req, reply), fields(parent = parent, name = ?name))]
    fn lookup(&mut self, _req: &Request<'_>, parent: u64, name: &OsStr, reply: ReplyEntry) {
        let name_str = name.to_string_lossy();
        debug!("lookup(parent={parent}, name={name_str})");

        // Ensure children are loaded
        let _ = self.get_or_load_children(parent);

        // Find child by name
        if let Some(entry) = self.inodes.find_child(parent, &name_str) {
            reply.entry(&TTL, &make_attr(&entry), 0);
        } else {
            reply.error(libc::ENOENT);
        }
    }

    #[instrument(skip(self, _req, reply), fields(ino = ino))]
    fn readdir(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _fh: u64,
        offset: i64,
        mut reply: ReplyDirectory,
    ) {
        debug!("readdir(ino={ino}, offset={offset})");

        let entry = match self.inodes.get(ino) {
            Some(e) => e,
            None => {
                reply.error(libc::ENOENT);
                return;
            }
        };

        if !entry.is_dir() {
            reply.error(libc::ENOTDIR);
            return;
        }

        // Load children if needed
        let child_inos = self.get_or_load_children(ino);

        // Get parent inode
        let parent_ino = self.inodes.get_parent(ino).unwrap_or(ino);

        // Build entries list: ".", "..", then children
        let mut entries: Vec<(u64, FileType, String)> = vec![
            (ino, FileType::Directory, ".".to_string()),
            (parent_ino, FileType::Directory, "..".to_string()),
        ];

        for &child_ino in &child_inos {
            if let Some(child_entry) = self.inodes.get(child_ino) {
                entries.push((child_ino, child_entry.file_type(), child_entry.name.clone()));
            }
        }

        // Return entries starting from offset
        for (i, (entry_ino, file_type, name)) in entries.iter().enumerate().skip(offset as usize) {
            let buffer_full = reply.add(*entry_ino, (i + 1) as i64, *file_type, name);
            if buffer_full {
                break;
            }
        }

        reply.ok();
    }

    #[instrument(skip(self, _req, reply), fields(ino = ino))]
    fn read(
        &mut self,
        _req: &Request<'_>,
        ino: u64,
        _fh: u64,
        offset: i64,
        size: u32,
        _flags: i32,
        _lock_owner: Option<u64>,
        reply: ReplyData,
    ) {
        debug!("read(ino={ino}, offset={offset}, size={size})");

        let entry = match self.inodes.get(ino) {
            Some(e) => e,
            None => {
                reply.error(libc::ENOENT);
                return;
            }
        };

        // Only files can be read
        if entry.is_dir() {
            reply.error(libc::EISDIR);
            return;
        }

        // Get the content
        let content = entry.content.as_deref().unwrap_or("");
        let content_bytes = content.as_bytes();

        let start = offset as usize;
        if start >= content_bytes.len() {
            reply.data(&[]);
        } else {
            let end = std::cmp::min(start + size as usize, content_bytes.len());
            reply.data(&content_bytes[start..end]);
        }
    }

    fn open(&mut self, _req: &Request<'_>, ino: u64, _flags: i32, reply: fuser::ReplyOpen) {
        debug!("open(ino={ino})");

        if self.inodes.get(ino).is_some() {
            reply.opened(0, 0);
        } else {
            reply.error(libc::ENOENT);
        }
    }

    fn opendir(&mut self, _req: &Request<'_>, ino: u64, _flags: i32, reply: fuser::ReplyOpen) {
        debug!("opendir(ino={ino})");

        if self.inodes.get(ino).is_some() {
            reply.opened(0, 0);
        } else {
            reply.error(libc::ENOENT);
        }
    }
}
