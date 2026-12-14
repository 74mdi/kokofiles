#!/usr/bin/env python3
"""The files the web harnesses put in the library, as real files of the type they claim.

Both harnesses used to write /dev/urandom into files named .pdf and .txt, so a preview handed
the browser noise and the browser correctly refused it, and a screenshot of that refusal looked
like a product bug. These are the same names and the same shapes, made honestly: valid PDFs
with a real xref table, real text, and the two JPGs the harnesses expect.

    python3 scripts/contrast-sweep/fixtures.py <output-dir>

Writes: invoice-2026.pdf, contract.pdf, a-long-name.pdf, notes.txt, inside.txt,
photo-sunset.jpg, roof-photo.jpg.
"""
from __future__ import annotations

import sys
from pathlib import Path


def write_pdf(path: Path, lines: list[str]) -> None:
    """A one-page PDF with a correct xref table, which is what makes a viewer accept it."""
    content = ("BT /F1 12 Tf 18 TL 40 790 Td\n" + "".join("(%s) Tj T*\n" % l for l in lines) + "ET\n").encode("latin-1")
    objs = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>",
        b"<< /Length " + str(len(content)).encode() + b" >>\nstream\n" + content + b"endstream",
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>",
    ]
    out = bytearray(b"%PDF-1.4\n")
    offsets = []
    for i, body in enumerate(objs, 1):
        offsets.append(len(out))
        out += str(i).encode() + b" 0 obj\n" + body + b"\nendobj\n"
    xref = len(out)
    out += b"xref\n0 " + str(len(objs) + 1).encode() + b"\n0000000000 65535 f \n"
    for off in offsets:
        out += ("%010d 00000 n \n" % off).encode()
    out += b"trailer\n<< /Size " + str(len(objs) + 1).encode() + b" /Root 1 0 R >>\nstartxref\n" + str(xref).encode() + b"\n%%EOF\n"
    path.write_bytes(bytes(out))


def main() -> int:
    out = Path(sys.argv[1] if len(sys.argv) > 1 else "/tmp")
    out.mkdir(parents=True, exist_ok=True)

    write_pdf(out / "invoice-2026.pdf", [
        "Invoice 2026-114", "Koko Studio", "", "Design retainer, November      2 400.00",
        "Hosting, one year                180.00", "", "Total due                      2 580.00",
    ])
    write_pdf(out / "contract.pdf", [
        "Service agreement", "", "1. Scope", "The supplier delivers the work described in schedule A.",
        "", "2. Term", "Twelve months from the date of signature.", "",
        "3. Payment", "Thirty days from the date of each invoice.",
    ])
    write_pdf(out / "a-long-name.pdf", ["A file whose name is longer than the card that holds it."])
    (out / "notes.txt").write_text("Shopping\n- coffee beans\n- olive oil\n- printer paper\n\nCall the plumber about the kitchen tap.\n")
    (out / "inside.txt").write_text("Everything in this folder belongs to the studio project.\n")

    from PIL import Image
    Image.new("RGB", (1200, 800), (120, 140, 160)).save(out / "photo-sunset.jpg", quality=85)
    Image.new("RGB", (900, 600), (80, 90, 70)).save(out / "roof-photo.jpg", quality=85)
    print(f"fixtures written to {out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
