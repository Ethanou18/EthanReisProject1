mod lexer;
mod parser;
mod semantic;
mod html;
mod compiler;

use compiler::{Compiler, LolCompiler};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("Usage error: lolcompiler input.lol");
        std::process::exit(1);
    }

    let input = Path::new(&args[1]);

    if input.extension().and_then(|ext| ext.to_str()) != Some("lol") {
        eprintln!("Usage error: Input file must have a .lol extension");
        std::process::exit(1);
    }

    let source = match fs::read_to_string(input) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("File error: {}", error);
            std::process::exit(1);
        }
    };

    let mut compiler = LolCompiler::new();

    compiler.compile(&source);

    let output = input.with_extension("html");

    if let Err(error) = fs::write(&output, &compiler.html) {
        eprintln!("File error: {}", error);
        std::process::exit(1);
    }

    println!("Compilation successful!");
    println!("HTML file created: {}", output.display());

    match Command::new("open").arg(&output).status() {
        Ok(status) if status.success() => {
            println!("Webpage opened successfully!");
        }

        _ => {
            eprintln!("Could not open the default browser.");
        }
    }
}