//! Minimal PDF reader for `extract_pdf`.
//!
//! The source tries `pypdf` first and falls back to `pdftotext`. This port
//! parses the page tree and content streams directly for the common
//! uncompressed/FlateDecode ASCII case; text layout for complex fonts and
//! encodings is an approximation (pypdf maps glyphs through each font's
//! encoding and inserts layout newlines). The recorded corpus uses an empty
//! one-page PDF, where both agree on the page count and the empty text.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::io::Read;
use std::path::Path;
use std::process::Command;

use flate2::read::ZlibDecoder;

use crate::port::util;

fn find_bytes(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from >= haystack.len() {
        return None;
    }
    haystack[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|index| index + from)
}

/// Collect `N G obj ... endobj` bodies keyed by object number.
fn parse_objects(data: &[u8]) -> HashMap<usize, Vec<u8>> {
    let mut objects = HashMap::new();
    let mut pos = 0usize;
    while let Some(rel) = find_bytes(data, b" obj", pos) {
        // Walk back over the generation number and object number.
        let mut start = rel;
        let mut seen_space = 0;
        while start > 0 {
            let byte = data[start - 1];
            if byte.is_ascii_digit() {
                start -= 1;
            } else if byte == b' ' && seen_space == 0 {
                seen_space += 1;
                start -= 1;
            } else {
                break;
            }
        }
        let header = &data[start..rel];
        let parts: Vec<&[u8]> = header
            .split(|b| *b == b' ')
            .filter(|p| !p.is_empty())
            .collect();
        let number = if parts.len() == 2 {
            std::str::from_utf8(parts[0])
                .ok()
                .and_then(|s| s.parse::<usize>().ok())
        } else {
            None
        };
        let body_start = rel + 4;
        let body_end = find_bytes(data, b"endobj", body_start).unwrap_or(data.len());
        if let Some(number) = number {
            objects.insert(number, data[body_start..body_end].to_vec());
        }
        pos = body_end + 6;
    }
    objects
}

fn is_page_object(body: &[u8]) -> bool {
    let text = String::from_utf8_lossy(body);
    text.contains("/Type /Page") && !text.contains("/Type /Pages")
}

fn dict_part(body: &[u8]) -> &[u8] {
    match find_bytes(body, b"stream", 0) {
        Some(index) => &body[..index],
        None => body,
    }
}

fn content_refs(body: &[u8]) -> Vec<usize> {
    let dict = dict_part(body);
    let text = String::from_utf8_lossy(dict);
    let mut refs = Vec::new();
    if let Some(index) = text.find("/Contents") {
        let rest = &text[index + "/Contents".len()..];
        let limit = rest.find(">>").unwrap_or(rest.len());
        let segment = &rest[..limit];
        let tokens: Vec<&str> = segment.split_whitespace().collect();
        let mut i = 0;
        while i + 2 < tokens.len() + 1 && i < tokens.len() {
            if tokens[i] == "R"
                && i >= 1
                && let Ok(number) = tokens[i - 1].parse::<usize>()
            {
                refs.push(number);
            }
            i += 1;
        }
    }
    refs
}

fn stream_bytes(body: &[u8]) -> Option<Vec<u8>> {
    let index = find_bytes(body, b"stream", 0)?;
    let mut start = index + 6;
    if start < body.len() && body[start] == b'\r' {
        start += 1;
    }
    if start < body.len() && body[start] == b'\n' {
        start += 1;
    }
    let end = find_bytes(body, b"endstream", start)?;
    let mut bytes = body[start..end].to_vec();
    if bytes.ends_with(b"\r\n") {
        bytes.truncate(bytes.len() - 2);
    } else if bytes.ends_with(b"\n") || bytes.ends_with(b"\r") {
        bytes.truncate(bytes.len() - 1);
    }
    let dict = &body[..index];
    let dict_text = String::from_utf8_lossy(dict);
    if dict_text.contains("/FlateDecode") {
        let mut decoder = ZlibDecoder::new(&bytes[..]);
        let mut out = Vec::new();
        decoder.read_to_end(&mut out).ok()?;
        Some(out)
    } else {
        Some(bytes)
    }
}

