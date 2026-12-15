"""Check the design-system boundaries for Glo's Rune desktop UI."""

from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
UI = "src/rune_ui/"
THEME = f"{UI}glo_theme.rs"
ICONS = f"{UI}glo_icons.rs"
MASCOT = f"{UI}glo_mascot.rs"
SEGMENTS = f"{UI}controls/segments.rs"

# Keep source coordinates when masking prose and string literals.
NON_CODE = re.compile(
    r'//[^\n]*|/\*[\s\S]*?\*/|r(?P<hashes>#*)\"[\s\S]*?\"(?P=hashes)'
    r'|\"(?:\\[\s\S]|[^\"\\])*\"|\'(?:\\.|[^\'\\\n])\''
)
RULES = (
    (
        THEME,
        re.compile(r"\brune_theme_opencode\b(?!\s*::\s*(?:FONTS|FAMILIES)\b)"),
        "Use glo_theme::kit or Paint for the Rune theme",
    ),
    (
        THEME,
        re.compile(
            r"\bColor\s*::\s*srgba?(?:_u8)?\s*\((?!\s*(?:\w+::)*glo_theme::[A-Z_]+\b)"
        ),
        "Source colors from a named role or token in glo_theme.rs",
    ),
    (
        ICONS,
        re.compile(r"\bIcon\s*\{\s*(?:name|view|body)\s*:"),
        "Register shared Gloam glyphs in glo_icons.rs",
    ),
    (
        SEGMENTS,
        re.compile(
            r"\bSegmented(?:Item)?\s*::\s*new\b|\brune_kit\s*::\s*segmented\b"
        ),
        "Build view tabs and exclusive choices with controls::segmented_tx, "
        "segmented, or compact_segmented",
    ),
)
RADIUS = re.compile(r"\.\s*radius\s*\(\s*(\d+(?:\.\d*)?)")
SVG_PAINT = re.compile(r'''\s(?:fill|stroke|stop-color|color)\s*=\s*(["'])(.*?)\1''')
SVG_STYLES = re.compile(r"<(?:\w+:)?style\b|\sstyle\s*=")
MASCOT_IMAGE = re.compile(r'include_bytes!\s*\(\s*"[^"]*assets/gloam/mascots/')


def source_findings(path: str, source: str) -> list[str]:
    code = NON_CODE.sub(lambda match: re.sub(r"[^\n]", " ", match[0]), source)
    findings = []
    for owner, pattern, guidance in RULES:
        if path != owner:
            findings.extend((match.start(), guidance) for match in pattern.finditer(code))
    if path != MASCOT:
        findings.extend(
            (match.start(), "Use the shared mascot renderer and profile choice")
            for match in MASCOT_IMAGE.finditer(source)
            if code.startswith("include_bytes", match.start())
        )

    # These dedicated illustration and capture-picker canvases draw custom shapes.
    illustrative = path.startswith(f"{UI}onboarding_kit/") or path in {
        f"{UI}capture_capsule/picker/canvas.rs",
        f"{UI}capture_capsule/picker/unified.rs",
    }
    if not illustrative:
        findings.extend(
            (match.start(), "Use the shared radius scale for component corners")
            for match in RADIUS.finditer(code)
            if float(match[1]) >= 3
        )

    lines = []
    for offset, guidance in sorted(findings):
        line = code.count("\n", 0, offset) + 1
        lines.append(f"{path}:{line}: {guidance}")
    return lines


def glyph_findings(root: Path) -> list[str]:
    catalog = (root / ICONS).read_text(encoding="utf-8")
    glyphs = re.findall(r'\bglyph!\(\s*\w+\s*,\s*"([^"]+)"\s*\)', catalog)
    files = {
        path.stem: path
        for path in (root / "assets/gloam/icons").glob("*.svg")
        if not path.name.startswith(".")
    }
    names = set(glyphs)
    findings = []
    for name in sorted(files.keys() - names):
        findings.append(f"{ICONS}: register {name}.svg in the glyph catalog")
    for name in sorted(names - files.keys()):
        findings.append(f"{ICONS}: missing Gloam SVG for {name}")
    if len(glyphs) != len(names):
        findings.append(f"{ICONS}: register each Gloam SVG only once")

    for path in sorted(files.values()):
        svg = path.read_text(encoding="utf-8")
        if SVG_STYLES.search(svg) or any(
            paint not in {"currentColor", "none", "inherit"}
            for _, paint in SVG_PAINT.findall(svg)
        ):
            findings.append(f"{path.relative_to(root)}: use currentColor for glyph paint")
    return findings


def main() -> int:
    sources = [ROOT / "src/rune_ui.rs", ROOT / "src/rune_hud.rs"]
    for directory in ("src/rune_ui", "src/rune_hud"):
        sources.extend(
            path
            for path in sorted((ROOT / directory).rglob("*.rs"))
            if not path.name.startswith(".")
        )
    findings = glyph_findings(ROOT)
    for path in sources:
        findings.extend(
            source_findings(path.relative_to(ROOT).as_posix(), path.read_text(encoding="utf-8"))
        )
    if findings:
        print("\n".join(findings), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
