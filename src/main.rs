use std::env;

use tracing::{error, info};
use tracing_subscriber::FmtSubscriber;

mod tokenizer;

fn main() {
    let subscriber = FmtSubscriber::builder()
        .with_target(false)
        .compact()
        .finish();

    tracing::subscriber::set_global_default(subscriber).expect("setting default subscriber failed");

    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <yaml-file>", args[0]);
        std::process::exit(1);
    }

    let file_path = &args[1];
    let file_content = std::fs::read_to_string(file_path).expect("can not read file");

    let mut lexer = tokenizer::Lexer::new(file_content);
    let (_, errors) = lexer.tokenize();

    if errors.is_empty() {
        info!("Tokenization successful — no validation errors");
    } else {
        for err in &errors {
            error!("{}", err);
        }
    }
}
