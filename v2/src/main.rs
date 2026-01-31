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

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use tracing::info;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod error;
mod fs;
mod trello;

/// `TrelloFS` - A FUSE filesystem for Trello
#[derive(Parser, Debug)]
#[command(name = "trellofs")]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Mount point for the filesystem
    mount: PathBuf,

    /// Path to the configuration file
    #[arg(short, long, default_value = "trellofs.config.yaml")]
    config: PathBuf,

    /// Enable debug logging
    #[arg(short, long)]
    debug: bool,

    /// Run in foreground (don't daemonize)
    #[arg(short, long)]
    foreground: bool,
}

fn setup_logging(debug: bool) {
    let filter = if debug {
        EnvFilter::new("debug")
    } else {
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"))
    };

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer())
        .init();
}

fn main() -> Result<()> {
    let args = Args::parse();

    setup_logging(args.debug);

    info!("trellofs v2 starting up");
    info!("config file: {:?}", args.config);
    info!("mount point: {:?}", args.mount);

    // Load configuration
    let config = config::Config::load(&args.config)
        .with_context(|| format!("error loading config {}", args.config.display()))?;
    info!("configuration loaded successfully");

    // Create the Trello API client
    let trello_client = trello::Client::new(config.auth.api_key.clone(), config.auth.token.clone());
    info!("trello client initialized");

    // Create and mount the filesystem
    let filesystem = fs::TrelloFs::new(trello_client, config);

    info!("mounting filesystem at {:?}", args.mount);

    let options = vec![
        fuser::MountOption::RO, // Start as read-only for now
        fuser::MountOption::FSName("trellofs".to_string()),
    ];

    if args.foreground {
        fuser::mount2(filesystem, &args.mount, &options)?;
    } else {
        // For now, just run in foreground
        // TODO: Implement proper daemonization
        fuser::mount2(filesystem, &args.mount, &options)?;
    }

    info!("trellofs unmounted, shutting down");
    Ok(())
}
