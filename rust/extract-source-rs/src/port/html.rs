//! `_HTMLTextExtractor`: the source's stdlib `HTMLParser` subclass.

#![forbid(unsafe_code)]

use crate::port::xml::decode_entities;

fn is_py_space(ch: char) -> bool {
    ch.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&ch)
}

fn collapse_ws(text: &str) -> String {
    let mut out = String::new();
    let mut in_space = false;
    for ch in text.chars() {
        if is_py_space(ch) {
            if !in_space {
                out.push(' ');
                in_space = true;
            }
        } else {
            out.push(ch);
            in_space = false;
        }
    }
    out
}

fn py_strip(text: &str) -> &str {
    text.trim_matches(is_py_space)
}

fn is_skip_tag(name: &str) -> bool {
    matches!(name, "script" | "style" | "noscript")
}

fn is_tag_start(ch: char) -> bool {
    ch.is_ascii_alphabetic()
}

fn is_tag_name_char(ch: char) -> bool {
    !ch.is_whitespace() && !matches!(ch, '>' | '/')
}

struct Extractors {
    skip_depth: usize,
    in_title: bool,
    title_chunks: Vec<String>,
    text_chunks: Vec<String>,
}

impl Extractors {
    fn start_tag(&mut self, name: &str) {
        if is_skip_tag(name) {
            self.skip_depth += 1;
        } else if name == "title" && self.skip_depth == 0 {
            self.in_title = true;
        }
    }

    fn end_tag(&mut self, name: &str) {
        if is_skip_tag(name) && self.skip_depth > 0 {
            self.skip_depth -= 1;
        } else if name == "title" {
            self.in_title = false;
        }
    }

    fn data(&mut self, text: &str) {
        if self.skip_depth > 0 || text.is_empty() {
            return;
        }
        if self.in_title {
            self.title_chunks.push(text.to_string());
        }
        self.text_chunks.push(text.to_string());
    }

    fn title(&self) -> String {
        let joined = self.title_chunks.concat();
        py_strip(&collapse_ws(&joined)).to_string()
    }

    fn text(&self) -> String {
        let joined = self.text_chunks.join(" ");
        py_strip(&collapse_ws(&joined)).to_string()
    }
}

fn feed(html: &str, state: &mut Extractors) {
    let bytes_len = html.len();
    let mut pos = 0usize;
    while pos < bytes_len {
        let rest = &html[pos..];
        match rest.find('<') {
            None => {
                let data = decode_entities(rest);
                state.data(&data);
                break;
            }
            Some(index) => {
                if index > 0 {
                    let data = decode_entities(&rest[..index]);
                    state.data(&data);
                    pos += index;
                    continue;
                }
                // At '<'.
                let tag_rest = &html[pos..];
                if let Some(after) = tag_rest.strip_prefix("<!--") {
                    match after.find("-->") {
                        Some(end) => pos += 4 + end + 3,
                        None => pos = bytes_len,
                    }
                    continue;
                }
                if let Some(after) = tag_rest.strip_prefix("<![CDATA[") {
                    match after.find("]]>") {
                        Some(end) => {
                            let data = after[..end].to_string();
                            state.data(&data);
                            pos += 9 + end + 3;
                        }
                        None => pos = bytes_len,
                    }
                    continue;
                }
                if tag_rest.starts_with("<!") || tag_rest.starts_with("<?") {
                    // Declarations and processing instructions: skip to '>'.
                    match tag_rest.find('>') {
                        Some(end) => pos += end + 1,
                        None => pos = bytes_len,
                    }
                    continue;
                }
                if let Some(after) = tag_rest.strip_prefix("</") {
                    let name_end = after
                        .char_indices()
                        .find(|(_, ch)| !is_tag_name_char(*ch))
                        .map(|(i, _)| i)
                        .unwrap_or(after.len());
                    let name = &after[..name_end];
                    if name.is_empty() || !is_tag_start(name.chars().next().unwrap_or(' ')) {
                        state.data("<");
                        pos += 1;
                        continue;
                    }
                    match tag_rest.find('>') {
                        Some(end) => {
                            state.end_tag(&name.to_lowercase());
                            pos += end + 1;
                        }
                        None => pos = bytes_len,
                    }
                    continue;
                }
                // Start tag: must begin with a letter.
                let first = tag_rest[1..].chars().next();
                if !matches!(first, Some(ch) if is_tag_start(ch)) {
                    state.data("<");
                    pos += 1;
                    continue;
                }
                let after = &tag_rest[1..];
                let name_end = after
                    .char_indices()
                    .find(|(_, ch)| !is_tag_name_char(*ch))
                    .map(|(i, _)| i)
                    .unwrap_or(after.len());
                let name = after[..name_end].to_string();
                // Find the closing '>', skipping quoted attribute values.
                let mut quote: Option<char> = None;
                let mut end_pos = None;
                for (i, ch) in tag_rest.char_indices() {
                    match quote {
                        Some(q) => {
                            if ch == q {
                                quote = None;
                            }
                        }
                        None => {
                            if ch == '"' || ch == '\'' {
                                quote = Some(ch);
                            } else if ch == '>' {
                                end_pos = Some(i);
                                break;
                            }
                        }
                    }
                }
                let end = match end_pos {
                    Some(end) => end,
                    None => {
                        // Incomplete tag at EOF: HTMLParser holds it; feed's
                        // close() discards it, so nothing is emitted.
                        break;
                    }
                };
                let self_closing = tag_rest[..end].trim_end().ends_with('/');
                let lower = name.to_lowercase();
                state.start_tag(&lower);
                if self_closing {
                    state.end_tag(&lower);
                }
                pos += end + 1;
            }
        }
    }
}

/// `extract_html_text_and_title(html_doc)`.
pub fn extract(html_doc: &str) -> (String, String) {
    let mut state = Extractors {
        skip_depth: 0,
        in_title: false,
        title_chunks: Vec::new(),
        text_chunks: Vec::new(),
    };
    feed(html_doc, &mut state);
    let title = state.title();
    let title = if title.is_empty() {
        "Web Source".to_string()
    } else {
        title
    };
    (title, state.text())
}
