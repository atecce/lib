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
    /// an UltraServer); 0 where its maker states none.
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
    /// TFLOPS a watt at the least precision both a chip and its forebears
    /// can be measured at: FP8 where it has it, else BF16 (FP16 on a V100),
    /// for the generational trend.
    pub fn fp8_or_bf16_per_watt(&self) -> Option<f64> { self.fp8_per_watt().or(self.bf16_per_watt()) }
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
        // Oldest first, then by maker and model: not the file's order (sorted by
        // maker and model, datafiles-check.pl).
        v.sort_by(|a, b| (a.year, a.maker, a.model).cmp(&(b.year, b.maker, b.model)));
        v
    })
}

/// A maker's chips.
pub fn by(maker: &str) -> Vec<&'static Chip> { chips().iter().filter(|c| c.maker == maker).collect() }

/// A system the chips come in (systems.tsv): a server, a rack, a pod, and
/// its whole power as published, so what a megawatt buys counts the CPUs,
/// networking, cooling and power conversion beside the chips.
#[derive(Clone, Debug, PartialEq)]
pub struct System {
    pub maker: &'static str,
    pub name: &'static str,
    /// hardware.tsv's model.
    pub chip_model: &'static str,
    pub chips: u32,
    pub year: i32,
    /// The whole system's power, kW: `None` where unpublished.
    pub kw: Option<f64>,
    pub source: &'static str,
    pub note: &'static str,
}

impl System {
    pub fn chip(&self) -> &'static Chip { chips().iter().find(|c| c.model == self.chip_model).expect("systems.tsv names a chip hardware.tsv has") }
    /// Its chips' memory, TB.
    pub fn memory_tb(&self) -> f64 { self.chip().memory_gb * self.chips as f64 / 1000.0 }
    /// Its chips' dense FP8 compute, PFLOPS.
    pub fn fp8_pflops(&self) -> Option<f64> { Some(self.chip().fp8_tflops? * self.chips as f64 / 1000.0) }
    /// Chips a megawatt of system power.
    pub fn chips_per_mw(&self) -> Option<f64> { Some(self.chips as f64 / self.kw? * 1000.0) }
    /// FP8 PFLOPS a megawatt of system power (the chip's own,
    /// Chip::fp8_pflops_per_mw, counts the chips alone).
    pub fn fp8_pflops_per_mw(&self) -> Option<f64> { Some(self.fp8_pflops()? / self.kw? * 1000.0) }
    /// The system's watts for each watt of its chips: what the rest of it
    /// (CPUs, network, cooling, conversion) adds.
    pub fn overhead(&self) -> Option<f64> { Some(self.kw? * 1000.0 / (self.chip().watts? * self.chips as f64)) }
}

/// Every system in systems.tsv, oldest first.
pub fn systems() -> &'static [System] {
    static SYSTEMS: OnceLock<Vec<System>> = OnceLock::new();
    SYSTEMS.get_or_init(|| {
        let mut v: Vec<System> = include_str!("systems.tsv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| {
            let f: Vec<&'static str> = l.split('\t').collect();
            let g = |i: usize| f.get(i).copied().unwrap_or("");
            System { maker: g(0), name: g(1), chip_model: g(2), chips: g(3).parse().expect("chips"), year: g(4).parse().expect("year"),
                     kw: num(g(5)), source: g(6), note: g(7) }
        }).collect();
        v.sort_by(|a, b| (a.year, a.maker, a.name).cmp(&(b.year, b.maker, b.name)));
        v
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every figure has a row in hardware_evidence.tsv: the document it's
    /// quoted from (perl/provenance-check.pl checks the quotes themselves,
    /// against the archived documents).
    #[test]
    fn every_figure_has_evidence() {
        let evidence: std::collections::HashSet<(&str, &str, &str)> = include_str!("hardware_evidence.tsv").lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f[0], f[1], f[2]) }).collect();
        let has = |table: &str, key: &str, field: &str| evidence.contains(&(table, key, field));
        for c in chips() {
            let key = format!("{} / {}", c.maker, c.model);
            let figures = [("transistors_bn", c.transistors_bn), ("memory_gb", Some(c.memory_gb)), ("bandwidth_tbs", Some(c.bandwidth_tbs)),
                           ("bf16_tflops", c.bf16_tflops), ("fp8_tflops", c.fp8_tflops), ("fp4_tflops", c.fp4_tflops), ("watts", c.watts),
                           ("scale_up", (c.scale_up > 0).then_some(c.scale_up as f64))];
            for (field, v) in figures {
                if v.is_some() { assert!(has("hardware", &key, field), "{key} {field}: no evidence") }
            }
        }
        for s in systems() {
            let key = format!("{} / {}", s.maker, s.name);
            assert!(has("systems", &key, "chips"), "{key} chips: no evidence");
            if s.kw.is_some() { assert!(has("systems", &key, "kw"), "{key} kw: no evidence") }
        }
    }

    #[test]
    fn every_row_reads() {
        assert!(chips().len() >= 21);
        for c in chips() {
            assert!(!c.source.is_empty(), "{} has no source", c.model);
            assert!(c.bf16_tflops.is_some() || c.fp8_tflops.is_some(), "{} has no compute", c.model);
        }
    }

    /// A watt's compute, generation by generation at the least precision
    /// each runs: a V100's 0.42 TFLOPS (FP16), an A100's 0.78 (BF16), an
    /// H100's 2.83 and a B200's 4.50 (FP8).
    #[test]
    fn generations() {
        let w = |n: &str| chips().iter().find(|c| c.model == n).unwrap().fp8_or_bf16_per_watt().unwrap();
        let line = ["V100 SXM2", "A100 SXM 80GB", "H100 SXM", "B200 HGX"].map(w);
        assert!(line.windows(2).all(|p| p[1] > p[0]), "{line:?}");
        assert!((line[0] - 0.4167).abs() < 0.001 && (line[3] - 4.5).abs() < 0.001);
        assert!(line[3] / line[0] > 10.0, "a watt does ten times the arithmetic it did in 2017");
    }

    /// A GB200 NVL72 rack: 360 FP8 PFLOPS on 120 kW, 3,000 PFLOPS a
    /// megawatt, against 4,167 counting its GPUs alone: the rack draws
    /// 1.39 W for each GPU watt.
    #[test]
    fn system_against_chip() {
        let s = systems().iter().find(|s| s.name == "GB200 NVL72").unwrap();
        let system = s.fp8_pflops_per_mw().unwrap();
        let chip = s.chip().fp8_pflops_per_mw().unwrap();
        assert!((system - 3000.0).abs() < 1.0, "{system}");
        assert!(system < chip);
        assert!((s.overhead().unwrap() - 1.3889).abs() < 0.001);
        assert!(systems().iter().all(|s| s.chips > 0 && !s.source.is_empty()));
        assert!(systems().iter().find(|s| s.name == "Trn3 UltraServer").unwrap().kw.is_none(), "AWS states no power");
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
