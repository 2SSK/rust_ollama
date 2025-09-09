use rust_ollama::consts::{DEFAULT_SYSTEM_MOCK, MODEL};
use rust_ollama::gen::gen_stream_print;
use rust_ollama::Result;

use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;

#[tokio::main]
async fn main() -> Result<()> {
    let ollama = Ollama::default();

    let model = MODEL;
    let prompt = "What is the best programming language? (Be concise)".to_string();

    let gen_req =
        GenerationRequest::new(model.to_string(), prompt).system(DEFAULT_SYSTEM_MOCK.to_string());

    gen_stream_print(&ollama, gen_req).await?;

    Ok(())
}
