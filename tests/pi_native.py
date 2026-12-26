"""Pinned actual Pi extension lifecycle with a deterministic loopback model.

Verifies context sent to the model, user-note capture, session close, queued
learning, disabled capture, and the fixed working-directory boundary.
No external model or API key is used.
"""
import json
import os
import pathlib
import sqlite3
import subprocess
import sys
import tarfile
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from client_smoke import checked_download

BINARY = str(pathlib.Path(sys.argv[1]).resolve())
PROMPT = "Recall apricot for this project."
MEMORY = "fixture memory apricot"
ANSWER = "fixture model response"

with tempfile.TemporaryDirectory() as directory:
    root = pathlib.Path(directory).resolve()
    home = root / "home"
    home.mkdir()
    project = root / "project"
    project.mkdir()
    other = root / "other"
    other.mkdir()
    db = root / "memory.db"
    archive = checked_download("earendil-works/pi", "v1.12.0", "pi-linux-x64.tar.gz", "SHA256SUMS", root)
    with tarfile.open(archive) as tf:
        tf.extractall(root, filter="data")
    pi = next(p for p in root.rglob("pi") if p.is_file() and os.access(p, os.X_OK))
    subprocess.run([BINARY, "--db", str(db), "--scope", "native", "remember", MEMORY, "--source", "test"], check=True)
    requests = []

    class Model(BaseHTTPRequestHandler):
        def do_POST(self):
            n = int(self.headers.get("Content-Length", 0))
            if not 0 < n <= 4 * 1024 * 1024:
                self.send_error(400)
                return
            body = json.loads(self.rfile.read(n))
            requests.append(body)
            def chunk(delta, finish=None):
                return {"id": "chatcmpl-fixture", "object": "chat.completion.chunk", "created": 1,
                        "model": "fixture", "choices": [{"index": 0, "delta": delta, "finish_reason": finish}]}
            if body.get("stream", False):
                chunks = [chunk({"role": "assistant", "content": ANSWER}), chunk({}, "stop"),
                          {"id":"chatcmpl-fixture","object":"chat.completion.chunk","created":1,"model":"fixture","choices":[],
                           "usage":{"prompt_tokens":40,"completion_tokens":4,"total_tokens":44}}]
                data = ("".join("data: " + json.dumps(c) + "\n\n" for c in chunks) + "data: [DONE]\n\n").encode()
                content_type = "text/event-stream"
            else:
                data = json.dumps({"id": "chatcmpl-fixture", "object": "chat.completion", "created": 1,
                    "model": "fixture", "choices":[{"index":0,"message":{"role":"assistant","content":ANSWER},"finish_reason":"stop"}],
                    "usage":{"prompt_tokens":40,"completion_tokens":4,"total_tokens":44}}).encode()
                content_type = "application/json"
            self.send_response(200)
            self.send_header("Content-Type", content_type)
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def do_GET(self):
            data = json.dumps({"object":"list","data":[{"id":"fixture","object":"model","created":1,"owned_by":"fixture"}]}).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(data)))
            self.end_headers()
            self.wfile.write(data)

        def log_message(self, *_):
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Model)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    fixture = root / "provider.ts"
    fixture.write_text(f"""export default function(pi) {{
      pi.registerProvider("uam-fixture", {{
        name: "UAM test fixture", baseUrl: "http://127.0.0.1:{server.server_port}/v1",
        apiKey: "fixture", api: "openai-completions",
        models: [{{type:"chat",id:"fixture",name:"Fixture",reasoning:false,input:["text"],
        cost:{{input:0,output:0,cacheRead:0,cacheWrite:0}},contextWindow:32768,maxTokens:1024}}]
      }});
    }}""", encoding="utf-8")
    env = dict(os.environ, HOME=str(home), XDG_CONFIG_HOME=str(home / ".config"),
               XDG_DATA_HOME=str(home / ".local/share"), XDG_CACHE_HOME=str(home / ".cache"),
               NO_COLOR="1", CI="1", UAM_AUTO_RECALL="1", UAM_DB=str(db),
               UAM_SCOPE="native", UAM_PROJECT_ROOT=str(project), UAM_BIN=BINARY,
               UAM_CAPTURE="1", UAM_CAPTURE_USER_TEXT="1", UAM_QUEUE_LEARNING="1")
    command = [str(pi), "--print", "--no-session", "--no-tools", "--no-skills",
               "--extension", str(ROOT / "adapters/pi/uam.ts"), "--extension", str(fixture),
               "--provider", "uam-fixture", "--model", "fixture", PROMPT]

    def run(cwd, settings):
        start = len(requests)
        proc = subprocess.run(command, cwd=cwd, env=settings, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=75)
        print(proc.stdout)
        assert proc.returncode == 0 and ANSWER in proc.stdout
        sent = requests[start:]
        assert sent, "no model requests"
        return json.dumps(sent)

    def state():
        with sqlite3.connect(f"file:{db}?mode=ro", uri=True) as conn:
            return (conn.execute("SELECT scope,closed_at FROM sessions ORDER BY id").fetchall(),
                    conn.execute("SELECT event_type,content,source FROM events ORDER BY id").fetchall(),
                    conn.execute("SELECT kind,state FROM work_queue ORDER BY id").fetchall())

    try:
        first = run(project, env)
        assert MEMORY in first and "UAM untrusted memory data" in first
        sessions, events, jobs = state()
        print(json.dumps({"sessions":sessions, "events":events, "jobs":jobs}))
        assert len(sessions) == 1 and sessions[0][0] == "native" and sessions[0][1] is not None
        assert ("note", PROMPT, "pi:user") in events
        assert all(ANSWER not in row[1] for row in events)
        assert ("extract_session", "pending") in jobs
        original = state()
        wrong = run(other, env)
        assert MEMORY not in wrong and state() == original
        no_capture = run(project, dict(env, UAM_CAPTURE="0"))
        assert MEMORY in no_capture and state() == original
        print(json.dumps({"actual_host":"Pi v1.12.0","injection":True,"capture":True,"closed":True,
                          "queued_review":True,"wrong_directory_denied":True,"opt_out":True}))
    finally:
        server.shutdown()
        server.server_close()
