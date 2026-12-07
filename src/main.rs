mod lexer;
mod parser;
mod semantic;

use lexer::Lexer;
use parser::{Parser, SyntaxAnalyzer};
use semantic::SemanticAnalyzer;

fn main() {
    let source = "#HAI
        #MAEK HEAD
            #GIMMEH TITLE
                #IHAZ name #ITIZ Ethan #MKAY
                #GIMMEH VAR name #OIC
            #OIC
        #MKAY
        #KBYE";

    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize();

    let mut parser = Parser::new(tokens);

    if let Err(error) = parser.parse_lolcode() {
        eprintln!("{}", error);
        std::process::exit(1);
    }

    let mut semantic = SemanticAnalyzer::new();

    match semantic.analyze(&parser.nodes) {
        Ok(nodes) => {
            println!("Semantic analysis successful!");
            println!("{:#?}", nodes);
        }

        Err(error) => {
            eprintln!("{}", error);
            std::process::exit(1);
        }
    }
}