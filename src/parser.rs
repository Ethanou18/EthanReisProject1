//! Checks the order of tokens and builds a syntax tree
//! that represents the LOLCODE document.

// Defines the parsing functions needed for the different grammar rules.
pub trait SyntaxAnalyzer {
    fn parse_lolcode(&mut self) -> Result<(), String>;
    fn parse_head(&mut self) -> Result<(), String>;
    fn parse_title(&mut self) -> Result<(), String>;
    fn parse_comment(&mut self) -> Result<(), String>;
    fn parse_body(&mut self) -> Result<(), String>;
    fn parse_paragraph(&mut self) -> Result<(), String>;
    fn parse_inner_paragraph(&mut self) -> Result<(), String>;
    fn parse_inner_text(&mut self) -> Result<(), String>;
    fn parse_variable_define(&mut self) -> Result<(), String>;
    fn parse_variable_use(&mut self) -> Result<(), String>;
    fn parse_bold(&mut self) -> Result<(), String>;
    fn parse_list(&mut self) -> Result<(), String>;
    fn parse_list_items(&mut self) -> Result<(), String>;
    fn parse_inner_list(&mut self) -> Result<(), String>;
    fn parse_link(&mut self) -> Result<(), String>;
    fn parse_newline(&mut self) -> Result<(), String>;
    fn parse_text(&mut self) -> Result<(), String>;
}

// Represents the different parts of a LOLCODE document.
// Some nodes contain other nodes, which allows us to build a tree.
#[derive(Debug, Clone, PartialEq)]
pub enum Node {
    Head(Vec<Node>),
    Title(Vec<Node>),
    Paragraph(Vec<Node>),
    Bold(Vec<Node>),
    List(Vec<Node>),
    ListItem(Vec<Node>),
    Link(String),
    Newline,
    Text(String),
    Comment(String),
    VariableDefine(String, String),
    VariableUse(String),
}

// Stores the tokens received from the lexer, the current position,
// and the nodes created while parsing.
pub struct Parser {
    tokens: Vec<String>,
    position: usize,
    pub nodes: Vec<Node>,
}

impl Parser {
    // Creates a new parser with the tokens provided by the lexer.
    // Starts at the first token with an empty syntax tree.
    pub fn new(tokens: Vec<String>) -> Self {
        Self {
            tokens,
            position: 0,
            nodes: Vec::new(),
        }
    }

    // Returns the current token without moving forward.
    // Returns an empty string if there are no tokens left.
    fn current(&self) -> &str {
        self.tokens
            .get(self.position)
            .map(String::as_str)
            .unwrap_or("")
    }

    // Moves to the next token if one is still available.
    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    // Creates an error message showing where the syntax error
    // occurred and what token was found.
    fn error(&self, message: &str) -> String {
        format!(
            "Syntax error at token {}: {}. Found: {:?}",
            self.position + 1,
            message,
            self.current()
        )
    }

    // Checks whether the current token matches what the grammar expects.
    // Moves forward if it matches or returns an error if it does not.
    fn expect(&mut self, expected: &str) -> Result<(), String> {
        if self.current() == expected {
            self.advance();
            Ok(())
        } else {
            Err(self.error(&format!("Expected {}", expected)))
        }
    }

    // Reads a regular text token.
    // An empty token or an annotation cannot be used as plain text.
    fn take_text(&mut self) -> Result<String, String> {
        let token = self.current().to_string();

        if token.is_empty() || token.starts_with('#') {
            return Err(self.error("Expected text"));
        }

        self.advance();
        Ok(token)
    }

    // Reads a variable name and makes sure it only contains letters.
    fn take_name(&mut self) -> Result<String, String> {
        let name = self.take_text()?;

        if !name.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(self.error("Invalid variable name"));
        }

        Ok(name)
    }

    // Parses a variable definition if one is present.
    // Otherwise, continues without changing anything.
    fn optional_variable_define(&mut self) -> Result<(), String> {
        if self.current() == "#IHAZ" {
            self.parse_variable_define()?;
        }

        Ok(())
    }

    // Parses one item inside a list, including its contents
    // and any optional variable definition.
    fn parse_list_item(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH ITEM")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;
        self.parse_inner_list()?;

        self.expect("#OIC")?;

        // Groups the nodes created inside this item into one ListItem node.
        let children = self.nodes.split_off(start);
        self.nodes.push(Node::ListItem(children));

        Ok(())
    }
}

