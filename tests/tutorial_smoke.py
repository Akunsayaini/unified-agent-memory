"""Run the exact beginner tutorial commands on a clean, temporary database."""
import json
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile

root = pathlib.Path(__file__).resolve().parents[1]
binary = str(pathlib.Path(sys.argv[1]).resolve())
tutorial = (root / "docs/01-TUTORIAL.md").read_text(encoding="utf-8")
section = tutorial.split("<!-- tutorial-smoke:start -->", 1)[1].split("<!-- tutorial-smoke:end -->", 1)[0]
commands = [line for block in re.findall(r"```sh\n(.*?)```", section, re.S) for line in block.splitlines() if line.startswith("uam ")]
assert len(commands) == 17, commands
with tempfile.TemporaryDirectory() as directory:
    outputs = []
    for line in commands:
        args = shlex.split(line)[1:]
        p = subprocess.run([binary, *args], cwd=directory, capture_output=True, text=True, encoding="utf-8", timeout=20, check=True)
        outputs.append(json.loads(p.stdout))
    assert outputs[1]["quick_check"] == "ok"
    assert outputs[2]["id"] == 1 and outputs[2]["version"] == 1
    assert outputs[3][0]["memory"]["content"] == "Run tests before committing."
    assert outputs[4] == []
    assert outputs[5]["version"] == 2
    assert outputs[7]["payload"]["pinned"][0]["content"] == "Run all tests before committing."
    assert outputs[8]["id"] == 1
    assert outputs[12][0]["memory"]["content"] == "Keep examples simple."
    assert outputs[15] == []
    assert outputs[16][0]["memory"]["content"] == "Run all tests before committing."
print(f"Passed all {len(commands)} tutorial commands")
