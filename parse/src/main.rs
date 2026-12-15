//! parse: sentences (stdin, one a line, their tokens split by spaces) as
//! dependency trees in CoNLL-U (stdout: ID, FORM, HEAD, DEPREL; the rest
//! "_"), by SuPar's biaffine parser on RoBERTa-large (Dozat and Manning's
//! biaffine attention; Zhang, Li and Zhang's SuPar), its Penn Treebank
//! model (Stanford Dependencies' labels: nsubj, dobj, num, prep, pobj).
//!
//! Its weights (SUPAR_MODEL, by default ~/tools/supar-rs-model) are
//! exported once from SuPar's checkpoint (README.md): model.safetensors,
//! labels.json, config.json, tokenizer.json. They're trained on the Penn
//! Treebank, which the LDC licenses: kept on the machine, never in lib.
//!
//! As SuPar computes it: each word split into RoBERTa's byte-level pieces
//! (a space before it; at most 20), "<s>" first, the root; RoBERTa-large
//! over the pieces; its last four layers mixed by learned weights; each
//! word the mean of its pieces, projected; two MLPs (LeakyReLU 0.1) for
//! dependents and heads, scored by biaffine attention: each word's head the
//! best-scoring, its label the best for that head.

mod roberta;

use std::io::{BufRead, Write};

use anyhow::{Context, Result};
use candle_core::{DType, Device, Tensor, D};
use candle_nn::VarBuilder;

fn main() -> Result<()> {
    let dir = std::env::var("SUPAR_MODEL").unwrap_or_else(|_| format!("{}/tools/supar-rs-model", std::env::var("HOME").unwrap_or_default()));
    let device = device();
    let parser = Parser::load(std::path::Path::new(&dir), &device)?;
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line?;
        let words: Vec<&str> = line.split_whitespace().collect();
        if words.is_empty() { continue }
        let parsed = parser.parse(&words)?;
        writeln!(out, "# text = {}", words.join(" "))?;
        for (i, (w, (head, rel))) in words.iter().zip(parsed).enumerate() {
            writeln!(out, "{}\t{w}\t_\t_\t_\t_\t{head}\t{rel}\t_\t_", i + 1)?;
        }
        writeln!(out)?;
    }
    Ok(())
}

#[cfg(feature = "metal")]
fn device() -> Device { Device::new_metal(0).unwrap_or(Device::Cpu) }
#[cfg(not(feature = "metal"))]
fn device() -> Device { Device::Cpu }

/// The best projective tree for arc scores `s[dependent][head]` (0 the
/// root, which depends on nothing), by Eisner's dynamic program over spans:
/// each word's head.
fn eisner(s: &[Vec<f32>]) -> Vec<usize> {
    let n = s.len();
    const NONE: f32 = f32::NEG_INFINITY;
    // [s][t]: complete and incomplete spans, headed left (→) or right (←),
    // with the split that made each.
    let new = || vec![vec![NONE; n]; n];
    let (mut c_r, mut c_l, mut i_r, mut i_l) = (new(), new(), new(), new());
    let (mut bc_r, mut bc_l, mut bi_r, mut bi_l) = (vec![vec![0; n]; n], vec![vec![0; n]; n], vec![vec![0; n]; n], vec![vec![0; n]; n]);
    for i in 0..n { c_r[i][i] = 0.0; c_l[i][i] = 0.0; }
    for k in 1..n {
        for a in 0..n - k {
            let b = a + k;
            // Incomplete: an arc between a and b over a split.
            let (mut best, mut at) = (NONE, a);
            for r in a..b {
                let v = c_r[a][r] + c_l[r + 1][b];
                if v > best { best = v; at = r; }
            }
            i_r[a][b] = best + s[b][a];
            bi_r[a][b] = at;
            // The root depends on nothing.
            i_l[a][b] = if a == 0 { NONE } else { best + s[a][b] };
            bi_l[a][b] = at;
            // Complete, headed left: a → ... b.
            let (mut best, mut at) = (NONE, a + 1);
            for r in a + 1..=b {
                let v = i_r[a][r] + c_r[r][b];
                if v > best { best = v; at = r; }
            }
            c_r[a][b] = best;
            bc_r[a][b] = at;
            // Complete, headed right: a ... ← b.
            let (mut best, mut at) = (NONE, a);
            for r in a..b {
                let v = c_l[a][r] + i_l[r][b];
                if v > best { best = v; at = r; }
            }
            c_l[a][b] = best;
            bc_l[a][b] = at;
        }
    }
    let mut heads = vec![0; n];
    // (a, b, complete, headed left)
    let mut stack = vec![(0, n - 1, true, true)];
    while let Some((a, b, complete, right)) = stack.pop() {
        if a == b { continue }
        match (complete, right) {
            (true, true) => { let r = bc_r[a][b]; stack.push((a, r, false, true)); stack.push((r, b, true, true)); }
            (true, false) => { let r = bc_l[a][b]; stack.push((a, r, true, false)); stack.push((r, b, false, false)); }
            (false, true) => { heads[b] = a; let r = bi_r[a][b]; stack.push((a, r, true, true)); stack.push((r + 1, b, true, false)); }
            (false, false) => { heads[a] = b; let r = bi_l[a][b]; stack.push((a, r, true, true)); stack.push((r + 1, b, true, false)); }
        }
    }
    heads
}

