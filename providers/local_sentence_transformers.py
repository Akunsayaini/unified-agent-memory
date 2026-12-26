#!/usr/bin/env python3
"""Opt-in local embedding provider. Requires a model already on disk and sentence-transformers."""
import argparse
import json
import os
import sys

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--model-dir", required=True)
    parser.add_argument("--prefix", choices=["none", "e5"], default="none")
    args = parser.parse_args()
    if not os.path.isdir(args.model_dir):
        raise ValueError("model-dir must be an existing local directory")
    os.environ["HF_HUB_OFFLINE"] = "1"
    os.environ["TRANSFORMERS_OFFLINE"] = "1"
    from sentence_transformers import SentenceTransformer
    request = json.load(sys.stdin)
    role = request["role"]
    inputs = request["inputs"]
    if role not in ("query", "passage") or not 1 <= len(inputs) <= 32:
        raise ValueError("invalid input")
    if any(not isinstance(s, str) or len(s.encode("utf-8")) > 65536 for s in inputs):
        raise ValueError("invalid input text")
    if args.prefix == "e5":
        inputs = [role + ": " + s for s in inputs]
    model = SentenceTransformer(args.model_dir, local_files_only=True, trust_remote_code=False, device="cpu")
    vectors = model.encode(inputs, normalize_embeddings=True, show_progress_bar=False)
    json.dump({"vectors": vectors.tolist()}, sys.stdout, allow_nan=False)

if __name__ == "__main__":
    main()
