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

//! Inode management for `TrelloFS`
//!
//! This module provides a unified inode table that consolidates all filesystem
//! state under a single lock to ensure atomic operations and prevent race
//! conditions during concurrent access.

use std::collections::HashMap;
use std::time::SystemTime;

use fuser::FileType;

/// The root inode number (standard for FUSE)
pub const ROOT_INODE: u64 = 1;

/// Represents the type of Trello entity an inode maps to
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum InodeKind {
    /// Root directory
    Root,

    /// A Trello workspace (organization)
    Workspace { id: String },

    /// A Trello board
    Board { id: String },

    /// A Trello list
    List { id: String },

    /// A Trello card (directory)
    Card { id: String },

    /// Card description file
    CardDescription { card_id: String },

    /// Card metadata file (.metadata)
    CardMetadata { card_id: String },

    /// Board metadata file
    BoardMetadata { board_id: String },

    /// List metadata file
    ListMetadata { list_id: String },

    /// Workspace metadata file
    WorkspaceMetadata { workspace_id: String },

    /// Comments directory for a card
    CommentsDir { card_id: String },

    /// A specific comment file
    Comment { card_id: String, comment_id: String },

    /// Attachments directory for a card
    AttachmentsDir { card_id: String },

    /// A specific attachment file
    Attachment {
        card_id: String,
        attachment_id: String,
    },

    /// Checklists directory for a card
    ChecklistsDir { card_id: String },

    /// A specific checklist file
    Checklist {
        card_id: String,
        checklist_id: String,
    },
}

impl InodeKind {
    /// Get the file type for this inode kind
    pub fn file_type(&self) -> FileType {
        match self {
            InodeKind::Root
            | InodeKind::Workspace { .. }
            | InodeKind::Board { .. }
            | InodeKind::List { .. }
            | InodeKind::Card { .. }
            | InodeKind::CommentsDir { .. }
            | InodeKind::AttachmentsDir { .. }
            | InodeKind::ChecklistsDir { .. } => FileType::Directory,

            InodeKind::CardDescription { .. }
            | InodeKind::CardMetadata { .. }
            | InodeKind::BoardMetadata { .. }
            | InodeKind::ListMetadata { .. }
            | InodeKind::WorkspaceMetadata { .. }
            | InodeKind::Comment { .. }
            | InodeKind::Attachment { .. }
            | InodeKind::Checklist { .. } => FileType::RegularFile,
        }
    }

    /// Check if this inode represents a directory
    pub fn is_dir(&self) -> bool {
        self.file_type() == FileType::Directory
    }

    /// Check if this inode represents a file
    pub fn is_file(&self) -> bool {
        self.file_type() == FileType::RegularFile
    }

    /// Get the Trello ID associated with this inode kind, if any
    pub fn trello_id(&self) -> Option<&str> {
        match self {
            InodeKind::Root => None,
            InodeKind::Workspace { id }
            | InodeKind::Board { id }
            | InodeKind::List { id }
            | InodeKind::Card { id } => Some(id),
            InodeKind::CardDescription { card_id }
            | InodeKind::CardMetadata { card_id }
            | InodeKind::CommentsDir { card_id }
            | InodeKind::Comment { card_id, .. }
            | InodeKind::AttachmentsDir { card_id }
            | InodeKind::Attachment { card_id, .. }
            | InodeKind::ChecklistsDir { card_id }
            | InodeKind::Checklist { card_id, .. } => Some(card_id),
            InodeKind::BoardMetadata { board_id } => Some(board_id),
            InodeKind::ListMetadata { list_id } => Some(list_id),
            InodeKind::WorkspaceMetadata { workspace_id } => Some(workspace_id),
        }
    }
}

/// Metadata for an inode entry
#[derive(Debug, Clone)]
pub struct InodeEntry {
    /// The inode number
    pub ino: u64,

    /// The kind of entity this inode represents
    pub kind: InodeKind,

    /// The parent inode (ROOT_INODE for root's parent)
    pub parent: u64,

    /// Name of this entry (for directory listings)
    pub name: String,

    /// Size in bytes (for files)
    pub size: u64,

