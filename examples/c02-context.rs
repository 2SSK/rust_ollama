use ollama_rs::generation::completion::GenerationContext;
use rust_ollama::consts::MODEL;
use rust_ollama::gen::gen_stream_print;
use rust_ollama::Result;

use ollama_rs::generation::completion::request::GenerationRequest;
use ollama_rs::Ollama;
use simple_fs::{ensure_file_dir, save_json};

#[tokio::main]
async fn main() -> Result<()> {
    let ollama = Ollama::default();

    let prompts = &[
        "Why the sky is red? (Be concise)",
        "What was my first question?",
    ];

    let mut last_ctx: Option<GenerationContext> = None;

    for prompt in prompts {
        println!("->> prompt: {prompt}");
        let mut gen_req = GenerationRequest::new(MODEL.to_string(), prompt.to_string());

        if let Some(last_ctx) = last_ctx.take() {
            gen_req = gen_req.context(last_ctx);
        }

        let final_data = gen_stream_print(&ollama, gen_req).await?;

        if let Some(last) = final_data.last() {
            last_ctx = Some(last.context.clone());

            let ctx_file_path = ".c02-data/ctx.json";
            ensure_file_dir(ctx_file_path)?;
            save_json(ctx_file_path, &last)?;
        }
    }

    Ok(())
}
