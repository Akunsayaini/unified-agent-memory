import { UamClient } from "../sdk/typescript/client.mjs";
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import assert from "node:assert/strict";
const dir=await mkdtemp(join(tmpdir(),"uam-sdk-"));
const client=new UamClient({binary:resolve(process.argv[2]),db:join(dir,"db"),scope:"sdk"});
try {
  const m=await client.call("memory.remember",{kind:"semantic",content:"sdk fixture apricot",source:"fixture"});
  assert.equal((await client.call("memory.recall",{query:"apricot"}))[0].memory.id,m.id);
  assert.equal((await client.call("memory.forget",{id:m.id})).deleted,true);
} finally { client.close(); await new Promise(r=>setTimeout(r,100)); await rm(dir,{recursive:true,force:true}); }
