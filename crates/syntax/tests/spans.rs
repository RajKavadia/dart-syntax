use std::path::PathBuf;
use std::process::Command;

use serde_json::Value;
use syntax::{flatten_spans, parse, parse_json};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn oracle(path: &std::path::Path) -> Value {
    let output = Command::new("dart")
        .args(["run", "bin/dump.dart"])
        .arg(path)
        .current_dir(repo_root().join("oracle"))
        .output()
        .expect("run dart");
    assert!(
        output.status.success(),
        "oracle failed\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).expect("oracle json")
}

fn assert_matches_oracle(file_name: &str) {
    let path = repo_root().join("corpus").join(file_name);
    let source = std::fs::read_to_string(&path).expect("read corpus");
    let parsed = parse(&source);
    let ours = flatten_spans(&parsed.tree);
    let expected = oracle(&path);
    let nodes = expected["nodes"].as_array().expect("nodes");
    assert_eq!(
        ours.len(),
        nodes.len(),
        "{file_name}: node count {} != {}",
        ours.len(),
        nodes.len()
    );
    for (index, (span, node)) in ours.iter().zip(nodes).enumerate() {
        let kind = node["kind"].as_str().unwrap();
        let start = node["start"].as_u64().unwrap() as u32;
        let end = node["end"].as_u64().unwrap() as u32;
        assert_eq!(
            (span.kind, span.start, span.end),
            (kind, start, end),
            "{file_name} node {index}"
        );
    }
    if expected["diagnostics"].as_array().unwrap().is_empty() {
        assert!(
            parsed.ok,
            "{file_name} diagnostics: {:?}",
            parsed.diagnostics
        );
    }
}

#[test]
fn directives_match_parse_string() {
    assert_matches_oracle("directives.dart");
}

#[test]
fn declarations_match_parse_string() {
    assert_matches_oracle("decls.dart");
}

#[test]
fn expressions_match_parse_string() {
    assert_matches_oracle("expr.dart");
}

#[test]
fn broken_file_recovers_with_a_placeholder() {
    let source = std::fs::read_to_string(repo_root().join("corpus/broken.dart")).unwrap();
    let value: Value = serde_json::from_str(&parse_json(&source)).unwrap();
    assert_eq!(value["ok"], false);
    assert!(!value["diagnostics"].as_array().unwrap().is_empty());
    assert!(contains_placeholder(&value["tree"]));
}

fn contains_placeholder(node: &Value) -> bool {
    node["kind"] == "Placeholder"
        || node["children"]
            .as_array()
            .unwrap()
            .iter()
            .any(contains_placeholder)
}
