//! The hardware that draws a data center's electricity, chip by chip: each
//! accelerator's shape as its maker publishes it (hardware.tsv: memory,
//! bandwidth, compute at each precision, power, how many share one
//! scale-up domain) and what follows from it per watt. The physical side of
//! the semiconductor companies: what a megawatt buys, model by model.
//!
//! Compute is dense; what a maker leaves unpublished (Google's and AWS's
//! power) stays `None`, so nothing per watt is said of it.

use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq)]
pub struct Chip {
    pub maker: &'static str,
    pub model: &'static str,
    /// gpu, tpu or asic.
    pub kind: &'static str,
    pub year: i32,
    pub process: Option<&'static str>,
    pub transistors_bn: Option<f64>,
    pub memory: &'static str,
    pub memory_gb: f64,
    pub bandwidth_tbs: f64,
    pub bf16_tflops: Option<f64>,
    pub fp8_tflops: Option<f64>,
    pub fp4_tflops: Option<f64>,
    /// The chip's rated power (its TDP), watts.
    pub watts: Option<f64>,
    /// How many chips share one scale-up domain (an NVLink rack, a TPU pod,
    /// an UltraServer).
    pub scale_up: u32,
    pub source: &'static str,
    pub note: &'static str,
}

impl Chip {
    /// The least precision it's rated at, and that compute: FP4 where it
    /// has it, else FP8, else BF16.
    pub fn lowest_precision(&self) -> Option<(&'static str, f64)> {
        self.fp4_tflops.map(|x| ("FP4", x)).or(self.fp8_tflops.map(|x| ("FP8", x))).or(self.bf16_tflops.map(|x| ("BF16", x)))
    }
    /// FP8 TFLOPS a watt (BF16 where it has no FP8 rating and FP8 runs no
    /// faster, as on Gaudi 3, is not assumed).
    pub fn fp8_per_watt(&self) -> Option<f64> { Some(self.fp8_tflops? / self.watts?) }
    pub fn bf16_per_watt(&self) -> Option<f64> { Some(self.bf16_tflops? / self.watts?) }
    pub fn lowest_per_watt(&self) -> Option<f64> { Some(self.lowest_precision()?.1 / self.watts?) }
    /// Memory a kilowatt, GB.
    pub fn memory_per_kw(&self) -> Option<f64> { Some(self.memory_gb / self.watts? * 1000.0) }
    /// Memory bandwidth a kilowatt, TB/s.
    pub fn bandwidth_per_kw(&self) -> Option<f64> { Some(self.bandwidth_tbs / self.watts? * 1000.0) }
    /// FP8 operations a byte of memory traffic (the roofline's ridge): above
    /// it a model is bound by compute, below it by memory, as inference's
    /// decoding mostly is.
    pub fn fp8_per_byte(&self) -> Option<f64> { Some(self.fp8_tflops? / self.bandwidth_tbs) }
    /// Chips a megawatt of chip power (the chips alone: hosts, network and
    /// cooling take more; a facility's PUE more again).
    pub fn chips_per_mw(&self) -> Option<f64> { Some(1e6 / self.watts?) }
    /// FP8 PFLOPS a megawatt of chip power.
    pub fn fp8_pflops_per_mw(&self) -> Option<f64> { Some(self.fp8_tflops? * self.chips_per_mw()? / 1000.0) }
}

fn opt(s: &'static str) -> Option<&'static str> { (!s.is_empty()).then_some(s) }
fn num(s: &str) -> Option<f64> { s.parse().ok() }

/// Every chip in hardware.tsv, oldest first.
pub fn chips() -> &'static [Chip] {
    static CHIPS: OnceLock<Vec<Chip>> = OnceLock::new();
    CHIPS.get_or_init(|| {
        let mut v: Vec<Chip> = include_str!("hardware.tsv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| {
            let f: Vec<&'static str> = l.split('\t').collect();
            let g = |i: usize| f.get(i).copied().unwrap_or("");
            Chip {
                maker: g(0), model: g(1), kind: g(2), year: g(3).parse().expect("year"), process: opt(g(4)), transistors_bn: num(g(5)),
                memory: g(6), memory_gb: num(g(7)).expect("memory"), bandwidth_tbs: num(g(8)).expect("bandwidth"),
                bf16_tflops: num(g(9)), fp8_tflops: num(g(10)), fp4_tflops: num(g(11)), watts: num(g(12)),
                scale_up: g(13).parse().expect("scale_up"), source: g(14), note: g(15),
            }
        }).collect();
        v.sort_by_key(|c| c.year);
        v
    })
}

/// A maker's chips.
pub fn by(maker: &str) -> Vec<&'static Chip> { chips().iter().filter(|c| c.maker == maker).collect() }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_reads() {
        assert!(chips().len() >= 14);
        for c in chips() {
            assert!(!c.source.is_empty(), "{} has no source", c.model);
            assert!(c.bf16_tflops.is_some() || c.fp8_tflops.is_some(), "{} has no compute", c.model);
        }
    }

    /// An H100 does 2.8 FP8 TFLOPS a watt; a GB300 3.6, and 10.7 at FP4:
    /// a watt's compute rose with each generation, most at lower precision.
    #[test]
    fn compute_per_watt() {
        let m = |n: &str| chips().iter().find(|c| c.model == n).unwrap();
        assert!((m("H100 SXM").fp8_per_watt().unwrap() - 2.827).abs() < 0.01);
        assert!((m("GB300 NVL72").lowest_per_watt().unwrap() - 10.71).abs() < 0.01);
        assert!(m("TPU v7 Ironwood").fp8_per_watt().is_none(), "Google states no watts");
        // An H200 is an H100 with more memory: the same compute a watt, more
        // bandwidth, so less compute a byte.
        assert_eq!(m("H100 SXM").fp8_per_watt(), m("H200 SXM").fp8_per_watt());
        assert!(m("H200 SXM").fp8_per_byte().unwrap() < m("H100 SXM").fp8_per_byte().unwrap());
    }
}
