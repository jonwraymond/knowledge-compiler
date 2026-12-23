//! PPTX/DOCX/XLSX extraction: the stdlib fallbacks and the library-shaped
//! paths (python-pptx, python-docx, openpyxl) the source tries first.

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fs::File;
use std::path::Path;

use crate::port::util;
use crate::port::xml::{self, Element};
use crate::port::zipread::{self, ZipArchive};

pub fn is_safe_media_extension(ext: &str) -> bool {
    matches!(
        ext,
        ".png"
            | ".jpg"
            | ".jpeg"
            | ".gif"
            | ".svg"
            | ".bmp"
            | ".tiff"
            | ".webp"
            | ".emf"
            | ".wmf"
            | ".mp4"
            | ".mov"
            | ".avi"
            | ".mp3"
            | ".wav"
            | ".bin"
    )
}

pub fn safe_parse_xml(bytes: &[u8]) -> Result<Element, String> {
    if bytes.is_empty() {
        return Err("ValueError: Empty XML content".to_string());
    }
    for variant in [
        util::decode_utf8_ignore(bytes),
        decode_utf16(bytes, 0),
        decode_utf16(bytes, 1),
        decode_utf16(bytes, 2),
        bytes.iter().map(|b| *b as char).collect::<String>(),
    ] {
        if zipread::has_doctype_or_entity(&variant) {
            return Err(
                "ValueError: Security violation: XML contains DOCTYPE or ENTITY declaration"
                    .to_string(),
            );
        }
    }
    xml::parse(&String::from_utf8_lossy(bytes))
}

fn decode_utf16(bytes: &[u8], mode: u8) -> String {
    let mut data = bytes;
    let big_endian = match mode {
        0 => {
            if data.starts_with(&[0xFF, 0xFE]) {
                data = &data[2..];
                false
            } else if data.starts_with(&[0xFE, 0xFF]) {
                data = &data[2..];
                true
            } else {
                false
            }
        }
        1 => false,
        _ => true,
    };
    let mut out = String::new();
    let mut i = 0usize;
    while i + 1 < data.len() {
        let unit = if big_endian {
            u16::from_be_bytes([data[i], data[i + 1]])
        } else {
            u16::from_le_bytes([data[i], data[i + 1]])
        };
        i += 2;
        if (0xD800..=0xDBFF).contains(&unit) && i + 1 < data.len() {
            let low = if big_endian {
                u16::from_be_bytes([data[i], data[i + 1]])
            } else {
                u16::from_le_bytes([data[i], data[i + 1]])
            };
            if (0xDC00..=0xDFFF).contains(&low) {
                i += 2;
                let code = 0x10000 + (((unit - 0xD800) as u32) << 10) + (low - 0xDC00) as u32;
                if let Some(ch) = char::from_u32(code) {
                    out.push(ch);
                }
                continue;
            }
        }
        if let Some(ch) = char::from_u32(unit as u32) {
            out.push(ch);
        }
    }
    out
}

pub fn member_xml(archive: &ZipArchive, path: &Path, name: &str) -> Result<Element, String> {
    let entry = archive
        .getinfo(name)
        .ok_or_else(|| format!("KeyError: 'There is no item named {name:?} in the archive'"))?;
    let mut file = File::open(path).map_err(|e| util::io_error(&e, &util::path_str(path)))?;
    let bytes = zipread::read_member(&mut file, entry, zipread::MAX_ZIP_MEMBER_BYTES)
        .map_err(|_| format!("BadZipFile: Bad CRC-32 for file {name:?}"))?;
    safe_parse_xml(&bytes)
}

// --- shared OOXML helpers --------------------------------------------------

fn rels_path(part: &str) -> String {
    match part.rsplit_once('/') {
        Some((dir, file)) => format!("{dir}/_rels/{file}.rels"),
        None => format!("_rels/{part}.rels"),
    }
}

struct Relationship {
    id: String,
    rel_type: String,
    target: String,
}

fn read_rels(archive: &ZipArchive, path: &Path, part: &str) -> Result<Vec<Relationship>, String> {
    let rels_name = rels_path(part);
    if !archive.contains(&rels_name) {
        return Ok(Vec::new());
    }
    let root = member_xml(archive, path, &rels_name)?;
    let mut out = Vec::new();
    for rel in root.descendants() {
        if rel.local() != "Relationship" {
            continue;
        }
        out.push(Relationship {
            id: rel.attr("Id").unwrap_or("").to_string(),
            rel_type: rel.attr("Type").unwrap_or("").to_string(),
            target: rel.attr("Target").unwrap_or("").to_string(),
        });
    }
    Ok(out)
}

