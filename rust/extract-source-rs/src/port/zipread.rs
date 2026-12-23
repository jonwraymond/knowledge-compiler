//! Minimal ZIP archive reader plus the source's OOXML safety checks.
//!
//! The source uses `zipfile.ZipFile` for `validate_safe_ooxml_zip` and for
//! unpacking members. This module reads the central directory itself so the
//! checks can see the fields Python exposes (`flag_bits`, `external_attr`,
//! `header_offset`, sizes and compression type) and decodes Deflate members
//! with raw inflate (`zlib.decompressobj(-15)`).

#![forbid(unsafe_code)]

use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use flate2::{Decompress, FlushDecompress};

pub const MAX_ZIP_ENTRIES: usize = 2000;
pub const MAX_ZIP_MEMBER_BYTES: u64 = 100 * 1024 * 1024;
pub const MAX_ZIP_TOTAL_BYTES: u64 = 500 * 1024 * 1024;
pub const MAX_ZIP_COMPRESSION_RATIO: f64 = 100.0;

#[derive(Debug, Clone)]
pub struct ZipEntry {
    pub name: String,
    pub flag_bits: u16,
    pub compress_type: u16,
    pub compress_size: u64,
    pub file_size: u64,
    pub header_offset: u64,
    pub external_attr: u32,
}

impl ZipEntry {
    pub fn is_dir(&self) -> bool {
        self.name.ends_with('/')
    }
}

pub struct ZipArchive {
    pub entries: Vec<ZipEntry>,
}

fn read_exact_at(file: &mut File, offset: u64, len: usize) -> Option<Vec<u8>> {
    file.seek(SeekFrom::Start(offset)).ok()?;
    let mut buf = vec![0u8; len];
    let mut read = 0usize;
    while read < len {
        match file.read(&mut buf[read..]) {
            Ok(0) => return None,
            Ok(n) => read += n,
            Err(_) => return None,
        }
    }
    Some(buf)
}

