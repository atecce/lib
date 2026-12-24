//! The period of production, measured where a company states each stage:
//! CoreWeave's quarters (companies::crwv::economics). Böhm-Bawerk's
//! roundaboutness (Produktionsumweg): capital is production carried out
//! over time, and its period is the lag between the committing and the
//! output. Here, three stages, each a lag in quarters:
//!
//! 1. contract to energize: how long until active power reaches a level
//!    once contracted (the first quarter active ≥ that contracted level);
//! 2. capex to megawatts: the lag k at which megawatts added per dollar of
//!    capex k quarters before is steadiest (least relative spread);
//! 3. megawatts to revenue: the lag k at which revenue per active megawatt
//!    k quarters before is steadiest.
//!
//! Seven quarters of power: a measurement of this structure, not a law.

fn main() {
    let q = equities::companies::crwv::economics::quarters();
    let with_mw: Vec<_> = q.iter().filter(|x| x.active_mw.is_some()).collect();
    println!("quarter      capex$bn  active MW  contracted MW  revenue$bn");
    for x in &with_mw {
        println!("{}  {:>8.1}  {:>9.0}  {:>13}  {:>10.2}", x.end, x.capex.unwrap_or(f64::NAN) / 1e9, x.active_mw.unwrap(),
                 x.contracted_mw.map_or("–".into(), |c| format!("{c:.0}")), x.revenue / 1e9);
    }

    // 1. Contract to energize.
    println!("\ncontract to energize:");
    let mut lags = Vec::new();
    for (i, x) in with_mw.iter().enumerate() {
        let Some(c) = x.contracted_mw else { continue };
        match with_mw[i..].iter().position(|y| y.active_mw.unwrap() >= c) {
            Some(k) => { println!("  {} contracted {:.0} MW: active reached it {k} quarters later ({})", x.end, c, with_mw[i + k].end); lags.push(k) }
            None => println!("  {} contracted {:.0} MW: not yet active (latest {:.0} MW)", x.end, c, with_mw.last().unwrap().active_mw.unwrap()),
        }
    }

    // A ratio's relative spread over the quarters: its standard deviation
    // over its mean.
    let spread = |v: &[f64]| {
        if v.len() < 3 { return f64::NAN }
        let m = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / v.len() as f64).sqrt() / m.abs()
    };

    // 2. Capex to megawatts: megawatts added in quarter t per dollar of
    // capex in t-k.
    println!("\ncapex to megawatts added (MW per $bn of capex k quarters before; spread = sd/mean):");
    for k in 0..=3 {
        let v: Vec<f64> = (1..with_mw.len()).filter_map(|t| {
            let added = with_mw[t].active_mw? - with_mw[t - 1].active_mw?;
            let i = q.iter().position(|y| y.end == with_mw[t].end)?;
            let capex = q.get(i.checked_sub(k)?)?.capex?;
            Some(added / (capex / 1e9))
        }).collect();
        println!("  k={k}: {:?}  spread {:.2}", v.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>(), spread(&v));
    }

    // 3. Megawatts to revenue: a quarter's revenue (a year's rate) per
    // megawatt active k quarters before.
    println!("\nactive megawatts to revenue ($m a year per MW active k quarters before):");
    for k in 0..=2 {
        let v: Vec<f64> = (k..with_mw.len()).filter_map(|t| Some(with_mw[t].revenue * 4.0 / with_mw[t - k].active_mw? / 1e6)).collect();
        println!("  k={k}: {:?}  spread {:.2}", v.iter().map(|x| (x * 10.0).round() / 10.0).collect::<Vec<_>>(), spread(&v));
    }
}
