# Copyright 2026 Google LLC
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

"""Build the binary fixture vaults for extract-source-rs.

    ../venv/bin/python rust/extract-source-rs/gen_fixtures.py

Deterministic content; the generated files are committed so recording and
replay do not depend on the Python libraries being present to rebuild them.
"""

from __future__ import annotations

import io
import struct
import zipfile
from pathlib import Path

from docx import Document
from docx.shared import Inches
from openpyxl import Workbook
from pptx import Presentation
from pptx.util import Inches as PptxInches

CRATE = Path(__file__).resolve().parent
FIX = CRATE / "fixtures"
FIXED_DATE = (2024, 1, 2, 3, 4, 6)


def _png() -> bytes:
    # 1x1 transparent PNG.
    return bytes.fromhex(
        "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489"
        "0000000d49444154789c63000100000500010d0a2db40000000049454e44ae426082"
    )


def _empty_pdf() -> bytes:
    """A one-page PDF whose page has an empty content stream."""
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for index, body in enumerate(objects, 1):
        offsets.append(len(out))
        out += f"{index} 0 obj\n".encode() + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 4\n0000000000 65535 f \n"
    for offset in offsets:
        out += f"{offset:010d} 00000 n \n".encode()
    out += b"trailer\n<< /Size 4 /Root 1 0 R >>\nstartxref\n"
    out += f"{xref}\n%%EOF\n".encode()
    return bytes(out)


def make_pptx(path: Path) -> None:
    prs = Presentation()
    slide = prs.slides.add_slide(prs.slide_layouts[1])  # Title and Content
    slide.shapes.title.text = "Quarterly Review"
    body = slide.placeholders[1]
    body.text = "Revenue up 12%"
    p2 = body.text_frame.add_paragraph()
    p2.text = "Costs flat"
    table_shape = slide.shapes.add_table(2, 2, PptxInches(1), PptxInches(4), PptxInches(4), PptxInches(1))
    table = table_shape.table
    table.cell(0, 0).text = "Region"
    table.cell(0, 1).text = "Sales"
    table.cell(1, 0).text = "North"
    table.cell(1, 1).text = "42"
    slide.notes_slide.notes_text_frame.text = "Remember to mention Q3."
    slide.shapes.add_picture(io.BytesIO(_png()), PptxInches(1), PptxInches(5))

    slide2 = prs.slides.add_slide(prs.slide_layouts[5])  # Title Only
    slide2.shapes.title.text = "Appendix"
    prs.save(path)


def make_docx(path: Path) -> None:
    doc = Document()
    doc.add_heading("Project Notes", level=1)
    doc.add_paragraph("First paragraph with Unicode — café.")
    doc.add_heading("Details", level=2)
    doc.add_paragraph("Second paragraph.")
    table = doc.add_table(rows=2, cols=2)
    table.cell(0, 0).text = "Key"
    table.cell(0, 1).text = "Value"
    table.cell(1, 0).text = "alpha"
    table.cell(1, 1).text = "line one\nline two"
    doc.save(path)


def make_xlsx(path: Path) -> None:
    wb = Workbook()
    ws = wb.active
    ws.title = "Summary"
    ws.append(["Name", "Qty", "Note"])
    ws.append(["Alpha", 3, "ok"])
    ws.append(["Beta", 2.5, "two words"])
    ws.append(["Gamma", None, ""])
    ws2 = wb.create_sheet("Extra")
    ws2.append(["Only", 7])
    wb.save(path)


def make_csv(path: Path) -> None:
    path.write_text(
        'Name,Qty,Note\n'
        'Alpha,3,"ok, with comma"\n'
        '"multi\nline",4,plain\n'
        'pipe|row,5,"a|b"\n'
        '\n'
        'café,6,"quoted ""text"""\n',
        encoding="utf-8",
    )


def _walk_rewrite(src: Path, dst: Path, replace: dict[str, bytes] | None = None) -> None:
    with zipfile.ZipFile(src) as zin, zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED) as zout:
        for info in zin.infolist():
            data = zin.read(info.filename)
            if replace and info.filename in replace:
                data = replace[info.filename]
            out = zipfile.ZipInfo(info.filename, date_time=FIXED_DATE)
            out.external_attr = info.external_attr
            out.compress_type = info.compress_type
            zout.writestr(out, data)


