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

pub struct Parser {
    tokens: Vec<String>,
    position: usize,
    pub nodes: Vec<Node>,
}

impl Parser {
    pub fn new(tokens: Vec<String>) -> Self {
        Self {
            tokens,
            position: 0,
            nodes: Vec::new(),
        }
    }

    fn current(&self) -> &str {
        self.tokens
            .get(self.position)
            .map(String::as_str)
            .unwrap_or("")
    }

    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    fn error(&self, message: &str) -> String {
        format!(
            "Syntax error at token {}: {}. Found: {:?}",
            self.position + 1,
            message,
            self.current()
        )
    }

    fn expect(&mut self, expected: &str) -> Result<(), String> {
        if self.current() == expected {
            self.advance();
            Ok(())
        } else {
            Err(self.error(&format!("Expected {}", expected)))
        }
    }

    fn take_text(&mut self) -> Result<String, String> {
        let token = self.current().to_string();

        if token.is_empty() || token.starts_with('#') {
            return Err(self.error("Expected text"));
        }

        self.advance();
        Ok(token)
    }

    fn take_name(&mut self) -> Result<String, String> {
        let name = self.take_text()?;

        if !name.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(self.error("Invalid variable name"));
        }

        Ok(name)
    }

    fn optional_variable_define(&mut self) -> Result<(), String> {
        if self.current() == "#IHAZ" {
            self.parse_variable_define()?;
        }

        Ok(())
    }

    fn parse_list_item(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH ITEM")?;

        let start = self.nodes.len();

        self.optional_variable_define()?;
        self.parse_inner_list()?;

        self.expect("#OIC")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::ListItem(children));

        Ok(())
    }
}

impl SyntaxAnalyzer for Parser {
    fn parse_lolcode(&mut self) -> Result<(), String> {
        self.expect("#HAI")?;

        while self.current() == "#OBTW" {
            self.parse_comment()?;
        }

        if self.current() == "#MAEK HEAD" {
            self.parse_head()?;
        }

        self.optional_variable_define()?;
        self.parse_body()?;
        self.expect("#KBYE")?;

        if !self.current().is_empty() {
            return Err(self.error("Unexpected content after #KBYE"));
        }

        Ok(())
    }

    fn parse_head(&mut self) -> Result<(), String> {
    self.expect("#MAEK HEAD")?;

    let start = self.nodes.len();

    self.optional_variable_define()?;

    self.parse_title()?;
    self.expect("#MKAY")?;

    let children = self.nodes.split_off(start);
    self.nodes.push(Node::Head(children));

    Ok(())
}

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

    fn parse_comment(&mut self) -> Result<(), String> {
        self.expect("#OBTW")?;

        let text = self.take_text()?;

        self.expect("#TLDR")?;
        self.nodes.push(Node::Comment(text));

        Ok(())
    }

    fn parse_body(&mut self) -> Result<(), String> {
        while self.current() != "#KBYE" {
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

    fn parse_inner_paragraph(&mut self) -> Result<(), String> {
        while self.current() != "#MKAY" {
            if self.current().is_empty() {
                return Err(self.error("Unclosed paragraph"));
            }

            self.parse_inner_text()?;
        }

        Ok(())
    }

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

    fn parse_variable_define(&mut self) -> Result<(), String> {
        self.expect("#IHAZ")?;

        let name = self.take_name()?;

        self.expect("#ITIZ")?;

        let value = self.take_text()?;

        self.expect("#MKAY")?;

        self.nodes.push(Node::VariableDefine(name, value));

        Ok(())
    }

    fn parse_variable_use(&mut self) -> Result<(), String> {
        self.expect("#GIMMEH VAR")?;

        let name = self.take_name()?;

        self.expect("#OIC")?;
        self.nodes.push(Node::VariableUse(name));

        Ok(())
    }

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

    fn parse_list(&mut self) -> Result<(), String> {
        self.expect("#MAEK LIST")?;

        let start = self.nodes.len();

        self.parse_list_items()?;
        self.expect("#MKAY")?;

        let children = self.nodes.split_off(start);
        self.nodes.push(Node::List(children));

        Ok(())
    }

    fn parse_list_items(&mut self) -> Result<(), String> {
        self.parse_list_item()?;

        while self.current() == "#GIMMEH ITEM" {
            self.parse_list_item()?;
        }

        Ok(())
    }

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

    fn parse_newline(&mut self) -> Result<(), String> {
        self.expect("#NEWLINE")?;
        self.nodes.push(Node::Newline);

        Ok(())
    }

    fn parse_text(&mut self) -> Result<(), String> {
        let text = self.take_text()?;
        self.nodes.push(Node::Text(text));

        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    fn create_parser(source: &str) -> Parser {
        let mut lexer = Lexer::new(source);
        Parser::new(lexer.tokenize())
    }

    #[test]
    fn test_valid_document() {
        let mut parser = create_parser("#HAI Hello #KBYE");

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    #[test]
    fn test_valid_paragraph() {
        let mut parser = create_parser(
            "#HAI #MAEK PARAGRAF Hello #MKAY #KBYE"
        );

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    #[test]
    fn test_missing_oic() {
        let mut parser = create_parser(
            "#HAI #GIMMEH BOLD Hello #KBYE"
        );

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    #[test]
    fn test_nested_paragraph() {
        let mut parser = create_parser(
            "#HAI #MAEK PARAGRAF
            #MAEK PARAGRAF Hello
            #MKAY #MKAY #KBYE"
        );

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    #[test]
    fn test_missing_kbye() {
        let mut parser = create_parser("#HAI Hello");

        assert_eq!(parser.parse_lolcode().is_err(), true);
    }

    #[test]
    fn test_valid_list() {
        let mut parser = create_parser(
            "#HAI #MAEK LIST
            #GIMMEH ITEM First #OIC
            #GIMMEH ITEM Second #OIC
            #MKAY #KBYE"
        );

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }

    #[test]
    fn test_variable_syntax() {
        let mut parser = create_parser(
            "#HAI
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #KBYE"
        );

        assert_eq!(parser.parse_lolcode(), Ok(()));
    }
}