fn u16_at(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn u32_at(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn cp437(byte: u8) -> char {
    const HIGH: [char; 128] = [
        'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ì', 'Ä', 'Å', 'É', 'æ',
        'Æ', 'ô', 'ö', 'ò', 'û', 'ù', 'ÿ', 'Ö', 'Ü', '¢', '£', '¥', '₧', 'ƒ', 'á', 'í', 'ó', 'ú',
        'ñ', 'Ñ', 'ª', 'º', '¿', '⌐', '¬', '½', '¼', '¡', '«', '»', '░', '▒', '▓', '│', '┤', '╡',
        '╢', '╖', '╕', '╣', '║', '╗', '╝', '╜', '╛', '┐', '└', '┴', '┬', '├', '─', '┼', '╞', '╟',
        '╚', '╔', '╩', '╦', '╠', '═', '╬', '╧', '╨', '╤', '╥', '╙', '╘', '╒', '╓', '╫', '╪', '┘',
        '┌', '█', '▄', '▌', '▐', '▀', 'α', 'ß', 'Γ', 'π', 'Σ', 'σ', 'µ', 'τ', 'Φ', 'Θ', 'Ω', 'δ',
        '∞', 'φ', 'ε', '∩', '≡', '±', '≥', '≤', '⌠', '⌡', '÷', '≈', '°', '∙', '·', '√', 'ⁿ', '²',
        '■', '\u{00A0}',
    ];
    if byte < 0x80 {
        byte as char
    } else {
        HIGH[(byte - 0x80) as usize]
    }
}

fn decode_name(bytes: &[u8], utf8: bool) -> String {
    if utf8 {
        String::from_utf8_lossy(bytes).to_string()
    } else {
        bytes.iter().map(|byte| cp437(*byte)).collect()
    }
}

impl ZipArchive {
    /// `zipfile.ZipFile(path, "r")`; `None` when it is not a usable archive.
    pub fn open(path: &Path) -> Option<ZipArchive> {
        let mut file = File::open(path).ok()?;
        let len = file.metadata().ok()?.len();
        if len < 22 {
            return None;
        }
        let tail_len = std::cmp::min(len, 65536 + 22) as usize;
        let tail = read_exact_at(&mut file, len - tail_len as u64, tail_len)?;
        let mut eocd = None;
        if tail.len() >= 22 {
            for index in (0..=tail.len() - 22).rev() {
                if tail[index..].starts_with(b"PK\x05\x06") {
                    let comment_len = u16_at(&tail, index + 20).unwrap_or(0) as usize;
                    if index + 22 + comment_len == tail.len() {
                        eocd = Some(index);
                        break;
                    }
                }
            }
        }
        let eocd = eocd?;
        let total = u16_at(&tail, eocd + 10)? as usize;
        let cd_size = u32_at(&tail, eocd + 12)? as u64;
        let cd_offset = u32_at(&tail, eocd + 16)? as u64;
        if total == 0xFFFF || cd_size == 0xFFFF_FFFF || cd_offset == 0xFFFF_FFFF {
            return None;
        }
        if cd_offset + cd_size > len {
            return None;
        }
        let cd = read_exact_at(&mut file, cd_offset, cd_size as usize)?;
        let mut entries = Vec::with_capacity(total);
        let mut pos = 0usize;
        for _ in 0..total {
            if cd.get(pos..pos + 4) != Some(b"PK\x01\x02") {
                return None;
            }
            let flag_bits = u16_at(&cd, pos + 8)?;
            let compress_type = u16_at(&cd, pos + 10)?;
            let compress_size = u32_at(&cd, pos + 20)? as u64;
            let file_size = u32_at(&cd, pos + 24)? as u64;
            let name_len = u16_at(&cd, pos + 28)? as usize;
            let extra_len = u16_at(&cd, pos + 30)? as usize;
            let comment_len = u16_at(&cd, pos + 32)? as usize;
            let external_attr = u32_at(&cd, pos + 38)?;
            let header_offset = u32_at(&cd, pos + 42)? as u64;
            let name_start = pos + 46;
            let name_bytes = cd.get(name_start..name_start + name_len)?;
            let name = decode_name(name_bytes, flag_bits & 0x800 != 0);
            entries.push(ZipEntry {
                name,
                flag_bits,
                compress_type,
                compress_size,
                file_size,
                header_offset,
                external_attr,
            });
            pos = name_start + name_len + extra_len + comment_len;
        }
        Some(ZipArchive { entries })
    }

    pub fn namelist(&self) -> Vec<String> {
        self.entries
            .iter()
            .map(|entry| entry.name.clone())
            .collect()
    }

    pub fn getinfo(&self, name: &str) -> Option<&ZipEntry> {
        self.entries.iter().find(|entry| entry.name == name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.getinfo(name).is_some()
    }
}

/// The offset of a member's data: checks the local header signature and reads
/// the name/extra lengths (`info.header_offset + 30 + nlen + elen`).
pub fn data_offset(file: &mut File, entry: &ZipEntry) -> Option<u64> {
    let header = read_exact_at(file, entry.header_offset, 30)?;
    if header.get(0..4) != Some(b"PK\x03\x04") {
        return None;
    }
    let name_len = u16_at(&header, 26)? as u64;
    let extra_len = u16_at(&header, 28)? as u64;
    Some(entry.header_offset + 30 + name_len + extra_len)
}

/// Decode a raw-deflate stream from `file[offset..offset+compress_size]`,
/// passing each output chunk to `emit`; stops early on `emit` returning Err.
pub fn inflate_member<F>(
    file: &mut File,
    offset: u64,
    compress_size: u64,
    mut emit: F,
) -> Result<(), ()>
where
    F: FnMut(&[u8]) -> Result<(), ()>,
{
    file.seek(SeekFrom::Start(offset)).map_err(|_| ())?;
    let mut decompressor = Decompress::new(false);
    let mut bytes_left = compress_size;
    let mut input = Vec::new();
    let mut pos = 0usize;
    let mut out = vec![0u8; 65536];
    loop {
        if pos >= input.len() && bytes_left > 0 {
            let to_read = std::cmp::min(bytes_left, 65536) as usize;
            let mut chunk = vec![0u8; to_read];
            let mut got = 0usize;
            while got < to_read {
                match file.read(&mut chunk[got..]) {
                    Ok(0) => return Err(()),
                    Ok(n) => got += n,
                    Err(_) => return Err(()),
                }
            }
            bytes_left -= got as u64;
            input = chunk;
            pos = 0;
        }
        let before_in = decompressor.total_in();
        let before_out = decompressor.total_out();
        let status = decompressor
            .decompress(&input[pos..], &mut out, FlushDecompress::None)
            .map_err(|_| ())?;
        let consumed = (decompressor.total_in() - before_in) as usize;
        let produced = (decompressor.total_out() - before_out) as usize;
        pos += consumed;
        if produced > 0 {
            emit(&out[..produced])?;
        }
        if status == flate2::Status::StreamEnd {
            return Ok(());
        }
        if consumed == 0 && produced == 0 {
            if bytes_left > 0 {
                continue;
            }
            // Truncated or stuck stream: `zlib.error` in the source.
            return Err(());
        }
    }
}

/// Read a whole member (`_read_member_bytes`), failing past `max_bytes`.
pub fn read_member(file: &mut File, entry: &ZipEntry, max_bytes: u64) -> Result<Vec<u8>, ()> {
    if entry.file_size > max_bytes {
        return Err(());
    }
    let offset = data_offset(file, entry).ok_or(())?;
    match entry.compress_type {
        0 => {
            if entry.compress_size != entry.file_size {
                return Err(());
            }
            file.seek(SeekFrom::Start(offset)).map_err(|_| ())?;
            let mut out = vec![0u8; entry.file_size as usize];
            file.read_exact(&mut out).map_err(|_| ())?;
            Ok(out)
        }
        8 => {
            let mut out = Vec::new();
            inflate_member(file, offset, entry.compress_size, |chunk| {
                if out.len() as u64 + chunk.len() as u64 > max_bytes {
                    return Err(());
                }
                out.extend_from_slice(chunk);
                Ok(())
            })?;
            Ok(out)
        }
        _ => Err(()),
    }
}

// --- `validate_safe_ooxml_zip` ---------------------------------------------

fn decode_utf8_ignore(bytes: &[u8]) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let byte = bytes[i];
        let (width, min, valid) = if byte < 0x80 {
            (1usize, 0u32, true)
        } else if byte >> 5 == 0b110 {
            (2, 0x80, true)
        } else if byte >> 4 == 0b1110 {
            (3, 0x800, true)
        } else if byte >> 3 == 0b11110 {
            (4, 0x10000, true)
        } else {
            (1, 0, false)
        };
        if !valid || i + width > bytes.len() {
            i += 1;
            continue;
        }
        let mut code = if width == 1 {
            byte as u32
        } else {
            (byte & (0xFF >> (width + 1))) as u32
        };
        let mut ok = true;
        for j in 1..width {
            let next = bytes[i + j];
            if next >> 6 != 0b10 {
                ok = false;
                break;
            }
            code = (code << 6) | (next & 0x3F) as u32;
        }
        if !ok || code < min || code > 0x10FFFF || (0xD800..=0xDFFF).contains(&code) {
            i += 1;
            continue;
        }
        if let Some(ch) = char::from_u32(code) {
            out.push(ch);
        }
        i += width;
    }
    out
}

fn decode_latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| *byte as char).collect()
}