    /// Last access time
    pub atime: SystemTime,

    /// Last modification time
    pub mtime: SystemTime,

    /// Creation time
    pub ctime: SystemTime,

    /// Content for file nodes (description, metadata, etc.)
    pub content: Option<String>,
}

impl InodeEntry {
    /// Create a new inode entry
    pub fn new(ino: u64, kind: InodeKind, parent: u64, name: String) -> Self {
        let now = SystemTime::now();
        Self {
            ino,
            kind,
            parent,
            name,
            size: 0,
            atime: now,
            // TODO: we will want to make 'mtime' and 'ctime' actual values provided by trello's
            // TODO: API responses for the various entities, defaulting to 'now' if not provided.
            mtime: now,
            ctime: now,
            content: None,
        }
    }

    /// Set the size of this entry
    #[must_use]
    pub fn with_size(mut self, size: u64) -> Self {
        self.size = size;
        self
    }

    /// Set the modification time
    #[must_use]
    pub fn with_mtime(mut self, mtime: SystemTime) -> Self {
        self.mtime = mtime;
        self
    }

    /// Set the content for file nodes
    #[must_use]
    pub fn with_content(mut self, content: String) -> Self {
        self.size = content.len() as u64;
        self.content = Some(content);
        self
    }

    /// Get the file type for this entry
    pub fn file_type(&self) -> FileType {
        self.kind.file_type()
    }

    /// Check if this entry is a directory
    #[must_use]
    pub fn is_dir(&self) -> bool {
        self.kind.is_dir()
    }

    /// Check if this entry is a file
    #[must_use]
    pub fn is_file(&self) -> bool {
        self.kind.is_file()
    }
}

/// Internal state of the inode table, protected by a single lock.
///
/// We protect this state with a single lock so we can easily achieve transactional
/// semantics, even if all requests are thus serialized. Given trellofs' scope and
/// purpose, we don't expect this to significantly affect the filesystem's performance.
#[derive(Debug)]
struct InodeTableInner {
    /// Counter for generating new inode numbers
    next_ino: u64,

    /// Map from inode number to entry
    entries: HashMap<u64, InodeEntry>,

    /// Reverse map from `InodeKind` to inode number (for deduplication)
    ///
    /// NOTE: `kind_to_ino` ensures we don't have duplicate child entries in the filesystem.
    /// Consider that each `InodeKind` will only match another `InodeKind` if all its values
    /// match.
    ///
    /// That means, each trello entity (which are unique by nature) will only ever map to a
    /// specific `InodeKind`. And this works because, e.g., a given card will always only
    /// belong to a given list, which in turn will belong to only one board, which in turn
    /// belongs to only one workspace.
    kind_to_ino: HashMap<InodeKind, u64>,

    /// Map from path to inode number
    path_to_ino: HashMap<String, u64>,

    /// Children mapping (parent_ino -> Vec<child_ino>)
    children: HashMap<u64, Vec<u64>>,
}

impl InodeTableInner {
    fn new() -> Self {
        let mut inner = Self {
            next_ino: ROOT_INODE + 1,
            entries: HashMap::new(),
            kind_to_ino: HashMap::new(),
            path_to_ino: HashMap::new(),
            children: HashMap::new(),
        };

        // Initialize the root inode
        let root_entry = InodeEntry::new(ROOT_INODE, InodeKind::Root, ROOT_INODE, "/".to_string());
        inner.entries.insert(ROOT_INODE, root_entry);
        inner.kind_to_ino.insert(InodeKind::Root, ROOT_INODE);
        inner.path_to_ino.insert("/".to_string(), ROOT_INODE);
        inner.children.insert(ROOT_INODE, Vec::new());

        inner
    }

    /// Allocate a new inode number
    fn alloc_ino(&mut self) -> u64 {
        let ino = self.next_ino;
        self.next_ino += 1;
        ino
    }

    /// Compute the path for a node given its parent and name
    fn compute_path(&self, parent_ino: u64, name: &str) -> String {
        let parent_path = self
            .path_to_ino
            .iter()
            .find(|&(_, &ino)| ino == parent_ino)
            .map(|(path, _)| path.as_str())
            .unwrap_or("/");

        if parent_path == "/" {
            format!("/{name}")
        } else {
            format!("{parent_path}/{name}")
        }
    }
}

