# The one-time export (the only Python): SuPar's RoBERTa biaffine
# dependency parser, read inertly (inert_load.py), rebuilt from SuPar's own
# code, checked, and written out for the Rust parser (candle):
#
#   OUT/model.safetensors   its weights, as filed (plain tensors)
#   OUT/labels.json         its 46 relation labels, in index order
#   OUT/config.json         RoBERTa-large's shape, and the parser's
#   OUT/tokenizer.json      RoBERTa's byte-level BPE (Hugging Face's)
#   OUT/reference.conllu    SuPar's own parses of the sentences given
#                           (stdin, one a line, tokens split by spaces),
#                           to check the Rust parser against
import json
import os
import sys

import torch
from safetensors.torch import save_file

from inert_load import load

src = os.path.expanduser("~/.cache/supar/ptb.biaffine.dep.roberta")
out = os.path.expanduser(sys.argv[1] if len(sys.argv) > 1 else "~/tools/supar-rs-model")
os.makedirs(out, exist_ok=True)

state, _ = load(src)
args = dict(state["args"].state) if isinstance(state["args"].state, dict) else dict(state["args"].__dict__)
labels = list(state["transform"].state["DEPREL"].state["vocab"].state["itos"])
sd = state["state_dict"]

# The model, from SuPar's own code, RoBERTa built from its config only (the
# checkpoint has its weights).
import transformers
_from_pretrained = transformers.AutoModel.from_pretrained
transformers.AutoModel.from_pretrained = classmethod(
    lambda cls, name, **kw: transformers.AutoModel.from_config(transformers.AutoConfig.from_pretrained(name, output_hidden_states=True)))
from supar.models.dep.biaffine.model import BiaffineDependencyModel
model = BiaffineDependencyModel(**args)
missing, unexpected = model.load_state_dict(sd, strict=False)
print("missing:", missing, "unexpected:", unexpected)
model.eval()

tokenizer = transformers.AutoTokenizer.from_pretrained(args["bert"])
tokenizer.backend_tokenizer.save(os.path.join(out, "tokenizer.json"))
vocab = {**tokenizer.get_vocab(), **tokenizer.get_added_vocab()}
pad, bos, unk = args["pad_index"], vocab[tokenizer.bos_token], vocab[tokenizer.unk_token]


def pieces(word):
    # SuPar's TransformerTokenizer: a space before the word (byte-level BPE).
    return [vocab.get(p.strip(), unk) for p in tokenizer.tokenize(" " + word)][: args["fix_len"]]


def parse(words):
    rows = [[bos]] + [pieces(w) or [unk] for w in words]
    t = torch.full((1, len(rows), args["fix_len"]), pad, dtype=torch.long)
    for i, r in enumerate(rows):
        t[0, i, : len(r)] = torch.tensor(r)
    with torch.no_grad():
        s_arc, s_rel = model(t)
    heads = s_arc[0].argmax(-1)
    rels = s_rel[0].argmax(-1).gather(-1, heads.unsqueeze(-1)).squeeze(-1)
    return [(int(heads[i]), labels[int(rels[i])]) for i in range(1, len(rows))], s_arc[0], s_rel[0]


tensors = {k: v.contiguous() for k, v in sd.items()}
save_file(tensors, os.path.join(out, "model.safetensors"))
json.dump(labels, open(os.path.join(out, "labels.json"), "w"))
config = transformers.AutoConfig.from_pretrained(args["bert"]).to_dict()
config["parser"] = {k: args[k] for k in ("n_bert_layers", "bert_pooling", "fix_len", "pad_index", "n_arc_mlp", "n_rel_mlp", "n_rels", "scale")}
json.dump(config, open(os.path.join(out, "config.json"), "w"), indent=1)

with open(os.path.join(out, "reference.conllu"), "w") as f:
    for line in sys.stdin:
        words = line.split()
        if not words:
            continue
        parsed, s_arc, _ = parse(words)
        f.write(f"# text = {' '.join(words)}\n")
        for i, (w, (h, r)) in enumerate(zip(words, parsed), 1):
            f.write(f"{i}\t{w}\t_\t_\t_\t_\t{h}\t{r}\t_\t_\n")
        f.write("\n")
print("wrote", out, "tensors", len(tensors), "labels", len(labels))
