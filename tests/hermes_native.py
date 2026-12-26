"""Exercise UAM's native Hermes provider using the pinned real upstream ABC."""
import importlib.util
import os
import pathlib
import subprocess
import sys
import tempfile
import time

root=pathlib.Path(__file__).resolve().parents[1]
binary=str(pathlib.Path(sys.argv[1]).resolve())
sys.path.insert(0,str(pathlib.Path(sys.argv[2]).resolve()))
from agent.memory_provider import MemoryProvider
spec=importlib.util.spec_from_file_location("uam_hermes_plugin",root/"adapters/hermes/uam/__init__.py")
plugin=importlib.util.module_from_spec(spec);spec.loader.exec_module(plugin)

with tempfile.TemporaryDirectory() as d:
    project=pathlib.Path(d).resolve();db=project/"test.db"
    args=[binary,"--db",str(db),"--scope","native"]
    subprocess.run(args+["remember","apricot integration fixture","--source","test"],check=True)
    os.environ.update(UAM_HERMES_LOCAL="1",UAM_DB=str(db),UAM_BIN=binary,UAM_SCOPE="native",UAM_PROJECT_ROOT=str(project))
    provider=plugin.UamMemoryProvider()
    assert isinstance(provider,MemoryProvider)
    provider.initialize("test",cwd=str(project),platform="cli")
    assert "apricot integration fixture" in provider.prefetch("apricot")
    provider.shutdown()
    provider.initialize("test",cwd=str(project),platform="gateway")
    assert not provider.prefetch("apricot")
    provider.initialize("test",cwd=str(project/"wrong"),platform="cli")
    assert not provider.prefetch("apricot")
    os.environ["UAM_CAPTURE_USER_TEXT"]="1"
    provider.initialize("test",cwd=str(project),platform="cli")
    session=provider._session
    assert session
    provider.sync_turn("remember a fixture note","untrusted assistant text")
    provider._queue.join()
    import json
    rows=json.loads(subprocess.check_output(args+["session-context",str(session)],text=True))
    assert any("fixture note" in x["content"] for x in rows)
    assert all("untrusted assistant" not in x["content"] for x in rows)
    provider.shutdown()
    jobs=json.loads(subprocess.check_output(args+["work-jobs"],text=True))
    assert any(x["session_id"]==session and x["state"]=="pending" for x in jobs)
