//! A small XML DOM for the OOXML parts the extractors read.
//!
//! The source uses `xml.etree.ElementTree`: `root.iter()` walks every element
//! in document order and `_xml_local_name` drops the namespace prefix. This
//! parser keeps the prefix in `name`, exposes `local()` and `attr(local)` with
//! the same local-name lookup, and decodes the five predefined entities plus
//! numeric character references.

#![forbid(unsafe_code)]

#[derive(Debug, Clone)]
pub enum Node {
    Elem(Element),
    Text(String),
}

#[derive(Debug, Clone)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<Node>,
}

pub fn local_name(tag: &str) -> &str {
    match tag.rsplit_once(':') {
        Some((_, local)) => local,
        None => tag,
    }
}

impl Element {
    pub fn local(&self) -> &str {
        local_name(&self.name)
    }

    pub fn attr(&self, local: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(name, _)| local_name(name) == local)
            .map(|(_, value)| value.as_str())
    }

    pub fn child_elems(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|node| match node {
            Node::Elem(element) => Some(element),
            Node::Text(_) => None,
        })
    }

    /// The element's own text nodes, concatenated (`elem.text` in ElementTree
    /// when the element has only text children, as `a:t` does).
    pub fn direct_text(&self) -> String {
        let mut out = String::new();
        for node in &self.children {
            if let Node::Text(text) = node {
                out.push_str(text);
            }
        }
        out
    }

    /// Every element in this subtree, this element first (`root.iter()`).
    pub fn descendants(&self) -> Vec<&Element> {
        let mut out = Vec::new();
        self.collect(&mut out);
        out
    }

    fn collect<'a>(&'a self, out: &mut Vec<&'a Element>) {
        out.push(self);
        for child in self.child_elems() {
            child.collect(out);
        }
    }
}

