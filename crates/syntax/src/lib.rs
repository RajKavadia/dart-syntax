//! Minimal Dart syntax parser.
//!
//! Spans are UTF-8 byte offsets. On the ASCII corpus they match the offsets
//! `package:analyzer` reports from `parseString`.

mod lex;
mod parse;

use serde::Serialize;

pub use parse::parse;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Node {
    pub kind: &'static str,
    pub start: u32,
    pub end: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    pub children: Vec<Node>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Diagnostic {
    pub message: String,
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ParseOutput {
    pub ok: bool,
    pub tree: Node,
    pub diagnostics: Vec<Diagnostic>,
}

/// Parse [source] and return one JSON object: `{ ok, tree, diagnostics }`.
pub fn parse_json(source: &str) -> String {
    serde_json::to_string(&parse(source)).expect("parse output is serializable")
}

/// Preorder `{ kind, start, end }` list, which is what the oracle compares.
pub fn flatten_spans(node: &Node) -> Vec<Span> {
    let mut out = Vec::new();
    flatten_into(node, &mut out);
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub kind: &'static str,
    pub start: u32,
    pub end: u32,
}

fn flatten_into(node: &Node, out: &mut Vec<Span>) {
    out.push(Span {
        kind: node.kind,
        start: node.start,
        end: node.end,
    });
    for child in &node.children {
        flatten_into(child, out);
    }
}
