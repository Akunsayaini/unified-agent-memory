"""Run a benchmark under Linux GNU time and preserve process resource metrics."""
import json
import pathlib
import subprocess
import sys
import tempfile

with tempfile.TemporaryDirectory() as d:
    stats=pathlib.Path(d)/"time.json"
    command=["/usr/bin/time","-f",'{"elapsed_seconds":%e,"user_cpu_seconds":%U,"system_cpu_seconds":%S,"peak_rss_kib":%M}',"-o",str(stats),*sys.argv[1:]]
    result=subprocess.run(command,check=True,text=True,stdout=subprocess.PIPE)
    report=json.loads(result.stdout)
    report["process_resources"]=json.loads(stats.read_text())
    print(json.dumps(report,indent=2))
