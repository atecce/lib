//! RoBERTa's encoder, as Hugging Face's RobertaModel computes it (post-
//! layer-norm Transformer, exact GELU), returning its last layers' hidden
//! states: what SuPar mixes.

use anyhow::{Context, Result};
use candle_core::{Tensor, D};
use candle_nn::{embedding, layer_norm, linear, Embedding, LayerNorm, Linear, Module, VarBuilder};

pub struct Roberta {
    words: Embedding,
    positions: Embedding,
    types: Embedding,
    norm: LayerNorm,
    layers: Vec<Layer>,
    pad: usize,
}

struct Layer {
    query: Linear,
    key: Linear,
    value: Linear,
    attention_out: Linear,
    attention_norm: LayerNorm,
    intermediate: Linear,
    output: Linear,
    output_norm: LayerNorm,
    heads: usize,
}

impl Roberta {
    pub fn load(vb: VarBuilder, config: &serde_json::Value) -> Result<Roberta> {
        let n = |k: &str| -> Result<usize> { Ok(config[k].as_u64().with_context(|| k.to_string())? as usize) };
        let (hidden, inter, heads) = (n("hidden_size")?, n("intermediate_size")?, n("num_attention_heads")?);
        let eps = config["layer_norm_eps"].as_f64().context("layer_norm_eps")?;
        let e = vb.pp("embeddings");
        let layers = (0..n("num_hidden_layers")?).map(|i| {
            let l = vb.pp(format!("encoder.layer.{i}"));
            Ok(Layer {
                query: linear(hidden, hidden, l.pp("attention.self.query"))?,
                key: linear(hidden, hidden, l.pp("attention.self.key"))?,
                value: linear(hidden, hidden, l.pp("attention.self.value"))?,
                attention_out: linear(hidden, hidden, l.pp("attention.output.dense"))?,
                attention_norm: layer_norm(hidden, eps, l.pp("attention.output.LayerNorm"))?,
                intermediate: linear(hidden, inter, l.pp("intermediate.dense"))?,
                output: linear(inter, hidden, l.pp("output.dense"))?,
                output_norm: layer_norm(hidden, eps, l.pp("output.LayerNorm"))?,
                heads,
            })
        }).collect::<Result<Vec<_>>>()?;
        Ok(Roberta {
            words: embedding(n("vocab_size")?, hidden, e.pp("word_embeddings"))?,
            positions: embedding(n("max_position_embeddings")?, hidden, e.pp("position_embeddings"))?,
            types: embedding(n("type_vocab_size")?, hidden, e.pp("token_type_embeddings"))?,
            norm: layer_norm(hidden, eps, e.pp("LayerNorm"))?,
            layers,
            pad: n("pad_token_id")?,
        })
    }

    /// `ids` [1, n] (no padding): the last `last` layers' outputs, each [1, n, hidden].
    pub fn forward(&self, ids: &Tensor, last: usize) -> Result<Vec<Tensor>> {
        let n = ids.dim(1)?;
        let device = ids.device();
        // RoBERTa's positions start after the padding index.
        let positions = Tensor::arange((self.pad + 1) as u32, (self.pad + 1 + n) as u32, device)?.unsqueeze(0)?;
        let types = Tensor::zeros((1, n), candle_core::DType::U32, device)?;
        let mut x = self.norm.forward(&((self.words.forward(ids)? + self.positions.forward(&positions)?)? + self.types.forward(&types)?)?)?;
        let mut out = Vec::new();
        let first_kept = self.layers.len().saturating_sub(last);
        for (i, layer) in self.layers.iter().enumerate() {
            x = layer.forward(&x)?;
            if i >= first_kept { out.push(x.clone()) }
        }
        Ok(out)
    }
}

impl Layer {
    fn forward(&self, x: &Tensor) -> Result<Tensor> {
        let (b, n, hidden) = x.dims3()?;
        let d = hidden / self.heads;
        let split = |t: Tensor| -> Result<Tensor> { Ok(t.reshape((b, n, self.heads, d))?.transpose(1, 2)?.contiguous()?) };
        let (q, k, v) = (split(self.query.forward(x)?)?, split(self.key.forward(x)?)?, split(self.value.forward(x)?)?);
        let scores = (q.matmul(&k.t()?)? / (d as f64).sqrt())?;
        let attention = candle_nn::ops::softmax(&scores, D::Minus1)?.matmul(&v)?;
        let attention = attention.transpose(1, 2)?.contiguous()?.reshape((b, n, hidden))?;
        let h = self.attention_norm.forward(&(self.attention_out.forward(&attention)? + x)?)?;
        let inter = self.intermediate.forward(&h)?.gelu_erf()?;
        Ok(self.output_norm.forward(&(self.output.forward(&inter)? + h)?)?)
    }
}