fn rel_type_ends(rel_type: &str, suffix: &str) -> bool {
    rel_type.ends_with(suffix)
}

fn paragraph_runs(elem: &Element) -> Vec<String> {
    let mut runs = Vec::new();
    for t in elem.descendants() {
        if t.local() == "t" {
            let text = t.direct_text();
            if !text.is_empty() {
                runs.push(text);
            }
        }
    }
    runs
}

fn text_frame_text(tx_body: &Element) -> String {
    let mut paragraphs: Vec<String> = Vec::new();
    for p in tx_body.child_elems() {
        if p.local() != "p" {
            continue;
        }
        let mut text = String::new();
        for child in p.child_elems() {
            match child.local() {
                "r" => {
                    for t in child.descendants() {
                        if t.local() == "t" {
                            text.push_str(&t.direct_text());
                        }
                    }
                }
                "br" => text.push('\u{000b}'),
                "fld" => {
                    for t in child.descendants() {
                        if t.local() == "t" {
                            text.push_str(&t.direct_text());
                        }
                    }
                }
                _ => {}
            }
        }
        paragraphs.push(text);
    }
    paragraphs.join("\n")
}

fn slide_shapes(slide_root: &Element) -> Vec<&Element> {
    let mut out = Vec::new();
    for c_sld in slide_root.child_elems() {
        if c_sld.local() != "cSld" {
            continue;
        }
        for sp_tree in c_sld.child_elems() {
            if sp_tree.local() != "spTree" {
                continue;
            }
            // Direct shape children only; p:grpSp children are nested group
            // shapes, python-pptx's `slide.shapes` yields them as groups.
            for shape in sp_tree.child_elems() {
                if matches!(shape.local(), "sp" | "graphicFrame") {
                    out.push(shape);
                }
            }
        }
    }
    out
}

fn shape_tx_body(shape: &Element) -> Option<&Element> {
    shape.child_elems().find(|e| e.local() == "txBody")
}

fn shape_placeholder(shape: &Element) -> Option<&Element> {
    for nv in shape.child_elems() {
        if nv.local() != "nvSpPr" {
            continue;
        }
        for nv_pr in nv.child_elems() {
            if nv_pr.local() != "nvPr" {
                continue;
            }
            for ph in nv_pr.child_elems() {
                if ph.local() == "ph" {
                    return Some(ph);
                }
            }
        }
    }
    None
}

fn is_title_placeholder(ph: &Element) -> bool {
    matches!(ph.attr("type"), Some("title") | Some("ctrTitle"))
}

fn table_of_shape(shape: &Element) -> Option<&Element> {
    for graphic in shape.child_elems() {
        if graphic.local() != "graphic" {
            continue;
        }
        for data in graphic.child_elems() {
            if data.local() != "graphicData" {
                continue;
            }
            for tbl in data.descendants() {
                if tbl.local() == "tbl" {
                    return Some(tbl);
                }
            }
        }
    }
    None
}

fn table_lines(tbl: &Element) -> Vec<String> {
    let mut lines = Vec::new();
    let mut row_idx = 0usize;
    for tr in tbl.child_elems() {
        if tr.local() != "tr" {
            continue;
        }
        let mut cells = Vec::new();
        for tc in tr.child_elems() {
            if tc.local() != "tc" {
                continue;
            }
            let tx_body = tc.child_elems().find(|e| e.local() == "txBody");
            let raw = tx_body.map(text_frame_text).unwrap_or_default();
            cells.push(raw.trim().replace('\n', " "));
        }
        lines.push(format!("| {} |", cells.join(" | ")));
        if row_idx == 0 {
            let dashes: Vec<&str> = vec!["---"; cells.len()];
            lines.push(format!("| {} |", dashes.join(" | ")));
        }
        row_idx += 1;
    }
    lines
}

// --- PPTX ------------------------------------------------------------------

