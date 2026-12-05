use crate::lexer::lexer::{LexToken, SYMBOL};

pub fn format_err(expected: &str, got: &String) -> String {
    format!("Expected {}, instead got: {}", expected, got)
}

pub fn escape_string(s: &str) -> String {
    let mut result = String::new();

    for c in s.chars() {
        match c {
            '\n' => result.push_str("\\n"),
            '\t' => result.push_str("\\t"),
            '\r' => result.push_str("\\r"),
            '\\' => result.push_str("\\\\"),
            '"' => result.push_str("\\\""),
            c => result.push(c),
        }
    }

    result
}

pub fn check_if_condition_all_possible_value(token: &LexToken) -> Result<bool, String> {
    match token.symbol {
        SYMBOL::A_NUM => Ok(true),
        SYMBOL::A_STR => Ok(true),
        SYMBOL::A_IDEN => Ok(true),
        _ => Err(format!("{} is not supported in if condition", token.val)),
    }
}