struct Parser {
    tokenizer: tokenizers::Tokenizer,
    roberta: roberta::Roberta,
    /// The last layers mixed: their softmaxed weights, and the scale.
    mix: Vec<f32>,
    gamma: f32,
    n_layers: usize,
    projection: Tensor,
    arc_d: (Tensor, Tensor),
    arc_h: (Tensor, Tensor),
    rel_d: (Tensor, Tensor),
    rel_h: (Tensor, Tensor),
    /// [1, n_arc + 1, n_arc]: dependents biased, heads not.
    arc_attn: Tensor,
    /// [n_rels, n_rel + 1, n_rel + 1]: both biased.
    rel_attn: Tensor,
    labels: Vec<String>,
    /// Decode a projective tree (Eisner's), not each word's best head
    /// alone, which can loop (PARSE_TREE=0: the best heads, as SuPar's
    /// predict without --tree).
    tree: bool,
    fix_len: usize,
    unk: u32,
    bos: u32,
    device: Device,
}

impl Parser {
    fn load(dir: &std::path::Path, device: &Device) -> Result<Parser> {
        let config: serde_json::Value = serde_json::from_reader(std::fs::File::open(dir.join("config.json"))?)?;
        let labels: Vec<String> = serde_json::from_reader(std::fs::File::open(dir.join("labels.json"))?)?;
        let tokenizer = tokenizers::Tokenizer::from_file(dir.join("tokenizer.json")).map_err(anyhow::Error::msg)?;
        let vb = unsafe { VarBuilder::from_mmaped_safetensors(&[dir.join("model.safetensors")], DType::F32, device)? };
        let roberta = roberta::Roberta::load(vb.pp("encoder.model"), &config)?;
        let weights = vb.get(4, "encoder.scalar_mix.weights")?.to_vec1::<f32>()?;
        let max = weights.iter().cloned().fold(f32::MIN, f32::max);
        let exp: Vec<f32> = weights.iter().map(|w| (w - max).exp()).collect();
        let sum: f32 = exp.iter().sum();
        let mix = exp.iter().map(|e| e / sum).collect();
        let gamma = vb.get(1, "encoder.scalar_mix.gamma")?.to_vec1::<f32>()?[0];
        let p = &config["parser"];
        let (n_arc, n_rel, n_rels) = (p["n_arc_mlp"].as_u64().context("n_arc_mlp")? as usize, p["n_rel_mlp"].as_u64().context("n_rel_mlp")? as usize, labels.len());
        let hidden = config["hidden_size"].as_u64().context("hidden_size")? as usize;
        let linear = |name: &str, n: usize| -> Result<(Tensor, Tensor)> {
            Ok((vb.get((n, hidden), &format!("{name}.linear.weight"))?, vb.get(n, &format!("{name}.linear.bias"))?))
        };
        let vocab = tokenizer.get_vocab(true);
        Ok(Parser {
            mix, gamma,
            n_layers: p["n_bert_layers"].as_u64().context("n_bert_layers")? as usize,
            projection: vb.get((hidden, hidden), "encoder.projection.weight")?,
            arc_d: linear("arc_mlp_d", n_arc)?, arc_h: linear("arc_mlp_h", n_arc)?,
            rel_d: linear("rel_mlp_d", n_rel)?, rel_h: linear("rel_mlp_h", n_rel)?,
            arc_attn: vb.get((1, n_arc + 1, n_arc), "arc_attn.weight")?,
            rel_attn: vb.get((n_rels, n_rel + 1, n_rel + 1), "rel_attn.weight")?,
            labels,
            tree: std::env::var("PARSE_TREE").map(|v| v != "0").unwrap_or(true),
            fix_len: p["fix_len"].as_u64().context("fix_len")? as usize,
            unk: *vocab.get("<unk>").context("<unk>")?,
            bos: *vocab.get("<s>").context("<s>")?,
            tokenizer, roberta, device: device.clone(),
        })
    }