fn slide_entries_stdlib(archive: &ZipArchive) -> (Vec<(usize, String)>, HashMap<usize, String>) {
    let mut slide_entries = Vec::new();
    let mut notes_map = HashMap::new();
    for name in archive.namelist() {
        if let Some(rest) = name.strip_prefix("ppt/slides/slide")
            && let Some(num) = rest.strip_suffix(".xml")
            && !num.is_empty()
            && num.chars().all(|c| c.is_ascii_digit())
            && let Ok(value) = num.parse::<usize>()
        {
            slide_entries.push((value, name.clone()));
        }
        if let Some(rest) = name.strip_prefix("ppt/notesSlides/notesSlide")
            && let Some(num) = rest.strip_suffix(".xml")
            && !num.is_empty()
            && num.chars().all(|c| c.is_ascii_digit())
            && let Ok(value) = num.parse::<usize>()
        {
            notes_map.insert(value, name.clone());
        }
    }
    slide_entries.sort_by_key(|(num, _)| *num);
    (slide_entries, notes_map)
}

pub fn pptx_stdlib_lines(
    archive: &ZipArchive,
    path: &Path,
    clean_title: &str,
    sha256_hash: &str,
    media_count: usize,
) -> Result<Vec<String>, String> {
    let (slide_entries, notes_map) = slide_entries_stdlib(archive);
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        format!("slides_count: {}", slide_entries.len()),
        format!("assets_count: {media_count}"),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)"),
        format!("**Total Slides**: {}", slide_entries.len()),
        format!(
            "**Extracted Media Assets**: {media_count} (saved to `raw/assets/{clean_title}/`)\n"
        ),
        "---\n".to_string(),
    ];
    for (idx, (_slide_num, slide_xml_name)) in slide_entries.iter().enumerate() {
        lines.push(format!("## Slide {}\n", idx + 1));
        let root = member_xml(archive, path, slide_xml_name)?;
        let mut paragraphs: Vec<String> = Vec::new();
        for elem in root.descendants() {
            if elem.local() != "p" {
                continue;
            }
            let runs: Vec<String> = paragraph_runs(elem);
            let para = runs.join("").trim().to_string();
            if !para.is_empty() {
                paragraphs.push(para);
            }
        }
        if !paragraphs.is_empty() {
            lines.push(format!("### Title: {}\n", paragraphs[0]));
            if paragraphs.len() > 1 {
                lines.push("### Content:".to_string());
                for b in &paragraphs[1..] {
                    lines.push(format!("- {b}"));
                }
                lines.push(String::new());
            }
        }
        if let Some(notes_name) = notes_map.get(_slide_num)
            && let Ok(n_root) = member_xml(archive, path, notes_name)
        {
            let mut n_runs = Vec::new();
            for t in n_root.descendants() {
                if t.local() == "t" {
                    let text = t.direct_text();
                    if !text.trim().is_empty() {
                        n_runs.push(text.trim().to_string());
                    }
                }
            }
            if !n_runs.is_empty() {
                lines.push("### Speaker Notes:".to_string());
                lines.push(format!("> {}\n", n_runs.join(" ")));
            }
        }
        lines.push("---\n".to_string());
    }
    Ok(lines)
}

fn slide_order(archive: &ZipArchive, path: &Path) -> Result<Vec<(String, String)>, String> {
    let presentation = member_xml(archive, path, "ppt/presentation.xml")?;
    let rels = read_rels(archive, path, "ppt/presentation.xml")?;
    let mut by_id: HashMap<String, String> = HashMap::new();
    for rel in rels {
        if rel_type_ends(&rel.rel_type, "/slide") {
            by_id.insert(rel.id, rel.target);
        }
    }
    let mut slides = Vec::new();
    for element in presentation.descendants() {
        if element.local() == "sldId" {
            // r:id has local name `id`; read the prefixed attribute.
            let rel_id = element
                .attrs
                .iter()
                .find(|(name, _)| name.ends_with(":id"))
                .map(|(_, value)| value.clone());
            if let Some(rel_id) = rel_id
                && let Some(target) = by_id.get(&rel_id)
            {
                let part = util::resolve_part("ppt/presentation.xml", target);
                slides.push((rel_id, part));
            }
        }
    }
    Ok(slides)
}

