[![progress-banner](https://backend.codecrafters.io/progress/claude-code/46ccca8a-51a0-403b-8c44-db3f8f456368)](https://app.codecrafters.io/users/Rohan-Singla?r=2qF)

> Built as part of the [CodeCrafters "Build Your Own Claude Code" Challenge](https://codecrafters.io/challenges/claude-code).

# Build Your Own Claude Code

A Rust CLI agent that takes a natural language prompt and uses an LLM to reason about and act on your codebase via an agent loop.

## How It Works

The agent repeatedly calls the model, executes any tool calls it requests, and feeds results back — until the model returns a final text response.

Available tools:

| Tool | Description |
|------|-------------|
| `Read` | Read a file from disk |
| `Write` | Write content to a file |
| `Bash` | Run a shell command and capture output |

## Setup

Set these environment variables:

```
OPENROUTER_API_KEY=<your-api-key>
OPENROUTER_BASE_URL=https://openrouter.ai/api/v1
```

## Usage

```sh
cargo run -- --prompt "Explain what src/main.rs does"
```

## Tech Stack

- **Rust** (edition 2024)
- **tokio** — async runtime
- **async-openai** — OpenAI-compatible API client
- **clap** — CLI argument parsing (builder API)
- **serde_json** — JSON serialization
