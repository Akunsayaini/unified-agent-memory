#!/usr/bin/env python3
"""Register UAM using OpenCode v2's documented runtime MCP API.

For a trusted local OpenCode server only. No credentials are passed to UAM,
and the process is read-only unless --write is explicitly selected.
"""
import argparse
import base64
import json
import os
from pathlib import Path
import time
import urllib.parse
import urllib.request

def register(server, directory, binary, database, scope, write=False, timeout=20):
    url=urllib.parse.urlsplit(server)
    if url.scheme != "http" or url.hostname not in ("127.0.0.1","localhost","::1") or url.username or url.password or url.query or url.fragment or url.path not in ("","/"):
        raise ValueError("only an explicitly trusted local HTTP server is supported")
    directory=Path(directory).resolve(strict=True)
    binary=Path(binary).resolve(strict=True)
    database=Path(database).resolve(strict=True)
    command=[str(binary),"--db",str(database),"--scope",scope,"mcp"]
    if not write:command.append("--read-only")
    query="?"+urllib.parse.urlencode({"location[directory]":str(directory)})
    password=os.environ.get("OPENCODE_PASSWORD")
    headers={"Content-Type":"application/json"}
    if password:headers["Authorization"]="Basic "+base64.b64encode(("opencode:"+password).encode()).decode()
    class NoRedirect(urllib.request.HTTPRedirectHandler):
        def redirect_request(self,*args,**kwargs):raise RuntimeError("redirect refused")
    opener=urllib.request.build_opener(urllib.request.ProxyHandler({}),NoRedirect)
    def api(path,method="GET",data=None):
        req=urllib.request.Request(server.rstrip("/")+path+query,method=method,headers=headers,data=json.dumps(data).encode() if data is not None else None)
        with opener.open(req,timeout=10) as response:
            raw=response.read(1024*1024+1)
            if len(raw)>1024*1024:raise RuntimeError("response exceeds limit")
            return json.loads(raw) if raw else None
    api("/api/experimental/mcp/uam","PUT",{"config":{"type":"local","command":command,"protocol":"legacy"}})
    end=time.monotonic()+timeout
    while time.monotonic()<end:
        result=api("/api/mcp")
        for row in (result.get("data",[]) if isinstance(result,dict) else result):
            status=row.get("status")
            status=status.get("status") if isinstance(status,dict) else status
            if row.get("name")=="uam" and status=="connected":
                return {"server":"uam","status":"connected","read_only":not write}
        time.sleep(0.5)
    raise RuntimeError("UAM did not connect")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--server",required=True)
    p.add_argument("--directory",required=True)
    p.add_argument("--binary",required=True)
    p.add_argument("--db",required=True)
    p.add_argument("--scope",required=True)
    p.add_argument("--write",action="store_true")
    args=p.parse_args()
    print(json.dumps(register(args.server,args.directory,args.binary,args.db,args.scope,args.write)))

if __name__=="__main__":main()
