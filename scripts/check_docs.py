"""Check documentation filenames, navigation and relative Markdown links."""
import pathlib
import re
import sys
from urllib.parse import unquote

root = pathlib.Path(__file__).resolve().parents[1]
docs = root / "docs"
guides = sorted(p.name for p in docs.glob("*.md") if p.name != "README.md")
errors = []
if len(guides) != 5 or any(
    not name.startswith(f"{i:02d}-") for i, name in enumerate(guides, 1)
):
    errors.append("Expected five guides numbered 01 through 05")
readme = (root / "README.md").read_text(encoding="utf-8")
start = readme.split("## Start here\n", 1)[1].split("\n## ", 1)[0]
if "| **I want to…** | **Guide** |" not in start:
    errors.append("Start here must use the original two-column table")
rows = [line for line in start.splitlines() if line.startswith("|")]
if len(rows) != 9 or any(line.count("|") != 3 for line in rows):
    errors.append("Start here must have seven topic rows and two columns")
paths = list(root.glob("*.md")) + list(docs.glob("*.md")) + list((root / "adapters").rglob("*.md"))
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
print(f"Checked {len(guides)} numbered guides, navigation and links in {len(paths)} documents")
