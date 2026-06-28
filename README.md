[![progress-banner](https://backend.codecrafters.io/progress/claude-code/46ccca8a-51a0-403b-8c44-db3f8f456368)](https://app.codecrafters.io/users/Rohan-Singla?r=2qF)

> Built as part of the [CodeCrafters "Build Your Own Claude Code" Challenge](https://codecrafters.io/challenges/claude-code).

# Build Your Own Claude Code (Rust)

A Rust implementation of an AI coding assistant — a command-line agent that takes a natural language prompt and uses an LLM (via an OpenAI-compatible API) to reason about and act on your codebase.

## What This Project Does

The agent runs an **agent loop** — repeatedly calling the model, executing tool calls the model requests, and feeding results back — until the model produces a final text response.

The agent has three built-in tools it can invoke:

| Tool | Description |
|------|-------------|
| `Read` | Read the contents of a file from disk |
| `Write` | Write content to a file |
| `Bash` | Execute an arbitrary shell command and capture output |

## Tech Stack

- **Rust** (edition 2024, rust-version 1.96)
- **[tokio](https://tokio.rs/)** — async runtime
- **[async-openai](https://github.com/64bit/async-openai)** — OpenAI-compatible API client (using `byot` / bring-your-own-types for raw JSON control)
- **[clap](https://docs.rs/clap)** — CLI argument parsing (builder API)
- **[serde_json](https://docs.rs/serde_json)** — JSON serialization

## Usage

### Prerequisites

Set the following environment variables:

```sh
export OPENROUTER_API_KEY=<your-api-key>
export OPENROUTER_BASE_URL=https://openrouter.ai/api/v1  # optional, this is the default
```

### Run

```sh
cargo build
./target/debug/codecrafters-claude-code --prompt "Explain what src/main.rs does"
```

Or use the convenience script (builds automatically):

```sh
./your_program.sh --prompt "Add a hello world function to src/main.rs"
```

### CLI Flags

| Flag | Short | Required | Description |
|------|-------|----------|-------------|
| `--prompt` | `-p` | Yes | The task or question to send to the AI agent |

## How It Works

1. The user's prompt is sent to the model as the first message.
2. The model responds — either with a final answer or with one or more tool calls.
3. If the model calls a tool (`Read`, `Write`, or `Bash`), the agent executes it and appends the result to the message history.
4. Steps 2–3 repeat until the model returns a plain text response, which is printed to stdout.

## Project Structure

```
src/
  main.rs        # Agent loop, tool dispatch, CLI entry point
Cargo.toml       # Dependencies
your_program.sh  # Convenience script to build and run
```