fn pdf_literal_strings(bytes: &[u8]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] != b'(' {
            i += 1;
            continue;
        }
        i += 1;
        let mut depth = 1;
        let mut text = Vec::new();
        while i < bytes.len() && depth > 0 {
            let byte = bytes[i];
            match byte {
                b'\\' => {
                    i += 1;
                    if i >= bytes.len() {
                        break;
                    }
                    match bytes[i] {
                        b'n' => text.push(b'\n'),
                        b'r' => text.push(b'\r'),
                        b't' => text.push(b'\t'),
                        b'b' => text.push(0x08),
                        b'f' => text.push(0x0c),
                        b'(' => text.push(b'('),
                        b')' => text.push(b')'),
                        b'\\' => text.push(b'\\'),
                        b'0'..=b'7' => {
                            let mut value = 0u32;
                            let mut count = 0;
                            while count < 3 && i < bytes.len() && (b'0'..=b'7').contains(&bytes[i])
                            {
                                value = value * 8 + (bytes[i] - b'0') as u32;
                                i += 1;
                                count += 1;
                            }
                            i -= 1;
                            text.push((value & 0xFF) as u8);
                        }
                        b'\n' => {}
                        other => text.push(other),
                    }
                }
                b'(' => {
                    depth += 1;
                    text.push(byte);
                }
                b')' => {
                    depth -= 1;
                    if depth > 0 {
                        text.push(byte);
                    }
                }
                _ => text.push(byte),
            }
            i += 1;
        }
        if !text.is_empty() {
            let decoded = String::from_utf8_lossy(&text).to_string();
            out.push(decoded);
        }
    }
    out.join("\n")
}

struct PdfDoc {
    pages: Vec<String>,
}

fn parse_pdf(data: &[u8]) -> Result<PdfDoc, String> {
    if !data.starts_with(b"%PDF-") && find_bytes(data, b"%PDF-", 0).is_none_or(|i| i > 1024) {
        return Err("PdfReadError: not a PDF".to_string());
    }
    let objects = parse_objects(data);
    if objects.is_empty() {
        return Err("PdfReadError: no objects".to_string());
    }
    let mut page_numbers: Vec<usize> = objects
        .iter()
        .filter(|(_, body)| is_page_object(body))
        .map(|(number, _)| *number)
        .collect();
    page_numbers.sort_unstable();
    let mut pages = Vec::new();
    for number in page_numbers {
        let body = match objects.get(&number) {
            Some(body) => body,
            None => continue,
        };
        let mut text = String::new();
        for reference in content_refs(body) {
            if let Some(stream) = objects.get(&reference).and_then(|b| stream_bytes(b)) {
                let extracted = pdf_literal_strings(&stream);
                if !extracted.is_empty() {
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    text.push_str(&extracted);
                }
            }
        }
        pages.push(text);
    }
    if pages.is_empty() {
        // An object-stream or xref-stream PDF this minimal reader cannot
        // follow; let the caller try `pdftotext`.
        return Err("PdfReadError: no page objects".to_string());
    }
    Ok(PdfDoc { pages })
}

/// `pypdf.PdfReader(path).pages` extraction; `Err` triggers the pdftotext path.
pub fn extract_with_pypdf(path: &Path) -> Result<(usize, Vec<String>), String> {
    let data = std::fs::read(path).map_err(|e| util::io_error(&e, &util::path_str(path)))?;
    let doc = parse_pdf(&data)?;
    Ok((doc.pages.len(), doc.pages))
}

/// The `pdftotext <path> -` fallback; returns `Ok(None)` when it fails like
/// the source's non-zero return code.
pub fn extract_with_pdftotext(path: &Path) -> Result<Option<(usize, Vec<String>)>, String> {
    let output = Command::new("pdftotext")
        .arg(util::path_str(path))
        .arg("-")
        .output();
    let output = match output {
        Ok(output) => output,
        Err(_) => return Ok(None),
    };
    if !output.status.success() {
        return Ok(None);
    }
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let mut raw_pages: Vec<String> = if stdout.is_empty() {
        Vec::new()
    } else {
        stdout.split('\x0c').map(str::to_string).collect()
    };
    if raw_pages.len() > 1 && raw_pages.last().map(|s| s.is_empty()).unwrap_or(false) {
        raw_pages.pop();
    }
    let page_count = raw_pages.len();
    let pages: Vec<String> = raw_pages.iter().map(|t| t.trim().to_string()).collect();
    Ok(Some((page_count, pages)))
}