    /// Each word's head (0 the root) and label.
    fn parse(&self, words: &[&str]) -> Result<Vec<(usize, String)>> {
        // Each word's pieces, "<s>" first.
        let mut rows: Vec<Vec<u32>> = vec![vec![self.bos]];
        for w in words {
            let enc = self.tokenizer.encode(format!(" {w}"), false).map_err(anyhow::Error::msg)?;
            let mut ids: Vec<u32> = enc.get_ids().iter().copied().take(self.fix_len).collect();
            if ids.is_empty() { ids.push(self.unk) }
            rows.push(ids);
        }
        let flat: Vec<u32> = rows.iter().flatten().copied().collect();
        let layers = self.roberta.forward(&Tensor::new(flat.as_slice(), &self.device)?.unsqueeze(0)?, self.n_layers)?;
        // The last layers mixed: [pieces, hidden].
        let mut x = (layers[0].squeeze(0)? * self.mix[0] as f64)?;
        for (h, w) in layers[1..].iter().zip(&self.mix[1..]) { x = (x + (h.squeeze(0)? * *w as f64)?)?; }
        let x = (x * self.gamma as f64)?;
        // Each word the mean of its pieces.
        let mut words_x = Vec::with_capacity(rows.len());
        let mut at = 0;
        for r in &rows {
            words_x.push(x.narrow(0, at, r.len())?.mean(0)?);
            at += r.len();
        }
        let x = Tensor::stack(&words_x, 0)?.matmul(&self.projection.t()?)?;
        let mlp = |(w, b): &(Tensor, Tensor)| -> Result<Tensor> {
            let y = x.matmul(&w.t()?)?.broadcast_add(b)?;
            Ok(y.maximum(&(&y * 0.1)?)?)
        };
        let ones = Tensor::ones((rows.len(), 1), DType::F32, &self.device)?;
        let (arc_d, arc_h) = (Tensor::cat(&[mlp(&self.arc_d)?, ones.clone()], 1)?, mlp(&self.arc_h)?);
        let (rel_d, rel_h) = (Tensor::cat(&[mlp(&self.rel_d)?, ones.clone()], 1)?, Tensor::cat(&[mlp(&self.rel_h)?, ones], 1)?);
        // [dependent, head]
        let s_arc = arc_d.matmul(&self.arc_attn.squeeze(0)?)?.matmul(&arc_h.t()?)?;
        // [label, dependent, head]
        let n_rels = self.labels.len();
        let s_rel = rel_d.unsqueeze(0)?.broadcast_as((n_rels, rows.len(), rel_d.dim(1)?))?.contiguous()?
            .matmul(&self.rel_attn)?
            .matmul(&rel_h.t()?.unsqueeze(0)?.broadcast_as((n_rels, rel_h.dim(1)?, rows.len()))?.contiguous()?)?;
        let heads = if self.tree { eisner(&s_arc.to_vec2::<f32>()?) } else { s_arc.argmax(D::Minus1)?.to_vec1::<u32>()?.into_iter().map(|h| h as usize).collect() };
        let s_rel = s_rel.to_vec3::<f32>()?;
        Ok((1..rows.len()).map(|d| {
            let h = heads[d];
            let best = (0..n_rels).max_by(|&a, &b| s_rel[a][d][h].total_cmp(&s_rel[b][d][h])).unwrap_or(0);
            (h, self.labels[best].clone())
        }).collect())
    }
}
