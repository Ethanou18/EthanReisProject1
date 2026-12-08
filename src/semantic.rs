//! Handles variable definitions, values, and scoping.

use crate::parser::Node;
use std::collections::HashMap;

// Each HashMap stores the variables belonging to a scope.
pub struct SemanticAnalyzer {
    scopes: Vec<HashMap<String, String>>,
}

impl SemanticAnalyzer {
    // Starts with an empty global scope.
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
        }
    }

    // Creates a new scope when entering a block.
    fn enter_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    // Removes the local scope when leaving a block.
    fn exit_scope(&mut self) {
        self.scopes.pop();
    }

    // Stores the variable and its value in the current scope.
    fn define_variable(&mut self, name: &str, value: &str) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.to_string(), value.to_string());
        }
    }

    // Looks for a variable starting from the closest scope.
    // Returns an error if the variable cannot be found.
    fn resolve_variable(&self, name: &str) -> Result<String, String> {
        for scope in self.scopes.iter().rev() {
            if let Some(value) = scope.get(name) {
                return Ok(value.clone());
            }
        }

        Err(format!(
            "Semantic error: Variable '{}' is not defined in the current scope",
            name
        ))
    }

    // Resets the scopes before analyzing a new document.
    pub fn analyze(&mut self, nodes: &[Node]) -> Result<Vec<Node>, String> {
        self.scopes.clear();
        self.enter_scope();

        self.process_nodes(nodes)
    }

    // Processes a block in its own scope and removes it afterward.
    fn process_block(&mut self, nodes: &[Node]) -> Result<Vec<Node>, String> {
        self.enter_scope();

        let result = self.process_nodes(nodes);

        self.exit_scope();

        result
    }

    // Goes through the syntax tree and replaces variable references
    // with their actual values.
    fn process_nodes(&mut self, nodes: &[Node]) -> Result<Vec<Node>, String> {
        let mut result = Vec::new();

        for node in nodes {
            match node {
                Node::VariableDefine(name, value) => {
                    self.define_variable(name, value);
                }

                Node::VariableUse(name) => {
                    let value = self.resolve_variable(name)?;
                    result.push(Node::Text(value));
                }

                // Each block is processed with its own scope.
                Node::Head(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::Head(resolved));
                }
                Node::Paragraph(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::Paragraph(resolved));
                }
                Node::Bold(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::Bold(resolved));
                }
                Node::Title(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::Title(resolved));
                }

                Node::List(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::List(resolved));
                }

                Node::ListItem(children) => {
                    let resolved = self.process_block(children)?;
                    result.push(Node::ListItem(resolved));
                }

                // Other nodes are kept as they are.
                _ => {
                    result.push(node.clone());
                }
            }
        }

        Ok(result)
    }
}

// Tests variable resolution, scoping, and error handling.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::{Parser, SyntaxAnalyzer};

    // Runs the source through the lexer, parser, and semantic analyzer.
    fn analyze_source(source: &str) -> Result<Vec<Node>, String> {
        let mut lexer = Lexer::new(source);
        let mut parser = Parser::new(lexer.tokenize());

        parser.parse_lolcode()?;

        let mut semantic = SemanticAnalyzer::new();
        semantic.analyze(&parser.nodes)
    }

    #[test]
    fn test_global_variable() {
        let result = analyze_source(
            "#HAI
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #KBYE",
        );

        assert_eq!(result, Ok(vec![Node::Text("Ethan".to_string())]));
    }

    #[test]
    fn test_undefined_variable() {
        let result = analyze_source("#HAI #GIMMEH VAR name #OIC #KBYE");

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn test_local_variable() {
        let result = analyze_source(
            "#HAI
            #MAEK PARAGRAF
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::Paragraph(vec![Node::Text("Ethan".to_string())])])
        );
    }

    // Checks that a local variable takes priority over a global one
    // with the same name.
    #[test]
    fn test_variable_shadowing() {
        let result = analyze_source(
            "#HAI
            #IHAZ name #ITIZ Josh #MKAY
            #GIMMEH VAR name #OIC
            #MAEK PARAGRAF
            #IHAZ name #ITIZ Jon #MKAY
            #GIMMEH VAR name #OIC
            #MKAY
            #GIMMEH VAR name #OIC
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![
                Node::Text("Josh".to_string()),
                Node::Paragraph(vec![Node::Text("Jon".to_string())]),
                Node::Text("Josh".to_string())
            ])
        );
    }

    // A local variable should not be available outside its block.
    #[test]
    fn test_out_of_scope_variable() {
        let result = analyze_source(
            "#HAI
            #MAEK PARAGRAF
            #IHAZ name #ITIZ Ethan #MKAY
            #MKAY
            #GIMMEH VAR name #OIC
            #KBYE",
        );

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn test_variable_inside_bold() {
        let result = analyze_source(
            "#HAI
            #IHAZ lastname #ITIZ Simpson #MKAY
            #GIMMEH BOLD
            #GIMMEH VAR lastname #OIC
            #OIC
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::Bold(vec![Node::Text("Simpson".to_string())])])
        );
    }

    #[test]
    fn test_undefined_variable_inside_bold() {
        let result = analyze_source(
            "#HAI
            #GIMMEH BOLD
            #GIMMEH VAR lastname #OIC
            #OIC
            #KBYE",
        );

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn test_variable_inside_title() {
        let result = analyze_source(
            "#HAI
            #MAEK HEAD
            #GIMMEH TITLE
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::Head(vec![Node::Title(vec![Node::Text(
                "Ethan".to_string()
            )])])])
        );
    }

    #[test]
    fn test_undefined_variable_inside_title() {
        let result = analyze_source(
            "#HAI
            #MAEK HEAD
            #GIMMEH TITLE
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(result.is_err(), true);
    }

    #[test]
    fn test_variable_inside_head() {
        let result = analyze_source(
            "#HAI
            #MAEK HEAD
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH TITLE
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::Head(vec![Node::Title(vec![Node::Text(
                "Ethan".to_string()
            )])])])
        );
    }

    #[test]
    fn test_head_variable_out_of_scope() {
        let result = analyze_source(
            "#HAI
            #MAEK HEAD
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH TITLE
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #GIMMEH VAR name #OIC
            #KBYE",
        );

        assert!(result.is_err());
    }

    #[test]
    fn test_variable_inside_list_item() {
        let result = analyze_source(
            "#HAI
            #IHAZ lastname #ITIZ Simpson #MKAY
            #MAEK LIST
            #GIMMEH ITEM Homer
            #GIMMEH VAR lastname #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::List(vec![Node::ListItem(vec![
                Node::Text("Homer".to_string()),
                Node::Text("Simpson".to_string())
            ])])])
        );
    }

    #[test]
    fn test_local_variable_inside_list_item() {
        let result = analyze_source(
            "#HAI
            #MAEK LIST
            #GIMMEH ITEM
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert_eq!(
            result,
            Ok(vec![Node::List(vec![Node::ListItem(vec![Node::Text(
                "Ethan".to_string()
            )])])])
        );
    }

    #[test]
    fn test_invalid_list_variable_declaration() {
        let result = analyze_source(
            "#HAI
            #MAEK LIST
            #IHAZ name #ITIZ Ethan #MKAY
            #GIMMEH ITEM
            #GIMMEH VAR name #OIC
            #OIC
            #MKAY
            #KBYE",
        );

        assert!(result.is_err());
    }
}