fn notes_part_for_slide(
    archive: &ZipArchive,
    path: &Path,
    slide_part: &str,
) -> Result<Option<String>, String> {
    let rels = read_rels(archive, path, slide_part)?;
    for rel in rels {
        if rel_type_ends(&rel.rel_type, "/notesSlide") {
            return Ok(Some(util::resolve_part(slide_part, &rel.target)));
        }
    }
    Ok(None)
}

fn notes_text(archive: &ZipArchive, path: &Path, notes_part: &str) -> Result<String, String> {
    if !archive.contains(notes_part) {
        return Ok(String::new());
    }
    let root = member_xml(archive, path, notes_part)?;
    for shape in slide_shapes(&root) {
        if shape.local() != "sp" {
            continue;
        }
        if let Some(ph) = shape_placeholder(shape)
            && ph.attr("type") == Some("body")
            && let Some(tx_body) = shape_tx_body(shape)
        {
            return Ok(text_frame_text(tx_body).trim().to_string());
        }
    }
    Ok(String::new())
}

pub fn pptx_lib_lines(
    archive: &ZipArchive,
    path: &Path,
    clean_title: &str,
    sha256_hash: &str,
    media_count: usize,
) -> Result<Vec<String>, String> {
    let slides = slide_order(archive, path)?;
    if slides.is_empty() && !archive.contains("ppt/presentation.xml") {
        return Err("PackageNotFoundError: presentation".to_string());
    }
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default();
    let mut lines = vec![
        "---".to_string(),
        format!("title: \"{clean_title}\""),
        "type: raw-source".to_string(),
        format!("source_file: \"{file_name}\""),
        format!("source_sha256: \"{sha256_hash}\""),
        format!("extracted_at: \"{}\"", util::iso_now()),
        format!("slides_count: {}", slides.len()),
        format!("assets_count: {media_count}"),
        "---".to_string(),
        String::new(),
        format!("# {clean_title}"),
        format!("\n**Source File**: `{file_name}` (SHA-256: `{sha256_hash}`)"),
        format!("**Total Slides**: {}", slides.len()),
        format!(
            "**Extracted Media Assets**: {media_count} (saved to `raw/assets/{clean_title}/`)\n"
        ),
        "---\n".to_string(),
    ];
    for (idx, (_rel_id, slide_part)) in slides.iter().enumerate() {
        lines.push(format!("## Slide {}\n", idx + 1));
        let root = member_xml(archive, path, slide_part)?;
        let mut title_text = String::new();
        let mut body_texts: Vec<String> = Vec::new();
        let mut tables: Vec<String> = Vec::new();
        for shape in slide_shapes(&root) {
            if let Some(tx_body) = shape_tx_body(shape) {
                let txt = text_frame_text(tx_body).trim().to_string();
                if txt.is_empty() {
                    continue;
                }
                let placeholder = shape_placeholder(shape);
                let is_title = placeholder.map(is_title_placeholder).unwrap_or(false);
                if is_title || (title_text.is_empty() && placeholder.is_some()) {
                    title_text = txt;
                } else {
                    body_texts.push(txt);
                }
            } else if shape.local() == "graphicFrame"
                && let Some(tbl) = table_of_shape(shape)
            {
                let t_lines = table_lines(tbl);
                if !t_lines.is_empty() {
                    tables.push(t_lines.join("\n"));
                }
            }
        }
        if !title_text.is_empty() {
            lines.push(format!("### Title: {title_text}\n"));
        }
        if !body_texts.is_empty() {
            lines.push("### Content:".to_string());
            for b in &body_texts {
                lines.push(format!("- {b}"));
            }
            lines.push(String::new());
        }
        if !tables.is_empty() {
            lines.push("### Tables:".to_string());
            for t in &tables {
                lines.push(t.clone());
                lines.push(String::new());
            }
        }
        let mut notes = String::new();
        if let Some(notes_part) = notes_part_for_slide(archive, path, slide_part)? {
            notes = notes_text(archive, path, &notes_part)?;
        }
        if !notes.is_empty() {
            lines.push("### Speaker Notes:".to_string());
            lines.push(format!("> {notes}\n"));
        }
        lines.push("---\n".to_string());
    }
    Ok(lines)
}

