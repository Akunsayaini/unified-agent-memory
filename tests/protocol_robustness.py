"""Deterministic malformed-input and read-only regression cases, not exhaustive fuzzing."""
import json
import pathlib
import random
import subprocess
import sys
import tempfile

binary = str(pathlib.Path(sys.argv[1]).resolve())
rng = random.Random(1729)
def request(i, method, params):
    return json.dumps({"jsonrpc": "2.0", "id": i, "method": method, "params": params}).encode()
def run(base, args, lines):
    proc = subprocess.run(base + args, input=b"\n".join(lines) + b"\n", stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=30)
    return [json.loads(line) for line in proc.stdout.splitlines()]

with tempfile.TemporaryDirectory() as directory:
    db = pathlib.Path(directory) / "db.sqlite"
    base = [binary, "--db", str(db), "--scope", "safe"]
    subprocess.run(base + ["remember", "private mango fixture", "--source", "test"], check=True, stdout=subprocess.DEVNULL)
    # Invalid envelopes, primitive values, malformed UTF-8 and seeded arbitrary bytes.
    lines = [b"null", b"[]", b"{}", b"true", b"42", b"\xff", b"{", b'{"jsonrpc":"1.0","id":1,"method":"memory.stats"}']
    lines += [request(value, "memory.stats", {}) for value in [True, [], {"x": 1}]]
    lines += [request(44, "memory.stats", value) for value in [None, True, 1, [], "bad"]]
    for _ in range(128):
        lines.append(b"!" + bytes(rng.choice(range(32, 127)) for _ in range(rng.randrange(1, 256))))
    lines.append(request("final", "memory.stats", {}))
    results = run(base, ["serve"], lines)
    assert len(results) == len(lines)
    assert all("error" in response for response in results[:-1])
    assert all(response["id"] is None and response["error"]["code"] == -32600 for response in results[8:11])
    assert results[-1]["result"]["records"] == 1
    # Read-only MCP must hide and reject every write tool, even direct calls.
    writes = ["memory_remember", "memory_update", "memory_forget", "memory_feedback"]
    messages = [request(1, "tools/list", {})]
    messages += [request(i + 2, "tools/call", {"name": name, "arguments": {"id": 1, "version": 1, "content": "changed", "kind": "semantic", "source": "test", "helpful": True}}) for i, name in enumerate(writes)]
    messages.append(request(6, "tools/call", {"name": "memory_recall", "arguments": {"query": "mango"}}))
    replies = run(base, ["mcp", "--read-only"], messages)
    assert not set(writes).intersection(t["name"] for t in replies[0]["result"]["tools"])
    assert all(r["result"]["isError"] for r in replies[1:5])
    assert "private mango fixture" in replies[-1]["result"]["content"][0]["text"]
    other = [binary, "--db", str(db), "--scope", "other"]
    reply = run(other, ["mcp", "--read-only"], [request(1, "tools/call", {"name": "memory_get", "arguments": {"id": 1}})])[0]
    assert reply["result"]["isError"] and "private mango fixture" not in json.dumps(reply)
    assert json.loads(subprocess.check_output(base + ["stats"], text=True))["records"] == 1
print("Protocol robustness and read-only boundary passed")
