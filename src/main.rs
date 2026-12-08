//! LOLCODE Markdown Compiler
//! COSC 455 - Project 1
//!
//! This program reads a LOLCODE file, compiles it into HTML,
//! and opens the result in a web browser.

mod compiler;
mod html;
mod lexer;
mod parser;
mod semantic;

use compiler::{Compiler, LolCompiler};
use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;

fn main() {
    let args: Vec<String> = env::args().collect();

    // Makes sure the user provides exactly one input file.
    if args.len() != 2 {
        eprintln!("Usage error: lolcompiler input.lol");
        std::process::exit(1);
    }

    let input = Path::new(&args[1]);

    // Only files with a .lol extension are accepted.
    if input.extension().and_then(|ext| ext.to_str()) != Some("lol") {
        eprintln!("Usage error: Input file must have a .lol extension");
        std::process::exit(1);
    }

    // Reads the contents of the input file.
    let source = match fs::read_to_string(input) {
        Ok(content) => content,
        Err(error) => {
            eprintln!("File error: {}", error);
            std::process::exit(1);
        }
    };

    // Creates the compiler and compiles the source code.
    let mut compiler = LolCompiler::new();

    compiler.compile(&source);

    // Saves the output with the same filename but an .html extension.
    let output = input.with_extension("html");

    if let Err(error) = fs::write(&output, &compiler.html) {
        eprintln!("File error: {}", error);
        std::process::exit(1);
    }

    println!("Compilation successful!");
    println!("HTML file created: {}", output.display());

    // Uses the Mac open command to display the HTML in the default browser.
    match Command::new("open").arg(&output).status() {
        Ok(status) if status.success() => {
            println!("Webpage opened successfully!");
        }

        _ => {
            eprintln!("Could not open the default browser.");
        }
    }
}