impl SyntaxAnalyzer for Parser {
    // Starting point of the parser.
    // Checks that the document follows the main LOLCODE grammar.
    fn parse_lolcode(&mut self) -> Result<(), String> {
        self.expect("#HAI")?;

        // A document can have comments before its head or body.
        while self.current() == "#OBTW" {
            self.parse_comment()?;
        }

        // The head section is optional.
        if self.current() == "#MAEK HEAD" {
            self.parse_head()?;
        }

        self.optional_variable_define()?;
        self.parse_body()?;
        self.expect("#KBYE")?;

        // Nothing should appear after the closing annotation.
        if !self.current().is_empty() {
            return Err(self.error("Unexpected content after #KBYE"));
        }

        Ok(())
    }

    // Parses the head section, which contains the title
    // and may contain a variable definition.
    fn parse_head(&mut self) -> Result<(), String> {
        self.expect("#MAEK HEAD")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;

        self.parse_title()?;
        self.expect("#MKAY")?;

        // Groups everything inside the head into a single Head node.
        let children = self.nodes.split_off(start);
        self.nodes.push(Node::Head(children));

        Ok(())
    }

    // Parses the title of the document.
    // The title can contain regular text and variable references.
    fn parse_title(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH TITLE")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;

        while self.current() != "#OIC" {
            if self.current() == "#GIMMEH VAR" {
                self.parse_variable_use()?;
            } else {
                self.parse_text()?;
            }
        }

        self.expect("#OIC")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::Title(children));

        Ok(())
    }

    // Reads the text between the opening and closing comment annotations.
    fn parse_comment(&mut self) -> Result<(), String> {
        self.expect("#OBTW")?;

        let text = self.take_text()?;

        self.expect("#TLDR")?;
        self.nodes.push(Node::Comment(text));

        Ok(())
    }

    // Parses the main content of the document until it reaches #KBYE.
    fn parse_body(&mut self) -> Result<(), String> {
        while self.current() != "#KBYE" {
            // Reaching the end without #KBYE means the document is incomplete.
            if self.current().is_empty() {
                return Err(self.error("Missing #KBYE"));
            }

            if self.current() == "#MAEK PARAGRAF" {
                self.parse_paragraph()?;
            } else {
                self.parse_inner_text()?;
            }
        }

        Ok(())
    }

    // Parses a paragraph and groups its contents into a Paragraph node.
    fn parse_paragraph(&mut self) -> Result<(), String> {
        self.expect("#MAEK PARAGRAF")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;
        self.parse_inner_paragraph()?;

        self.expect("#MKAY")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::Paragraph(children));

        Ok(())
    }

    // Reads the contents of a paragraph until its closing annotation.
    fn parse_inner_paragraph(&mut self) -> Result<(), String> {
        while self.current() != "#MKAY" {
            if self.current().is_empty() {
                return Err(self.error("Unclosed paragraph"));
            }

            self.parse_inner_text()?;
        }

        Ok(())
    }

    // Looks at the current token to decide which parsing function to call.
    // This allows the parser to handle different types of content.
    fn parse_inner_text(&mut self) -> Result<(), String> {
        match self.current() {
            "#GIMMEH VAR" => self.parse_variable_use(),
            "#OBTW" => self.parse_comment(),
            "#GIMMEH BOLD" => self.parse_bold(),
            "#MAEK LIST" => self.parse_list(),
            "#GIMMEH LINX" => self.parse_link(),
            "#NEWLINE" => self.parse_newline(),
            _ => self.parse_text(),
        }
    }

    // Reads a variable definition by collecting its name and value.
    // Stores both in a node for the semantic analyzer to process later.
    fn parse_variable_define(&mut self) -> Result<(), String> {
        self.expect("#IHAZ")?;

        let name = self.take_name()?;

        self.expect("#ITIZ")?;

        let value = self.take_text()?;

        self.expect("#MKAY")?;

        self.nodes.push(Node::VariableDefine(name, value));

        Ok(())
    }

    // Reads a reference to a variable and stores its name.
    // The actual value will be resolved during semantic analysis.
    fn parse_variable_use(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH VAR")?;

        let name = self.take_name()?;

        self.expect("#OIC")?;
        self.nodes.push(Node::VariableUse(name));

        Ok(())
    }

    // Parses bold content, which can include regular text,
    // variable references, and an optional variable definition.
    fn parse_bold(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH BOLD")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;

        while self.current() != "#OIC" {
            if self.current() == "#GIMMEH VAR" {
                self.parse_variable_use()?;
            } else {
                self.parse_text()?;
            }
        }

        self.expect("#OIC")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::Bold(children));

        Ok(())
    }

    // Parses a list and groups its items into a single List node.
    fn parse_list(&mut self) -> Result<(), String> {
        self.expect("#MAEK LIST")?;

        let start = self.nodes.len();

        self.parse_list_items()?;
        self.expect("#MKAY")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::List(children));

        Ok(())
    }

    // A list must contain at least one item.
    // Keeps parsing items as long as another item annotation is found.
    fn parse_list_items(&mut self) -> Result<(), String> {
        self.parse_list_item()?;

        while self.current() == "#GIMMEH ITEM" {
            self.parse_list_item()?;
        }

        Ok(())
    }

    // Handles the different types of content allowed inside a list item.
    fn parse_inner_list(&mut self) -> Result<(), String> {
        while self.current() != "#OIC" {
            match self.current() {
                "#GIMMEH BOLD" => self.parse_bold()?,
                "#OBTW" => self.parse_comment()?,
                "#GIMMEH LINX" => self.parse_link()?,
                "#NEWLINE" => self.parse_newline()?,
                "#GIMMEH VAR" => self.parse_variable_use()?,
                _ => self.parse_text()?,
            }
        }

        Ok(())
    }

    // Reads a hyperlink address and makes sure it contains no whitespace.
    fn parse_link(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH LINX")?;

        let address = self.take_text()?;

        if address.chars().any(|c| c.is_whitespace()) {
            return Err(self.error("Invalid link address"));
        }

        self.expect("#OIC")?;
        self.nodes.push(Node::Link(address));

        Ok(())
    }

    // Creates a newline node when the newline annotation is found.
    fn parse_newline(&mut self) -> Result<(), String> {
        self.expect("#NEWLINE")?;
        self.nodes.push(Node::Newline);

        Ok(())
    }

    // Reads regular text and stores it in a Text node.
    fn parse_text(&mut self) -> Result<(), String> {
        let text = self.take_text()?;
        self.nodes.push(Node::Text(text));

        Ok(())
    }
}

