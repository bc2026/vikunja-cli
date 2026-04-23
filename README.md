# Vikunja CLI

A Rust terminal client for Vikunja with a polished editor-style layout inspired by Claude Code, Cursor, and Copilot:

- three-pane workspace
- dense keyboard-first navigation
- inline task creation
- quick task toggle and refresh
- token-based config via env vars or config file

## Setup

1. Install Rust.
2. Create your config file. On macOS this app uses `/Users/bc/Library/Application Support/vikunja-cli/config.toml` via the standard config directory. On Linux it is typically `~/.config/vikunja-cli/config.toml`:

```toml
base_url = "https://your-vikunja.example.com"
token = "your_api_token"
```

Or use environment variables:

```bash
export VIKUNJA_BASE_URL="https://your-vikunja.example.com"
export VIKUNJA_TOKEN="your_api_token"
```

## Run

```bash
cargo run -- ui
```

Useful commands:

```bash
cargo run -- projects
cargo run -- tasks --project 12
cargo run -- task show 42
cargo run -- task done 42 --set true
cargo run -- task create --project 12 --title "Ship terminal client"
```

## Keys

- `j` / `k`: move
- `tab`: switch pane
- `enter`: open task detail
- `n`: create task in selected project
- `space`: toggle selected task done
- `r`: refresh
- `q`: quit

## Notes

- Authentication follows Vikunja's documented `Authorization: Bearer <token>` header.
- Task creation uses `PUT /api/v1/projects/{project}/tasks`, which matches current Vikunja behavior discussed in the project community and related generated client bindings.
