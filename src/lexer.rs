pub trait LexicalAnalyzer {
    fn get_char(&mut self) -> char;
    fn add_char(&mut self, c: char);
    fn lookup(&self, s: &str) -> bool;
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    buffer: String,
    pub token_line: usize,
    pub token_column: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            input: source.chars().collect(),
            position: 0,
            buffer: String::new(),
            token_line: 1,
            token_column: 1,
            line: 1,
            column: 1,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    fn lexical_error(&self, message: &str) -> ! {
        eprintln!(
            "Lexical error at line {}, column {}: {}",
            self.token_line,
            self.token_column,
            message
        );
        std::process::exit(1);
    }

    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if !matches!(c, ' ' | '\t' | '\r' | '\n') {
                break;
            }
            self.get_char();
        }
    }

    fn allowed_text(c: char) -> bool {
        c.is_ascii_alphanumeric()
            || matches!(
                c,
                ' ' | '\t' | '\r' | '\n'
                | ',' | '.' | '"' | ':' | '?'
                | '!' | '%' | '=' | '/'
            )
    }

    fn read_word(&mut self) {
        while let Some(c) = self.peek() {
            if !c.is_ascii_alphabetic() {
                break;
            }

            let ch = self.get_char();
            self.add_char(ch);
        }
    }

    pub fn next_token(&mut self) -> String {
        self.skip_whitespace();
        self.buffer.clear();

        self.token_line = self.line;
        self.token_column = self.column;

        let first = match self.peek() {
            Some(c) => c,
            None => return String::new(),
        };

        if first == '#' {
            let ch = self.get_char();
            self.add_char(ch);

            self.read_word();

            let prefix = self.buffer.to_ascii_uppercase();

            if prefix == "#MAEK" || prefix == "#GIMMEH" {
                if !matches!(self.peek(), Some(' ' | '\t')) {
                    self.lexical_error("Missing command separator");
                }

                while matches!(self.peek(), Some(' ' | '\t')) {
                    self.get_char();
                }

                self.add_char(' ');
                self.read_word();
            }

            let token = self.buffer.to_ascii_uppercase();

            if let Some(c) = self.peek() {
                if !matches!(c, ' ' | '\t' | '\r' | '\n' | '#') {
                    self.lexical_error("Invalid annotation boundary");
                }
            }

            if !self.lookup(&token) {
                self.lexical_error(
                    &format!("Unknown annotation: {}", token)
                );
            }

            return token;
        }

        while let Some(c) = self.peek() {
            if c == '#' {
                break;
            }

            if !Self::allowed_text(c) {
                self.lexical_error(
                    &format!("Invalid character: {}", c)
                );
            }

            let ch = self.get_char();
            self.add_char(ch);
        }

        self.buffer.trim().to_string()
    }

    pub fn tokenize(&mut self) -> Vec<String> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token();

            if token.is_empty() {
                break;
            }

            tokens.push(token);
        }

        tokens
    }
}

impl LexicalAnalyzer for Lexer {
    fn get_char(&mut self) -> char {
        if self.position >= self.input.len() {
            self.lexical_error("Unexpected end of input");
        }

        let c = self.input[self.position];
        self.position += 1;

        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        c
    }

    fn add_char(&mut self, c: char) {
        self.buffer.push(c);
    }

    fn lookup(&self, s: &str) -> bool {
        matches!(
            s.to_ascii_uppercase().as_str(),
            "#HAI"
                | "#KBYE"
                | "#OBTW"
                | "#TLDR"
                | "#MAEK HEAD"
                | "#GIMMEH TITLE"
                | "#MAEK PARAGRAF"
                | "#GIMMEH BOLD"
                | "#MAEK LIST"
                | "#GIMMEH ITEM"
                | "#GIMMEH LINX"
                | "#GIMMEH VAR"
                | "#NEWLINE"
                | "#IHAZ"
                | "#ITIZ"
                | "#MKAY"
                | "#OIC"
        )
    }
 }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_annotations() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#HAI"), true);
        assert_eq!(lexer.lookup("#KBYE"), true);
        assert_eq!(lexer.lookup("#MAEK PARAGRAF"), true);
    }

    #[test]
    fn test_invalid_annotations() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#HEY"), false);
        assert_eq!(lexer.lookup("#UNKNOWN"), false);
    }

    #[test]
    fn test_case_insensitivity() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#hai"), true);
        assert_eq!(lexer.lookup("#kbye"), true);
    }

    #[test]
    fn test_tokenization() {
        let mut lexer = Lexer::new("#HAI Hello World! #KBYE");

        assert_eq!(
            lexer.tokenize(),
            vec!["#HAI", "Hello World!", "#KBYE"]
        );
    }

    #[test]
    fn test_get_char() {
        let mut lexer = Lexer::new("ABC");

        assert_eq!(lexer.get_char(), 'A');
        assert_eq!(lexer.get_char(), 'B');
        assert_eq!(lexer.get_char(), 'C');
    }
}
