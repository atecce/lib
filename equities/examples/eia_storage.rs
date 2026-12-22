//! eia_storage FILE.xlsx: the EIA-860M inventory's batteries (Technology
//! "Batteries"), operating and planned: by owner, MW and MWh, largest first;
//! and the total by year in service.
use calamine::{open_workbook_auto, Data, Reader};
use std::collections::BTreeMap;

fn num(c: &Data) -> f64 { match c { Data::Float(f) => *f, Data::Int(i) => *i as f64, Data::String(s) => s.trim().parse().unwrap_or(0.0), _ => 0.0 } }

fn main() {
    let path = std::env::args().nth(1).expect("usage: eia_storage FILE.xlsx");
    let mut wb = open_workbook_auto(&path).expect("open");
    for sheet in ["Operating", "Planned"] {
        let r = wb.worksheet_range(sheet).expect("sheet");
        let mut rows = r.rows();
        // The header: the first row naming "Entity Name" (a title row may precede it).
        let head: Vec<String> = loop {
            let row: Vec<String> = rows.next().expect("no header").iter().map(|c| c.to_string().trim().to_string()).collect();
            if row.iter().any(|h| h == "Entity Name") { break row }
        };
        let col = |name: &str| head.iter().position(|h| h.starts_with(name));
        let (owner, tech, mw, mwh, year) = (col("Entity Name").unwrap(), col("Technology").unwrap(), col("Nameplate Capacity (MW)").unwrap(),
                                             col("Nameplate Energy Capacity (MWh)"), col("Operating Year").or(col("Planned Operation Year")).unwrap());
        let mut by_owner: BTreeMap<String, (f64, f64, u32)> = BTreeMap::new();
        let mut by_year: BTreeMap<i64, f64> = BTreeMap::new();
        let (mut tmw, mut tmwh) = (0.0, 0.0);
        for row in rows {
            if row[tech].to_string() != "Batteries" { continue }
            let (m, e) = (num(&row[mw]), mwh.map(|i| num(&row[i])).unwrap_or(0.0));
            let o = by_owner.entry(row[owner].to_string()).or_default();
            o.0 += m; o.1 += e; o.2 += 1;
            *by_year.entry(num(&row[year]) as i64).or_default() += m;
            tmw += m; tmwh += e;
        }
        println!("== {sheet}: {:.0} MW, {:.0} MWh, {} owners", tmw, tmwh, by_owner.len());
        let mut v: Vec<_> = by_owner.into_iter().collect();
        v.sort_by(|a, b| b.1.0.partial_cmp(&a.1.0).unwrap());
        for (o, (m, e, n)) in v.iter().take(25) { println!("  {:>7.0} MW {:>8.0} MWh {:>3} units  {}", m, e, n, o) }
        println!("  by year: {}", by_year.iter().filter(|(y, _)| **y >= 2015).map(|(y, m)| format!("{y} {:.0}", m)).collect::<Vec<_>>().join(", "));
    }
}