// Tests valid and invalid LOLCODE syntax.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    // Helper function that converts source code into tokens
    // and uses those tokens to create a parser for testing.
    fn create_parser(source: &str) -> Parser {
        let mut lexer = Lexer::new(source);
        Parser::new(lexer.tokenize())
    }

    // Checks that a basic LOLCODE document is accepted.
    #[test]
    fn test_valid_document() {
        let mut parser = create_parser("#HAI Hello #KBYE");

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    // Makes sure a properly opened and closed paragraph is accepted.
    #[test]
    fn test_valid_paragraph() {
        let mut parser = create_parser("#HAI #MAEK PARAGRAF Hello #MKAY #KBYE");

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    // Checks that a bold annotation without its closing #OIC
    // produces a syntax error.
    #[test]
    fn test_missing_oic() {
        let mut parser = create_parser("#HAI #GIMMEH BOLD Hello #KBYE");

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    // Makes sure a paragraph cannot be placed inside another paragraph.
    #[test]
    fn test_nested_paragraph() {
        let mut parser = create_parser(
            "#HAI #MAEK PARAGRAF
            #MAEK PARAGRAF Hello
            #MKAY #MKAY #KBYE",
        );

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    // Checks that a document without #KBYE is rejected.
    #[test]
    fn test_missing_kbye() {
        let mut parser = create_parser("#HAI Hello");

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    // Checks that a list containing multiple items is accepted.
    #[test]
    fn test_valid_list() {
        let mut parser = create_parser(
            "#HAI #MAEK LIST
            #GIMMEH ITEM First #OIC
            #GIMMEH ITEM Second #OIC
            #MKAY #KBYE",
        );

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    // Makes sure variable definitions and variable references
    // follow the correct grammar rules.
    #[test]
    fn test_variable_syntax() {
        let mut parser = create_parser(
            "#HAI
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #KBYE",
        );

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }
}