/// The inode table manages all inodes in the filesystem.
///
/// All state is consolidated under a single `RwLock` to ensure atomic
/// operations. This prevents race conditions that could occur if different
/// pieces of inode state (entries, parents, children, paths) were protected
/// by separate locks.
///
/// We are choosing to serialize operations on the inode table in detriment of parallelism.
/// However, we believe that this will not have a significant impact in trellofs' performance,
/// given its nature and scope.
pub struct InodeTable {
    inner: std::sync::RwLock<InodeTableInner>,
}

impl InodeTable {
    /// Create a new inode table with the root inode initialized
    pub fn new() -> Self {
        Self {
            inner: std::sync::RwLock::new(InodeTableInner::new()),
        }
    }

    /// Get an inode entry by inode number
    pub fn get(&self, ino: u64) -> Option<InodeEntry> {
        let inner = self.inner.read().unwrap();
        inner.entries.get(&ino).cloned()
    }

    /// Get an inode number by kind, if it already exists
    pub fn get_by_kind(&self, kind: &InodeKind) -> Option<u64> {
        let inner = self.inner.read().unwrap();
        inner.kind_to_ino.get(kind).copied()
    }

    /// Get an inode number by path
    pub fn get_by_path(&self, path: &str) -> Option<u64> {
        let inner = self.inner.read().unwrap();
        inner.path_to_ino.get(path).copied()
    }

    /// Insert a new inode entry atomically, returning the inode number.
    ///
    /// This operation is atomic - all internal state (entries, kind_to_ino,
    /// path_to_ino, children) is updated under a single lock acquisition.
    ///
    /// If an entry with the same `InodeKind` already exists, it will be updated
    /// and the existing inode number will be returned.
    pub fn insert(&self, kind: InodeKind, parent: u64, name: String) -> u64 {
        let mut inner = self.inner.write().unwrap();

        // Check if we already have this kind (deduplication)
        if let Some(&existing_ino) = inner.kind_to_ino.get(&kind) {
            // TODO: we probably should be updating 'mtime' here.

            // Find and remove old path first
            let old_path: Option<String> = inner
                .path_to_ino
                .iter()
                .find(|&(_, &ino)| ino == existing_ino)
                .map(|(path, _)| path.clone());

            if let Some(old_path) = old_path {
                inner.path_to_ino.remove(&old_path);
            }

            // Compute and insert new path
            let new_path = inner.compute_path(parent, &name);
            inner.path_to_ino.insert(new_path, existing_ino);

            // Now update the entry
            if let Some(entry) = inner.entries.get_mut(&existing_ino) {
                entry.name = name;
                entry.parent = parent;
            }

            return existing_ino;
        }

        // Allocate a new inode number
        let ino = inner.alloc_ino();
        let path = inner.compute_path(parent, &name);

        let entry = InodeEntry::new(ino, kind.clone(), parent, name);

        // Update all state atomically
        inner.entries.insert(ino, entry);
        inner.kind_to_ino.insert(kind, ino);
        inner.path_to_ino.insert(path, ino);
        inner.children.entry(parent).or_default().push(ino);
        inner.children.entry(ino).or_default(); // Initialize children list for directories

        ino
    }

    /// Insert an entry with content (for file nodes)
    pub fn insert_with_content(
        &self,
        kind: InodeKind,
        parent: u64,
        name: String,
        content: String,
    ) -> u64 {
        let ino = self.insert(kind, parent, name);

        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(&ino) {
            entry.size = content.len() as u64;
            entry.content = Some(content);
        }

        ino
    }

    /// Insert an entry with a specific size
    pub fn insert_with_size(&self, kind: InodeKind, parent: u64, name: String, size: u64) -> u64 {
        let ino = self.insert(kind, parent, name);

        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(&ino) {
            entry.size = size;
        }

        ino
    }

    /// Update the size of an inode
    pub fn update_size(&self, ino: u64, size: u64) {
        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(&ino) {
            entry.size = size;
        }
    }

