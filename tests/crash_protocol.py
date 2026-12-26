"""Actual process termination/restart, oversized/malformed JSON-RPC, and backup recovery."""
import json
import pathlib
import subprocess
import sys
import tempfile

binary=str(pathlib.Path(sys.argv[1]).resolve())

def call(base,*args):
    return json.loads(subprocess.check_output(base+list(args),text=True,timeout=15))

with tempfile.TemporaryDirectory() as directory:
    root=pathlib.Path(directory);db=root/"test.db"
    base=[binary,"--db",str(db),"--scope","crash"]
    record=call(base,"remember","durable acknowledged memory","--source","fixture")
    # Kill an actual SQLite writer while it holds a transaction containing an uncommitted change.
    child=subprocess.Popen([sys.executable,"-u","-c",'''import sqlite3,sys,time
c=sqlite3.connect(sys.argv[1])
c.execute("BEGIN IMMEDIATE")
c.execute("UPDATE memories SET content='uncommitted mutation' WHERE id=?", (int(sys.argv[2]),))
print("transaction-open",flush=True)
time.sleep(60)
''',str(db),str(record["id"])],stdout=subprocess.PIPE,text=True)
    try:
        assert child.stdout.readline().strip()=="transaction-open"
    finally:
        child.kill();child.wait(timeout=10);child.stdout.close()
    assert call(base,"get",str(record["id"]))["memory"]["content"]=="durable acknowledged memory"
    backup=root/"backup.db"
    call(base,"backup",str(backup))
    assert call([binary,"--db",str(backup),"--scope","crash"],"recall","acknowledged")[0]["memory"]["id"]==record["id"]
    # Recover after a too-large frame and invalid JSON without breaking the stream.
    valid=json.dumps({"jsonrpc":"2.0","id":1,"method":"memory.recall","params":{"query":"acknowledged"}})
    frames="x"*(1024*1024+10)+"\n{bad json}\n"+valid+"\n"
    p=subprocess.run(base+["serve"],input=frames,text=True,stdout=subprocess.PIPE,check=True,timeout=20)
    results=[json.loads(x) for x in p.stdout.splitlines()]
    assert len(results)==3
    assert results[0]["error"]["code"]==-32600
    assert results[1]["error"]["code"]==-32700
    assert results[2]["result"][0]["memory"]["id"]==record["id"]
