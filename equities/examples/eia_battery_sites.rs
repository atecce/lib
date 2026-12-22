//! eia_battery_sites FILE.xlsx MIN-MW: the EIA-860M inventory's operating
//! battery plants of at least MIN-MW (its units summed by plant), as Rust
//! for src/sources/grid_sites_eia.rs: name, owner, state, MW, MWh, place.
use calamine::{open_workbook_auto, Data, Reader};
use std::collections::BTreeMap;

fn num(c: &Data) -> f64 { match c { Data::Float(f) => *f, Data::Int(i) => *i as f64, Data::String(s) => s.trim().parse().unwrap_or(0.0), _ => 0.0 } }

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let min: f64 = args[2].parse().unwrap();
    let mut wb = open_workbook_auto(&args[1]).expect("open");
    let r = wb.worksheet_range("Operating").expect("sheet");
    let mut rows = r.rows();
    let head: Vec<String> = loop {
        let row: Vec<String> = rows.next().expect("no header").iter().map(|c| c.to_string().trim().to_string()).collect();
        if row.iter().any(|h| h == "Entity Name") { break row }
    };
    let col = |n: &str| head.iter().position(|h| h.starts_with(n)).unwrap_or_else(|| panic!("no {n}"));
    let (owner, plant_id, plant, state, mw, mwh, tech, lat, lon) = (col("Entity Name"), col("Plant ID"), col("Plant Name"), col("Plant State"),
        col("Nameplate Capacity (MW)"), col("Nameplate Energy Capacity (MWh)"), col("Technology"), col("Latitude"), col("Longitude"));
    // plant id -> (name, owner, state, mw, mwh, lat, lon)
    let mut by: BTreeMap<String, (String, String, String, f64, f64, f64, f64)> = BTreeMap::new();
    for row in rows {
        if row[tech].to_string() != "Batteries" { continue }
        let e = by.entry(row[plant_id].to_string()).or_insert_with(|| (row[plant].to_string(), row[owner].to_string(), row[state].to_string(), 0.0, 0.0, num(&row[lat]), num(&row[lon])));
        e.3 += num(&row[mw]); e.4 += num(&row[mwh]);
    }
    let mut v: Vec<_> = by.into_values().filter(|p| p.3 >= min && p.5 != 0.0).collect();
    v.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    println!("//! The EIA-860M inventory's largest operating battery plants (at least {min} MW).\n//! Generated: regenerate rather than edit (examples/eia_battery_sites.rs).\n");
    println!("use super::grid::{{Site, SiteKind}};\n\n/// Largest first.\npub static BATTERIES: &[Site] = &[");
    let esc = |s: &str| s.replace('\\', "").replace('"', "'");
    for p in &v {
        println!("    Site {{ name: \"{}\", owner: \"{}\", ticker: None, kind: SiteKind::Battery, region: \"{}\", country: \"US\", lat: {:.4}, lon: {:.4}, mw: {:.1}, mwh: Some({:.1}), source: \"EIA-860M, November 2026\" }},",
                 esc(&p.0), esc(&p.1), p.2, p.5, p.6, p.3, p.4);
    }
    println!("];");
    eprintln!("{} plants", v.len());
}