    /// Update the content of a file inode
    pub fn update_content(&self, ino: u64, content: String) {
        let mut inner = self.inner.write().unwrap();
        if let Some(entry) = inner.entries.get_mut(&ino) {
            entry.size = content.len() as u64;
            entry.content = Some(content);
            entry.mtime = SystemTime::now();
        }
    }

    /// Remove an inode entry atomically.
    ///
    /// This removes the entry from all internal maps and updates the parent's
    /// children list, all under a single lock.
    pub fn remove(&self, ino: u64) -> Option<InodeEntry> {
        let mut inner = self.inner.write().unwrap();

        // Don't allow removing the root
        if ino == ROOT_INODE {
            return None;
        }

        if let Some(entry) = inner.entries.remove(&ino) {
            // Remove from kind_to_ino
            inner.kind_to_ino.remove(&entry.kind);

            // Remove from path_to_ino
            let path_to_remove: Option<String> = inner
                .path_to_ino
                .iter()
                .find(|&(_, &i)| i == ino)
                .map(|(path, _)| path.clone());
            if let Some(path) = path_to_remove {
                inner.path_to_ino.remove(&path);
            }

            // Remove from parent's children list
            if let Some(siblings) = inner.children.get_mut(&entry.parent) {
                siblings.retain(|&child_ino| child_ino != ino);
            }

            // Remove this node's children list
            inner.children.remove(&ino);

            Some(entry)
        } else {
            None
        }
    }

    /// Remove an inode and all its descendants recursively.
    ///
    /// Returns the list of all removed entries.
    pub fn remove_recursive(&self, ino: u64) -> Vec<InodeEntry> {
        let mut inner = self.inner.write().unwrap();
        let mut removed = Vec::new();

        // Don't allow removing the root
        if ino == ROOT_INODE {
            return removed;
        }

        // Collect all descendants first
        let mut to_remove = vec![ino];
        let mut i = 0;
        while i < to_remove.len() {
            let current = to_remove[i];
            if let Some(children) = inner.children.get(&current) {
                to_remove.extend(children.iter().copied());
            }
            i += 1;
        }

        // Remove in reverse order (children first)
        for &remove_ino in to_remove.iter().rev() {
            if let Some(entry) = inner.entries.remove(&remove_ino) {
                inner.kind_to_ino.remove(&entry.kind);

                let path_to_remove: Option<String> = inner
                    .path_to_ino
                    .iter()
                    .find(|&(_, &i)| i == remove_ino)
                    .map(|(path, _)| path.clone());
                if let Some(path) = path_to_remove {
                    inner.path_to_ino.remove(&path);
                }

                inner.children.remove(&remove_ino);
                removed.push(entry);
            }
        }

        // Update the original parent's children list
        if let Some(first_entry) = removed.last() {
            if let Some(siblings) = inner.children.get_mut(&first_entry.parent) {
                siblings.retain(|&child_ino| child_ino != ino);
            }
        }

        removed
    }

