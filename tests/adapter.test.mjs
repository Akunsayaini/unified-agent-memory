import test from "node:test";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { install } from "../adapters/pi/uam.ts";

test("opt-in context hook uses fixed scope and does not persist messages", async () => {
  const root = resolve("test-project");
  const config = { enabled: true, db: resolve("test.db"), root, scope: "demo", bin: "uam" };
  let handler;
  const pi = { on(name, fn) { assert.equal(name, "context"); handler = fn; } };
  let args;
  install(pi, config, async (program, input) => {
    assert.equal(program, "uam"); args = input;
    return { payload: { pinned: [], relevant: [{ content: "testing fact" }], recent: [] } };
  });
  const messages = [{ role: "user", content: [{ type: "text", text: "--help" }] }];
  assert.equal(await handler({ messages }, { cwd: resolve("another") }), undefined);
  assert.equal(args, undefined);
  const result = await handler({ messages }, { cwd: root });
  assert.equal(messages.length, 1);
  assert.equal(result.messages.length, 2);
  assert.equal(result.messages[0].customType, "uam-context");
  assert.deepEqual(args.slice(-2), ["--", "--help"]);
  assert.equal(args[3], "demo");
});
test("disabled and failed providers do not break the host", async () => {
  const root = resolve("test-project");
  const pi = { on() { throw new Error("must not register"); } };
  install(pi, { enabled: false });
  let handler;
  install({on(_name,fn){handler=fn}}, {enabled:true,db:resolve("test.db"),root,scope:"demo"}, async()=>{throw new Error("unavailable")});
  const messages=[{role:"user",content:"test"}];
  assert.deepEqual(await handler({messages},{cwd:root}),{messages});
});
