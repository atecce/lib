# The checkpoint's relation labels in index order, read inertly: the
# CoNLL transform's DEPREL field's vocabulary.
import os
import sys

from inert_load import load, Stub

path = os.path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/.cache/supar/ptb.biaffine.dep.roberta")
state, _ = load(path)
t = state["transform"].state
print("transform fields:", {k: type(v).__name__ for k, v in t.items()} if isinstance(t, dict) else type(t))


def field(x):
    return x[0] if isinstance(x, (list, tuple)) else x


rel = field(t["DEPREL"])
print("DEPREL field:", rel, list(rel.state.keys()) if isinstance(rel.state, dict) else rel.state)
vocab = rel.state["vocab"]
v = vocab.state
print("vocab keys:", list(v.keys()) if isinstance(v, dict) else type(v))
stoi = v.get("stoi") if isinstance(v, dict) else None
itos = v.get("itos") if isinstance(v, dict) else None
if itos is None and stoi is not None:
    itos = [s for s, _ in sorted(stoi.items(), key=lambda kv: kv[1])]
print(len(itos), itos)
