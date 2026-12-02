use napi_derive::napi;

/// Parse Dart source and return one JSON object: `{ ok, tree, diagnostics }`.
#[napi(js_name = "parseDart")]
pub fn parse_dart(source: String) -> String {
    syntax::parse_json(&source)
}