    /// Get all children of a parent inode
    pub fn get_children(&self, parent_ino: u64) -> Vec<InodeEntry> {
        let inner = self.inner.read().unwrap();

        inner
            .children
            .get(&parent_ino)
            .map(|child_inos| {
                child_inos
                    .iter()
                    .filter_map(|&ino| inner.entries.get(&ino).cloned())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get child inode numbers for a parent
    pub fn get_child_inos(&self, parent_ino: u64) -> Vec<u64> {
        let inner = self.inner.read().unwrap();
        inner.children.get(&parent_ino).cloned().unwrap_or_default()
    }

    /// Check if a parent has any children
    pub fn has_children(&self, parent_ino: u64) -> bool {
        let inner = self.inner.read().unwrap();
        inner
            .children
            .get(&parent_ino)
            .is_some_and(|children| !children.is_empty())
    }

    /// Find a child by name
    pub fn find_child(&self, parent_ino: u64, name: &str) -> Option<InodeEntry> {
        let inner = self.inner.read().unwrap();

        inner.children.get(&parent_ino).and_then(|child_inos| {
            child_inos.iter().find_map(|&ino| {
                inner
                    .entries
                    .get(&ino)
                    .filter(|entry| entry.name == name)
                    .cloned()
            })
        })
    }

    /// Get the parent inode for a given inode
    pub fn get_parent(&self, ino: u64) -> Option<u64> {
        let inner = self.inner.read().unwrap();
        inner.entries.get(&ino).map(|entry| entry.parent)
    }

    /// Clear all entries except the root
    pub fn clear(&self) {
        let mut inner = self.inner.write().unwrap();

        // Save the root entry
        let root_entry = inner.entries.get(&ROOT_INODE).cloned();

        inner.entries.clear();
        inner.kind_to_ino.clear();
        inner.path_to_ino.clear();
        inner.children.clear();

        // Restore root
        if let Some(root) = root_entry {
            inner.entries.insert(ROOT_INODE, root);
            inner.kind_to_ino.insert(InodeKind::Root, ROOT_INODE);
            inner.path_to_ino.insert("/".to_string(), ROOT_INODE);
            inner.children.insert(ROOT_INODE, Vec::new());
        }

        // Reset the counter
        inner.next_ino = ROOT_INODE + 1;
    }

    /// Get the total number of inodes
    pub fn len(&self) -> usize {
        let inner = self.inner.read().unwrap();
        inner.entries.len()
    }

    /// Check if the table is empty (only root)
    pub fn is_empty(&self) -> bool {
        self.len() <= 1
    }

    /// Execute a function with read access to an entry
    ///
    /// This is useful when we need to read an entry and perform some
    /// computation without cloning the entry.
    pub fn with_entry<F, R>(&self, ino: u64, f: F) -> Option<R>
    where
        F: FnOnce(&InodeEntry) -> R,
    {
        let inner = self.inner.read().unwrap();
        inner.entries.get(&ino).map(f)
    }

    /// Execute a function with write access to an entry
    ///
    /// This is useful when you need to modify an entry in place.
    pub fn with_entry_mut<F, R>(&self, ino: u64, f: F) -> Option<R>
    where
        F: FnOnce(&mut InodeEntry) -> R,
    {
        let mut inner = self.inner.write().unwrap();
        inner.entries.get_mut(&ino).map(f)
    }
}

impl Default for InodeTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_table_has_root() {
        let table = InodeTable::new();
        assert!(table.get(ROOT_INODE).is_some());
        assert_eq!(table.get(ROOT_INODE).unwrap().name, "/");
    }

    #[test]
    fn test_insert_and_get() {
        let table = InodeTable::new();
        let kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ino = table.insert(kind.clone(), ROOT_INODE, "My Workspace".to_string());

        assert!(ino > ROOT_INODE);

        let entry = table.get(ino).unwrap();
        assert_eq!(entry.name, "My Workspace");
        assert_eq!(entry.parent, ROOT_INODE);
        assert!(matches!(entry.kind, InodeKind::Workspace { id } if id == "ws1"));
    }

    #[test]
    fn test_deduplication() {
        let table = InodeTable::new();
        let kind = InodeKind::Board {
            id: "board1".to_string(),
        };

        let ino1 = table.insert(kind.clone(), ROOT_INODE, "Board".to_string());
        let ino2 = table.insert(kind.clone(), ROOT_INODE, "Board".to_string());

        assert_eq!(ino1, ino2);
    }

    #[test]
    fn test_get_children() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind, ROOT_INODE, "Workspace 1".to_string());

        let board1_kind = InodeKind::Board {
            id: "b1".to_string(),
        };
        let board2_kind = InodeKind::Board {
            id: "b2".to_string(),
        };
        table.insert(board1_kind, ws_ino, "Board 1".to_string());
        table.insert(board2_kind, ws_ino, "Board 2".to_string());

        let children = table.get_children(ws_ino);
        assert_eq!(children.len(), 2);
    }

    #[test]
    fn test_find_child() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        table.insert(ws_kind, ROOT_INODE, "My Workspace".to_string());

        let child = table.find_child(ROOT_INODE, "My Workspace");
        assert!(child.is_some());

