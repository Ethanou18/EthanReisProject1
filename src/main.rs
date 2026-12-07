mod lexer;
mod parser;

use lexer::Lexer;
use parser::{Parser, SyntaxAnalyzer};

fn main() {
    let source = "#HAI
        #MAEK PARAGRAF
        #GIMMEH BOLD Hello World!
        #MKAY
        #KBYE";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);

    match parser.parse_lolcode() {
        Ok(()) => {
            println!("Syntax analysis successful!");
            println!("{:#?}", parser.nodes);
        }
        Err(error) => {
            eprintln!("{}", error);
            std::process::exit(1);
        }
    }
}