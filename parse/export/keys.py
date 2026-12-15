# The exported weights' names and shapes, but RoBERTa's 24 layers' (whose
# layer 0 stands for them all).
import os, sys
from safetensors import safe_open
with safe_open(os.path.expanduser("~/tools/supar-rs-model/model.safetensors"), "pt") as f:
    for k in f.keys():
        if ".layer." in k and ".layer.0." not in k:
            continue
        print(k, tuple(f.get_slice(k).get_shape()), f.get_slice(k).get_dtype())
