//! The OKF stdlib YAML pre-scanner and parser (transliterated from okf.py).

use super::util::*;
use serde_json::{Map, Value, json};

pub const MAX_NESTING_DEPTH: usize = 64;

fn leading_spaces(line: &str) -> usize {
    line.chars().take_while(|c| *c == ' ').count()
}

pub fn extract_block_header_indent_digit(header: &str) -> Option<usize> {
    header.chars().skip(1).find_map(|ch| {
        if ch.is_ascii_digit() && ch != '0' {
            Some((ch as u8 - b'0') as usize)
        } else {
            None
        }
    })
}

pub fn strip_comment_from_block_header_tail(tail: &str) -> String {
    let cs = chars(tail);
    for (i, &ch) in cs.iter().enumerate() {
        if ch == '#' && (i == 0 || cs[i - 1] == ' ' || cs[i - 1] == '\t') {
            return strip_ws(&cs[..i].iter().collect::<String>());
        }
    }
    strip_ws(tail)
}

/// `_check_forbidden_yaml_constructs`.
pub fn check_forbidden_yaml_constructs(yaml_text: &str, strict: bool) -> Result<(), String> {
    let mut in_block_scalar = false;
    let mut block_parent_indent = 0usize;
    let mut block_base_indent: Option<usize> = None;

    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut flow_stack: Vec<char> = Vec::new();
    let mut at_node_start = true;
    let mut in_plain_scalar = false;
    let mut just_closed_quote = false;

    let lines = py_lines(yaml_text);
    'lines: for (idx0, raw_line) in lines.iter().enumerate() {
        let idx = idx0 + 1;
        if in_block_scalar {
            if strip_ws(raw_line).is_empty() {
                continue;
            }
            let leading_sp = leading_spaces(raw_line);
            if leading_sp > block_parent_indent
                && (block_base_indent.is_none() || leading_sp >= block_base_indent.unwrap_or(0))
            {
                if block_base_indent.is_none() {
                    block_base_indent = Some(leading_sp);
                }
                continue;
            }
            in_block_scalar = false;
            block_base_indent = None;
        }

        if in_quote.is_none() {
            if strip_ws(raw_line).is_empty() {
                if flow_stack.is_empty() {
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                }
                continue;
            }

            let lcs = chars(raw_line);
            if strict && lcs.first() == Some(&' ') {
                let sp = leading_spaces(raw_line);
                if lcs.get(sp) == Some(&'\t') {
                    return Err(format!(
                        "Tab indentation is not allowed in YAML frontmatter (line {idx})"
                    ));
                }
            } else if strict && lcs.first() == Some(&'\t') {
                return Err(format!(
                    "Tab indentation is not allowed in YAML frontmatter (line {idx})"
                ));
            }

            if flow_stack.is_empty() {
                let stripped_line = strip_ws(raw_line);
                if leading_spaces(raw_line) == 0
                    && (stripped_line == "..."
                        || stripped_line.starts_with("... ")
                        || stripped_line.starts_with("...\t")
                        || stripped_line.starts_with("...#"))
                {
                    break 'lines;
                }
                at_node_start = true;
                in_plain_scalar = false;
                just_closed_quote = false;
            }
        }

        let line_indent = leading_spaces(raw_line);
        if strict && line_indent > MAX_NESTING_DEPTH * 2 {
            return Err(format!(
                "YAML block indentation depth ({line_indent}) exceeds maximum allowed limit (line {idx})"
            ));
        }
        let mut current_key_col = line_indent;
        let mut saw_colon_on_line = false;
        let mut pending_node_col: Option<usize> = None;

        let cs = chars(raw_line);
        let n = cs.len();
        let mut i = 0usize;
        while i < n {
            let ch = cs[i];
            if in_quote == Some('"') {
                if escaped {
                    escaped = false;
                } else if ch == '\\' {
                    escaped = true;
                } else if ch == '"' {
                    in_quote = None;
                    at_node_start = false;
                    in_plain_scalar = false;
                    just_closed_quote = true;
                }
                i += 1;
                continue;
            }
            if in_quote == Some('\'') {
                if ch == '\'' {
                    if i + 1 < n && cs[i + 1] == '\'' {
                        i += 2;
                        continue;
                    }
                    in_quote = None;
                    at_node_start = false;
                    in_plain_scalar = false;
                    just_closed_quote = true;
                }
                i += 1;
                continue;
            }

            if ch == '#' && (i == 0 || cs[i - 1] == ' ' || cs[i - 1] == '\t') {
                break;
            }

            if ch == ' ' || ch == '\t' {
                if strict
                    && ch == '\t'
                    && in_plain_scalar
                    && flow_stack.is_empty()
                    && strip_ws(&cs[i..].iter().collect::<String>()).is_empty()
                {
                    return Err(format!(
                        "Trailing tab character after plain scalar is not allowed in YAML (line {idx})"
                    ));
                }
                i += 1;
                continue;
            }

            if at_node_start {
                if flow_stack.is_empty()
                    && (ch == '-' || ch == '?')
                    && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t')
                {
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    pending_node_col = None;
                    i += 1;
                    continue;
                }
                if pending_node_col.is_none() && !saw_colon_on_line {
                    pending_node_col = Some(i);
                }
                if ch == '<' && i + 1 < n && cs[i + 1] == '<' {
                    let rest: String = cs[i..].iter().collect();
                    if is_merge_key_start(&rest) {
                        return Err(format!(
                            "YAML merge keys ('<<:') are forbidden in OKF frontmatter (line {idx})"
                        ));
                    }
                }
                if ch == '&' || ch == '*' {
                    let kind = if ch == '&' { "anchor" } else { "alias" };
                    return Err(format!(
                        "YAML {kind} is forbidden in OKF frontmatter (line {idx})"
                    ));
                }
                if ch == '!' {
                    while i < n && !matches!(cs[i], ' ' | '\t' | ',' | ']' | '}') {
                        i += 1;
                    }
                    continue;
                }
                if ch == '"' || ch == '\'' {
                    in_quote = Some(ch);
                    escaped = false;
                    at_node_start = false;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if ch == '[' || ch == '{' {
                    flow_stack.push(if ch == '[' { ']' } else { '}' });
                    if strict && flow_stack.len() > MAX_NESTING_DEPTH {
                        return Err(format!(
                            "YAML flow collection nesting depth exceeds maximum allowed limit ({MAX_NESTING_DEPTH}) at line {idx}"
                        ));
                    }
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if (ch == ']' || ch == '}') && !flow_stack.is_empty() {
                    if flow_stack.last() != Some(&ch) {
                        if strict {
                            return Err(format!(
                                "Mismatched closing bracket '{ch}' in YAML frontmatter (line {idx})"
                            ));
                        }
                    } else {
                        flow_stack.pop();
                    }
                    at_node_start = false;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if ch == ',' && !flow_stack.is_empty() {
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if flow_stack.is_empty() && (ch == '|' || ch == '>') {
                    let tail: String = cs[i..].iter().collect();
                    let hdr = strip_comment_from_block_header_tail(&tail);
                    if is_block_scalar_header(&hdr) {
                        in_block_scalar = true;
                        block_parent_indent = if saw_colon_on_line {
                            current_key_col
                        } else {
                            line_indent
                        };
                        let explicit_digit = extract_block_header_indent_digit(&hdr);
                        block_base_indent = explicit_digit.map(|d| block_parent_indent + d);
                        break;
                    }
                }
                if ch == ':' && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t') {
                    saw_colon_on_line = true;
                    current_key_col = pending_node_col.unwrap_or(line_indent);
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if strict && (ch == '@' || ch == '`') {
                    return Err(format!(
                        "Reserved YAML indicator '{ch}' cannot start a plain scalar (line {idx})"
                    ));
                }
                at_node_start = false;
                in_plain_scalar = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }

            if ch == ':' {
                let is_map_colon = i + 1 == n
                    || cs[i + 1] == ' '
                    || cs[i + 1] == '\t'
                    || just_closed_quote
                    || (!flow_stack.is_empty() && matches!(cs[i + 1], ',' | ']' | '}'));
                if is_map_colon {
                    if !saw_colon_on_line && flow_stack.is_empty() {
                        saw_colon_on_line = true;
                        current_key_col = pending_node_col.unwrap_or(line_indent);
                    }
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
            }

            if !flow_stack.is_empty() {
                if ch == ',' {
                    at_node_start = true;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
                if ch == ']' || ch == '}' {
                    if flow_stack.last() != Some(&ch) {
                        if strict {
                            return Err(format!(
                                "Mismatched closing bracket '{ch}' in YAML frontmatter (line {idx})"
                            ));
                        }
                    } else {
                        flow_stack.pop();
                    }
                    at_node_start = false;
                    in_plain_scalar = false;
                    just_closed_quote = false;
                    i += 1;
                    continue;
                }
            }

            if just_closed_quote && flow_stack.is_empty() && strict {
                return Err(format!(
                    "Unexpected trailing characters after quoted YAML scalar (line {idx})"
                ));
            }
            just_closed_quote = false;
            i += 1;
        }
    }

    if strict && in_quote.is_some() {
        return Err("Unclosed quoted string in YAML frontmatter".to_string());
    }
    if strict && !flow_stack.is_empty() {
        return Err("Unclosed flow collection in YAML frontmatter".to_string());
    }
    Ok(())
}

fn is_merge_key_start(rest: &str) -> bool {
    let cs = chars(rest);
    if cs.len() < 3 || cs[0] != '<' || cs[1] != '<' {
        return false;
    }
    let mut i = 2;
    while i < cs.len() && (cs[i] == ' ' || cs[i] == '\t') {
        i += 1;
    }
    if i >= cs.len() || cs[i] != ':' {
        return false;
    }
    i += 1;
    i == cs.len() || matches!(cs[i], ' ' | '\t' | ',' | ']' | '}') || {
        // The regex only accepts one of the listed characters, not arbitrary whitespace.
        false
    }
}

/// `_strip_inline_comment`.
pub fn strip_inline_comment(line: &str) -> String {
    let cs = chars(line);
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut flow_stack: Vec<char> = Vec::new();
    let mut at_node_start = true;
    let mut just_closed_quote = false;
    let mut i = 0usize;
    let n = cs.len();
    while i < n {
        let ch = cs[i];
        if in_quote == Some('"') {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if in_quote == Some('\'') {
            if ch == '\'' {
                if i + 1 < n && cs[i + 1] == '\'' {
                    i += 2;
                    continue;
                }
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if ch == '#' && (i == 0 || cs[i - 1] == ' ' || cs[i - 1] == '\t') {
            return rstrip_sp_tab(&cs[..i].iter().collect::<String>()).to_string();
        }
        if ch == ' ' || ch == '\t' {
            i += 1;
            continue;
        }
        if at_node_start {
            if flow_stack.is_empty()
                && (ch == '-' || ch == '?')
                && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t')
            {
                i += 1;
                continue;
            }
            if ch == '!' || ch == '&' {
                while i < n && !matches!(cs[i], ' ' | '\t' | ',' | ']' | '}') {
                    i += 1;
                }
                continue;
            }
            if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
                escaped = false;
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == '[' || ch == '{' {
                flow_stack.push(if ch == '[' { ']' } else { '}' });
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if (ch == ']' || ch == '}') && !flow_stack.is_empty() {
                flow_stack.pop();
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ',' && !flow_stack.is_empty() {
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ':' && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t') {
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            at_node_start = false;
            just_closed_quote = false;
            i += 1;
            continue;
        }
        if ch == ':'
            && (i + 1 == n
                || cs[i + 1] == ' '
                || cs[i + 1] == '\t'
                || just_closed_quote
                || (!flow_stack.is_empty() && matches!(cs[i + 1], ',' | ']' | '}')))
        {
            at_node_start = true;
            just_closed_quote = false;
            i += 1;
            continue;
        }
        if !flow_stack.is_empty() {
            if ch == ',' {
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ']' || ch == '}' {
                flow_stack.pop();
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
        }
        just_closed_quote = false;
        i += 1;
    }
    rstrip_sp_tab(line).to_string()
}

pub fn find_top_level_colon(text: &str) -> isize {
    let cs = chars(text);
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 0i32;
    let mut at_node_start = true;
    let mut just_closed_quote = false;
    let n = cs.len();
    let mut i = 0;
    while i < n {
        let ch = cs[i];
        if in_quote == Some('"') {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if in_quote == Some('\'') {
            if ch == '\'' {
                if i + 1 < n && cs[i + 1] == '\'' {
                    i += 2;
                    continue;
                }
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if ch == ' ' || ch == '\t' {
            i += 1;
            continue;
        }
        if at_node_start {
            if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
                escaped = false;
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == '[' || ch == '{' {
                depth += 1;
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if (ch == ']' || ch == '}') && depth > 0 {
                depth -= 1;
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ',' && depth > 0 {
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ':' && depth == 0 && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t') {
                return i as isize;
            }
            at_node_start = false;
            just_closed_quote = false;
            i += 1;
            continue;
        }
        if (ch == '[' || ch == '{') && depth > 0 {
            depth += 1;
            just_closed_quote = false;
        } else if (ch == ']' || ch == '}') && depth > 0 {
            depth -= 1;
            just_closed_quote = false;
        } else if ch == ',' && depth > 0 {
            at_node_start = true;
            just_closed_quote = false;
        } else if ch == ':' && depth == 0 {
            if i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t' || just_closed_quote {
                return i as isize;
            }
            just_closed_quote = false;
        } else if ch == ':' && depth > 0 && (i + 1 == n || cs[i + 1] == ' ' || cs[i + 1] == '\t') {
            at_node_start = true;
            just_closed_quote = false;
        } else {
            just_closed_quote = false;
        }
        i += 1;
    }
    -1
}

pub fn flow_bracket_balance(text: &str) -> Result<usize, String> {
    let cs = chars(text);
    let mut stack: Vec<char> = Vec::new();
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut at_node_start = true;
    let mut just_closed_quote = false;
    let mut i = 0;
    let n = cs.len();
    while i < n {
        let ch = cs[i];
        if in_quote == Some('"') {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if in_quote == Some('\'') {
            if ch == '\'' {
                if i + 1 < n && cs[i + 1] == '\'' {
                    i += 2;
                    continue;
                }
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if matches!(ch, ' ' | '\t' | '\r' | '\n') {
            i += 1;
            continue;
        }
        if at_node_start {
            if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
                escaped = false;
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == '[' || ch == '{' {
                stack.push(if ch == '[' { ']' } else { '}' });
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ']' || ch == '}' {
                if stack.last() != Some(&ch) {
                    return Err(format!(
                        "Mismatched closing bracket '{ch}' in YAML flow collection"
                    ));
                }
                stack.pop();
                at_node_start = false;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == ',' && !stack.is_empty() {
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            at_node_start = false;
            just_closed_quote = false;
            i += 1;
            continue;
        }
        if ch == ']' || ch == '}' {
            if stack.last() != Some(&ch) {
                return Err(format!(
                    "Mismatched closing bracket '{ch}' in YAML flow collection"
                ));
            }
            stack.pop();
            at_node_start = false;
            just_closed_quote = false;
        } else if (ch == ',' && !stack.is_empty())
            || (ch == ':'
                && (i + 1 == n
                    || matches!(cs[i + 1], ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}')
                    || just_closed_quote))
        {
            at_node_start = true;
            just_closed_quote = false;
        } else {
            just_closed_quote = false;
        }
        i += 1;
    }
    if in_quote.is_some() {
        return Err("Unclosed quoted string inside YAML flow collection".to_string());
    }
    Ok(stack.len())
}

pub fn split_flow_items(inner: &str) -> Vec<String> {
    let cs = chars(inner);
    let mut items = Vec::new();
    let mut buf: Vec<char> = Vec::new();
    let mut in_quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 0i32;
    let mut at_node_start = true;
    let mut just_closed_quote = false;
    let mut i = 0;
    let n = cs.len();
    while i < n {
        let ch = cs[i];
        if in_quote == Some('"') {
            buf.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if in_quote == Some('\'') {
            buf.push(ch);
            if ch == '\'' {
                if i + 1 < n && cs[i + 1] == '\'' {
                    buf.push('\'');
                    i += 2;
                    continue;
                }
                in_quote = None;
                at_node_start = false;
                just_closed_quote = true;
            }
            i += 1;
            continue;
        }
        if matches!(ch, ' ' | '\t' | '\r' | '\n') {
            buf.push(ch);
            i += 1;
            continue;
        }
        if at_node_start {
            if ch == '"' || ch == '\'' {
                in_quote = Some(ch);
                escaped = false;
                at_node_start = false;
                just_closed_quote = false;
                buf.push(ch);
                i += 1;
                continue;
            }
            if ch == '[' || ch == '{' {
                depth += 1;
                at_node_start = true;
                just_closed_quote = false;
                buf.push(ch);
                i += 1;
                continue;
            }
            if (ch == ']' || ch == '}') && depth > 0 {
                depth -= 1;
                at_node_start = false;
                just_closed_quote = false;
                buf.push(ch);
                i += 1;
                continue;
            }
            if ch == ',' && depth == 0 {
                items.push(strip_ws(&buf.iter().collect::<String>()));
                buf.clear();
                at_node_start = true;
                just_closed_quote = false;
                i += 1;
                continue;
            }
            if ch == '&' || ch == '!' {
                let rest: String = cs[i..].iter().collect();
                if let Some(prop) = parse_flow_property(&rest) {
                    buf.extend(prop.chars());
                    i += prop.chars().count();
                    at_node_start = true;
                    just_closed_quote = false;
                    continue;
                }
            }
            at_node_start = false;
            just_closed_quote = false;
            buf.push(ch);
            i += 1;
            continue;
        }
        if (ch == ']' || ch == '}') && depth > 0 {
            depth -= 1;
            just_closed_quote = false;
            buf.push(ch);
        } else if ch == ',' && depth == 0 {
            items.push(strip_ws(&buf.iter().collect::<String>()));
            buf.clear();
            at_node_start = true;
            just_closed_quote = false;
        } else if (ch == ',' && depth > 0)
            || (ch == ':'
                && (i + 1 == n
                    || matches!(cs[i + 1], ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}')
                    || just_closed_quote))
        {
            at_node_start = true;
            just_closed_quote = false;
            buf.push(ch);
        } else {
            just_closed_quote = false;
            buf.push(ch);
        }
        i += 1;
    }
    let tail = strip_ws(&buf.iter().collect::<String>());
    if !tail.is_empty() {
        items.push(tail);
    }
    items
}

pub fn unescape_double_quoted(inner: &str) -> String {
    let cs = chars(inner);
    let mut out = String::new();
    let mut i = 0;
    let n = cs.len();
    while i < n {
        let ch = cs[i];
        if ch == '\\' && i + 1 < n {
            let nxt = cs[i + 1];
            let mapped = match nxt {
                'n' => Some('\n'),
                'r' => Some('\r'),
                't' => Some('\t'),
                '\\' => Some('\\'),
                '"' => Some('"'),
                '/' => Some('/'),
                '0' => Some('\0'),
                'a' => Some('\u{07}'),
                'b' => Some('\u{08}'),
                'e' => Some('\u{1b}'),
                'f' => Some('\u{0c}'),
                'v' => Some('\u{0b}'),
                ' ' => Some(' '),
                '_' => Some('\u{a0}'),
                'N' => Some('\u{85}'),
                'L' => Some('\u{2028}'),
                'P' => Some('\u{2029}'),
                _ => None,
            };
            if let Some(c) = mapped {
                out.push(c);
                i += 2;
                continue;
            }
            if nxt == 'x'
                && i + 3 < n
                && let Ok(v) = u32::from_str_radix(&cs[i + 2..i + 4].iter().collect::<String>(), 16)
                && let Some(c) = char::from_u32(v)
            {
                out.push(c);
                i += 4;
                continue;
            }
            if nxt == 'u'
                && i + 5 < n
                && let Ok(v) = u32::from_str_radix(&cs[i + 2..i + 6].iter().collect::<String>(), 16)
                && let Some(c) = char::from_u32(v)
            {
                out.push(c);
                i += 6;
                continue;
            }
            if nxt == 'U'
                && i + 9 < n
                && let Ok(v) =
                    u32::from_str_radix(&cs[i + 2..i + 10].iter().collect::<String>(), 16)
                && let Some(c) = char::from_u32(v)
            {
                out.push(c);
                i += 10;
                continue;
            }
            out.push(nxt);
            i += 2;
            continue;
        }
        out.push(ch);
        i += 1;
    }
    out
}

pub fn find_closing_quote(s: &str, quote_ch: char, start_idx: usize) -> isize {
    let cs = chars(s);
    let mut i = start_idx;
    let n = cs.len();
    if quote_ch == '"' {
        let mut escaped = false;
        while i < n {
            let ch = cs[i];
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                return i as isize;
            }
            i += 1;
        }
        return -1;
    }
    while i < n {
        if cs[i] == '\'' {
            if i + 1 < n && cs[i + 1] == '\'' {
                i += 2;
                continue;
            }
            return i as isize;
        }
        i += 1;
    }
    -1
}

pub fn fold_quoted_segments(segments: &[String], quote_ch: char) -> String {
    if segments.is_empty() {
        return String::new();
    }
    let raw_inner: String = if segments.len() == 1 {
        segments[0].clone()
    } else {
        let mut out_parts: Vec<String> = vec![segments[0].clone()];
        let mut i = 1;
        let n = segments.len();
        while i < n {
            if segments[i].is_empty() {
                let mut blanks = 0;
                while i < n && segments[i].is_empty() {
                    blanks += 1;
                    i += 1;
                }
                let prev = out_parts.last().cloned().unwrap_or_default();
                let trailing_bs = prev.chars().rev().take_while(|c| *c == '\\').count();
                if quote_ch == '"' && trailing_bs % 2 == 1 {
                    let mut cut = prev.clone();
                    cut.pop();
                    if let Some(last) = out_parts.last_mut() {
                        *last = cut;
                    }
                    out_parts.push("\n".repeat(blanks));
                } else {
                    out_parts.push("\n".repeat(blanks));
                }
                if i < n {
                    out_parts.push(segments[i].clone());
                    i += 1;
                }
                continue;
            }
            let prev = out_parts.last().cloned().unwrap_or_default();
            let trailing_bs = prev.chars().rev().take_while(|c| *c == '\\').count();
            if quote_ch == '"' && trailing_bs % 2 == 1 {
                let mut cut = prev.clone();
                cut.pop();
                if let Some(last) = out_parts.last_mut() {
                    *last = cut;
                }
                out_parts.push(segments[i].clone());
            } else {
                out_parts.push(" ".to_string());
                out_parts.push(segments[i].clone());
            }
            i += 1;
        }
        out_parts.concat()
    };
    if quote_ch == '"' {
        unescape_double_quoted(&raw_inner)
    } else {
        raw_inner.replace("''", "'")
    }
}

pub fn consume_multiline_quoted(
    raw_lines: &[String],
    first_val: &str,
    next_idx: usize,
    quote_ch: char,
    strict: bool,
) -> Result<(String, usize), String> {
    let close_idx = find_closing_quote(first_val, quote_ch, 1);
    if close_idx >= 0 {
        let cidx = close_idx as usize;
        let cs = chars(first_val);
        let trailing = strip_ws(&cs[cidx + 1..].iter().collect::<String>());
        if !trailing.is_empty() && !trailing.starts_with('#') && strict {
            return Err(format!(
                "Unexpected trailing characters after quoted YAML scalar: {}",
                py_repr_owned(first_val)
            ));
        }
        let inner = sub_chars(first_val, 1, cidx);
        return Ok((fold_quoted_segments(&[inner], quote_ch), next_idx));
    }
    let cs = chars(first_val);
    let first_tail: String = cs[1..].iter().collect();
    let mut segments: Vec<String> = vec![rstrip_sp_tab(&first_tail).to_string()];
    let mut idx = next_idx;
    let n = raw_lines.len();
    while idx < n {
        let raw = &raw_lines[idx];
        if strip_ws(raw).is_empty() {
            segments.push(String::new());
            idx += 1;
            continue;
        }
        let trimmed = lstrip_sp_tab(raw);
        let c_idx = find_closing_quote(trimmed, quote_ch, 0);
        if c_idx >= 0 {
            let ci = c_idx as usize;
            let tcs = chars(trimmed);
            let trailing = strip_ws(&tcs[ci + 1..].iter().collect::<String>());
            if !trailing.is_empty() && !trailing.starts_with('#') && strict {
                return Err(format!(
                    "Unexpected trailing characters after multi-line quoted scalar at line {}",
                    idx + 1
                ));
            }
            segments.push(sub_chars(trimmed, 0, ci));
            idx += 1;
            return Ok((fold_quoted_segments(&segments, quote_ch), idx));
        }
        segments.push(rstrip_sp_tab(trimmed).to_string());
        idx += 1;
    }
    if strict {
        return Err("Unclosed multi-line quoted string in YAML frontmatter".to_string());
    }
    Ok((fold_quoted_segments(&segments, quote_ch), idx))
}

pub fn parse_key_token(raw_key: &str, strict: bool) -> Result<String, String> {
    let k = strip_node_properties(&strip_ws(raw_key));
    if k.is_empty() {
        if strict {
            return Err("Empty mapping key in YAML frontmatter".to_string());
        }
        return Ok(String::new());
    }
    let kcs = chars(&k);
    if k.starts_with('"') {
        let close_idx = find_closing_quote(&k, '"', 1);
        if close_idx != kcs.len() as isize - 1 {
            if strict {
                return Err(format!(
                    "Unclosed double quote in YAML key: {}",
                    py_repr_owned(raw_key)
                ));
            }
            return Ok(strip_quotes(&k, '"'));
        }
        return Ok(unescape_double_quoted(&sub_chars(&k, 1, kcs.len() - 1)));
    }
    if k.starts_with('\'') {
        let close_idx = find_closing_quote(&k, '\'', 1);
        if close_idx != kcs.len() as isize - 1 {
            if strict {
                return Err(format!(
                    "Unclosed single quote in YAML key: {}",
                    py_repr_owned(raw_key)
                ));
            }
            return Ok(strip_quotes(&k, '\''));
        }
        return Ok(sub_chars(&k, 1, kcs.len() - 1).replace("''", "'"));
    }
    if strict && k.chars().any(|c| matches!(c, '[' | ']' | '{' | '}')) {
        return Err(format!(
            "Invalid flow bracket in unquoted YAML key: {}",
            py_repr_owned(raw_key)
        ));
    }
    Ok(k)
}

fn parse_int_to_value(s: &str) -> Value {
    if let Ok(v) = s.parse::<i64>() {
        return json!(v);
    }
    if let Ok(v) = s.parse::<u64>() {
        return json!(v);
    }
    if let Ok(v) = s.parse::<i128>()
        && v >= 0
    {
        return json!(v as u64);
    }
    json!(s)
}

fn parse_hex_to_value(s: &str) -> Value {
    let (neg, body) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s.strip_prefix('+').unwrap_or(s)),
    };
    let digits = body
        .strip_prefix("0x")
        .or_else(|| body.strip_prefix("0X"))
        .unwrap_or(body);
    if let Ok(v) = u128::from_str_radix(digits, 16) {
        if neg {
            let iv = -(v as i128);
            if iv >= i64::MIN as i128 {
                return json!(iv as i64);
            }
        } else if v <= u64::MAX as u128 {
            return json!(v as u64);
        }
    }
    json!(s)
}

fn parse_float_rust(s: &str) -> Option<f64> {
    let mut text = s.to_string();
    if text.contains('e') || text.contains('E') {
        // Rust accepts `1.e5` and `.5e5` after normalizing a dangling dot.
    }
    if let Some(pos) = text.find(['e', 'E']) {
        let (mant, exp) = text.split_at(pos);
        let mant = if mant.ends_with('.') {
            format!("{mant}0")
        } else {
            mant.to_string()
        };
        text = format!("{mant}{exp}");
    }
    if text.starts_with('.') {
        text = format!("0{text}");
    } else if text.starts_with('+') {
        let rest = &text[1..];
        if rest.starts_with('.') {
            text = format!("+0{rest}");
        }
    } else if text.starts_with("-.") {
        text = format!("-0{}", &text[1..]);
    }
    let text = text.replace("e+", "e").replace("E+", "e");
    text.parse::<f64>().ok()
}

/// `_coerce_unquoted_scalar`.
pub fn coerce_unquoted_scalar(s: &str) -> Value {
    if s.is_empty() || matches!(s, "null" | "Null" | "NULL" | "~") {
        return Value::Null;
    }
    if matches!(s, "true" | "True" | "TRUE") {
        return Value::Bool(true);
    }
    if matches!(s, "false" | "False" | "FALSE") {
        return Value::Bool(false);
    }
    if is_int_literal(s) {
        return parse_int_to_value(s);
    }
    if is_hex_int_literal(s) {
        return parse_hex_to_value(s);
    }
    if is_float_literal(s)
        && let Some(v) = parse_float_rust(s)
    {
        return json!(v);
    }
    let low = s.to_lowercase();
    if low == ".inf" || low == "+.inf" {
        return float_inf(false);
    }
    if low == "-.inf" {
        return float_inf(true);
    }
    if low == ".nan" {
        return Value::String("NaN".to_string());
    }
    Value::String(s.to_string())
}

pub fn parse_scalar_or_flow(val_str: &str, strict: bool) -> Result<Value, String> {
    let mut s = strip_ws(val_str);
    if s.is_empty() {
        return Ok(Value::Null);
    }
    let mut force_str = false;
    while s.starts_with('!') {
        let Some((tag_tok, rest)) = parse_tag(&s) else {
            break;
        };
        if tag_tok == "!!str" {
            force_str = true;
        }
        s = strip_ws(&rest);
        if s.is_empty() {
            return Ok(if force_str {
                Value::String(String::new())
            } else {
                Value::Null
            });
        }
    }

    if s.starts_with('[') {
        if !s.ends_with(']') {
            if strict {
                return Err(format!(
                    "Unclosed flow sequence: {}",
                    py_repr_owned(val_str)
                ));
            }
            s.push(']');
        }
        flow_bracket_balance(&s)?;
        let scs = chars(&s);
        let inner = strip_ws(&sub_chars(&s, 1, scs.len() - 1));
        if inner.is_empty() {
            return Ok(Value::Array(Vec::new()));
        }
        let mut items = Vec::new();
        for item in split_flow_items(&inner) {
            items.push(parse_scalar_or_flow(&item, strict)?);
        }
        return Ok(Value::Array(items));
    }

    if s.starts_with('{') {
        if !s.ends_with('}') {
            if strict {
                return Err(format!("Unclosed flow mapping: {}", py_repr_owned(val_str)));
            }
            s.push('}');
        }
        flow_bracket_balance(&s)?;
        let scs = chars(&s);
        let inner = strip_ws(&sub_chars(&s, 1, scs.len() - 1));
        if inner.is_empty() {
            return Ok(Value::Object(Map::new()));
        }
        let mut result = Map::new();
        for entry in split_flow_items(&inner) {
            if entry.is_empty() {
                continue;
            }
            let colon_idx = find_top_level_colon(&entry);
            if colon_idx < 0 {
                if strict {
                    return Err(format!(
                        "Missing ':' in flow mapping entry: {}",
                        py_repr_owned(&entry)
                    ));
                }
                continue;
            }
            let ci = colon_idx as usize;
            let ecs = chars(&entry);
            let k = parse_key_token(&sub_chars(&entry, 0, ci), strict)?;
            let v_raw = strip_ws(&ecs[ci + 1..].iter().collect::<String>());
            let v = parse_scalar_or_flow(&v_raw, strict)?;
            result.insert(k, v);
        }
        return Ok(Value::Object(result));
    }

    let scs = chars(&s);
    if s.starts_with('"') {
        let close_pos = find_closing_quote(&s, '"', 1);
        if close_pos != scs.len() as isize - 1 {
            if strict {
                return Err(format!(
                    "Malformed double-quoted YAML scalar: {}",
                    py_repr_owned(val_str)
                ));
            }
            return Ok(Value::String(strip_quotes(&s, '"')));
        }
        return Ok(Value::String(unescape_double_quoted(&sub_chars(
            &s,
            1,
            scs.len() - 1,
        ))));
    }
    if s.starts_with('\'') {
        let close_pos = find_closing_quote(&s, '\'', 1);
        if close_pos != scs.len() as isize - 1 {
            if strict {
                return Err(format!(
                    "Malformed single-quoted YAML scalar: {}",
                    py_repr_owned(val_str)
                ));
            }
            return Ok(Value::String(strip_quotes(&s, '\'')));
        }
        return Ok(Value::String(
            sub_chars(&s, 1, scs.len() - 1).replace("''", "'"),
        ));
    }

    if strict {
        let first = scs.first().copied().unwrap_or('\0');
        if first == '@' || first == '`' {
            return Err(format!(
                "Reserved YAML indicator '{first}' cannot start a plain scalar: {}",
                py_repr_owned(val_str)
            ));
        }
        if s == "-" || starts_any(&s, &["- ", "-\t", "? ", "?\t"]) {
            return Err(format!(
                "Block indicator cannot start an inline YAML scalar value: {}",
                py_repr_owned(val_str)
            ));
        }
        if find_top_level_colon(&s) >= 0 {
            return Err(format!(
                "Invalid unquoted colon in YAML scalar value: {}",
                py_repr_owned(val_str)
            ));
        }
    }
    if force_str {
        return Ok(Value::String(s));
    }
    Ok(coerce_unquoted_scalar(&s))
}

pub fn fold_block_lines(content_lines: &[String]) -> String {
    if content_lines.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut i = 0;
    let n = content_lines.len();
    while i < n {
        let line = &content_lines[i];
        if line.is_empty() {
            let start_blank = i;
            let mut blanks = 0;
            while i < n && content_lines[i].is_empty() {
                blanks += 1;
                i += 1;
            }
            let prev_more_indented =
                start_blank > 0 && starts_any(&content_lines[start_blank - 1], &[" ", "\t"]);
            let next_more_indented = i < n && starts_any(&content_lines[i], &[" ", "\t"]);
            if start_blank > 0 && i < n && (prev_more_indented || next_more_indented) {
                out.push_str(&"\n".repeat(blanks + 1));
            } else {
                out.push_str(&"\n".repeat(blanks));
            }
            continue;
        }
        let is_more_indented = starts_any(line, &[" ", "\t"]);
        out.push_str(line);
        if i + 1 < n {
            let nxt = &content_lines[i + 1];
            if nxt.is_empty() {
                // no separator
            } else if is_more_indented || starts_any(nxt, &[" ", "\t"]) {
                out.push('\n');
            } else {
                out.push(' ');
            }
        }
        i += 1;
    }
    out
}

pub fn consume_block_scalar(
    raw_lines: &[String],
    start_idx: usize,
    parent_indent: usize,
    header: &str,
) -> (String, usize) {
    let hcs = chars(header);
    let style = hcs.first().copied().unwrap_or('|');
    let chomp = if header.contains('-') {
        "-"
    } else if header.contains('+') {
        "+"
    } else {
        "clip"
    };
    let explicit_digit = extract_block_header_indent_digit(header);

    let mut collected_raw: Vec<String> = Vec::new();
    let mut idx = start_idx;
    let n = raw_lines.len();
    let mut base_indent: Option<usize> = explicit_digit.map(|d| parent_indent + d);

    while idx < n {
        let line = &raw_lines[idx];
        if strip_ws(line).is_empty() {
            collected_raw.push(String::new());
            idx += 1;
            continue;
        }
        let indent = leading_spaces(line);
        if indent <= parent_indent {
            break;
        }
        if base_indent.is_none() {
            base_indent = Some(indent);
        } else if indent < base_indent.unwrap_or(0) {
            break;
        }
        let bi = base_indent.unwrap_or(0);
        collected_raw.push(sub_chars(line, bi, char_len(line)));
        idx += 1;
    }

    let mut trailing_empty = 0;
    while collected_raw.last().is_some_and(|s| s.is_empty()) {
        collected_raw.pop();
        trailing_empty += 1;
    }
    if collected_raw.is_empty() {
        return (String::new(), idx);
    }
    let body_text = if style == '|' {
        collected_raw.join("\n")
    } else {
        fold_block_lines(&collected_raw)
    };
    if chomp == "-" {
        return (body_text, idx);
    }
    if chomp == "+" {
        return (
            format!("{body_text}{}", "\n".repeat(1 + trailing_empty)),
            idx,
        );
    }
    (format!("{body_text}\n"), idx)
}

struct FlowState {
    stack: Vec<char>,
    in_quote: Option<char>,
    escaped: bool,
    at_node_start: bool,
    just_closed_quote: bool,
}

impl FlowState {
    fn feed(&mut self, seg: &str) -> Result<(), String> {
        let cs = chars(seg);
        let mut i = 0;
        let seg_len = cs.len();
        while i < seg_len {
            let ch = cs[i];
            if self.in_quote == Some('"') {
                if self.escaped {
                    self.escaped = false;
                } else if ch == '\\' {
                    self.escaped = true;
                } else if ch == '"' {
                    self.in_quote = None;
                    self.at_node_start = false;
                    self.just_closed_quote = true;
                }
                i += 1;
                continue;
            }
            if self.in_quote == Some('\'') {
                if ch == '\'' {
                    if i + 1 < seg_len && cs[i + 1] == '\'' {
                        i += 2;
                        continue;
                    }
                    self.in_quote = None;
                    self.at_node_start = false;
                    self.just_closed_quote = true;
                }
                i += 1;
                continue;
            }
            if matches!(ch, ' ' | '\t' | '\r' | '\n') {
                i += 1;
                continue;
            }
            if self.at_node_start {
                if ch == '"' || ch == '\'' {
                    self.in_quote = Some(ch);
                    self.escaped = false;
                    self.at_node_start = false;
                    self.just_closed_quote = false;
                } else if ch == '[' || ch == '{' {
                    self.stack.push(if ch == '[' { ']' } else { '}' });
                    self.at_node_start = true;
                    self.just_closed_quote = false;
                } else if ch == ']' || ch == '}' {
                    if self.stack.last() != Some(&ch) {
                        return Err(format!(
                            "Mismatched closing bracket '{ch}' in YAML flow collection"
                        ));
                    }
                    self.stack.pop();
                    self.at_node_start = false;
                    self.just_closed_quote = false;
                } else if ch == ',' && !self.stack.is_empty() {
                    self.at_node_start = true;
                    self.just_closed_quote = false;
                } else if ch == ':' && !self.stack.is_empty() {
                    // The scanner treats only the flow commas and brackets specially at node start.
                    self.at_node_start = false;
                    self.just_closed_quote = false;
                } else {
                    self.at_node_start = false;
                    self.just_closed_quote = false;
                }
                i += 1;
                continue;
            }
            if ch == ']' || ch == '}' {
                if self.stack.last() != Some(&ch) {
                    return Err(format!(
                        "Mismatched closing bracket '{ch}' in YAML flow collection"
                    ));
                }
                self.stack.pop();
                self.at_node_start = false;
                self.just_closed_quote = false;
            } else if (ch == ',' && !self.stack.is_empty())
                || (ch == ':'
                    && (i + 1 == seg_len
                        || matches!(cs[i + 1], ' ' | '\t' | '\r' | '\n' | ',' | ']' | '}')
                        || self.just_closed_quote))
            {
                self.at_node_start = true;
                self.just_closed_quote = false;
            } else {
                self.just_closed_quote = false;
            }
            i += 1;
        }
        Ok(())
    }
}

pub fn accumulate_multiline_flow(
    raw_lines: &[String],
    start_val: &str,
    next_idx: usize,
    strict: bool,
) -> Result<(String, usize), String> {
    let mut parts = vec![start_val.to_string()];
    let mut idx = next_idx;
    let n = raw_lines.len();
    let mut state = FlowState {
        stack: Vec::new(),
        in_quote: None,
        escaped: false,
        at_node_start: true,
        just_closed_quote: false,
    };
    state.feed(start_val)?;
    while (!state.stack.is_empty() || state.in_quote.is_some()) && idx < n {
        let cleaned = if state.in_quote.is_some() {
            strip_ws(&raw_lines[idx])
        } else {
            strip_ws(&strip_inline_comment(&raw_lines[idx]))
        };
        if !cleaned.is_empty() {
            parts.push(cleaned.clone());
            state.feed(&cleaned)?;
        }
        idx += 1;
    }
    if (!state.stack.is_empty() || state.in_quote.is_some()) && strict {
        return Err("Unclosed multi-line flow collection in YAML frontmatter".to_string());
    }
    Ok((parts.join(" "), idx))
}

pub fn next_nonempty_line(
    raw_lines: &[String],
    start_idx: usize,
) -> Option<(usize, usize, String)> {
    let mut idx = start_idx;
    let n = raw_lines.len();
    while idx < n {
        let raw = &raw_lines[idx];
        let cleaned = strip_inline_comment(raw);
        let stripped = strip_ws(&cleaned);
        if !stripped.is_empty() {
            let indent = leading_spaces(raw);
            if indent == 0
                && (stripped == "..."
                    || stripped.starts_with("... ")
                    || stripped.starts_with("...\t"))
            {
                return None;
            }
            return Some((idx, indent, stripped));
        }
        idx += 1;
    }
    None
}

pub fn parse_block_sequence(
    raw_lines: &[String],
    start_idx: usize,
    seq_indent: usize,
    strict: bool,
) -> Result<(Vec<Value>, usize), String> {
    let mut items: Vec<Value> = Vec::new();
    let mut idx = start_idx;
    let n = raw_lines.len();
    while idx < n {
        let Some((line_idx, indent, stripped)) = next_nonempty_line(raw_lines, idx) else {
            idx = n;
            break;
        };
        if indent < seq_indent {
            idx = line_idx;
            break;
        }
        if indent > seq_indent {
            if strict {
                return Err(format!(
                    "Unexpected indentation inside YAML sequence at line {}",
                    line_idx + 1
                ));
            }
            idx = line_idx + 1;
            continue;
        }
        if !(stripped == "-" || stripped.starts_with("- ")) {
            idx = line_idx;
            break;
        }
        let scs = chars(&stripped);
        let after_dash = strip_ws(&scs[1..].iter().collect::<String>());
        idx = line_idx + 1;
        if after_dash.is_empty() {
            let peek = next_nonempty_line(raw_lines, idx);
            if peek.is_none() || peek.as_ref().map(|p| p.1) <= Some(seq_indent) {
                items.push(Value::Null);
                continue;
            }
            let (p_idx, p_indent, p_stripped) = peek.unwrap_or((0, 0, String::new()));
            if p_stripped == "-" || p_stripped.starts_with("- ") {
                let (sub_seq, next) = parse_block_sequence(raw_lines, p_idx, p_indent, strict)?;
                items.push(Value::Array(sub_seq));
                idx = next;
            } else {
                let (sub_map, next) = parse_block_mapping(raw_lines, p_idx, p_indent, strict)?;
                items.push(Value::Object(sub_map));
                idx = next;
            }
            continue;
        }
        if after_dash == "-" || after_dash.starts_with("- ") {
            let lcs = chars(&raw_lines[line_idx]);
            let dash_offset = lcs.iter().position(|c| *c == '-').unwrap_or(0);
            let inner_dash_offset = lcs
                .iter()
                .enumerate()
                .skip(dash_offset + 1)
                .find(|(_, c)| **c == '-')
                .map(|(i, _)| i)
                .unwrap_or(0);
            let mut patched_lines = raw_lines.to_vec();
            let tail: String = lcs[inner_dash_offset..].iter().collect();
            patched_lines[line_idx] = format!("{}{}", " ".repeat(inner_dash_offset), tail);
            let (sub_seq, next) =
                parse_block_sequence(&patched_lines, line_idx, inner_dash_offset, strict)?;
            items.push(Value::Array(sub_seq));
            idx = next;
            continue;
        }
        if is_block_scalar_header(&after_dash) {
            let (block_str, next) = consume_block_scalar(raw_lines, idx, seq_indent, &after_dash);
            items.push(Value::String(block_str));
            idx = next;
            continue;
        }
        if after_dash.starts_with('[') || after_dash.starts_with('{') {
            let (flow_str, next) = accumulate_multiline_flow(raw_lines, &after_dash, idx, strict)?;
            items.push(parse_scalar_or_flow(&flow_str, strict)?);
            idx = next;
            continue;
        }
        let acs = chars(&after_dash);
        if acs.first().is_some_and(|c| *c == '"' || *c == '\'') {
            let q_ch = acs[0];
            let c_idx = find_closing_quote(&after_dash, q_ch, 1);
            if c_idx < 0 {
                let (q_val, next) =
                    consume_multiline_quoted(raw_lines, &after_dash, idx, q_ch, strict)?;
                items.push(Value::String(q_val));
                idx = next;
                continue;
            }
            let ci = c_idx as usize;
            let after_q = strip_ws(&acs[ci + 1..].iter().collect::<String>());
            if !after_q.starts_with(':') {
                let (q_val, next) =
                    consume_multiline_quoted(raw_lines, &after_dash, idx, q_ch, strict)?;
                items.push(Value::String(q_val));
                idx = next;
                continue;
            }
        }
        let colon_pos = find_top_level_colon(&after_dash);
        if colon_pos >= 0 {
            let cp = colon_pos as usize;
            let k = parse_key_token(&sub_chars(&after_dash, 0, cp), strict)?;
            let v_str = strip_ws(&acs[cp + 1..].iter().collect::<String>());
            let lcs = chars(&raw_lines[line_idx]);
            let dash_offset = lcs.iter().position(|c| *c == '-').unwrap_or(0);
            let after_dash_raw: String = lcs[dash_offset + 1..].iter().collect();
            let content_offset =
                char_len(&after_dash_raw) - char_len(lstrip_sp_tab(&after_dash_raw));
            let item_map_indent = dash_offset + 1 + content_offset.max(1);
            let mut item_dict = Map::new();
            let (val, next) =
                resolve_mapping_value(raw_lines, idx, item_map_indent, &v_str, strict)?;
            item_dict.insert(k, val);
            idx = next;
            let peek = next_nonempty_line(raw_lines, idx);
            if let Some((p_idx, p_indent, p_stripped)) = peek.clone()
                && p_indent == item_map_indent
                && !(p_stripped == "-" || p_stripped.starts_with("- "))
            {
                let (more_map, next_map) =
                    parse_block_mapping(raw_lines, p_idx, item_map_indent, strict)?;
                for (mk, mv) in more_map {
                    item_dict.insert(mk, mv);
                }
                idx = next_map;
            } else if let Some((p_idx, p_indent, _)) = peek
                && p_indent > seq_indent
                && p_indent != item_map_indent
                && strict
            {
                return Err(format!(
                    "Inconsistent indentation in sequence item mapping at line {}",
                    p_idx + 1
                ));
            }
            items.push(Value::Object(item_dict));
            continue;
        }
        items.push(parse_scalar_or_flow(&after_dash, strict)?);
    }
    Ok((items, idx))
}

pub fn resolve_mapping_value(
    raw_lines: &[String],
    next_idx: usize,
    key_indent: usize,
    v_str_in: &str,
    strict: bool,
) -> Result<(Value, usize), String> {
    let mut had_str_tag = false;
    let mut v_str = v_str_in.to_string();
    while v_str.starts_with('!') {
        let Some((tag_tok, rest)) = parse_tag(&v_str) else {
            break;
        };
        if tag_tok == "!!str" {
            had_str_tag = true;
        }
        v_str = strip_ws(&rest);
    }

    if is_block_scalar_header(&v_str) {
        let (body, idx) = consume_block_scalar(raw_lines, next_idx, key_indent, &v_str);
        return Ok((Value::String(body), idx));
    }
    if v_str.starts_with('[') || v_str.starts_with('{') {
        let (flow_str, idx) = accumulate_multiline_flow(raw_lines, &v_str, next_idx, strict)?;
        let v = parse_scalar_or_flow(&flow_str, strict)?;
        return Ok((v, idx));
    }
    let vcs = chars(&v_str);
    if vcs.first().is_some_and(|c| *c == '"' || *c == '\'') {
        let q_ch = vcs[0];
        let (val, idx) = consume_multiline_quoted(raw_lines, &v_str, next_idx, q_ch, strict)?;
        return Ok((Value::String(val), idx));
    }
    if v_str.is_empty() {
        let peek = next_nonempty_line(raw_lines, next_idx);
        let Some((p_idx, p_indent, p_stripped)) = peek else {
            return Ok((
                if had_str_tag {
                    Value::String(String::new())
                } else {
                    Value::Null
                },
                raw_lines.len(),
            ));
        };
        if p_indent >= key_indent && (p_stripped == "-" || p_stripped.starts_with("- ")) {
            let (seq, idx) = parse_block_sequence(raw_lines, p_idx, p_indent, strict)?;
            return Ok((Value::Array(seq), idx));
        }
        if p_indent > key_indent {
            let p_clean = strip_ws(&strip_inline_comment(&p_stripped));
            if find_top_level_colon(&p_clean) < 0
                && !p_clean.starts_with('?')
                && !p_clean.starts_with('-')
            {
                let v = if had_str_tag {
                    format!("!!str {p_clean}")
                } else {
                    p_clean
                };
                return resolve_mapping_value(raw_lines, p_idx + 1, key_indent, &v, strict);
            }
            let (map, idx) = parse_block_mapping(raw_lines, p_idx, p_indent, strict)?;
            return Ok((Value::Object(map), idx));
        }
        return Ok((
            if had_str_tag {
                Value::String(String::new())
            } else {
                Value::Null
            },
            p_idx,
        ));
    }

    let val = if had_str_tag {
        parse_scalar_or_flow(&format!("!!str {v_str}"), strict)?
    } else {
        parse_scalar_or_flow(&v_str, strict)?
    };
    let mut val = val;
    let mut idx = next_idx;
    while idx < raw_lines.len() {
        let peek = next_nonempty_line(raw_lines, idx);
        let Some((p_idx, p_indent, p_stripped)) = peek else {
            break;
        };
        if p_indent <= key_indent {
            break;
        }
        if strict
            && (p_stripped == "-"
                || p_stripped.starts_with("- ")
                || find_top_level_colon(&p_stripped) >= 0)
        {
            return Err(format!(
                "Unexpected indented block under scalar value at line {}",
                p_idx + 1
            ));
        }
        if let Value::String(mut s) = val.clone() {
            let blank_count = (idx..p_idx)
                .filter(|k| strip_ws(&raw_lines[*k]).is_empty())
                .count();
            if blank_count > 0 {
                s.push_str(&"\n".repeat(blank_count));
                s.push_str(&p_stripped);
            } else {
                s = strip_ws(&format!("{s} {p_stripped}"));
            }
            val = Value::String(s);
        }
        idx = p_idx + 1;
    }
    Ok((val, idx))
}

pub fn parse_block_mapping(
    raw_lines: &[String],
    start_idx: usize,
    base_indent: usize,
    strict: bool,
) -> Result<(Map<String, Value>, usize), String> {
    let mut mapping = Map::new();
    let mut idx = start_idx;
    let n = raw_lines.len();
    while idx < n {
        let Some((line_idx, indent, stripped)) = next_nonempty_line(raw_lines, idx) else {
            idx = n;
            break;
        };
        if indent < base_indent {
            idx = line_idx;
            break;
        }
        if indent > base_indent {
            if strict {
                return Err(format!(
                    "Unexpected indentation in YAML mapping at line {}",
                    line_idx + 1
                ));
            }
            idx = line_idx + 1;
            continue;
        }
        if stripped == "-" || stripped.starts_with("- ") {
            if strict {
                return Err(format!(
                    "Expected YAML mapping key:value, got sequence item at line {}",
                    line_idx + 1
                ));
            }
            idx = line_idx + 1;
            continue;
        }
        if stripped == "?" || stripped.starts_with("? ") {
            let scs = chars(&stripped);
            let k = parse_key_token(&strip_ws(&scs[1..].iter().collect::<String>()), strict)?;
            let after_q = next_nonempty_line(raw_lines, line_idx + 1);
            if let Some((q_idx, q_indent, q_stripped)) = after_q
                && q_indent == base_indent
                && (q_stripped == ":" || q_stripped.starts_with(": "))
            {
                let qcs = chars(&q_stripped);
                let v_str = strip_ws(&qcs[1..].iter().collect::<String>());
                let (val, next) =
                    resolve_mapping_value(raw_lines, q_idx + 1, base_indent, &v_str, strict)?;
                mapping.insert(k, val);
                idx = next;
                continue;
            }
            mapping.insert(k, Value::Null);
            idx = line_idx + 1;
            continue;
        }
        let colon_pos = find_top_level_colon(&stripped);
        if colon_pos < 0 {
            if strict {
                return Err(format!(
                    "Missing ':' in YAML mapping entry at line {}: {}",
                    line_idx + 1,
                    py_repr_owned(&stripped)
                ));
            }
            idx = line_idx + 1;
            continue;
        }
        let cp = colon_pos as usize;
        let scs = chars(&stripped);
        let k = parse_key_token(&sub_chars(&stripped, 0, cp), strict)?;
        let v_str = strip_ws(&scs[cp + 1..].iter().collect::<String>());
        let (val, next) =
            resolve_mapping_value(raw_lines, line_idx + 1, base_indent, &v_str, strict)?;
        mapping.insert(k, val);
        idx = next;
    }
    Ok((mapping, idx))
}

pub fn stdlib_parse_yaml(yaml_text: &str, strict: bool) -> Result<Value, String> {
    let raw_lines = py_lines(yaml_text);
    let Some((first_idx, first_indent, first_stripped)) = next_nonempty_line(&raw_lines, 0) else {
        return Ok(Value::Object(Map::new()));
    };
    if first_stripped.starts_with('{') {
        let (flow_str, next_idx) =
            accumulate_multiline_flow(&raw_lines, &first_stripped, first_idx + 1, strict)?;
        let rem = next_nonempty_line(&raw_lines, next_idx);
        if let Some((r_idx, _, _)) = rem
            && strict
        {
            return Err(format!(
                "Trailing content after top-level flow mapping at line {}",
                r_idx + 1
            ));
        }
        let parsed = parse_scalar_or_flow(&flow_str, strict)?;
        if !is_dict(&parsed) {
            if strict {
                return Err("Top-level YAML frontmatter must be a mapping".to_string());
            }
            return Ok(Value::Object(Map::new()));
        }
        return Ok(parsed);
    }
    if first_stripped.starts_with('[') || first_stripped == "-" || first_stripped.starts_with("- ")
    {
        if strict {
            return Err("Top-level YAML frontmatter must be a mapping, not a sequence".to_string());
        }
        return Ok(Value::Object(Map::new()));
    }
    let (mapping, _) = parse_block_mapping(&raw_lines, first_idx, first_indent, strict)?;
    Ok(Value::Object(mapping))
}
