# Read a SuPar checkpoint without running anything it pickled: an
# unpickler that builds only torch's tensor rebuilders and plain
# containers, and makes every other class or function the file names an
# inert stub that records its arguments and state (a pickled function,
# dill's, included: never called, never built). What comes back: the
# state dict's tensors, and the stubs' recorded data (the hyperparameters,
# the label vocabulary) to read.
import collections
import pickle
import types

import torch

REAL = {
    ("collections", "OrderedDict"): collections.OrderedDict,
    ("collections", "defaultdict"): collections.defaultdict,
    ("collections", "Counter"): collections.Counter,
    ("builtins", "set"): set,
    ("builtins", "frozenset"): frozenset,
    ("builtins", "slice"): slice,
    ("torch._utils", "_rebuild_tensor_v2"): torch._utils._rebuild_tensor_v2,
    ("torch._utils", "_rebuild_parameter"): torch._utils._rebuild_parameter,
    ("torch", "Size"): torch.Size,
}
for _name in ("FloatStorage", "LongStorage", "IntStorage", "BoolStorage", "HalfStorage", "DoubleStorage", "ByteStorage"):
    REAL[("torch", _name)] = getattr(torch, _name)
for _dtype in ("float32", "float16", "int64", "int32", "bool", "uint8", "float64", "bfloat16"):
    REAL[("torch", _dtype)] = getattr(torch, _dtype)


class Stub:
    """Anything else the file names: its name, the arguments it was given,
    and the state it was set to. Nothing about it runs."""

    def __init__(self, *args, **kwargs):
        self.args, self.kwargs, self.state = args, kwargs, None

    def __setstate__(self, state):
        self.state = state

    def __call__(self, *args, **kwargs):
        s = Stub(*args, **kwargs)
        s.stub_of = self.stub_of
        return s

    def __repr__(self):
        return f"<stub {self.stub_of}>"


def stub_class(module, name):
    cls = type(name, (Stub,), {"stub_of": f"{module}.{name}"})
    return cls


class InertUnpickler(pickle.Unpickler):
    seen = set()

    def find_class(self, module, name):
        if (module, name) in REAL:
            return REAL[(module, name)]
        InertUnpickler.seen.add(f"{module}.{name}")
        return stub_class(module, name)


inert = types.ModuleType("inert")
inert.Unpickler = InertUnpickler
inert.load = lambda f, **kw: InertUnpickler(f, **kw).load()
inert.__name__ = "pickle"


def load(path):
    state = torch.load(path, map_location="cpu", pickle_module=inert, weights_only=False)
    return state, sorted(InertUnpickler.seen)


def walk(x, path="", depth=0, out=None):
    """The stubs' recorded data, as (path, value) for what's plain."""
    out = [] if out is None else out
    if depth > 12:
        return out
    if isinstance(x, Stub):
        walk(getattr(x, "state", None), f"{path}<{x.stub_of}>", depth + 1, out)
        for i, a in enumerate(getattr(x, "args", ())):
            walk(a, f"{path}<{x.stub_of}>.args[{i}]", depth + 1, out)
    elif isinstance(x, dict):
        for k, v in x.items():
            walk(v, f"{path}.{k}", depth + 1, out)
    elif isinstance(x, (list, tuple)) and x and all(isinstance(e, str) for e in x):
        out.append((path, list(x)))
    elif isinstance(x, (list, tuple)):
        for i, v in enumerate(x):
            walk(v, f"{path}[{i}]", depth + 1, out)
    elif isinstance(x, (str, int, float, bool)) or x is None:
        out.append((path, x))
    return out