/// Unpack `ppt/media/*` members into `raw/assets/<title>/`; returns the count.
pub fn unpack_media(archive: &ZipArchive, path: &Path, assets_dir: &Path) -> usize {
    let mut media_count = 0usize;
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return 0,
    };
    let assets_resolved = util::lexical(&absolute(assets_dir));
    for entry in &archive.entries {
        if !entry.name.starts_with("ppt/media/") {
            continue;
        }
        if entry.is_dir() {
            continue;
        }
        if (entry.external_attr >> 16) & 0o170000 == 0o120000 {
            continue;
        }
        let fname = entry.name.rsplit('/').next().unwrap_or("").to_string();
        if fname.is_empty() || fname == "." || fname == ".." {
            continue;
        }
        if fname.chars().count() > 200 || fname.starts_with('.') {
            continue;
        }
        let ext = match fname.rfind('.') {
            Some(index) if index > 0 => fname[index..].to_lowercase(),
            _ => String::new(),
        };
        if !is_safe_media_extension(&ext) {
            continue;
        }
        let out_path = assets_dir.join(&fname);
        let out_resolved = util::lexical(&absolute(&out_path));
        if !util::is_relative_to(&out_resolved, &assets_resolved) {
            continue;
        }
        match zipread::read_member(&mut file, entry, zipread::MAX_ZIP_MEMBER_BYTES) {
            Ok(bytes) => {
                if std::fs::write(&out_path, &bytes).is_ok() {
                    media_count += 1;
                }
            }
            Err(_) => continue,
        }
    }
    media_count
}

fn absolute(path: &Path) -> std::path::PathBuf {
    kc_vault_shared::pypath::py_resolve(path)
}

// --- DOCX ------------------------------------------------------------------

fn style_name_ui(name: &str) -> String {
    let lower = name.to_lowercase();
    if let Some(rest) = lower.strip_prefix("heading ")
        && !rest.is_empty()
        && rest.chars().all(|c| c.is_ascii_digit())
    {
        return format!("Heading {rest}");
    }
    name.to_string()
}

fn styles_map(archive: &ZipArchive, path: &Path) -> Result<HashMap<String, String>, String> {
    let mut map = HashMap::new();
    if !archive.contains("word/styles.xml") {
        return Ok(map);
    }
    let root = member_xml(archive, path, "word/styles.xml")?;
    for style in root.descendants() {
        if style.local() != "style" {
            continue;
        }
        let style_id = match style.attr("styleId") {
            Some(id) => id.to_string(),
            None => continue,
        };
        let mut name = None;
        for child in style.child_elems() {
            if child.local() == "name" {
                name = child.attr("val").map(str::to_string);
            }
        }
        if let Some(name) = name {
            map.insert(style_id, style_name_ui(&name));
        }
    }
    Ok(map)
}

fn docx_run_text(run: &Element) -> String {
    let mut out = String::new();
    for child in run.child_elems() {
        match child.local() {
            "t" => out.push_str(&child.direct_text()),
            "br" => {
                if child.attr("type").is_none() || child.attr("type") == Some("textWrapping") {
                    out.push('\n');
                }
            }
            "cr" => out.push('\n'),
            "tab" | "ptab" => out.push('\t'),
            "noBreakHyphen" => out.push('\u{2011}'),
            _ => {}
        }
    }
    out
}

fn docx_paragraph_text(p: &Element) -> String {
    let mut out = String::new();
    for child in p.child_elems() {
        if child.local() == "r" {
            out.push_str(&docx_run_text(child));
        } else if child.local() == "hyperlink" {
            for run in child.child_elems() {
                if run.local() == "r" {
                    out.push_str(&docx_run_text(run));
                }
            }
        }
    }
    out
}

fn docx_cell_text(tc: &Element) -> String {
    let mut paragraphs: Vec<String> = Vec::new();
    for p in tc.child_elems() {
        if p.local() != "p" {
            continue;
        }
        paragraphs.push(docx_paragraph_text(p));
    }
    paragraphs.join("\n")
}

