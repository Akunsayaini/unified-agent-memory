"""Exercise the actual subprocess provider and CLI on a disposable database."""
import json
import subprocess
import sys
import tempfile
from pathlib import Path

if len(sys.argv) > 1 and sys.argv[1] == "fixture":
    request = json.load(sys.stdin)
    vectors = [[1.0, 0.0] if ("apple" in s or "fruit" in s) else [0.0, 1.0] for s in request["inputs"]]
    json.dump({"vectors": vectors}, sys.stdout)
    sys.exit(0)

binary = Path(sys.argv[1]).resolve()
script = Path(__file__).resolve()
with tempfile.TemporaryDirectory() as directory:
    db = Path(directory) / "test.db"
    base = [str(binary), "--db", str(db), "--scope", "fixture"]
    def call(*args):
        return json.loads(subprocess.check_output(base + list(args), text=True, timeout=30))
    call("remember", "apple", "--source", "test")
    call("remember", "car", "--source", "test")
    provider = ["--provider", sys.executable, "--provider-arg", str(script), "--provider-arg", "fixture", "--model", "test-model"]
    assert call("index", *provider)["indexed"] == 2
    answer = call("semantic-recall", "fruit", *provider, "--always")
    assert answer["strategy"] == "hybrid"
    assert answer["hits"][0]["memory"]["content"] == "apple"

    # Context injection must use the configured semantic provider, not keyword-only recall.
    config = Path(directory) / "config.toml"
    config.write_text(
        "[engine]\nmode = 'balanced'\n[embeddings]\nenabled = true\n"
        + "program = " + json.dumps(str(Path(sys.executable).resolve())) + "\n"
        + "args = " + json.dumps([str(script), "fixture"]) + "\n"
        + "model = 'test-model'\n",
        encoding="utf-8",
    )
    packed = call("--config", str(config), "context", "fruit")
    assert packed["payload"]["relevant"][0]["content"] == "apple"