def make_zips(deck: Path) -> None:
    zips = FIX / "zips"
    zips.mkdir(parents=True, exist_ok=True)

    # Valid OOXML-looking archive (a copy of the deck).
    _walk_rewrite(deck, zips / "valid.zip")

    (zips / "not_zip.bin").write_bytes(b"this is not a zip archive\n")
    (zips / "truncated.zip").write_bytes(b"PK\x03\x04" + b"\0" * 20)
    with zipfile.ZipFile(zips / "empty.zip", "w"):
        pass

    with zipfile.ZipFile(zips / "traversal.zip", "w") as z:
        z.writestr("../evil.txt", "evil")
        z.writestr("ok.txt", "ok")
    with zipfile.ZipFile(zips / "abs.zip", "w") as z:
        z.writestr("/abs.txt", "abs")
    with zipfile.ZipFile(zips / "backslash.zip", "w") as z:
        z.writestr("\\abs.txt", "abs")
    with zipfile.ZipFile(zips / "drive.zip", "w") as z:
        z.writestr("C:/win.txt", "drive")

    # Symlink member.
    with zipfile.ZipFile(zips / "symlink.zip", "w") as z:
        info = zipfile.ZipInfo("link.txt", date_time=FIXED_DATE)
        info.external_attr = (0o120777 << 16)
        z.writestr(info, "/etc/passwd")
    # Encrypted flag bit.
    with zipfile.ZipFile(zips / "encrypted.zip", "w") as z:
        z.writestr("member.txt", "secret")
    data = bytearray((zips / "encrypted.zip").read_bytes())
    # Central directory entry flag and local header flag both set bit 0.
    pos = data.find(b"PK\x01\x02")
    struct.pack_into("<H", data, pos + 8, 0x1)
    lpos = data.find(b"PK\x03\x04")
    struct.pack_into("<H", data, lpos + 6, 0x1)
    (zips / "encrypted.zip").write_bytes(bytes(data))

    # Unsupported compression method.
    with zipfile.ZipFile(zips / "bzip2.zip", "w", compression=zipfile.ZIP_BZIP2) as z:
        z.writestr("member.txt", "hello" * 100)

    # High compression ratio member: 2 MiB of zeros deflated.
    with zipfile.ZipFile(zips / "ratio.zip", "w", compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr("zeros.bin", b"\0" * (2 * 1024 * 1024))

    # Too many entries.
    with zipfile.ZipFile(zips / "many.zip", "w") as z:
        for i in range(2001):
            z.writestr(f"e{i}.txt", "")

    # XML member with DOCTYPE, deflated and stored.
    doctype = b'<?xml version="1.0"?><!DOCTYPE foo [<!ENTITY x "y">]><root><t>hi</t></root>'
    with zipfile.ZipFile(zips / "doctype.zip", "w", compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr("[Content_Types].xml", doctype)
    with zipfile.ZipFile(zips / "doctype_stored.zip", "w", compression=zipfile.ZIP_STORED) as z:
        z.writestr("word/document.xml", doctype)

    # UTF-16 XML with a DOCTYPE declaration.
    utf16 = '<?xml version="1.0"?>\n<!DOCTYPE root><root/>'.encode("utf-16")
    with zipfile.ZipFile(zips / "doctype_utf16.zip", "w", compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr("sheet.xml", utf16)

    # Plain XML member without a declaration; valid zip.
    with zipfile.ZipFile(zips / "plain_xml.zip", "w", compression=zipfile.ZIP_STORED) as z:
        z.writestr("note.xml", "<root><t>hello</t></root>")

    # Corrupt deflate stream: central directory intact, payload flipped.
    good = zips / "good_deflate.zip"
    with zipfile.ZipFile(good, "w", compression=zipfile.ZIP_DEFLATED) as z:
        z.writestr("member.bin", b"hello world " * 100)
    raw = bytearray(good.read_bytes())
    lpos = raw.find(b"PK\x03\x04")
    start = lpos + 30
    for i in range(start + 2, start + 12):
        raw[i] ^= 0xFF
    (zips / "corrupt_deflate.zip").write_bytes(bytes(raw))
    good.unlink()

    # Local header signature corrupted.
    raw = bytearray((zips / "valid.zip").read_bytes())
    lpos = raw.find(b"PK\x03\x04")
    raw[lpos] = 0x00
    (zips / "bad_local.zip").write_bytes(bytes(raw))

    # Stored member whose central sizes disagree (patch central compress_size).
    stored = zips / "stored_mismatch.zip"
    with zipfile.ZipFile(stored, "w", compression=zipfile.ZIP_STORED) as z:
        z.writestr("member.txt", "1234567890")
    raw = bytearray(stored.read_bytes())
    cpos = raw.find(b"PK\x01\x02")
    struct.pack_into("<I", raw, cpos + 20, 5)  # compress_size
    (zips / "stored_mismatch.zip").write_bytes(bytes(raw))

    # Central directory with a member larger than the 100 MiB limit.
    with zipfile.ZipFile(zips / "member_too_big.zip", "w", compression=zipfile.ZIP_STORED) as z:
        z.writestr("big.bin", "x")
    raw = bytearray((zips / "member_too_big.zip").read_bytes())
    cpos = raw.find(b"PK\x01\x02")
    struct.pack_into("<I", raw, cpos + 24, 100 * 1024 * 1024 + 1)  # file_size
    (zips / "member_too_big.zip").write_bytes(bytes(raw))


def main() -> None:
    basic = FIX / "vault-basic"
    inbox = basic / "inbox"
    inbox.mkdir(parents=True, exist_ok=True)

    make_pptx(inbox / "deck.pptx")
    make_docx(inbox / "doc.docx")
    make_xlsx(inbox / "sheet.xlsx")
    make_csv(inbox / "data.csv")
    (inbox / "note.md").write_text("# Note\n\nPlain markdown.\n", encoding="utf-8")
    (inbox / "plain.txt").write_text("Plain text line.\r\nSecond line.\n", encoding="utf-8")
    (inbox / "sample.pdf").write_bytes(_empty_pdf())
    (inbox / "bad.pptx").write_bytes(b"not a zip\n")
    (inbox / "empty.csv").write_bytes(b"")

    # Raw directory stays empty in the pristine fixture.
    (basic / "raw").mkdir(parents=True, exist_ok=True)
    (basic / "raw" / ".gitkeep").write_text("", encoding="utf-8")

    empty = FIX / "vault-empty"
    (empty / "raw").mkdir(parents=True, exist_ok=True)
    (empty / "raw" / ".gitkeep").write_text("", encoding="utf-8")

    find = FIX / "vault-find"
    (find / "raw").mkdir(parents=True, exist_ok=True)
    (find / "wiki").mkdir(parents=True, exist_ok=True)
    (find / "wiki" / "index.md").write_text("# Wiki\n", encoding="utf-8")
    (find / "GEMINI.md").write_text("# Vault\n", encoding="utf-8")
    (find / "raw" / "seed.md").write_text("Seed note.\n", encoding="utf-8")
    (find / "plain").mkdir(parents=True, exist_ok=True)
    (find / "plain" / ".gitkeep").write_text("", encoding="utf-8")
    (find / "file.txt").write_text("file\n", encoding="utf-8")

    plain = FIX / "vault-plain"
    plain.mkdir(parents=True, exist_ok=True)
    (plain / "readme.md").write_text("plain\n", encoding="utf-8")
    (plain / "blob.bin").write_bytes(b"a\xffb\r\nc\n")

    obsidian = FIX / "ObsidianVault"
    (obsidian / "raw").mkdir(parents=True, exist_ok=True)
    (obsidian / "raw" / ".gitkeep").write_text("", encoding="utf-8")

    make_zips(inbox / "deck.pptx")
    print("fixtures written")


if __name__ == "__main__":
    main()
