//! Python `csv.reader` on a universally-newline-translated text file.

#![forbid(unsafe_code)]

/// Parse CSV rows the way `csv.reader` does with the default dialect:
/// quoted fields may contain commas and newlines, `""` is a literal quote,
/// a blank line yields an empty row, and a trailing newline adds no row.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut at_field_start = true;
    let mut line_has_data = false;
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if in_quotes {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(ch);
            }
            continue;
        }
        match ch {
            '"' if at_field_start => {
                in_quotes = true;
                at_field_start = false;
                line_has_data = true;
            }
            ',' => {
                row.push(std::mem::take(&mut field));
                at_field_start = true;
                line_has_data = true;
            }
            '\n' => {
                if at_field_start && row.is_empty() && field.is_empty() && !line_has_data {
                    rows.push(Vec::new());
                } else {
                    row.push(std::mem::take(&mut field));
                    rows.push(std::mem::take(&mut row));
                }
                row = Vec::new();
                field = String::new();
                at_field_start = true;
                line_has_data = false;
            }
            '\r' => {}
            _ => {
                field.push(ch);
                at_field_start = false;
                line_has_data = true;
            }
        }
    }
    if in_quotes || !row.is_empty() || !field.is_empty() || line_has_data {
        row.push(field);
        rows.push(row);
    }
    rows
}
