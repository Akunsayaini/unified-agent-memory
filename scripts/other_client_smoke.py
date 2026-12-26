"""Pinned binary integration probes for Oh My Pi and ZeroClaw.

No external generation provider, credentials, or private data. The OMP probe
verifies the ACP server actually initializes MCP; ZeroClaw uses a deterministic
loopback OpenAI-compatible fixture to execute a memory tool end to end.
"""
import json
import os
import pathlib
import queue
import subprocess
import sys
import tempfile
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import tarfile

from client_smoke import checked_download, run

def write_wrapper(root,binary,args):
    log=root/"mcp-wire.jsonl"
    script=root/"mcp_tap.py"
    script.write_text("""import json, pathlib, subprocess, sys, threading
log=pathlib.Path(sys.argv[1])
p=subprocess.Popen(sys.argv[2:],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
def upstream():
    for line in sys.stdin:
        try:
            item=json.loads(line)
            with log.open('a') as f:f.write(json.dumps({'id':item.get('id'),'method':item.get('method'),'name':item.get('params',{}).get('name')})+'\\n')
        except Exception:pass
        p.stdin.write(line);p.stdin.flush()
    p.stdin.close()
threading.Thread(target=upstream,daemon=True).start()
for line in p.stdout:
    try:
        item=json.loads(line)
        with log.open('a') as f:f.write(json.dumps({'response_id':item.get('id'),'fixture_returned':'fixture memory apricot' in line,'error':item.get('error'),'is_error':item.get('result',{}).get('isError')})+'\\n')
    except Exception:pass
    sys.stdout.write(line);sys.stdout.flush()
p.wait()
""")
    return [sys.executable,str(script),str(log),binary,*args],log

