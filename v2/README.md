# TrelloFS v2

A FUSE filesystem for interacting with Trello, written in Rust.

TrelloFS maps Trello's data model to a POSIX filesystem hierarchy, allowing you
to navigate your Trello workspaces, boards, lists, and cards using standard
filesystem tools.

## Filesystem Hierarchy

```
/trellofs/
├── <workspace-name>/
│   ├── .metadata              # JSON with workspace info
│   └── <board-name>/
│       ├── .metadata          # JSON with board info
│       └── <list-name>/
│           ├── .metadata      # JSON with list info
│           └── <card-name>/
│               ├── description.md   # Card description (Markdown)
│               └── .metadata        # JSON with card details
```

## Requirements

- Linux (FUSE support required)
- Rust 1.85 or later (Rust 2024 edition)
- FUSE libraries (`libfuse-dev` on Debian/Ubuntu, `fuse-devel` on Fedora)
- Trello API credentials

## Building

```bash
cd v2
cargo build --release
```

The binary will be located at `target/release/trellofs`.

## Configuration

Create a configuration file (default: `trellofs.config.yaml`):

```yaml
version: 2
auth:
    api_key: "your_api_key_here"
    token: "your_token_here"

# Optional settings
cache:
    ttl_seconds: 300 # Cache TTL in seconds (default: 300)
    max_items: 10000 # Maximum cache entries (default: 10000)

filesystem:
    show_metadata_files: true # Show .metadata files (default: true)
    description_extension: "md" # Extension for description files (default: "md")
    read_only: true # Read-only mode (default: true)
```

## Obtaining Trello API Credentials

1. Go to [Trello's Developer Portal](https://trello.com/app-key)
2. Copy your API Key
3. Click on "Token" link to generate a token with appropriate permissions
4. Add both values to your configuration file

**Security Note**: Keep your configuration file secure! Consider restricting
file permissions:

```bash
chmod 600 trellofs.config.yaml
```

## Usage

```bash
# Mount the filesystem
trellofs --config trellofs.config.yaml --mount /path/to/mountpoint

# Run in foreground with debug output
trellofs --config trellofs.config.yaml --mount /path/to/mountpoint --foreground --debug

# Show help
trellofs --help
```

### Options

| Option         | Short | Description                                                  |
| -------------- | ----- | ------------------------------------------------------------ |
| `--config`     | `-c`  | Path to configuration file (default: `trellofs.config.yaml`) |
| `--mount`      | `-m`  | Mount point for the filesystem (required)                    |
| `--foreground` | `-f`  | Run in foreground (don't daemonize)                          |
| `--debug`      | `-d`  | Enable debug logging                                         |

## Example Session

```bash
# Create mount point
mkdir -p ~/trello

# Mount TrelloFS
trellofs -c ~/.config/trellofs.yaml -m ~/trello -f

# In another terminal, explore your Trello data
cd ~/trello
ls                          # List workspaces
cd "My Workspace"           # Enter a workspace
ls                          # List boards
cd "Project Board"          # Enter a board
ls                          # List lists
cd "To Do"                  # Enter a list
ls                          # List cards
cat "My Card/description.md"  # Read card description
cat "My Card/.metadata"       # View card metadata as JSON

# Unmount when done (Ctrl+C in the trellofs terminal, or:)
fusermount -u ~/trello
```

## Development

```bash
# Run tests
cargo test

# Run with logging
RUST_LOG=debug cargo run -- -c config.yaml -m /tmp/trello -f

# Check for issues
cargo clippy

# Format code
cargo fmt
```

## Contributing

### Code Quality Requirements

All contributions must pass the following checks before being merged:

```bash
# 1. Format check (must pass with no changes needed)
cargo fmt --check

# 2. Lint check (must pass with no warnings)
cargo clippy -- -D warnings

# 3. Tests (all must pass)
cargo test
```

You can also use the provided alias:

```bash
cargo lint    # Equivalent to: cargo clippy -- -D warnings
```

### Code Style

This project uses:

- **Rust 2024 edition** with `rustfmt` defaults (100 character line width)
- **Clippy pedantic lints** enabled (with some exceptions configured in `Cargo.toml`)
- **Lowercase error messages** without trailing punctuation (per Rust conventions)

### Before Submitting

1. Run `cargo fmt` to format your code
2. Run `cargo clippy -- -D warnings` to check for lint issues
3. Run `cargo test` to ensure all tests pass
4. Add tests for new functionality where appropriate

### Project Configuration

Lint and formatting configuration can be found in:

- `rustfmt.toml` - Formatting options
- `Cargo.toml` - Clippy lint configuration under `[lints.clippy]`
- `.cargo/config.toml` - Cargo aliases

## Architecture

- **`src/main.rs`**: CLI entry point and argument parsing
- **`src/config.rs`**: YAML configuration loading and validation
- **`src/error.rs`**: Custom error types
- **`src/trello/`**: Trello API client and data models
    - `client.rs`: HTTP client for Trello REST API
    - `models.rs`: Data structures for Trello entities
- **`src/fs/`**: FUSE filesystem implementation
    - `trellofs.rs`: Main filesystem implementation
    - `inode.rs`: Inode management and mapping

## Current Limitations

- Read-only (write support planned for future versions)
- No offline caching/persistence
- Comments and attachments not yet exposed
- Checklists not yet exposed

## License

This program is free software: you can redistribute it and/or modify
it under the terms of the GNU General Public License as published by
the Free Software Foundation, either version 3 of the License, or
(at your option) any later version.

See the [LICENSE](LICENSE) file for more information.
