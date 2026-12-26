#!/usr/bin/env python3
"""Offline BGE/E5 ONNX embedding provider. Requires local tokenizer.json and model.onnx.

Only explicitly supplied files are opened. No model download or remote code execution.
"""
import argparse
import json
from pathlib import Path
import sys

def arguments():
    parser = argparse.ArgumentParser()
    parser.add_argument("--model", required=True, type=Path)
    parser.add_argument("--tokenizer", required=True, type=Path)
    parser.add_argument("--family", choices=["bge", "e5"], default="bge")
    parser.add_argument("--max-length", type=int, default=512)
    parser.add_argument("--threads", type=int, default=2)
    args = parser.parse_args()
    if not 8 <= args.max_length <= 512 or not 1 <= args.threads <= 16:
        parser.error("invalid resource bounds")
    return args

class Encoder:
    def __init__(self, model, tokenizer, family="bge", max_length=512, threads=2):
        import numpy as np
        import onnxruntime as ort
        from tokenizers import Tokenizer
        self.np = np
        self.family = family
        self.tokenizer = Tokenizer.from_file(str(tokenizer))
        self.tokenizer.enable_truncation(max_length=max_length)
        pad_id = self.tokenizer.token_to_id("[PAD]")
        if pad_id is None:
            pad_id = self.tokenizer.token_to_id("<pad>")
        if pad_id is None:
            raise ValueError("tokenizer has no known padding token")
        self.tokenizer.enable_padding(pad_id=pad_id, pad_token=self.tokenizer.id_to_token(pad_id))
        options = ort.SessionOptions()
        options.intra_op_num_threads = threads
        options.inter_op_num_threads = 1
        self.session = ort.InferenceSession(str(model), sess_options=options, providers=["CPUExecutionProvider"])
        self.inputs = {i.name: i.type for i in self.session.get_inputs()}

    def encode(self, role, texts):
        np = self.np
        if role not in ("query", "passage") or not 1 <= len(texts) <= 32:
            raise ValueError("invalid embedding batch")
        if any(not isinstance(t, str) or not t.strip() or len(t.encode("utf-8")) > 65536 for t in texts):
            raise ValueError("invalid text")
        if self.family == "e5":
            texts = [role + ": " + t for t in texts]
        elif role == "query":
            texts = ["Represent this sentence for searching relevant passages: " + t for t in texts]
        encoded = self.tokenizer.encode_batch(texts)
        features = {"input_ids":[e.ids for e in encoded], "attention_mask":[e.attention_mask for e in encoded], "token_type_ids":[e.type_ids for e in encoded]}
        feeds = {}
        for name, kind in self.inputs.items():
            if name not in features or kind not in ("tensor(int64)","tensor(int32)"):
                raise ValueError(f"unsupported ONNX input: {name} {kind}")
            feeds[name] = np.asarray(features[name], dtype=np.int64 if kind=="tensor(int64)" else np.int32)
        outputs = self.session.run(None, feeds)
        # Accept explicit sentence embeddings or a token hidden-state tensor.
        hidden = next((v for v in outputs if v.ndim==3), None)
        if hidden is not None:
            if self.family == "bge":
                vectors = hidden[:,0,:]
            else:
                mask = np.asarray(features["attention_mask"], dtype=np.float32)[...,None]
                vectors = (hidden*mask).sum(axis=1)/mask.sum(axis=1)
        else:
            vectors = next((v for v in outputs if v.ndim==2 and v.shape[0]==len(texts)), None)
            if vectors is None:raise ValueError("no supported embedding output")
        vectors = vectors.astype(np.float32)
        norms = np.linalg.norm(vectors,axis=1,keepdims=True)
        if not np.isfinite(vectors).all() or np.any(norms<=0):raise ValueError("invalid vector")
        return (vectors/norms).tolist()

def main():
    args = arguments()
    raw = sys.stdin.buffer.read(3*1024*1024+1)
    if len(raw)>3*1024*1024:raise ValueError("request too large")
    req=json.loads(raw)
    encoder=Encoder(args.model,args.tokenizer,args.family,args.max_length,args.threads)
    json.dump({"vectors":encoder.encode(req["role"],req["inputs"])},sys.stdout,allow_nan=False)

if __name__=="__main__":main()