pub fn docx_lib(archive: &ZipArchive, path: &Path) -> Result<(Vec<String>, Vec<String>), String> {
    if !archive.contains("word/document.xml") {
        return Err("PackageNotFoundError: document".to_string());
    }
    let root = member_xml(archive, path, "word/document.xml")?;
    let styles = styles_map(archive, path)?;
    let body = root
        .child_elems()
        .find(|e| e.local() == "body")
        .unwrap_or(&root);
    let mut paragraphs = Vec::new();
    let mut tables = Vec::new();
    for child in body.child_elems() {
        match child.local() {
            "p" => {
                let txt = docx_paragraph_text(child).trim().to_string();
                if txt.is_empty() {
                    continue;
                }
                let mut style_name = "Normal".to_string();
                let mut p_style = None;
                for p_pr in child.child_elems() {
                    if p_pr.local() == "pPr" {
                        for style in p_pr.child_elems() {
                            if style.local() == "pStyle" {
                                p_style = style.attr("val").map(str::to_string);
                            }
                        }
                    }
                }
                if let Some(style_id) = p_style {
                    match styles.get(&style_id) {
                        Some(name) => style_name = name.clone(),
                        None => {
                            return Err(format!("KeyError: no style with id {style_id:?}"));
                        }
                    }
                }
                if style_name.starts_with("Heading 1") {
                    paragraphs.push(format!("# {txt}"));
                } else if style_name.starts_with("Heading 2") {
                    paragraphs.push(format!("## {txt}"));
                } else if style_name.starts_with("Heading 3") {
                    paragraphs.push(format!("### {txt}"));
                } else {
                    paragraphs.push(txt);
                }
            }
            "tbl" => {
                let mut table_lines = Vec::new();
                let mut row_idx = 0usize;
                for tr in child.child_elems() {
                    if tr.local() != "tr" {
                        continue;
                    }
                    let mut cells = Vec::new();
                    for tc in tr.child_elems() {
                        if tc.local() != "tc" {
                            continue;
                        }
                        let raw = docx_cell_text(tc);
                        cells.push(raw.trim().replace('\n', " "));
                    }
                    table_lines.push(format!("| {} |", cells.join(" | ")));
                    if row_idx == 0 {
                        let dashes: Vec<&str> = vec!["---"; cells.len()];
                        table_lines.push(format!("| {} |", dashes.join(" | ")));
                    }
                    row_idx += 1;
                }
                if !table_lines.is_empty() {
                    tables.push(table_lines.join("\n"));
                }
            }
            _ => {}
        }
    }
    Ok((paragraphs, tables))
}

fn collapse_spaces(text: &str) -> String {
    text.split_whitespace().collect::<Vec<&str>>().join(" ")
}

pub fn docx_stdlib(
    archive: &ZipArchive,
    path: &Path,
) -> Result<(Vec<String>, Vec<String>), String> {
    if !archive.contains("word/document.xml") {
        return Ok((Vec::new(), Vec::new()));
    }
    let root = member_xml(archive, path, "word/document.xml")?;
    let body = root
        .child_elems()
        .find(|e| e.local() == "body")
        .unwrap_or(&root);
    let mut paragraphs = Vec::new();
    let mut tables = Vec::new();
    for child in body.child_elems() {
        match child.local() {
            "p" => {
                let runs: Vec<String> = paragraph_runs(child);
                let txt = runs.join("").trim().to_string();
                if !txt.is_empty() {
                    paragraphs.push(txt);
                }
            }
            "tbl" => {
                let mut t_lines = Vec::new();
                let mut r_idx = 0usize;
                for tr in child.child_elems() {
                    if tr.local() != "tr" {
                        continue;
                    }
                    let mut cells = Vec::new();
                    for tc in tr.child_elems() {
                        if tc.local() != "tc" {
                            continue;
                        }
                        let c_runs: Vec<String> = paragraph_runs(tc);
                        cells.push(collapse_spaces(&c_runs.join("")));
                    }
                    if !cells.is_empty() {
                        t_lines.push(format!("| {} |", cells.join(" | ")));
                        if r_idx == 0 {
                            let dashes: Vec<&str> = vec!["---"; cells.len()];
                            t_lines.push(format!("| {} |", dashes.join(" | ")));
                        }
                    }
                    r_idx += 1;
                }
                if !t_lines.is_empty() {
                    tables.push(t_lines.join("\n"));
                }
            }
            _ => {}
        }
    }
    Ok((paragraphs, tables))
}

// --- XLSX ------------------------------------------------------------------

pub struct SheetData {
    pub name: String,
    pub rows: Vec<Vec<String>>,
    pub total_rows: usize,
    pub true_width: usize,
}

