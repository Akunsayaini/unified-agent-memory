"""Dependency-free trusted-host JSON-RPC client with a fixed local database scope."""
import json
import queue
import subprocess
import threading

class UamClient:
    def __init__(self, db, scope, binary="uam", config=None, timeout=10):
        if not db or not scope:
            raise ValueError("db and scope required")
        args = [binary, "--db", str(db), "--scope", scope]
        if config:
            args += ["--config", str(config)]
        args += ["serve"]
        self._process = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                         stderr=subprocess.DEVNULL, text=True, encoding="utf-8")
        self._lines = queue.Queue(maxsize=8)
        self._lock = threading.Lock()
        self._id = 0
        self._timeout = timeout
        threading.Thread(target=self._read, daemon=True).start()

    def _read(self):
        try:
            for line in self._process.stdout:
                self._lines.put(line)
        finally:
            self._lines.put(None)

    def call(self, method, params=None):
        with self._lock:
            if self._process.poll() is not None:
                raise RuntimeError("UAM process exited")
            self._id += 1
            line = json.dumps({"jsonrpc": "2.0", "id": self._id, "method": method,
                               "params": params or {}}, ensure_ascii=False) + "\n"
            if len(line.encode("utf-8")) > 1024 * 1024:
                raise ValueError("Request too large")
            self._process.stdin.write(line)
            self._process.stdin.flush()
            try:
                raw = self._lines.get(timeout=self._timeout)
            except queue.Empty as exc:
                self.close()
                raise TimeoutError("UAM request timed out") from exc
            if raw is None:
                raise RuntimeError("UAM process exited")
            res = json.loads(raw)
            if res.get("id") != self._id:
                self.close()
                raise RuntimeError("Mismatched response")
            if "error" in res:
                raise RuntimeError(res["error"].get("message", "UAM request failed"))
            return res["result"]

    def close(self):
        if self._process.poll() is None:
            self._process.stdin.close()
            try:
                self._process.wait(timeout=2)
            except subprocess.TimeoutExpired:
                self._process.kill()
                self._process.wait()
        self._process.stdout.close()

    def __enter__(self):
        return self

    def __exit__(self, *_):
        self.close()
