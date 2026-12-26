import test from "node:test";
import assert from "node:assert/strict";
import { resolve } from "node:path";
import { install, installLifecycle } from "../adapters/pi/uam.ts";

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

test("lifecycle capture is opt-in and does not copy tool payloads",async()=>{
  const root=resolve("test-project"), handlers={}, calls=[];
  let closed=false;
  installLifecycle({on(name,fn){handlers[name]=fn}}, {capture:true,captureUserText:true,root,scope:"test",db:resolve("fixture.db"),allowedTools:["test"],queueLearning:true},()=>({call:async(method,params)=>{calls.push({method,params});return {id:42};},close(){closed=true;}}));
  await handlers.session_start({}, {cwd:root});
  await handlers.message_end({message:{role:"user",content:"test instruction"}},{cwd:root});
  await handlers.tool_execution_end({toolName:"test",result:"secret payload",isError:false},{cwd:root});
  await handlers.session_shutdown({}, {cwd:root});
  assert.equal(calls[0].method,"memory.session_start");
  assert.equal(calls[1].params.observation.event_type,"note");
  assert.ok(!JSON.stringify(calls).includes("secret payload"));
  assert.equal(calls.at(-1).params.queue_learning,true);
  assert.ok(closed);
});
