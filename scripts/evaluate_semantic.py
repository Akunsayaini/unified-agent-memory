"""Real local-model retrieval evaluation; report metrics without publishing conversation contents."""
import argparse
import json
import pathlib
import statistics
import subprocess
import sys
import tempfile
import time

ROOT=pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/"providers"))
sys.path.insert(0,str(ROOT/"sdk/python"))
from local_onnx import Encoder
from uam import UamClient

def main():
    p=argparse.ArgumentParser()
    p.add_argument("binary",type=pathlib.Path)
    p.add_argument("--model",required=True,type=pathlib.Path)
    p.add_argument("--tokenizer",required=True,type=pathlib.Path)
    p.add_argument("--revision",required=True)
    p.add_argument("--dataset",type=pathlib.Path,help="Optional LongMemEval JSON input")
    p.add_argument("--max-questions",type=int,default=20)
    p.add_argument("--dataset-revision")
    a=p.parse_args()
    enc=Encoder(a.model,a.tokenizer)
    fixture=json.loads((ROOT/"benchmarks/semantic_fixture.json").read_text())
    cases=[]
    if a.dataset:
        for question in json.loads(a.dataset.read_text())[:a.max_questions]:
            records=[];ids=set(question["answer_session_ids"])
            for sid,session in zip(question["haystack_session_ids"],question["haystack_sessions"]):
                content="\n".join(f'{t["role"]}: {t["content"]}' for t in session)
                if len(content.encode())>65536:
                    raise ValueError("session exceeds UAM record limit")
                records.append((content,sid in ids))
            if any(relevant for _,relevant in records):
                cases.append((question["question"],records))
        dataset="LongMemEval session-level labeled retrieval subset"
    else:
        cases=[(c["query"],[(c["positive"],True)]+[(x,False) for x in c["negative"]]) for c in fixture]
        dataset="Original curated paraphrase/contradiction fixture"
    metrics={mode:{"recall":[],"precision":[],"rr":[],"latency_ms":[]} for mode in ["keyword","vector","hybrid"]}
    provider_ms=0.;calls=0
    start=time.perf_counter()
    with tempfile.TemporaryDirectory() as d:
        for i,(query,records) in enumerate(cases):
            db=pathlib.Path(d)/f"case-{i}.db"
            args=[str(a.binary.resolve()),"--db",str(db),"--scope","evaluation"]
            config=pathlib.Path(d)/"evaluation.toml"
            config.write_text("[retrieval]\nbyte_budget = 1048576\n",encoding="utf-8")
            with UamClient(db,"evaluation",binary=str(a.binary.resolve()),config=config) as client:
                truth=set()
                for offset in range(0,len(records),32):
                    batch=records[offset:offset+32]
                    t=time.perf_counter()
                    vectors=enc.encode("passage",[r[0] for r in batch]);calls+=1
                    provider_ms+=(time.perf_counter()-t)*1000
                    for (content,relevant),values in zip(batch,vectors):
                        m=client.call("memory.remember",{"kind":"episodic","source":f"fixture:{offset}","content":content})
                        if relevant:truth.add(m["id"])
                        subprocess.run(args+["vector",str(m["id"]),str(m["version"]),json.dumps({"model":"bge-small-en-v1.5:"+a.revision,"values":values})],check=True,stdout=subprocess.DEVNULL,timeout=20)
                t=time.perf_counter();q=enc.encode("query",[query])[0];calls+=1;provider_ms+=(time.perf_counter()-t)*1000
                for mode in metrics:
                    req={"query":"" if mode=="vector" else query,"limit":5,"byte_budget":1048576}
                    if mode!="keyword":req["vector"]={"model":"bge-small-en-v1.5:"+a.revision,"values":q}
                    t=time.perf_counter();hits=client.call("memory.recall",req)
                    ids=[h["memory"]["id"] for h in hits]
                    found=sum(x in truth for x in ids)
                    metrics[mode]["recall"].append(found/len(truth))
                    metrics[mode]["precision"].append(found/5)
                    metrics[mode]["rr"].append(next((1/(i+1) for i,x in enumerate(ids) if x in truth),0))
                    metrics[mode]["latency_ms"].append((time.perf_counter()-t)*1000)
    report={}
    for mode,values in metrics.items():
        times=sorted(values["latency_ms"])
        report[mode]={"recall_at_5":statistics.mean(values["recall"]),"precision_at_5":statistics.mean(values["precision"]),"mrr":statistics.mean(values["rr"]),"p50_ms":statistics.median(times),"p95_ms":times[max(0,(95*len(times)+99)//100-1)]}
    print(json.dumps({"dataset":dataset,"dataset_revision":a.dataset_revision,"questions":len(cases),"model_revision":a.revision,"embedding_calls":calls,"embedding_ms":provider_ms,"elapsed_seconds":time.perf_counter()-start,"metrics":report},indent=2))

if __name__=="__main__":main()