fn shared_strings(archive: &ZipArchive, path: &Path) -> Result<Vec<String>, String> {
    let mut strings = Vec::new();
    if !archive.contains("xl/sharedStrings.xml") {
        return Ok(strings);
    }
    let root = member_xml(archive, path, "xl/sharedStrings.xml")?;
    for si in root.child_elems() {
        if si.local() != "si" {
            continue;
        }
        let parts: Vec<String> = paragraph_runs(si);
        strings.push(parts.join(""));
    }
    Ok(strings)
}

fn cell_ref_col(reference: &str) -> Option<usize> {
    let mut letters = String::new();
    for ch in reference.chars() {
        if ch.is_ascii_alphabetic() {
            letters.push(ch.to_ascii_uppercase());
        } else {
            break;
        }
    }
    if letters.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for ch in letters.chars() {
        col = col * 26 + (ch as u8 - b'A' + 1) as usize;
    }
    Some(col)
}

fn xlsx_cell_value(cell: &Element, shared: &[String]) -> Option<String> {
    let value_type = cell.attr("t").unwrap_or("");
    let v_el = cell.child_elems().find(|e| e.local() == "v");
    if value_type == "s" {
        if let Some(v) = v_el {
            let text = v.direct_text();
            if !text.is_empty() {
                let stripped = text.trim();
                if let Ok(idx) = stripped.parse::<i64>()
                    && idx >= 0
                    && (idx as usize) < shared.len()
                {
                    return Some(shared[idx as usize].clone());
                }
                return Some(text);
            }
        }
        return None;
    }
    if value_type == "inlineStr" {
        let runs: Vec<String> = paragraph_runs(cell);
        return Some(runs.join(""));
    }
    if let Some(v) = v_el {
        let text = v.direct_text();
        if !text.is_empty() {
            if value_type == "b" {
                return Some(if text.trim() == "1" { "True" } else { "False" }.to_string());
            }
            return Some(text.trim().to_string());
        }
    }
    None
}

fn parse_worksheet_rows(root: &Element, shared: &[String]) -> Vec<Vec<Option<String>>> {
    let mut rows = Vec::new();
    for row in root.descendants() {
        if row.local() != "row" {
            continue;
        }
        let mut cells: Vec<Option<String>> = Vec::new();
        let mut next_col = 1usize;
        for c in row.child_elems() {
            if c.local() != "c" {
                continue;
            }
            let col = c.attr("r").and_then(cell_ref_col).unwrap_or(next_col);
            while cells.len() < col {
                cells.push(None);
            }
            cells[col - 1] = xlsx_cell_value(c, shared);
            next_col = col + 1;
        }
        rows.push(cells);
    }
    rows
}

pub fn xlsx_lib(archive: &ZipArchive, path: &Path) -> Result<Vec<SheetData>, String> {
    if !archive.contains("xl/workbook.xml") {
        return Err("InvalidFileException: workbook".to_string());
    }
    let workbook = member_xml(archive, path, "xl/workbook.xml")?;
    let rels = read_rels(archive, path, "xl/workbook.xml")?;
    let mut targets: HashMap<String, String> = HashMap::new();
    for rel in rels {
        if rel_type_ends(&rel.rel_type, "/worksheet") {
            targets.insert(rel.id, rel.target);
        }
    }
    let shared = shared_strings(archive, path)?;
    let mut sheets = Vec::new();
    for sheet in workbook.descendants() {
        if sheet.local() != "sheet" {
            continue;
        }
        let name = match sheet.attr("name") {
            Some(name) if !name.is_empty() => name.to_string(),
            _ => continue,
        };
        let rel_id = sheet
            .attrs
            .iter()
            .find(|(attr, _)| attr.ends_with(":id"))
            .map(|(_, value)| value.clone());
        let target = match rel_id.and_then(|id| targets.get(&id).cloned()) {
            Some(target) => target,
            None => return Err(format!("KeyError: worksheet for {name:?}")),
        };
        let sheet_part = util::resolve_part("xl/workbook.xml", &target);
        if !archive.contains(&sheet_part) {
            return Err(format!("KeyError: {sheet_part:?}"));
        }
        let ws_root = member_xml(archive, path, &sheet_part)?;
        let raw_rows = parse_worksheet_rows(&ws_root, &shared);
        let first_row_cells: &[Option<String>] = raw_rows.first().map(Vec::as_slice).unwrap_or(&[]);
        let mut true_width = 0usize;
        for (index, value) in first_row_cells.iter().enumerate() {
            if let Some(text) = value
                && !text.trim().is_empty()
            {
                true_width = true_width.max(index + 1);
            }
        }
        let cap = 50usize;
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut total_real = 0usize;
        for row in &raw_rows {
            let has_val = row
                .iter()
                .any(|value| value.as_deref().is_some_and(|text| !text.trim().is_empty()));
            if !has_val {
                continue;
            }
            total_real += 1;
            if rows.len() < cap + 1 {
                let mut cleaned: Vec<String> = row
                    .iter()
                    .map(|value| match value {
                        Some(text) => text.replace('\n', " ").trim().to_string(),
                        None => String::new(),
                    })
                    .collect();
                while cleaned.last().map(|s| s.is_empty()).unwrap_or(false) {
                    cleaned.pop();
                }
                if !cleaned.is_empty() {
                    rows.push(cleaned);
                }
            }
        }
        sheets.push(SheetData {
            name,
            rows,
            total_rows: total_real,
            true_width,
        });
    }
    Ok(sheets)
}

