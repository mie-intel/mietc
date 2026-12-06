# Writes the colored terminal shown in the README, in the website's colors:
#   python3 .github/assets/make_demo.py dark  .github/assets/demo-dark.svg
#   python3 .github/assets/make_demo.py light .github/assets/demo-light.svg
import sys
from xml.sax.saxutils import escape
THEMES = {
    # Catppuccin Mocha, like the site's dark theme.
    "dark": dict(BG="#181825", BAR="#11111b", FG="#cdd6f4", DIM="#7f849c", ACC="#cba6f7",
                 OK="#a6e3a1", BAD="#f38ba8", WARN="#f9e2af", DOT="#313244"),
    # The site's light theme: paper and ink, maroon accent.
    "light": dict(BG="#efe7d6", BAR="#e8dfcb", FG="#2c1d18", DIM="#6b5a4a", ACC="#8c2333",
                  OK="#1d6b3f", BAD="#a6394a", WARN="#9a5518", DOT="#ddd1bb"),
}
theme, out_path = sys.argv[1], sys.argv[2]
globals().update(THEMES[theme])


def mix(a, b, t):
    """Color a over b at opacity t, as a hex color (renderers differ on fill-opacity)."""
    pa = [int(a[i:i + 2], 16) for i in (1, 3, 5)]
    pb = [int(b[i:i + 2], 16) for i in (1, 3, 5)]
    return "#" + "".join(f"{round(x * t + y * (1 - t)):02x}" for x, y in zip(pa, pb))
CW, LH, FS, PADX, TOP = 7.8, 21, 13, 22, 58
# A line is a list of (column, text, color, bold).
def cmd(c, comment=""):
    parts = [(0, "$", ACC, False), (2, c, FG, False)]
    if comment:
        parts.append((19, "# " + comment, DIM, False))
    return parts
head = ["solution", "expected", "got", "max time", "max mem", "status"]
rows = [
    ("solution.cpp", "AC", "AC", "0.09s", "22MB", "ok"),
    ("ac/naive.cpp", "AC", "AC", "0.36s", "100MB", "ok"),
    ("wa/off-by-one.cpp", "WA", "WA on tc_1_2", "0.04s", "9MB", "ok"),
    ("tle/overflow.cpp", "TLE", "WA on tc_1_7", "0.12s", "12MB", "MISMATCH"),
]
widths = [max(len(h), *(len(r[i]) for r in rows)) + 2 for i, h in enumerate(head)]
cols = [sum(widths[:i]) for i in range(len(head))]
tone = lambda v: OK if v.startswith("AC") else BAD if v.startswith("WA") else WARN
lines = [
    cmd("mietc init my-problem"),
    [(0, "created my-problem/", DIM, False)],
    cmd("cd my-problem"),
    cmd("mietc gen", "build the generator, write tc/"),
    [(0, "tc/ generated (12 test cases)", DIM, False)],
    cmd("mietc verify", "run verifier.py on every input"),
    cmd("mietc grade-alt", "grade every solution"),
    [(cols[i], h, DIM, False) for i, h in enumerate(head)],
]
for r in rows:
    bad = r[5] != "ok"
    lines.append([
        (cols[0], r[0], BAD if bad else FG, False),
        (cols[1], r[1], tone(r[1]), False),
        (cols[2], r[2], tone(r[2]), False),
        (cols[3], r[3], BAD if bad else FG, False),
        (cols[4], r[4], BAD if bad else FG, False),
        (cols[5], r[5], BAD if bad else OK, True),
    ])
lines += [
    [(0, "time limit 1.0s · slowest AC 0.36s (2.8x headroom)", DIM, False)],
    cmd("echo $?"),
    [(0, "1", BAD, False)],
]
W = PADX * 2 + CW * 76
H = TOP + LH * len(lines) + 14
out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W:.0f}" height="{H}" viewBox="0 0 {W:.0f} {H}" role="img" aria-label="mietc in a terminal: init, gen, verify and grade-alt, with one solution getting an unexpected verdict">',
       f'<rect width="100%" height="100%" rx="12" fill="{BG}"/>',
       f'<path d="M12 0h{W-24:.0f}a12 12 0 0 1 12 12v22H0V12A12 12 0 0 1 12 0z" fill="{BAR}"/>',
       *[f'<circle cx="{22+i*16}" cy="17" r="5" fill="{DOT}"/>' for i in range(3)],
       f'<text x="{W-PADX:.0f}" y="21" text-anchor="end" font-family="ui-monospace,SFMono-Regular,Menlo,Consolas,monospace" font-size="11" fill="{DIM}">~/contest</text>',
       f'<g font-family="ui-monospace,SFMono-Regular,Menlo,Consolas,Liberation Mono,monospace" font-size="{FS}" xml:space="preserve">']
bad_row = 8 + len(rows) - 1
for i, line in enumerate(lines):
    y = TOP + i * LH
    if i == bad_row:
        out.append(f'<rect x="{PADX-8}" y="{y-15}" width="{W-2*PADX+16:.0f}" height="{LH}" rx="4" fill="{mix(BAD, BG, 0.12)}"/>')
    for col, text, color, bold in line:
        w = ' font-weight="700"' if bold else ''
        out.append(f'<text x="{PADX + col*CW:.1f}" y="{y}" fill="{color}"{w}>{escape(text)}</text>')
out += ['</g>', '</svg>']
open(out_path, "w").write("\n".join(out) + "\n")
