# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build Commands

```bash
cargo build                    # Development build
cargo build --release          # Release build
cargo test                     # Run all 91 unit tests
cargo clippy -- -D warnings    # Lint with strict warnings
cargo run -- --help            # Run application
cargo run -- -d                # Run with debug logging
```

Run a single test:
```bash
cargo test test_name           # e.g., cargo test test_pane_creation
cargo test module::tests::     # Run all tests in a module
```

## Architecture Overview

Cometty is a GPU-accelerated terminal emulator written in Rust. The architecture follows a layered design:

```
┌─────────────────────────────────────────────────────────┐
│                    main.rs (Entry)                      │
│         Args parsing → Config loading → GuiApplication  │
└─────────────────────────────────────────────────────────┘
                            │
┌───────────────────────────┼───────────────────────────┐
│                     app/ module                        │
│   AppModel (state) + GuiApplication (event loop)      │
└───────────────────────────┼───────────────────────────┘
                            │
        ┌───────────────────┼───────────────────┐
        ▼                   ▼                   ▼
┌──────────────┐   ┌──────────────┐   ┌──────────────┐
│   terminal/  │   │    pane/     │   │     ui/      │
│  PTY + ANSI  │   │  Multiplexer │   │  Components  │
└──────────────┘   └──────────────┘   └──────────────┘
```

### Core Data Flow

1. **PTY I/O Loop**: `Shell ← PTY (pty.rs) ← User Input`
2. **ANSI Processing**: `PTY output → parser.rs → buffer.rs → screen cells`
3. **Pane System**: `PaneTree` manages multiple `PaneView` instances, each with its own `TerminalBuffer` and `PtyHandler`

### Key Modules

- **terminal/**: PTY management (`portable-pty`), ANSI parser (state machine), terminal buffer with scrollback
- **pane/**: tmux-style window multiplexing. `PaneTree` is a binary tree of splits; `PaneView` holds per-pane state
- **ai/**: Multi-provider AI integration. `AiProvider` trait with OpenAI implementation, LRU response cache
- **autocomplete/**: Multi-source completion engine with fuzzy matching (`fuzzy-matcher` crate)
- **config/**: JavaScript-style config parsing (simplified parser, not full JS engine)
- **input/**: Keybinding system with customizable shortcuts, mouse event handling

### Important Types

- `AppResult<T>` / `AppError` - Error handling throughout the codebase
- `PaneId` - u64 identifier for panes
- `TerminalBuffer` - Screen content with cursor position and attributes
- `AiRequest` / `AiResponse` - AI provider interface types

## Configuration

Config file location: `~/.config/cometty/config.js` (or `~/.cometty/config.js`)

Environment variables:
- `OPENAI_API_KEY` - Required for AI features
- `OPENAI_MODEL` - Optional, defaults to `gpt-4-turbo`

## Testing Patterns

Tests are colocated in each module under `#[cfg(test)] mod tests`. Key test files:
- `terminal/buffer.rs` - ANSI processing tests
- `pane/pane_tree.rs` - Split/navigate/layout tests
- `ai/openai.rs` - MockProvider for offline testing