pub fn xlsx_stdlib(archive: &ZipArchive, path: &Path) -> Result<Vec<SheetData>, String> {
    let names: Vec<String> = archive.namelist();
    let shared = shared_strings(archive, path)?;
    let mut sheet_names: Vec<String> = Vec::new();
    if archive.contains("xl/workbook.xml") {
        let wb_root = member_xml(archive, path, "xl/workbook.xml")?;
        for element in wb_root.descendants() {
            if element.local() == "sheet"
                && let Some(name) = element.attr("name")
                && !name.is_empty()
            {
                sheet_names.push(name.to_string());
            }
        }
    }
    let mut ws_files: Vec<(usize, String)> = Vec::new();
    for name in &names {
        let rest = match name.strip_prefix("xl/worksheets/sheet") {
            Some(rest) => rest,
            None => continue,
        };
        let num = match rest.strip_suffix(".xml") {
            Some(num) if !num.is_empty() && num.chars().all(|c| c.is_ascii_digit()) => num,
            _ => continue,
        };
        if let Ok(value) = num.parse::<usize>() {
            ws_files.push((value, name.clone()));
        }
    }
    ws_files.sort_by_key(|(num, _)| *num);
    let mut sheets = Vec::new();
    for (idx, (_num, ws_path)) in ws_files.iter().enumerate() {
        let s_title = if idx < sheet_names.len() {
            sheet_names[idx].clone()
        } else {
            format!("Sheet{}", idx + 1)
        };
        let ws_root = member_xml(archive, path, ws_path)?;
        let mut rows: Vec<Vec<String>> = Vec::new();
        for el in ws_root.descendants() {
            if el.local() != "row" {
                continue;
            }
            let mut row_vals: Vec<String> = Vec::new();
            for c in el.child_elems() {
                if c.local() != "c" {
                    continue;
                }
                let value_type = c.attr("t").unwrap_or("");
                let v_el = c.child_elems().find(|e| e.local() == "v");
                if value_type == "s" {
                    if let Some(v) = v_el {
                        let text = v.direct_text();
                        if !text.is_empty() {
                            let stripped = text.trim();
                            if let Ok(idx) = stripped.parse::<usize>() {
                                if idx < shared.len() {
                                    row_vals.push(shared[idx].clone());
                                } else {
                                    row_vals.push(text.clone());
                                }
                            } else {
                                row_vals.push(text.clone());
                            }
                        } else {
                            row_vals.push(String::new());
                        }
                    } else {
                        row_vals.push(String::new());
                    }
                } else if value_type == "inlineStr" {
                    let runs = paragraph_runs(c);
                    row_vals.push(runs.join(""));
                } else if let Some(v) = v_el {
                    let text = v.direct_text();
                    if !text.is_empty() {
                        row_vals.push(text.trim().to_string());
                    } else {
                        row_vals.push(String::new());
                    }
                } else {
                    row_vals.push(String::new());
                }
            }
            if row_vals.iter().any(|value| !value.is_empty()) {
                let total = row_vals.len();
                rows.push(row_vals);
                let _ = total;
            }
        }
        let total_rows = rows.len();
        sheets.push(SheetData {
            name: s_title,
            rows,
            total_rows,
            true_width: 0,
        });
    }
    Ok(sheets)
}
