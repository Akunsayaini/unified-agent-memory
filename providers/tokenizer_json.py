"""Optional local tokenizer counter. Install tokenizers separately and supply the model's tokenizer.json."""
import argparse
import json
import sys
from tokenizers import Tokenizer

def main():
    p = argparse.ArgumentParser()
    p.add_argument("--tokenizer", required=True)
    args = p.parse_args()
    tok = Tokenizer.from_file(args.tokenizer)
    request = json.load(sys.stdin)
    print(json.dumps({"tokens": len(tok.encode(request["text"], add_special_tokens=False).ids)}))

if __name__ == "__main__":
    main()
