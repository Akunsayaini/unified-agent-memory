import { spawn } from "node:child_process";
import { createInterface } from "node:readline";

/** Trusted-host local JSON-RPC client. One fixed scope per process. */
export class UamClient {
  #child;
  #pending = new Map();
  #next = 1;
  #timeout;
  #closed = false;
  constructor({ binary = "uam", db, scope, config, timeout = 10000 }) {
    if (!db || !scope) throw new Error("db and scope required");
    this.#timeout = timeout;
    const args = ["--db", db, "--scope", scope];
    if (config) args.push("--config", config);
    args.push("serve");
    this.#child = spawn(binary, args, { stdio: ["pipe", "pipe", "pipe"], windowsHide: true, shell: false });
    this.#child.stderr.resume();
    this.#child.stdin.on("error", e => this.#fail(e));
    this.#child.on("error", e => this.#fail(e));
    this.#child.on("exit", () => this.#fail(new Error("UAM process exited")));
    const lines = createInterface({ input: this.#child.stdout, crlfDelay: Infinity });
    lines.on("line", line => {
      try {
        const res = JSON.parse(line);
        const p = this.#pending.get(res.id);
        if (!p) return;
        this.#pending.delete(res.id); clearTimeout(p.timer);
        if (res.error) p.reject(new Error(res.error.message || "UAM request failed"));
        else p.resolve(res.result);
      } catch { this.#fail(new Error("Invalid UAM response")); }
    });
  }
  #fail(error) {
    this.#closed = true;
    for (const p of this.#pending.values()) { clearTimeout(p.timer); p.reject(error); }
    this.#pending.clear();
    if (!this.#child.killed) this.#child.kill();
  }
  call(method, params = {}) {
    if (this.#closed) return Promise.reject(new Error("UAM client closed"));
    const id = this.#next++;
    const line = JSON.stringify({ jsonrpc: "2.0", id, method, params }) + "\n";
    if (Buffer.byteLength(line) > 1024 * 1024) return Promise.reject(new Error("Request too large"));
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => this.#fail(new Error("UAM request timed out")), this.#timeout);
      this.#pending.set(id, { resolve, reject, timer });
      this.#child.stdin.write(line);
    });
  }
  close() { this.#fail(new Error("UAM client closed")); }
}
