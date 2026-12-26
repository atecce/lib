//! eia861_sales DIR...: every utility's yearly sales to ultimate customers
//! from the EIA-861's Sales_Ult_Cust files (each DIR an unzipped f861YYYY),
//! summed across its states and parts, as CSV on standard output:
//! year,utility,name,ownership,states,service,res_mwh,com_mwh,ind_mwh,
//! trans_mwh,total_mwh,customers,revenue_k. `service` is bundled (the utility
//! supplies and delivers), delivery (it delivers another supplier's power)
//! or energy (a supplier that doesn't deliver): a utility's deliveries are
//! its bundled and delivery rows. Columns found by their headers, so each
//! year's layout reads.
use calamine::{open_workbook_auto, Data, Reader};
use std::collections::{BTreeMap, BTreeSet};

fn num(c: &Data) -> f64 {
    match c { Data::Float(f) => *f, Data::Int(i) => *i as f64, Data::String(s) => s.trim().replace(',', "").parse().unwrap_or(0.0), _ => 0.0 }
}

#[derive(Default)]
struct Sum { name: String, ownership: String, states: BTreeSet<String>, v: [f64; 7] }

fn main() {
    println!("year,utility,name,ownership,states,service,res_mwh,com_mwh,ind_mwh,trans_mwh,total_mwh,customers,revenue_k");
    for dir in std::env::args().skip(1) {
        let year = dir.trim_end_matches('/').rsplit('/').next().unwrap().to_string();
        let path = format!("{dir}/Sales_Ult_Cust_{year}.xlsx");
        let Ok(mut wb) = open_workbook_auto(&path) else { eprintln!("{path}: can't open"); continue };
        let Ok(r) = wb.worksheet_range("States") else { eprintln!("{path}: no States sheet"); continue };
        let mut rows = r.rows();
        let head: Vec<String> = loop {
            let Some(row) = rows.next() else { eprintln!("{path}: no header"); return };
            let cells: Vec<String> = row.iter().map(|c| c.to_string().replace('\n', " ").trim().to_string()).collect();
            if cells.iter().any(|h| h == "Utility Number") { break cells }
        };
        let col = |name: &str| head.iter().position(|h| h.starts_with(name));
        let all = |name: &str| head.iter().enumerate().filter(|(_, h)| h.starts_with(name)).map(|(i, _)| i).collect::<Vec<_>>();
        let (num_c, name_c, state_c, own_c, service_c) = (col("Utility Number").unwrap(), col("Utility Name").unwrap(), col("State").unwrap(), col("Ownership"), col("Service Type"));
        let (mwh, count, dollars) = (all("Megawatthours"), all("Count"), all("Thousand"));
        if mwh.len() < 5 { eprintln!("{path}: {} MWh columns", mwh.len()); continue }
        let mut by: BTreeMap<(String, String), Sum> = BTreeMap::new();
        for row in rows {
            let id = row[num_c].to_string();
            if id.is_empty() || id.parse::<f64>().is_err() { continue }
            let service = service_c.map(|i| row[i].to_string().to_lowercase()).unwrap_or_else(|| "bundled".into());
            let s = by.entry((id, service)).or_default();
            s.name = row[name_c].to_string().replace(',', " ");
            if let Some(i) = own_c { s.ownership = row[i].to_string() }
            s.states.insert(row[state_c].to_string());
            for k in 0..5 { s.v[k] += num(&row[mwh[k]]) }
            s.v[5] += count.get(4).map(|&i| num(&row[i])).unwrap_or(0.0);
            s.v[6] += dollars.get(4).map(|&i| num(&row[i])).unwrap_or(0.0);
        }
        for ((id, service), s) in &by {
            println!("{year},{id},{},{},{},{service},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0},{:.0}", s.name, s.ownership,
                     s.states.iter().cloned().collect::<Vec<_>>().join(" "), s.v[0], s.v[1], s.v[2], s.v[3], s.v[4], s.v[5], s.v[6]);
        }
        eprintln!("{year}: {} utility rows", by.len());
    }
}
