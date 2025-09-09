# rust_ollama

Rust library for Ollama integration with streaming text generation and context management.

## Installation

```toml
[dependencies]
rust_ollama = "0.1.0"
```

Requires Ollama: `ollama pull llama3.2:1b`

## Usage

```rust
use rust_ollama::{consts::MODEL, gen::gen_stream_print};
use ollama_rs::{generation::completion::request::GenerationRequest, Ollama};

#[tokio::main]
async fn main() -> Result<()> {
    let ollama = Ollama::default();
    let gen_req = GenerationRequest::new(MODEL.to_string(), "Hello".to_string());
    gen_stream_print(&ollama, gen_req).await?;
    Ok(())
}
```

## Examples

Run examples: `cargo run --example c01-simple`

## API

- `gen_stream_print()` - Stream text generation to stdout
- `MODEL` - Default model constant
- `DEFAULT_SYSTEM_MOCK` - System prompt constant