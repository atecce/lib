//! Each accelerator's shape and what it does a watt, and the systems they
//! come in (equities::hardware).
fn main() {
    let f = |x: Option<f64>, p: usize| x.map(|v| format!("{v:.p$}")).unwrap_or_else(|| "—".into());
    println!("{:<9} {:<17} {:>4} {:>5} {:>6} {:>6} {:>6} {:>6} {:>5} {:>7} {:>7} {:>6} {:>6} {:>7}",
             "maker", "model", "year", "GB", "TB/s", "BF16", "FP8", "FP4", "W", "8|16/W", "low/W", "GB/kW", "FP8/B", "PF/MW");
    for c in equities::hardware::chips() {
        println!("{:<9} {:<17} {:>4} {:>5} {:>6} {:>6} {:>6} {:>6} {:>5} {:>7} {:>7} {:>6} {:>6} {:>7}",
                 c.maker, c.model, c.year, c.memory_gb, c.bandwidth_tbs, f(c.bf16_tflops, 0), f(c.fp8_tflops, 0), f(c.fp4_tflops, 0), f(c.watts, 0),
                 f(c.fp8_or_bf16_per_watt(), 2), f(c.lowest_per_watt(), 2), f(c.memory_per_kw(), 0), f(c.fp8_per_byte(), 0), f(c.fp8_pflops_per_mw(), 0));
    }
    println!("\n{:<26} {:>5} {:>4} {:>8} {:>8} {:>9} {:>11} {:>10} {:>8}", "system", "chips", "year", "kW", "TB", "FP8 PF", "PF/MW sys", "PF/MW chip", "W/chip W");
    for s in equities::hardware::systems() {
        println!("{:<26} {:>5} {:>4} {:>8} {:>8.1} {:>9} {:>11} {:>10} {:>8}", s.name, s.chips, s.year, f(s.kw, 1), s.memory_tb(), f(s.fp8_pflops(), 1),
                 f(s.fp8_pflops_per_mw(), 0), f(s.chip().fp8_pflops_per_mw(), 0), f(s.overhead(), 2));
    }
}
