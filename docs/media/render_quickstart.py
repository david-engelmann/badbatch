"""Render docs/media/quickstart.svg from a real run of the committed examples.

Run from the repository root after `cargo build`.

    python3 docs/media/render_quickstart.py

The script runs the stamp and recall commands shown in the README,
captures their output and exit codes, and writes a terminal-style SVG.
Nothing in the image is typed by hand, so rerunning the script on an
unchanged tree writes the same bytes.
"""

import subprocess
import sys
from xml.sax.saxutils import escape

BIN = "./target/debug/badbatch"
RUNS = [
    [BIN, "stamp", "examples/run-record.txt"],
    [BIN, "recall", "examples/stamp.txt", "examples/current-state.txt", "src/report.py"],
]
OUT = "docs/media/quickstart.svg"
COLS = 92
CHAR_W = 8.4
LINE_H = 18
PAD = 20
TOP = 44

COLORS = {
    "prompt": "#7ee787",
    "command": "#e6edf3",
    "text": "#c9d1d9",
    "dim": "#8b949e",
}


def wrap(text):
    """Break a line at spaces so no row runs past COLS characters."""
    rows = []
    while len(text) > COLS:
        cut = text.rfind(" ", 0, COLS + 1)
        if cut <= 0:
            cut = COLS
        rows.append(text[:cut])
        text = "  " + text[cut:].lstrip(" ")
    rows.append(text)
    return rows


def style_for(line):
    if line.startswith("Note:"):
        return "dim"
    return "text"


def main():
    rows = []
    for n, cmd in enumerate(RUNS):
        if n:
            rows.append(("text", ""))
        shown = " ".join(cmd)
        first = True
        for piece in wrap("$ " + shown):
            rows.append(("command", piece) if not first else ("prompt", piece))
            first = False
        proc = subprocess.run(cmd, capture_output=True, text=True)
        out = (proc.stdout + proc.stderr).rstrip("\n")
        for line in out.split("\n"):
            kind = style_for(line)
            for piece in wrap(line):
                rows.append((kind, piece))
        rows.append(("dim", "$ echo $?"))
        rows.append(("text", str(proc.returncode)))

    width = int(PAD * 2 + COLS * CHAR_W)
    height = TOP + LINE_H * len(rows) + PAD
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" role="img" '
        'aria-label="badbatch stamping a run record, then recalling everything downstream of src/report.py">',
        f'<rect width="{width}" height="{height}" rx="8" fill="#0d1117"/>',
        '<circle cx="20" cy="18" r="6" fill="#ff5f57"/>',
        '<circle cx="40" cy="18" r="6" fill="#febc2e"/>',
        '<circle cx="60" cy="18" r="6" fill="#28c840"/>',
        '<g font-family="ui-monospace, SFMono-Regular, Menlo, Consolas, monospace" '
        'font-size="13" xml:space="preserve">',
    ]
    for i, (kind, text) in enumerate(rows):
        y = TOP + LINE_H * i + 12
        if kind == "prompt" and text.startswith("$ "):
            parts.append(
                f'<text x="{PAD}" y="{y}"><tspan fill="{COLORS["prompt"]}">$</tspan>'
                f'<tspan fill="{COLORS["command"]}">{escape(text[1:])}</tspan></text>'
            )
        else:
            parts.append(f'<text x="{PAD}" y="{y}" fill="{COLORS[kind]}">{escape(text)}</text>')
    parts.append("</g>")
    parts.append("</svg>")
    with open(OUT, "w", encoding="utf-8", newline="\n") as fh:
        fh.write("\n".join(parts) + "\n")
    print(f"wrote {OUT}, {len(rows)} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
