#[allow(dead_code)]
pub fn clean_import(raw_import: &str) -> String {
    // Remove trailing punctuation often found in code
    let cleaned = raw_import
        .trim_matches(|c| c == ';' || c == ',' || c == '\'' || c == '"')
        .to_string();
        
    cleaned
}