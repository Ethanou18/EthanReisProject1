use crate::lexer::Lexer;
use crate::parser::{Parser, SyntaxAnalyzer};
use crate::semantic::SemanticAnalyzer;
use crate::html::HtmlGenerator;

pub trait Compiler {
    fn compile(&mut self, source: &str);
    fn next_token(&mut self) -> String;
    fn parse(&mut self);
    fn current_token(&self) -> String;
    fn set_current_token(&mut self, tok: String);
}

pub struct LolCompiler {
    tokens: Vec<String>,
    position: usize,
    current: String,
    pub html: String,
}

impl LolCompiler {
    pub fn new() -> Self {
        Self {
            tokens: Vec::new(),
            position: 0,
            current: String::new(),
            html: String::new(),
        }
    }
}

impl Compiler for LolCompiler {
    fn compile(&mut self, source: &str) {
        let mut lexer = Lexer::new(source);

        self.tokens = lexer.tokenize();
        self.position = 0;
        self.html.clear();

        let token = self.next_token();
        self.set_current_token(token);

        self.parse();
    }

    fn next_token(&mut self) -> String {
        if self.position < self.tokens.len() {
            let token = self.tokens[self.position].clone();
            self.position += 1;
            token
        } else {
            String::new()
        }
    }

    fn parse(&mut self) {
        let mut parser = Parser::new(self.tokens.clone());

        if let Err(error) = parser.parse_lolcode() {
            eprintln!("{}", error);
            std::process::exit(1);
        }

        let mut semantic = SemanticAnalyzer::new();

        match semantic.analyze(&parser.nodes) {
            Ok(nodes) => {
                self.html = HtmlGenerator::generate(&nodes);
            }

            Err(error) => {
                eprintln!("{}", error);
                std::process::exit(1);
            }
        }
    }

    fn current_token(&self) -> String {
        self.current.clone()
    }

    fn set_current_token(&mut self, tok: String) {
        self.current = tok;
    }
} #[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_current_token() {
        let mut compiler = LolCompiler::new();

        compiler.set_current_token("#HAI".to_string());

        assert_eq!(compiler.current_token(), "#HAI");
    }

    #[test]
    fn test_next_token() {
        let mut compiler = LolCompiler::new();

        compiler.tokens = vec![
            "#HAI".to_string(),
            "#KBYE".to_string()
        ];

        assert_eq!(compiler.next_token(), "#HAI");
        assert_eq!(compiler.next_token(), "#KBYE");
        assert_eq!(compiler.next_token(), "");
    }

    #[test]
    fn test_compile() {
        let mut compiler = LolCompiler::new();

        compiler.compile(
            "#HAI #MAEK PARAGRAF Hello World! #MKAY #KBYE"
        );

        assert!(compiler.html.contains("<p>Hello World!</p>"));
    }

    #[test]
    fn test_parse() {
        let mut compiler = LolCompiler::new();

        compiler.tokens = vec![
            "#HAI".to_string(),
            "Hello".to_string(),
            "#KBYE".to_string()
        ];

        compiler.parse();

        assert!(compiler.html.contains("Hello"));
    }

    #[test]
    fn test_set_current_token() {
        let mut compiler = LolCompiler::new();

        compiler.set_current_token("#HAI".to_string());
        compiler.set_current_token("#KBYE".to_string());

        assert_eq!(compiler.current_token(), "#KBYE");
    }
}