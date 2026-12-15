# What SuPar's checkpoint holds, read inertly (inert_load.py): its top
# keys, the names it pickled (stubbed, never built), its tensors' shapes,
# and its plain recorded data (hyperparameters, label vocabularies).
import os
import sys

import torch

from inert_load import load, walk, Stub

path = os.path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/.cache/supar/ptb.biaffine.dep.roberta")
state, seen = load(path)
print("top:", list(state.keys()))
print("stubbed:", seen)
sd = state["state_dict"]
print("tensors:", len(sd), "e.g.", [(k, tuple(v.shape)) for k, v in list(sd.items()) if not k.startswith("encoder.bert.encoder")][:30])
for p, v in walk({k: v for k, v in state.items() if k != "state_dict"}):
    s = repr(v)
    print(p[:140], "=", s[:300])