fn decode_utf16(bytes: &[u8], mode: u8) -> String {
    // mode: 0 = utf-16 (BOM aware, native little-endian), 1 = le, 2 = be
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

fn decoded_variants(bytes: &[u8]) -> [String; 5] {
    [
        decode_utf8_ignore(bytes),
        decode_utf16(bytes, 0),
        decode_utf16(bytes, 1),
        decode_utf16(bytes, 2),
        decode_latin1(bytes),
    ]
}

fn is_py_space(ch: char) -> bool {
    ch.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&ch)
}

/// `re.search(r"<!\s*(DOCTYPE|ENTITY)", decoded.upper())`.
pub fn has_doctype_or_entity(text: &str) -> bool {
    let upper = text.to_uppercase();
    let chars: Vec<char> = upper.chars().collect();
    let mut i = 0usize;
    while i + 1 < chars.len() {
        if chars[i] == '<' && chars[i + 1] == '!' {
            let mut j = i + 2;
            while j < chars.len() && is_py_space(chars[j]) {
                j += 1;
            }
            let rest: String = chars[j..].iter().take(7).collect();
            if rest.starts_with("DOCTYPE") || rest.starts_with("ENTITY") {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn path_traversal(name: &str) -> bool {
    // PurePosixPath(name).parts / PureWindowsPath(name).parts containing ".."
    let posix_has = name.split('/').any(|part| part == "..");
    // PureWindowsPath splits on both / and \; repeated separators and "."
    // vanish, ".." stays.
    let win_has = name.split(['/', '\\']).any(|part| part == "..");
    posix_has || win_has
}

fn ascii_drive_prefix(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':'
}

pub fn validate_safe_ooxml_zip(path: &Path) -> bool {
    if !std::fs::metadata(path)
        .map(|m| m.is_file())
        .unwrap_or(false)
    {
        return false;
    }
    let archive = match ZipArchive::open(path) {
        Some(archive) => archive,
        None => return false,
    };
    if archive.entries.len() > MAX_ZIP_ENTRIES {
        return false;
    }
    let mut file = match File::open(path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut total_decompressed: u64 = 0;
    for info in &archive.entries {
        let name = &info.name;
        if name.is_empty() || name.contains('\0') {
            return false;
        }
        if name.starts_with('/') || name.starts_with('\\') {
            return false;
        }
        if ascii_drive_prefix(name) {
            return false;
        }
        if path_traversal(name) {
            return false;
        }
        if info.flag_bits & 0x1 != 0 {
            return false;
        }
        if (info.external_attr >> 16) & 0o170000 == 0o120000 {
            return false;
        }
        if info.compress_type != 0 && info.compress_type != 8 {
            return false;
        }
        if info.file_size > MAX_ZIP_MEMBER_BYTES {
            return false;
        }
        if info.is_dir() {
            continue;
        }
        let offset = match data_offset(&mut file, info) {
            Some(offset) => offset,
            None => return false,
        };
        let is_xml = {
            let lower = name.to_lowercase();
            lower.ends_with(".xml") || lower.ends_with(".rels")
        };
        let mut xml_chunks: Vec<Vec<u8>> = Vec::new();
        if info.compress_type == 0 {
            if info.compress_size != info.file_size {
                return false;
            }
            total_decompressed = total_decompressed.saturating_add(info.file_size);
            if total_decompressed > MAX_ZIP_TOTAL_BYTES {
                return false;
            }
            if is_xml {
                let read_len = std::cmp::min(info.file_size, 10 * 1024 * 1024);
                if file.seek(SeekFrom::Start(offset)).is_err() {
                    return false;
                }
                let mut bytes = vec![0u8; read_len as usize];
                if file.read_exact(&mut bytes).is_err() {
                    return false;
                }
                xml_chunks.push(bytes);
            }
        } else if info.compress_type == 8 {
            let mut member_decompressed: u64 = 0;
            let mut ratio_failed = false;
            let result = inflate_member(&mut file, offset, info.compress_size, |chunk| {
                member_decompressed = member_decompressed.saturating_add(chunk.len() as u64);
                total_decompressed = total_decompressed.saturating_add(chunk.len() as u64);
                if member_decompressed > info.file_size
                    || member_decompressed > MAX_ZIP_MEMBER_BYTES
                    || total_decompressed > MAX_ZIP_TOTAL_BYTES
                {
                    return Err(());
                }
                if member_decompressed > 1024 * 1024 {
                    if info.compress_size == 0 {
                        ratio_failed = true;
                        return Err(());
                    }
                    if (member_decompressed as f64) / (info.compress_size as f64)
                        > MAX_ZIP_COMPRESSION_RATIO
                    {
                        ratio_failed = true;
                        return Err(());
                    }
                }
                if is_xml && xml_chunks.len() < 500 {
                    xml_chunks.push(chunk.to_vec());
                }
                Ok(())
            });
            let _ = ratio_failed;
            if result.is_err() {
                return false;
            }
            if member_decompressed != info.file_size {
                return false;
            }
        }
        if is_xml && !xml_chunks.is_empty() {
            let full: Vec<u8> = xml_chunks.concat();
            for decoded in decoded_variants(&full) {
                if has_doctype_or_entity(&decoded) {
                    return false;
                }
            }
        }
    }
    true
}
