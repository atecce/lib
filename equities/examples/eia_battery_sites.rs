//! eia_battery_sites FILE.xlsx MIN-MW [PROJECTS.csv COMMIT]: the EIA-860M
//! inventory's operating battery plants of at least MIN-MW (its units summed
//! by plant), as Rust for src/sources/grid_sites_eia.rs: name, owner, state,
//! MW, MWh, place. With the tesla-megapack-tracker's projects.csv (MIT,
//! Lorenz Gruber; COMMIT the one read), each plant's supplier where the
//! tracker names one, joined on the EIA plant ID (its external_id).
use calamine::{open_workbook_auto, Data, Reader};
use std::collections::{BTreeMap, HashMap};

fn num(c: &Data) -> f64 { match c { Data::Float(f) => *f, Data::Int(i) => *i as f64, Data::String(s) => s.trim().parse().unwrap_or(0.0), _ => 0.0 } }

/// A CSV line's fields: quoted ones may hold commas and doubled quotes
/// (the tracker's have no newlines inside).
fn fields(line: &str) -> Vec<String> {
    let (mut out, mut cur, mut quoted, mut it) = (vec![], String::new(), false, line.chars().peekable());
    while let Some(c) = it.next() {
        match (c, quoted) {
            ('"', true) if it.peek() == Some(&'"') => { cur.push('"'); it.next(); }
            ('"', _) => quoted = !quoted,
            (',', false) => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// The tracker's US plants with a manufacturer, by EIA plant ID: (supplier
/// as named, with the product where given; its first link).
fn tracked(path: &str) -> HashMap<String, (String, String)> {
    let text = std::fs::read_to_string(path).expect("projects.csv");
    let mut lines = text.lines();
    let head = fields(lines.next().expect("header"));
    let col = |n: &str| head.iter().position(|h| h == n).unwrap_or_else(|| panic!("no {n}"));
    let (id, country, maker, kind, site, l1) = (col("external_id"), col("country"), col("manufacturer"), col("type"), col("project_website"), col("link1"));
    let mut by = HashMap::new();
    for l in lines {
        let f = fields(l);
        if f.len() <= l1 || f[country] != "usa" || f[maker].trim().is_empty() || f[id].trim().is_empty() { continue }
        let m = f[maker].trim();
        let mut name = if m.chars().all(|c| c.is_lowercase()) { m[..1].to_uppercase() + &m[1..] } else { m.to_string() };
        if !f[kind].trim().is_empty() {
            let k = f[kind].trim();
            name += &format!(" ({})", if k.starts_with("mega") || k.starts_with("power") { k[..1].to_uppercase() + &k[1..] } else { k.to_string() });
        }
        let link = [&f[l1], &f[site]].into_iter().find(|s| !s.is_empty()).cloned().unwrap_or_default();
        by.entry(f[id].trim().to_string()).or_insert((name, link));
    }
    by
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let min: f64 = args[2].parse().unwrap();
    let suppliers = args.get(3).map(|p| tracked(p)).unwrap_or_default();
    let commit = args.get(4).map(|c| &c[..c.len().min(7)]).unwrap_or("");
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
    // plant id -> (name, owner, state, mw, mwh, lat, lon, id)
    let mut by: BTreeMap<String, (String, String, String, f64, f64, f64, f64, String)> = BTreeMap::new();
    for row in rows {
        if row[tech].to_string() != "Batteries" { continue }
        let id = num(&row[plant_id]).to_string();
        let e = by.entry(id.clone()).or_insert_with(|| (row[plant].to_string(), row[owner].to_string(), row[state].to_string(), 0.0, 0.0, num(&row[lat]), num(&row[lon]), id));
        e.3 += num(&row[mw]); e.4 += num(&row[mwh]);
    }
    let mut v: Vec<_> = by.into_values().filter(|p| p.3 >= min && p.5 != 0.0).collect();
    v.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap());
    println!("//! The EIA-860M inventory's largest operating battery plants (at least {min} MW),\n//! and their suppliers where the tesla-megapack-tracker names them.\n//! Generated: regenerate rather than edit (examples/eia_battery_sites.rs).\n");
    println!("use super::grid::{{Site, SiteKind, Vendor}};\n\n/// Largest first.\npub static BATTERIES: &[Site] = &[");
    let esc = |s: &str| s.replace('\\', "").replace('"', "'");
    for p in &v {
        println!("    Site {{ name: \"{}\", owner: \"{}\", ticker: None, kind: SiteKind::Battery, region: \"{}\", country: \"US\", lat: {:.4}, lon: {:.4}, mw: {:.1}, mwh: Some({:.1}), source: \"EIA-860M, November 2026\" }},",
                 esc(&p.0), esc(&p.1), p.2, p.5, p.6, p.3, p.4);
    }
    println!("];\n");
    println!("/// Suppliers from github.com/lorenz-g/tesla-megapack-tracker (MIT License,\n/// Copyright (c) 2021 Lorenz Gruber), commit {commit}: its projects.csv, joined on\n/// the EIA plant ID. Each source is the tracker's first link for the plant.\npub static TRACKED_VENDORS: &[Vendor] = &[");
    let mut n = 0;
    for p in &v {
        if let Some((name, link)) = suppliers.get(&p.7) {
            println!("    Vendor {{ plant: \"{}\", vendor: \"{}\", source: \"tesla-megapack-tracker (MIT, Lorenz Gruber), EIA plant {}: {}\" }},", esc(&p.0), esc(name), p.7, esc(link));
            n += 1;
        }
    }
    println!("];");
    eprintln!("{} plants, {n} with a tracked supplier", v.len());
}