def omp_test(root,env,binary,args):
    asset=checked_download("can1357/oh-my-pi","v19.8.14","omp-linux-x64","SHA256SUMS.txt",root)
    asset.chmod(0o755)
    command,log=write_wrapper(root,binary,args)
    proc=subprocess.Popen([str(asset),"acp"],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
    lines=queue.Queue()
    def reader():
        for line in proc.stdout:lines.put(line)
        lines.put(None)
    threading.Thread(target=reader,daemon=True).start()
    def request(i,method,params):
        proc.stdin.write(json.dumps({"jsonrpc":"2.0","id":i,"method":method,"params":params})+"\n");proc.stdin.flush()
        deadline=time.monotonic()+45
        while time.monotonic()<deadline:
            line=lines.get(timeout=max(0.1,deadline-time.monotonic()))
            if line is None:raise RuntimeError("ACP process stopped")
            obj=json.loads(line)
            if obj.get("id")==i:
                if "error" in obj:raise RuntimeError(str(obj["error"]))
                return obj["result"]
    try:
        request(1,"initialize",{"protocolVersion":1,"clientCapabilities":{}})
        request(2,"session/new",{"cwd":str(root),"mcpServers":[{"name":"uam","command":command[0],"args":command[1:],"env":[]}]})
        deadline=time.monotonic()+30
        while time.monotonic()<deadline:
            if log.exists() and '"method": "tools/list"' in log.read_text():
                print(json.dumps({"client":"oh-my-pi","actual_mcp_catalog_request":True}));return
            time.sleep(0.2)
        raise RuntimeError("Oh My Pi did not request MCP tool catalog")
    finally:
        proc.stdin.close()
        try:proc.wait(timeout=5)
        except subprocess.TimeoutExpired:proc.kill();proc.wait(timeout=5)
        proc.stdout.close()

def zeroclaw_test(root,env,binary,args):
    archive=checked_download("zeroclaw-labs/zeroclaw","v0.9.1","zeroclaw-x86_64-unknown-linux-gnu.tar.gz","SHA256SUMS",root)
    with tarfile.open(archive) as tf:tf.extractall(root,filter="data")
    client=next(p for p in root.rglob("zeroclaw") if p.is_file());client.chmod(0o755)
    command,log=write_wrapper(root,binary,args)
    observed={"tool_call":False,"tool_result":False,"search":False,"requests":0}
    class Fixture(BaseHTTPRequestHandler):
        def send_json(self,value):
            raw=json.dumps(value).encode();self.send_response(200);self.send_header("Content-Type","application/json");self.send_header("Content-Length",str(len(raw)));self.end_headers();self.wfile.write(raw)
        def do_GET(self):
            self.send_json({"object":"list","data":[{"id":"fixture","object":"model","created":0,"owned_by":"fixture"}]})
        def do_POST(self):
            length=int(self.headers.get("Content-Length",0));body=json.loads(self.rfile.read(length))
            observed["requests"]+=1
            messages=body.get("messages",[])
            tool_result=any(m.get("role")!="system" and "fixture memory apricot" in str(m.get("content")) for m in messages)
            print(json.dumps({"stream":body.get("stream"),"roles":[m.get("role") for m in messages],"tool_messages":[m for m in messages if m.get("role") in ("tool","function")]}),flush=True)
            observed["tool_result"]|=tool_result
            tools=[t.get("function",{}).get("name","") for t in body.get("tools",[])]
            target="uam__memory_recall"
            print(json.dumps({"uam_tools":[t for t in tools if "uam" in t or t=="tool_search"]}),flush=True)
            if target in tools and not observed["tool_call"]:
                observed["tool_call"]=True
                message={"role":"assistant","content":None,"tool_calls":[{"id":"call_fixture","type":"function","function":{"name":target,"arguments":json.dumps({"query":"apricot"})}}]};reason="tool_calls"
            elif "tool_search" in tools and not observed["search"] and not observed["tool_call"]:
                observed["search"]=True
                message={"role":"assistant","content":None,"tool_calls":[{"id":"search_fixture","type":"function","function":{"name":"tool_search","arguments":json.dumps({"query":"select:"+target})}}]};reason="tool_calls"
            else:
                message={"role":"assistant","content":"UAM integration fixture complete" if tool_result else "fixture response"};reason="stop"
            if body.get("stream"):
                if message.get("tool_calls"):
                    message["tool_calls"][0]["index"]=0
                    message.pop("content",None)
                chunks=[{"id":"chatcmpl-fixture","object":"chat.completion.chunk","created":0,"model":"fixture","choices":[{"index":0,"delta":message,"finish_reason":None}]},{"id":"chatcmpl-fixture","object":"chat.completion.chunk","created":0,"model":"fixture","choices":[{"index":0,"delta":{},"finish_reason":reason}]}]
                raw=("".join("data: "+json.dumps(x)+"\n\n" for x in chunks)+"data: [DONE]\n\n").encode()
                self.send_response(200);self.send_header("Content-Type","text/event-stream");self.send_header("Content-Length",str(len(raw)));self.end_headers();self.wfile.write(raw)
            else:
                self.send_json({"id":"chatcmpl-fixture","object":"chat.completion","created":0,"model":"fixture","choices":[{"index":0,"message":message,"finish_reason":reason}],"usage":{"prompt_tokens":10,"completion_tokens":5,"total_tokens":15}})
        def log_message(self,*_):pass
    server=ThreadingHTTPServer(("127.0.0.1",0),Fixture);threading.Thread(target=server.serve_forever,daemon=True).start()
    try:
        conf=root/"zero-config";conf.mkdir()
        (conf/"config.toml").write_text(f"""schema_version = 4
[providers.models.custom.fixture]
uri = "http://127.0.0.1:{server.server_port}/v1"
model = "fixture"
native_tools = true
timeout_secs = 15
[agents.assistant]
model_provider = "custom.fixture"
risk_profile = "fixture"
mcp_bundles = ["uam_memory"]
[risk_profiles.fixture]
level = "supervised"
auto_approve = ["uam__memory_recall", "tool_search"]
[[mcp.servers]]
name = "uam"
transport = "stdio"
command = {json.dumps(command[0])}
args = {json.dumps(command[1:])}
[mcp_bundles.uam_memory]
servers = ["uam"]
""")
        run([str(client),"--config-dir",str(conf),"agent","-a","assistant","-m","Recall apricot using the memory tool."],root,env)
        print(json.dumps(observed))
        wire=[json.loads(line) for line in log.read_text().splitlines()] if log.exists() else []
        print(json.dumps({"mcp_wire":wire}))
        calls={x.get("id") for x in wire if x.get("method")=="tools/call"}
        assert observed["tool_call"] and observed["tool_result"] and any(x.get("response_id") in calls and x.get("fixture_returned") and not x.get("is_error") for x in wire),"actual MCP execution and model tool-result delivery were not observed"
    finally:server.shutdown();server.server_close()

def main():
    binary=str(pathlib.Path(sys.argv[1]).resolve())
    kind=sys.argv[2]
    with tempfile.TemporaryDirectory() as d:
        root=pathlib.Path(d);home=root/"home";home.mkdir()
        env=dict(os.environ,HOME=str(home),XDG_CONFIG_HOME=str(home/".config"),XDG_DATA_HOME=str(home/".local/share"),XDG_CACHE_HOME=str(home/".cache"),NO_COLOR="1",CI="1")
        db=root/"memory.db"
        base=[binary,"--db",str(db),"--scope","smoke"]
        subprocess.run(base+["remember","fixture memory apricot","--source","integration"],check=True)
        args=base[1:]+["mcp","--read-only"]
        if kind=="omp":omp_test(root,env,binary,args)
        elif kind=="zeroclaw":zeroclaw_test(root,env,binary,args)
        else:raise ValueError(kind)

if __name__=="__main__":main()
