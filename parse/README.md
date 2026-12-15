# parse

Dependency parsing in Rust: sentences in (one a line, tokens split by
spaces), trees out (CoNLL-U: each token's head and relation). The model is
SuPar's biaffine dependency parser on RoBERTa-large (Dozat and Manning's
biaffine attention; Yu Zhang's SuPar), trained on the Penn Treebank with
Stanford Dependencies' relations, within half a point of the best published
parsers (about 97.3 UAS / 95.9 LAS on the Penn Treebank). It runs on
[candle](https://github.com/huggingface/candle), Hugging Face's Rust tensor
library (`--features metal` for the Mac's GPU), with no Python and no C++
runtime.

    cargo build --release
    echo "In Q3 , Tesla delivered 26,150 vehicles , of which 14,065 were Model S ." \
      | target/release/parse

It decodes a projective tree (Eisner's algorithm), as the Penn Treebank's
are; `PARSE_TREE=0` takes each word's best head alone, as SuPar's predict
does without `--tree` (those can loop). Its own workspace, so lib's tests
don't build candle.

lib's `equities/perl/vehicles_in_prose.pl` reads Tesla's deliveries by model
from its 2012-19 releases' prose with it.

## The weights

`SUPAR_MODEL` (by default `~/tools/supar-rs-model`) holds them:

| file | what |
|---|---|
| `model.safetensors` | the checkpoint's 404 tensors, as trained (1.4 GB) |
| `labels.json` | its 46 relation labels, in index order |
| `config.json` | RoBERTa-large's shape, and the parser's (4 layers mixed, mean pooling, MLPs of 500 and 100) |
| `tokenizer.json` | RoBERTa's byte-level BPE |
| `reference.conllu` | SuPar's own parses of 52 sentences, to check this against |

They're exported once from SuPar's release checkpoint
(`ptb.biaffine.dep.roberta`, from github.com/yzhangcs/parser's v1.1.0
release) by the Python in `export/`, the only Python in the work:

    python3.10 -m venv venv && venv/bin/pip install -r export/requirements.txt
    mkdir -p ~/.cache/supar
    curl -L -o ~/.cache/supar/ptb.biaffine.dep.roberta.zip \
      https://github.com/yzhangcs/parser/releases/download/v1.1.0/ptb.biaffine.dep.roberta.zip
    unzip -d ~/.cache/supar ~/.cache/supar/ptb.biaffine.dep.roberta.zip
    cd export && ../venv/bin/python export.py ~/tools/supar-rs-model < sentences.txt

| script | what |
|---|---|
| `inert_load.py` | reads the checkpoint without running anything it pickled |
| `inspect_checkpoint.py` | what it holds: hyperparameters, the names it pickled, tensors' shapes |
| `labels.py` | its relation labels, in index order |
| `export.py` | rebuilds the model from SuPar's code, writes the weights, labels, config, tokenizer and reference parses |
| `keys.py` | the exported weights' names and shapes |
| `sentences.txt` | the reference's 52 sentences (Tesla's releases') |

The checkpoint is a pickle, and it pickles Python functions (dill's): it's
read by an unpickler that builds only torch's tensor rebuilders and plain
containers and turns every other class or function into an inert stub, so
nothing in the file runs. The model is then rebuilt from SuPar's own code
(its GitHub commit bebdd350, with transformers 4.x), its weights loaded,
and its parses written as the reference. This parser gives the same head
and relation for every one of the reference's 933 tokens, decoding each
word's best head as SuPar did.

The weights are trained on the Penn Treebank, which the LDC licenses: they
stay on the machine, never in lib.
