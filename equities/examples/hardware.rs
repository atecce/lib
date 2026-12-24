//! Each accelerator's shape and what it does a watt (equities::hardware).
fn main() {
    let f = |x: Option<f64>, p: usize| x.map(|v| format!("{v:.p$}")).unwrap_or_else(|| "—".into());
    println!("{:<8} {:<17} {:>4} {:>5} {:>5} {:>6} {:>6} {:>6} {:>5} {:>7} {:>7} {:>6} {:>6} {:>7}",
             "maker", "model", "year", "GB", "TB/s", "BF16", "FP8", "FP4", "W", "FP8/W", "low/W", "GB/kW", "FP8/B", "PF/MW");
    for c in equities::hardware::chips() {
        println!("{:<8} {:<17} {:>4} {:>5} {:>5} {:>6} {:>6} {:>6} {:>5} {:>7} {:>7} {:>6} {:>6} {:>7}",
                 c.maker, c.model, c.year, c.memory_gb, c.bandwidth_tbs, f(c.bf16_tflops, 0), f(c.fp8_tflops, 0), f(c.fp4_tflops, 0), f(c.watts, 0),
                 f(c.fp8_per_watt(), 2), f(c.lowest_per_watt(), 2), f(c.memory_per_kw(), 0), f(c.fp8_per_byte(), 0), f(c.fp8_pflops_per_mw(), 0));
    }
}
