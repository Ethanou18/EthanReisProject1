//! Reads the source code one character at a time and breaks it into tokens.

// Defines the functions needed by the lexical analyzer.
pub trait LexicalAnalyzer {
    fn get_char(&mut self) -> char;
    fn add_char(&mut self, c: char);
    fn lookup(&self, s: &str) -> bool;
}

// Keeps track of the input, current position, and the token
// being built. It also tracks line and column numbers for errors.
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
    // Creates a new lexer and converts the source code into characters.
    // Reading starts at the first character on line 1.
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

    // Looks at the next character without moving the position forward.
    fn peek(&self) -> Option<char> {
        self.input.get(self.position).copied()
    }

    // Displays the location and cause of a lexical error
    // before stopping the program.
    fn lexical_error(&self, message: &str) -> ! {
        eprintln!(
            "Lexical error at line {}, column {}: {}",
            self.token_line, self.token_column, message
        );
        std::process::exit(1);
    }

    // Skips spaces, tabs, and line breaks before reading a new token.
    fn skip_whitespace(&mut self) {
        while let Some(c) = self.peek() {
            if !matches!(c, ' ' | '\t' | '\r' | '\n') {
                break;
            }
            self.get_char();
        }
    }

    // Checks whether a character is allowed in regular LOLCODE text.
    fn allowed_text(c: char) -> bool {
        c.is_ascii_alphanumeric()
            || matches!(
                c,
                ' ' | '\t' | '\r' | '\n' | ',' | '.' | '"' | ':' | '?' | '!' | '%' | '=' | '/'
            )
    }

    // Reads letters one at a time and adds them to the buffer.
    // Stops when it reaches something that is not a letter.
    fn read_word(&mut self) {
        while let Some(c) = self.peek() {
            if !c.is_ascii_alphabetic() {
                break;
            }

            let ch = self.get_char();
            self.add_char(ch);
        }
    }

    // Reads the next token from the source code.
    // A token can either be an annotation or regular text.
    pub fn next_token(&mut self) -> String {
        self.skip_whitespace();
        self.buffer.clear();

        // Saves where the token begins in case an error occurs.
        self.token_line = self.line;
        self.token_column = self.column;

        let first = match self.peek() {
            Some(c) => c,
            None => return String::new(),
        };

        // An annotation always starts with a hashtag.
        if first == '#' {
            let ch = self.get_char();
            self.add_char(ch);

            self.read_word();

            // Converts the command to uppercase because
            // LOLCODE annotations are case-insensitive.
            let prefix = self.buffer.to_ascii_uppercase();

            // MAEK and GIMMEH need a second word to form
            // a complete annotation.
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

            // Makes sure the annotation ends at a valid boundary.
            if let Some(c) = self.peek() {
                if !matches!(c, ' ' | '\t' | '\r' | '\n' | '#') {
                    self.lexical_error("Invalid annotation boundary");
                }
            }

            // Rejects annotations that are not part of the language.
            if !self.lookup(&token) {
                self.lexical_error(&format!("Unknown annotation: {}", token));
            }

            return token;
        }

        // If the token does not start with a hashtag,
        // reads it as regular text until the next annotation.
        while let Some(c) = self.peek() {
            if c == '#' {
                break;
            }

            // Stops the program if the text contains
            // a character that is not allowed.
            if !Self::allowed_text(c) {
                self.lexical_error(&format!("Invalid character: {}", c));
            }

            let ch = self.get_char();
            self.add_char(ch);
        }

        // Removes extra whitespace from the beginning and end.
        self.buffer.trim().to_string()
    }

    // Collects all the tokens into a vector that can be
    // passed to the parser.
    pub fn tokenize(&mut self) -> Vec<String> {
        let mut tokens = Vec::new();

        loop {
            let token = self.next_token();

            // An empty token means there is nothing left to read.
            if token.is_empty() {
                break;
            }

            tokens.push(token);
        }

        tokens
    }
}

impl LexicalAnalyzer for Lexer {
    // Reads one character and moves to the next position.
    // Also updates the line and column numbers.
    fn get_char(&mut self) -> char {
        if self.position >= self.input.len() {
            self.lexical_error("Unexpected end of input");
        }

        let c = self.input[self.position];
        self.position += 1;

        // Starts a new line whenever a newline character is found.
        if c == '\n' {
            self.line += 1;
            self.column = 1;
        } else {
            self.column += 1;
        }

        c
    }

    // Adds a character to the token currently being built.
    fn add_char(&mut self, c: char) {
        self.buffer.push(c);
    }

    // Checks whether a given annotation is one of the
    // recognized LOLCODE commands.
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

// Tests the main features of the lexical analyzer.
#[cfg(test)]
mod tests {
    use super::*;

    // Makes sure valid LOLCODE annotations are recognized.
    #[test]
    fn test_valid_annotations() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#HAI"), true);
        assert_eq!(lexer.lookup("#KBYE"), true);
        assert_eq!(lexer.lookup("#MAEK PARAGRAF"), true);
    }

    // Checks that unknown annotations are rejected by lookup.
    #[test]
    fn test_invalid_annotations() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#HEY"), false);
        assert_eq!(lexer.lookup("#UNKNOWN"), false);
    }

    // Makes sure lowercase annotations are accepted as well.
    #[test]
    fn test_case_insensitivity() {
        let lexer = Lexer::new("");

        assert_eq!(lexer.lookup("#hai"), true);
        assert_eq!(lexer.lookup("#kbye"), true);
    }

    // Checks that the source code is split into the correct tokens.
    #[test]
    fn test_tokenization() {
        let mut lexer = Lexer::new("#HAI Hello World! #KBYE");

        assert_eq!(lexer.tokenize(), vec!["#HAI", "Hello World!", "#KBYE"]);
    }

    // Makes sure characters are read one at a time
    // and in the correct order.
    #[test]
    fn test_get_char() {
        let mut lexer = Lexer::new("ABC");

        assert_eq!(lexer.get_char(), 'A');
        assert_eq!(lexer.get_char(), 'B');
        assert_eq!(lexer.get_char(), 'C');
    }
}
