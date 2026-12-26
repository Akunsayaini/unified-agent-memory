"""Validate relative Markdown file links, ignoring external URLs and anchors."""
import pathlib
import re
import sys
from urllib.parse import unquote

root = pathlib.Path(__file__).resolve().parents[1]
paths = [root / "README.md", root / "CONTRIBUTING.md"] + list((root / "docs").glob("*.md"))
errors = []
for path in paths:
    text = path.read_text(encoding="utf-8")
    text = re.sub(r"```.*?```", "", text, flags=re.S)
    for link in re.findall(r"\]\(([^\s)]+)\)", text):
        if ":" in link or link.startswith("#"):
            continue
        target = unquote(link.split("#", 1)[0])
        if target and not (path.parent / target).exists():
            errors.append(f"{path.relative_to(root)}: {link}")
if errors:
    sys.exit("\n".join(errors))
print(f"Checked relative links in {len(paths)} documents")