fn is_name_char(ch: char) -> bool {
    !ch.is_whitespace() && !matches!(ch, '>' | '/' | '=')
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
    root: Option<Element>,
    stack: Vec<Element>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<char> {
        self.text[self.pos..].chars().next()
    }

    fn bump(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    fn starts_with(&self, prefix: &str) -> bool {
        self.text[self.pos..].starts_with(prefix)
    }

    fn skip_ws(&mut self) {
        while let Some(ch) = self.peek() {
            if ch.is_whitespace() {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
    }

    fn skip_past(&mut self, end: &str) {
        match self.text[self.pos..].find(end) {
            Some(index) => self.pos += index + end.len(),
            None => self.pos = self.text.len(),
        }
    }

    fn read_name(&mut self) -> String {
        let start = self.pos;
        while let Some(ch) = self.peek() {
            if is_name_char(ch) {
                self.pos += ch.len_utf8();
            } else {
                break;
            }
        }
        self.text[start..self.pos].to_string()
    }

    fn push_text(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        let decoded = decode_entities(raw);
        if let Some(parent) = self.stack.last_mut() {
            if let Some(Node::Text(last)) = parent.children.last_mut() {
                last.push_str(&decoded);
            } else {
                parent.children.push(Node::Text(decoded));
            }
        }
    }

    fn start_element(&mut self, element: Element) {
        self.stack.push(element);
    }

    fn attach_closed(&mut self, closed: Element) {
        if let Some(parent) = self.stack.last_mut() {
            parent.children.push(Node::Elem(closed));
        } else {
            self.root = Some(closed);
        }
    }

    fn finish_element(&mut self, name: &str) {
        while let Some(open) = self.stack.last() {
            if open.name == name {
                if let Some(closed) = self.stack.pop() {
                    self.attach_closed(closed);
                }
                return;
            }
            // Be lenient about mismatched end tags, like HTML; OOXML is
            // well-formed, so this only guards a malformed part.
            if self.stack.len() <= 1 {
                return;
            }
            if let Some(closed) = self.stack.pop() {
                self.attach_closed(closed);
            }
        }
    }

    fn parse(&mut self) -> Result<(), String> {
        while self.pos < self.text.len() {
            if self.starts_with("<?") {
                self.pos += 2;
                self.skip_past("?>");
            } else if self.starts_with("<!--") {
                self.pos += 4;
                self.skip_past("-->");
            } else if self.starts_with("<![CDATA[") {
                self.pos += 9;
                let start = self.pos;
                match self.text[self.pos..].find("]]>") {
                    Some(index) => {
                        let raw = self.text[start..start + index].to_string();
                        self.pos = start + index + 3;
                        if let Some(parent) = self.stack.last_mut() {
                            parent.children.push(Node::Text(raw));
                        }
                    }
                    None => {
                        let raw = self.text[start..].to_string();
                        self.pos = self.text.len();
                        if let Some(parent) = self.stack.last_mut() {
                            parent.children.push(Node::Text(raw));
                        }
                    }
                }
            } else if self.starts_with("<!") {
                self.pos += 2;
                let mut depth = 0i32;
                while let Some(ch) = self.bump() {
                    match ch {
                        '[' => depth += 1,
                        ']' => depth -= 1,
                        '>' if depth <= 0 => break,
                        _ => {}
                    }
                }
            } else if self.starts_with("</") {
                self.pos += 2;
                let name = self.read_name();
                while let Some(ch) = self.bump() {
                    if ch == '>' {
                        break;
                    }
                }
                self.finish_element(&name);
            } else if self.starts_with("<") {
                self.pos += 1;
                let name = self.read_name();
                if name.is_empty() {
                    self.push_text("<");
                    continue;
                }
                let mut element = Element {
                    name,
                    attrs: Vec::new(),
                    children: Vec::new(),
                };
                let mut self_closing = false;
                loop {
                    self.skip_ws();
                    match self.peek() {
                        None => break,
                        Some('/') => {
                            self.pos += 1;
                            if self.peek() == Some('>') {
                                self.pos += 1;
                                self_closing = true;
                            }
                            break;
                        }
                        Some('>') => {
                            self.pos += 1;
                            break;
                        }
                        Some(_) => {
                            let attr_name = self.read_name();
                            if attr_name.is_empty() {
                                self.pos += 1;
                                continue;
                            }
                            self.skip_ws();
                            let mut value = String::new();
                            if self.peek() == Some('=') {
                                self.pos += 1;
                                self.skip_ws();
                                match self.peek() {
                                    Some(quote @ ('"' | '\'')) => {
                                        self.pos += 1;
                                        let start = self.pos;
                                        match self.text[self.pos..].find(quote) {
                                            Some(index) => {
                                                value = self.text[start..start + index].to_string();
                                                self.pos = start + index + 1;
                                            }
                                            None => {
                                                value = self.text[start..].to_string();
                                                self.pos = self.text.len();
                                            }
                                        }
                                    }
                                    Some(_) => {
                                        let start = self.pos;
                                        while let Some(ch) = self.peek() {
                                            if ch.is_whitespace() || ch == '>' || ch == '/' {
                                                break;
                                            }
                                            self.pos += ch.len_utf8();
                                        }
                                        value = self.text[start..self.pos].to_string();
                                    }
                                    None => {}
                                }
                            }
                            element.attrs.push((attr_name, decode_entities(&value)));
                        }
                    }
                }
                let element_name = element.name.clone();
                self.start_element(element);
                if self_closing {
                    self.finish_element(&element_name);
                }
            } else {
                let start = self.pos;
                while let Some(ch) = self.peek() {
                    if ch == '<' {
                        break;
                    }
                    self.pos += ch.len_utf8();
                }
                let raw = self.text[start..self.pos].to_string();
                self.push_text(&raw);
            }
        }
        Ok(())
    }
}

pub fn parse(xml: &str) -> Result<Element, String> {
    let mut parser = Parser {
        text: xml,
        pos: 0,
        root: None,
        stack: Vec::new(),
    };
    parser.parse()?;
    parser
        .root
        .ok_or_else(|| "ParseError: no element found".to_string())
}

/// Decode the XML predefined entities and numeric character references.
pub fn decode_entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);
        let after = &rest[index + 1..];
        match after.find(';') {
            Some(end) if end <= 32 => {
                let name = &after[..end];
                let replacement = named_entity(name).or_else(|| numeric_entity(name));
                match replacement {
                    Some(ch) => {
                        out.push_str(&ch);
                        rest = &after[end + 1..];
                    }
                    None => {
                        out.push('&');
                        rest = after;
                    }
                }
            }
            _ => {
                out.push('&');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

fn numeric_entity(name: &str) -> Option<String> {
    let digits = name.strip_prefix('#')?;
    let code = if let Some(hex) = digits
        .strip_prefix('x')
        .or_else(|| digits.strip_prefix('X'))
    {
        u32::from_str_radix(hex, 16).ok()?
    } else {
        digits.parse::<u32>().ok()?
    };
    if code == 0 {
        return Some("\u{FFFD}".to_string());
    }
    char::from_u32(code).map(|ch| ch.to_string())
}

fn named_entity(name: &str) -> Option<String> {
    let text = match name {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{00A0}",
        "copy" => "\u{00A9}",
        "reg" => "\u{00AE}",
        "trade" => "\u{2122}",
        "mdash" => "\u{2014}",
        "ndash" => "\u{2013}",
        "hellip" => "\u{2026}",
        "lsquo" => "\u{2018}",
        "rsquo" => "\u{2019}",
        "ldquo" => "\u{201C}",
        "rdquo" => "\u{201D}",
        "laquo" => "\u{00AB}",
        "raquo" => "\u{00BB}",
        "deg" => "\u{00B0}",
        "euro" => "\u{20AC}",
        "pound" => "\u{00A3}",
        "yen" => "\u{00A5}",
        "cent" => "\u{00A2}",
        "sect" => "\u{00A7}",
        "para" => "\u{00B6}",
        "middot" => "\u{00B7}",
        "times" => "\u{00D7}",
        "divide" => "\u{00F7}",
        "plusmn" => "\u{00B1}",
        "frac12" => "\u{00BD}",
        "frac14" => "\u{00BC}",
        "frac34" => "\u{00BE}",
        "sup2" => "\u{00B2}",
        "sup3" => "\u{00B3}",
        "micro" => "\u{00B5}",
        "aacute" => "\u{00E1}",
        "eacute" => "\u{00E9}",
        "iacute" => "\u{00ED}",
        "oacute" => "\u{00F3}",
        "uacute" => "\u{00FA}",
        "ntilde" => "\u{00F1}",
        "uuml" => "\u{00FC}",
        "ouml" => "\u{00F6}",
        "auml" => "\u{00E4}",
        "szlig" => "\u{00DF}",
        "ccedil" => "\u{00E7}",
        "alpha" => "\u{03B1}",
        "beta" => "\u{03B2}",
        "gamma" => "\u{03B3}",
        "delta" => "\u{03B4}",
        "pi" => "\u{03C0}",
        "sigma" => "\u{03C3}",
        "omega" => "\u{03C9}",
        _ => return None,
    };
    Some(text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_self_closing_and_attrs() {
        let root = parse(r#"<?xml version='1.0'?><p:presentation xmlns:r="x"><p:sldIdLst><p:sldId id="256" r:id="rId7"/></p:sldIdLst></p:presentation>"#).unwrap();
        let locals: Vec<String> = root
            .descendants()
            .iter()
            .map(|e| e.local().to_string())
            .collect();
        println!("locals={locals:?}");
        let sld = root
            .descendants()
            .into_iter()
            .find(|e| e.local() == "sldId")
            .unwrap();
        println!("attrs={:?}", sld.attrs);
    }
}
