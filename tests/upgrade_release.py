"""Upgrade and restore data created by the actual previous v0.4.0 Linux executable."""
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile
import urllib.request

binary = str(pathlib.Path(sys.argv[1]).resolve())
url = "https://github.com/Akunsayaini/unified-agent-memory/releases/download/v0.4.0/uam-linux-x86_64"
digest = "28d95a2b4773726485d28aeb44bcf4df31aff15def2aa2366d6ce30e818ed033"
with tempfile.TemporaryDirectory() as d:
    root = pathlib.Path(d)
    old = root / "old-uam"
    with urllib.request.urlopen(url, timeout=60) as response:
        data = response.read(16 * 1024 * 1024 + 1)
    assert len(data) <= 16 * 1024 * 1024 and hashlib.sha256(data).hexdigest() == digest
    old.write_bytes(data)
    old.chmod(0o700)
    db = root / "upgrade.db"
    def call(exe, path, scope, *args):
        return json.loads(subprocess.check_output([str(exe), "--db", str(path), "--scope", scope, *args], text=True, timeout=20))
    first = call(old, db, "project", "remember", "legacy apricot rule", "--source", "fixture")
    call(old, db, "other", "remember", "legacy private rule", "--source", "fixture")
    before = root / "before.db"
    call(old, db, "project", "backup", str(before))
    assert call(binary, db, "project", "doctor")["schema_version"] == 5
    assert call(binary, db, "project", "recall", "apricot")[0]["memory"]["id"] == first["id"]
    assert call(binary, db, "other", "recall", "apricot") == []
    assert call(binary, db, "other", "recall", "private")[0]["memory"]["content"] == "legacy private rule"
    # Old-version backup remains independently usable.
    assert call(old, before, "project", "recall", "apricot")[0]["memory"]["id"] == first["id"]
    after = root / "after.db"
    call(binary, db, "project", "backup", str(after))
    assert call(binary, after, "project", "recall", "apricot")[0]["memory"]["id"] == first["id"]
    assert after.stat().st_mode & 0o077 == 0
    assert call(binary, after, "other", "recall", "private")[0]["memory"]["content"] == "legacy private rule"
print("Verified v0.4.0 binary upgrade, two-scope preservation and backup restoration")
