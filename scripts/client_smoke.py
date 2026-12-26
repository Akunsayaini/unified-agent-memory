"""Pinned real Pi/OpenCode MCP discovery smoke. No model API keys required."""
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile
import urllib.request
import tarfile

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
            output=run([str(candidates[0]),"--standalone","mcp","list"],root,env)
        else:raise ValueError(kind)
        if not any("uam" in line.lower() and "connected" in line.lower() and "disconnected" not in line.lower() for line in output.splitlines()):
            raise RuntimeError("UAM connection was not verified")
        print(json.dumps({"client":kind,"mcp_discovery":"passed"}))

if __name__=="__main__":main()
