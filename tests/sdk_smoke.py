import sys
import tempfile
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "sdk" / "python"))
from uam import UamClient

binary = str(Path(sys.argv[1]).resolve())
with tempfile.TemporaryDirectory() as d:
    with UamClient(Path(d) / "db", "fixture", binary=binary) as client:
        session = client.call("memory.session_start", {"title": "SDK fixture"})
        result = client.call("memory.observe", {"session": session["id"], "observation": {
            "event_type": "user_instruction", "content": "Use deterministic tests",
            "source": "fixture", "learn_kind": "user"}})
        assert result["memory_id"]
        client.call("memory.session_close", {"id": session["id"], "queue_learning": True})
        assert client.call("memory.recall", {"query": "deterministic"})[0]["memory"]["id"] == result["memory_id"]
        assert client.call("memory.session_forget", {"id": session["id"]})["deleted"]
