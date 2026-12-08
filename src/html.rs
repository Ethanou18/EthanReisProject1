//! Converts the syntax tree into HTML.

use crate::parser::Node;

pub struct HtmlGenerator;

impl HtmlGenerator {
    // Generates the complete HTML document.
    pub fn generate(nodes: &[Node]) -> String {
        format!("<html>\n{}\n</html>", Self::render_nodes(nodes))
    }

    // Converts each node into HTML and joins them together.
    fn render_nodes(nodes: &[Node]) -> String {
        nodes
            .iter()
            .map(Self::render_node)
            .collect::<Vec<String>>()
            .join(" ")
    }

    // Converts each type of node into its corresponding HTML.
    fn render_node(node: &Node) -> String {
        match node {
            Node::Head(children) => Self::wrap("head", children),

            Node::Title(children) => Self::wrap("title", children),

            Node::Paragraph(children) => Self::wrap("p", children),

            Node::Bold(children) => Self::wrap("b", children),

            Node::List(children) => Self::wrap("ul", children),

            Node::ListItem(children) => Self::wrap("li", children),

            Node::Link(address) => {
                // Adds HTTPS to addresses that start with www.
                let url = if address.starts_with("www.") {
                    format!("https://{}", address)
                } else {
                    address.clone()
                };

                format!(
                    "<a href=\"{}\">{}</a>",
                    Self::escape_html(&url),
                    Self::escape_html(address)
                )
            }

            Node::Newline => "<br>".to_string(),

            Node::Text(text) => Self::escape_html(text),

            Node::Comment(text) => {
                format!("<!-- {} -->", text)
            }

            // Variable definitions do not need to appear in the HTML.
            Node::VariableDefine(_, _) => String::new(),

            // All variables should already have been resolved.
            Node::VariableUse(name) => {
                panic!("Unresolved variable: {}", name)
            }
        }
    }

    // Places the content between opening and closing HTML tags.
    fn wrap(tag: &str, children: &[Node]) -> String {
        format!("<{}>{}</{}>", tag, Self::render_nodes(children), tag)
    }

    // Replaces special characters so they are displayed correctly in HTML.
    fn escape_html(text: &str) -> String {
        text.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
    }
}

// Tests that each type of node produces the correct HTML.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_title() {
        let nodes = vec![Node::Head(vec![Node::Title(vec![Node::Text(
            "My Website".to_string(),
        )])])];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<head><title>My Website</title></head>"));
    }

    #[test]
    fn test_paragraph() {
        let nodes = vec![Node::Paragraph(vec![Node::Text(
            "Hello World!".to_string(),
        )])];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<p>Hello World!</p>"));
    }

    #[test]
    fn test_bold() {
        let nodes = vec![Node::Bold(vec![Node::Text("Welcome".to_string())])];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<b>Welcome</b>"));
    }

    #[test]
    fn test_list() {
        let nodes = vec![Node::List(vec![
            Node::ListItem(vec![Node::Text("First".to_string())]),
            Node::ListItem(vec![Node::Text("Second".to_string())]),
        ])];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<li>First</li>"));
        assert!(html.contains("<li>Second</li>"));
        assert!(html.contains("<ul>"));
        assert!(html.contains("</ul>"));
    }

    #[test]
    fn test_link() {
        let nodes = vec![Node::Link("www.towson.edu".to_string())];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<a href=\"https://www.towson.edu\">www.towson.edu</a>"));
    }

    #[test]
    fn test_newline() {
        let nodes = vec![Node::Newline];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<br>"));
    }

    #[test]
    fn test_comment() {
        let nodes = vec![Node::Comment("Example comment".to_string())];

        let html = HtmlGenerator::generate(&nodes);

        assert!(html.contains("<!-- Example comment -->"));
    }

    #[test]
    fn test_document() {
        let nodes = vec![Node::Text("Hello".to_string())];

        let html = HtmlGenerator::generate(&nodes);

        assert_eq!(html, "<html>\nHello\n</html>");
    }
}
