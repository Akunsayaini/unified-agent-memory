"""Pinned real Pi/OpenCode MCP discovery smoke. No model API keys required."""
import base64
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import urllib.request
import tarfile
import time
import urllib.parse

def download(url, path):
    with urllib.request.urlopen(url, timeout=120) as response, open(path, "wb") as target:
        while data := response.read(1024 * 1024):
            target.write(data)

def checked_download(repo, tag, name, checksums, root):
    base=f"https://github.com/{repo}/releases/download/{tag}/"
    manifest=root/"checksums.txt"
    download(base+checksums,manifest)
    expected=None
    for line in manifest.read_text().splitlines():
        fields=line.split()
        if len(fields)>=2 and fields[-1].lstrip("*")==name:
            expected=fields[0];break
    if expected is None:raise RuntimeError(f"missing checksum for {name}")
    archive=root/name;download(base+name,archive)
    if hashlib.sha256(archive.read_bytes()).hexdigest().lower()!=expected.lower():
        raise RuntimeError("release checksum mismatch")
    return archive

def run(args, cwd, env):
    result=subprocess.run(args,cwd=cwd,env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=90)
    print(result.stdout)
    if result.returncode:raise RuntimeError(f"client failed ({result.returncode})")
    return result.stdout

def main():
    binary=str(pathlib.Path(sys.argv[1]).resolve())
    kind=sys.argv[2]
    with tempfile.TemporaryDirectory() as tmp:
        root=pathlib.Path(tmp); home=root/"home";home.mkdir()
        env=dict(os.environ,HOME=str(home),XDG_CONFIG_HOME=str(home/".config"),XDG_DATA_HOME=str(home/".local/share"),XDG_CACHE_HOME=str(home/".cache"),NO_COLOR="1",CI="1")
        db=root/"test.db"
        subprocess.run([binary,"--db",str(db),"--scope","smoke","init"],check=True)
        args=["--db",str(db),"--scope","smoke","mcp","--read-only"]
        if kind=="pi":
            archive=checked_download("earendil-works/pi","v1.12.0","pi-linux-x64.tar.gz","SHA256SUMS",root)
            with tarfile.open(archive) as tf:tf.extractall(root,filter="data")
            candidates=[p for p in root.rglob("pi") if p.is_file() and os.access(p,os.X_OK)]
            if not candidates:raise RuntimeError("Pi executable missing")
            agent=home/".pi"/"agent";agent.mkdir(parents=True)
            (agent/"mcp.json").write_text(json.dumps({"mcpServers":{"uam":{"command":binary,"args":args}}}))
            output=run([str(candidates[0]),"mcp","list"],root,env)
        elif kind=="opencode":
            archive=checked_download("anomalyco/opencode","v2.6.7","opencode-linux-x64.tar.gz","SHA256SUMS",root)
            with tarfile.open(archive) as tf:tf.extractall(root,filter="data")
            candidates=[p for p in root.rglob("opencode") if p.is_file()]
            if not candidates:raise RuntimeError("OpenCode executable missing")
            candidates[0].chmod(0o755)
            subprocess.run(["git","init","-q",str(root)],check=True)
            config=root/"opencode.json"
            config.write_text(json.dumps({"mcp":{"servers":{"uam":{"type":"local","command":[binary,*args],"protocol":"legacy"}}}}))
            env["OPENCODE_CONFIG"]=str(config)
            # Test the documented V2 runtime registration API as well as file discovery.
            # A failed file discovery is reported separately, not mistaken for MCP success.
            file_output=run([str(candidates[0]),"--standalone","mcp","list"],root,env)
            print(json.dumps({"file_discovery": any("uam" in l.lower() and "connected" in l.lower() and "disconnected" not in l.lower() for l in file_output.splitlines())}))
            output=opencode_runtime(str(candidates[0]),root,env,binary,args)
        else:raise ValueError(kind)
        if not any("uam" in line.lower() and "connected" in line.lower() and "disconnected" not in line.lower() for line in output.splitlines()):
            raise RuntimeError("UAM connection was not verified")
        print(json.dumps({"client":kind,"mcp_discovery":"passed"}))

def opencode_runtime(client,root,env,binary,args):
    import queue
    import threading
    password="uam-ci-"+os.urandom(16).hex()
    env=dict(env,OPENCODE_PASSWORD=password)
    proc=subprocess.Popen([client,"serve","--stdio","--port","0"],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)
    lines=queue.Queue()
    def read():
        for line in proc.stdout:
            lines.put(line)
        lines.put(None)
    threading.Thread(target=read,daemon=True).start()
    try:
        deadline=time.monotonic()+30
        ready=None
        while time.monotonic()<deadline:
            line=lines.get(timeout=max(0.1,deadline-time.monotonic()))
            if line is None:break
            try:
                value=json.loads(line)
                if isinstance(value,dict) and "url" in value:
                    ready=value["url"];break
            except json.JSONDecodeError:pass
        if not ready:raise RuntimeError("OpenCode server failed to report readiness")
        query="?"+urllib.parse.urlencode({"location[directory]":str(root)})
        def api(path,method="GET",data=None):
            headers={"Authorization":"Basic "+base64.b64encode(("opencode:"+password).encode()).decode(),"Content-Type":"application/json"}
            req=urllib.request.Request(ready.rstrip("/")+path+query,data=None if data is None else json.dumps(data).encode(),headers=headers,method=method)
            with urllib.request.urlopen(req,timeout=15) as response:
                raw=response.read()
                return json.loads(raw) if raw else None
        api("/api/experimental/mcp/uam","PUT",{"config":{"type":"local","command":[binary,*args],"protocol":"legacy"}})
        for _ in range(20):
            report=api("/api/mcp")
            print(json.dumps(report))
            servers=report.get("data",[]) if isinstance(report,dict) else report
            for server in servers:
                status=server.get("status")
                status=status.get("status") if isinstance(status,dict) else status
                if server.get("name")=="uam" and status=="connected":
                    return "uam connected (runtime registration)"
            time.sleep(0.5)
        raise RuntimeError("OpenCode runtime MCP connection not established")
    finally:
        proc.stdin.close()
        try:proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            proc.kill();proc.wait(timeout=10)
        proc.stdout.close()

if __name__=="__main__":main()