        let not_found = table.find_child(ROOT_INODE, "Nonexistent");
        assert!(not_found.is_none());
    }

    #[test]
    fn test_file_types() {
        assert!(InodeKind::Root.is_dir());
        assert!(
            InodeKind::Workspace {
                id: "x".to_string()
            }
            .is_dir()
        );
        assert!(
            InodeKind::Board {
                id: "x".to_string()
            }
            .is_dir()
        );
        assert!(
            InodeKind::CardDescription {
                card_id: "x".to_string()
            }
            .is_file()
        );
        assert!(
            InodeKind::CardMetadata {
                card_id: "x".to_string()
            }
            .is_file()
        );
    }

    #[test]
    fn test_remove() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind.clone(), ROOT_INODE, "Workspace".to_string());

        assert!(table.get(ws_ino).is_some());
        assert!(table.get_by_kind(&ws_kind).is_some());

        let removed = table.remove(ws_ino);
        assert!(removed.is_some());
        assert!(table.get(ws_ino).is_none());
        assert!(table.get_by_kind(&ws_kind).is_none());
    }

    #[test]
    fn test_remove_recursive() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind, ROOT_INODE, "Workspace".to_string());

        let board_kind = InodeKind::Board {
            id: "b1".to_string(),
        };
        let board_ino = table.insert(board_kind, ws_ino, "Board".to_string());

        let list_kind = InodeKind::List {
            id: "l1".to_string(),
        };
        let list_ino = table.insert(list_kind, board_ino, "List".to_string());

        // All three should exist
        assert!(table.get(ws_ino).is_some());
        assert!(table.get(board_ino).is_some());
        assert!(table.get(list_ino).is_some());

        // Remove workspace recursively
        let removed = table.remove_recursive(ws_ino);
        assert_eq!(removed.len(), 3);

        // All should be gone
        assert!(table.get(ws_ino).is_none());
        assert!(table.get(board_ino).is_none());
        assert!(table.get(list_ino).is_none());
    }

    #[test]
    fn test_insert_with_content() {
        let table = InodeTable::new();

        let kind = InodeKind::CardDescription {
            card_id: "card1".to_string(),
        };
        let content = "This is the card description.".to_string();
        let ino = table.insert_with_content(
            kind,
            ROOT_INODE,
            "description.md".to_string(),
            content.clone(),
        );

        let entry = table.get(ino).unwrap();
        assert_eq!(entry.size, content.len() as u64);
        assert_eq!(entry.content, Some(content));
    }

    #[test]
    fn test_path_tracking() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind, ROOT_INODE, "workspace".to_string());

        let board_kind = InodeKind::Board {
            id: "b1".to_string(),
        };
        let board_ino = table.insert(board_kind, ws_ino, "board".to_string());

        assert_eq!(table.get_by_path("/workspace"), Some(ws_ino));
        assert_eq!(table.get_by_path("/workspace/board"), Some(board_ino));
    }

    #[test]
    fn test_has_children() {
        let table = InodeTable::new();

        assert!(!table.has_children(ROOT_INODE));

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        table.insert(ws_kind, ROOT_INODE, "Workspace".to_string());

        assert!(table.has_children(ROOT_INODE));
    }

    #[test]
    fn test_clear() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind, ROOT_INODE, "Workspace".to_string());

        assert!(table.get(ws_ino).is_some());

        table.clear();

        assert!(table.get(ws_ino).is_none());
        assert!(table.get(ROOT_INODE).is_some()); // Root should still exist
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn test_with_entry() {
        let table = InodeTable::new();

        let result = table.with_entry(ROOT_INODE, |entry| entry.name.clone());
        assert_eq!(result, Some("/".to_string()));

        let missing = table.with_entry(999, |entry| entry.name.clone());
        assert!(missing.is_none());
    }

    #[test]
    fn test_with_entry_mut() {
        let table = InodeTable::new();

        let ws_kind = InodeKind::Workspace {
            id: "ws1".to_string(),
        };
        let ws_ino = table.insert(ws_kind, ROOT_INODE, "Workspace".to_string());

        table.with_entry_mut(ws_ino, |entry| {
            entry.size = 42;
        });

        let entry = table.get(ws_ino).unwrap();
        assert_eq!(entry.size, 42);
    }
}
