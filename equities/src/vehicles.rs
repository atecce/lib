//! The vehicles that draw on fuel and electricity, make by make and model
//! by model: each one's physical shape as the EPA's certification tests
//! record it (vehicles.tsv, perl/epa_vehicles.pl: weight, horsepower, the
//! road-load force, fuel economy, CO2), and who makes it (automakers.tsv).
//! The automakers' counterpart to equities::hardware: what a vehicle needs
//! of energy, at the wheels, whatever its powertrain.
//!
//! The road load is the physics: the force to hold a speed v (mph) on the
//! flat is a + b·v + c·v² pounds-force, rolling resistance mostly in a and
//! air in c. Times a mile, it's the energy the wheels deliver, the same
//! measure for a gasoline car and an electric one.

use std::sync::OnceLock;

/// Watt-hours in a pound-force over a mile (4.44822 N × 1,609.344 m ÷
/// 3,600 J/Wh).
pub const WH_PER_LBF_MILE: f64 = 4.448_222 * 1_609.344 / 3_600.0;
/// A gallon of gasoline's energy, the EPA's MPGe basis, watt-hours.
pub const WH_PER_GALLON: f64 = 33_705.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Vehicle {
    pub year: i32,
    pub make: &'static str,
    pub model: &'static str,
    /// electric, plug-in, gasoline, diesel, hydrogen, e85.
    pub powertrain: &'static str,
    /// The EPA test vehicles behind it.
    pub tests: u32,
    pub hp: Option<f64>,
    /// Equivalent test weight, pounds.
    pub lbs: Option<f64>,
    /// Road-load coefficients: lbf, lbf/mph, lbf/mph².
    pub a: Option<f64>,
    pub b: Option<f64>,
    pub c: Option<f64>,
    /// Combined city and highway, unadjusted (above the window sticker's);
    /// for hydrogen, miles a kilogram (a kilogram's ~33.3 kWh, near a
    /// gallon's).
    pub mpg: Option<f64>,
    /// Grams of CO2 a mile, combined.
    pub co2: Option<f64>,
    pub drive: &'static str,
    /// The EPA workbook its test vehicles were read from (documents.tsv's
    /// id, archived), and the sheet.
    pub document: &'static str,
    pub sheet: &'static str,
}

impl Vehicle {
    /// The road-load force at `mph`, pounds-force.
    pub fn force(&self, mph: f64) -> Option<f64> { Some(self.a? + self.b? * mph + self.c? * mph * mph) }
    /// The energy at the wheels a mile at a steady `mph`, watt-hours.
    pub fn wheel_wh_per_mile(&self, mph: f64) -> Option<f64> { Some(self.force(mph)? * WH_PER_LBF_MILE) }
    /// The share of the road load that's air at `mph` (c·v² of it).
    pub fn drag_share(&self, mph: f64) -> Option<f64> { Some(self.c? * mph * mph / self.force(mph)?) }
    /// Horsepower a ton (2,000 lbs).
    pub fn hp_per_ton(&self) -> Option<f64> { Some(self.hp? / self.lbs? * 2000.0) }
    /// Fuel's energy a mile on the combined cycle, watt-hours (for the
    /// fuels; an electric vehicle's is the window sticker's, not here).
    pub fn fuel_wh_per_mile(&self) -> Option<f64> { Some(WH_PER_GALLON / self.mpg?) }
    pub fn electric(&self) -> bool { self.powertrain == "electric" }
    /// Who makes it.
    pub fn maker(&self) -> Option<&'static Automaker> { automakers().iter().find(|m| m.make == self.make) }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Automaker {
    pub make: &'static str,
    pub parent: &'static str,
    /// A US ticker where there's one, its home exchange's otherwise.
    pub listing: Option<&'static str>,
    pub home: &'static str,
}

fn num(s: &str) -> Option<f64> { s.parse().ok() }

/// Every row of vehicles.tsv.
pub fn vehicles() -> &'static [Vehicle] {
    static V: OnceLock<Vec<Vehicle>> = OnceLock::new();
    V.get_or_init(|| include_str!("vehicles.tsv").lines().skip(1).filter(|l| !l.trim().is_empty()).map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        let g = |i: usize| f.get(i).copied().unwrap_or("");
        Vehicle {
            year: g(0).parse().expect("year"), make: g(1), model: g(2), powertrain: g(3), tests: g(4).parse().unwrap_or(1),
            hp: num(g(5)), lbs: num(g(6)), a: num(g(7)), b: num(g(8)), c: num(g(9)), mpg: num(g(10)), co2: num(g(11)), drive: g(12),
            document: g(13), sheet: g(14),
        }
    }).collect())
}

/// Every make and its parent.
pub fn automakers() -> &'static [Automaker] {
    static M: OnceLock<Vec<Automaker>> = OnceLock::new();
    M.get_or_init(|| include_str!("automakers.tsv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| {
        let f: Vec<&'static str> = l.split('\t').collect();
        Automaker { make: f[0], parent: f[1], listing: f.get(2).copied().filter(|s| !s.is_empty()), home: f.get(3).copied().unwrap_or("") }
    }).collect())
}

/// A parent's lineup in a model year, summed up.
#[derive(Clone, Debug, PartialEq)]
pub struct Lineup {
    pub parent: &'static str,
    pub listing: Option<&'static str>,
    pub home: &'static str,
    pub makes: Vec<&'static str>,
    pub models: usize,
    /// Models by powertrain: electric, plug-in, the fuels.
    pub electric: usize,
    pub plug_in: usize,
    /// Medians over its models.
    pub lbs: Option<f64>,
    pub hp: Option<f64>,
    pub wheel_wh_per_mile_65: Option<f64>,
    pub electric_wheel_wh_per_mile_65: Option<f64>,
    pub mpg: Option<f64>,
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() { return None }
    v.sort_by(f64::total_cmp);
    let n = v.len();
    Some(if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 })
}

/// Each parent's lineup in `year`, the most models first.
pub fn lineups(year: i32) -> Vec<Lineup> {
    let mut parents: Vec<&Automaker> = Vec::new();
    for m in automakers() { if !parents.iter().any(|p| p.parent == m.parent) { parents.push(m) } }
    let mut out: Vec<Lineup> = parents.into_iter().filter_map(|p| {
        let makes: Vec<&'static str> = automakers().iter().filter(|m| m.parent == p.parent).map(|m| m.make).collect();
        let v: Vec<&Vehicle> = vehicles().iter().filter(|v| v.year == year && makes.contains(&v.make)).collect();
        if v.is_empty() { return None }
        Some(Lineup {
            parent: p.parent, listing: p.listing, home: p.home, makes, models: v.len(),
            electric: v.iter().filter(|v| v.electric()).count(), plug_in: v.iter().filter(|v| v.powertrain == "plug-in").count(),
            lbs: median(v.iter().filter_map(|v| v.lbs).collect()), hp: median(v.iter().filter_map(|v| v.hp).collect()),
            wheel_wh_per_mile_65: median(v.iter().filter_map(|v| v.wheel_wh_per_mile(65.0)).collect()),
            electric_wheel_wh_per_mile_65: median(v.iter().filter(|v| v.electric()).filter_map(|v| v.wheel_wh_per_mile(65.0)).collect()),
            mpg: median(v.iter().filter(|v| v.powertrain == "gasoline").filter_map(|v| v.mpg).collect()),
        })
    }).collect();
    out.sort_by(|a, b| b.models.cmp(&a.models));
    out
}

/// A name's words, uppercase, letters and digits only ("Mach-E" is MACHE,
/// "F-150" F150).
fn words(s: &str) -> Vec<String> {
    s.split(|c: char| c.is_whitespace() || c == '/' || c == '(').map(|w| w.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase()).filter(|w| !w.is_empty()).collect()
}

/// The EPA's models a sales nameplate counts, in `parent`'s `year`: those
/// whose name begins with the nameplate's words (light duty's LD and a
/// parenthesis dropped; "Model 3/Y" either; "F-Series", its Super Duty too, the
/// F-150), an electric nameplate only electric models and the rest none.
pub fn models_of(parent: &str, nameplate: &str, year: i32) -> Vec<&'static Vehicle> {
    let base = nameplate.split('(').next().unwrap_or(nameplate);
    let alternatives: Vec<Vec<String>> = match base.trim() {
        "F-Series" => vec![words("F150")],
        b if b.contains('/') && b.starts_with("Model ") => b.trim_start_matches("Model ").split('/').map(|x| words(&format!("Model {x}"))).collect(),
        b => vec![words(b).into_iter().filter(|w| w != "LD").collect()],
    };
    // Heavy and medium duty (HD, MD, Super Duty) are exempt from the EPA's
    // fuel economy tests: none of its models stand for them.
    if words(base).iter().any(|w| w == "HD" || w == "MD") || base.contains("Super Duty") { return Vec::new() }
    let ev_plate = words(base).iter().any(|w| w == "EV" || w == "IQ");
    vehicles().iter().filter(|v| v.year == year && v.maker().map(|m| m.parent) == Some(parent)).filter(|v| {
        // The EPA's file writes some models with their make first ("FORD
        // MAVERICK AWD") and spells one as it likes ("Maverik FWD").
        let mut w = words(v.model);
        if w.first().is_some_and(|x| *x == v.make.to_uppercase()) { w.remove(0); }
        for x in w.iter_mut() { if x == "MAVERIK" { *x = "MAVERICK".into() } }
        let named = alternatives.iter().any(|a| !a.is_empty() && w.len() >= a.len() && w[..a.len()] == a[..]);
        named && (ev_plate || !w.iter().any(|x| x == "EV"))
    }).collect()
}

/// A maker's sold fleet by its vehicles' physics: units sold by nameplate
/// weighted by each nameplate's median energy at the wheels a mile at 65
/// mph (its EPA models), over the units whose nameplate matches models.
#[derive(Clone, Debug, PartialEq)]
pub struct Fleet {
    pub units: u64,
    /// The units whose nameplate found EPA models.
    pub matched: u64,
    pub wheel_wh_per_mile_65: Option<f64>,
    /// The matched units' share that's electric.
    pub electric_share: Option<f64>,
    /// Each nameplate: units, its models' median wheel energy, electric.
    pub nameplates: Vec<(String, u64, Option<f64>, bool)>,
}

pub fn fleet(parent: &str, year: i32, sold: &[(&str, u64)]) -> Fleet {
    let mut f = Fleet { units: 0, matched: 0, wheel_wh_per_mile_65: None, electric_share: None, nameplates: Vec::new() };
    let (mut energy, mut electric) = (0.0, 0u64);
    for &(name, units) in sold {
        f.units += units;
        let models = models_of(parent, name, year);
        let wh = median(models.iter().filter_map(|v| v.wheel_wh_per_mile(65.0)).collect());
        let is_ev = !models.is_empty() && models.iter().all(|v| v.electric());
        if let Some(wh) = wh { f.matched += units; energy += wh * units as f64; if is_ev { electric += units } }
        f.nameplates.push((name.to_string(), units, wh, is_ev));
    }
    if f.matched > 0 { f.wheel_wh_per_mile_65 = Some(energy / f.matched as f64); f.electric_share = Some(electric as f64 / f.matched as f64) }
    f.nameplates.sort_by(|a, b| b.1.cmp(&a.1));
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every row read from an archived EPA workbook (documents.tsv).
    #[test]
    fn every_row_names_its_workbook() {
        let documents: Vec<&str> = include_str!("documents.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').next()).collect();
        for v in vehicles() {
            assert!(!v.sheet.is_empty(), "{} {}: no sheet", v.make, v.model);
            for d in v.document.split(' ') { assert!(documents.contains(&d), "{} {}: {d:?} isn't in documents.tsv", v.make, v.model) }
        }
    }

    /// Every make's parent quoted from a document the parent published
    /// (automakers_evidence.tsv; perl/provenance-check.pl checks the quotes).
    #[test]
    fn every_parent_has_evidence() {
        let evidenced: Vec<&str> = include_str!("automakers_evidence.tsv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .filter_map(|l| { let f: Vec<&str> = l.split('\t').collect(); (f[0] == "automakers" && f[2] == "parent").then_some(f[1]) }).collect();
        for l in include_str!("automakers.tsv").lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let make = l.split('\t').next().unwrap();
            assert!(evidenced.contains(&make), "{make}: its parent has no evidence");
        }
    }

    #[test]
    fn every_make_has_a_parent() {
        assert!(vehicles().len() > 1000);
        let orphans: Vec<&str> = vehicles().iter().filter(|v| v.maker().is_none()).map(|v| v.make).collect();
        assert!(orphans.is_empty(), "makes with no parent in automakers.tsv: {orphans:?}");
    }

    /// The physics: a Model Y holding 65 mph needs about 140 lbf, ~280 Wh
    /// a mile at the wheels, over half of it air; a Raptor R needs twice
    /// the wheel energy.
    #[test]
    fn road_load() {
        let find = |make: &str, model: &str| vehicles().iter().find(|v| v.year == 2026 && v.make == make && v.model == model).unwrap();
        let y = find("Tesla", "Model Y Long Range AWD");
        let wh = y.wheel_wh_per_mile(65.0).unwrap();
        assert!((200.0..350.0).contains(&wh), "{wh}");
        assert!(y.drag_share(65.0).unwrap() > 0.5);
        let raptor = find("Ford", "F150 Raptor R");
        assert!(raptor.wheel_wh_per_mile(65.0).unwrap() > 1.8 * wh);
        assert!(raptor.fuel_wh_per_mile().unwrap() > 2000.0, "15 mpg is 2.2 kWh of gasoline a mile");
    }

    /// GM's third quarter of 2026 as sold: its trucks outweigh its lineup,
    /// so the sold fleet needs more at the wheels than the median model.
    #[test]
    fn gm_sold_fleet() {
        let sold: Vec<(&str, u64)> = crate::sources::model_sales::by("GM").into_iter()
            .filter(|s| (s.year, s.quarter, s.scope) == (2026, 3, "quarter")).map(|s| (s.nameplate, s.units)).collect();
        let f = fleet("General Motors", 2026, &sold);
        assert!(f.matched as f64 > 0.8 * f.units as f64, "{f:?}");
        let lineup = lineups(2026).into_iter().find(|l| l.parent == "General Motors").unwrap();
        assert!(f.wheel_wh_per_mile_65.unwrap() > lineup.wheel_wh_per_mile_65.unwrap());
        assert!(models_of("General Motors", "Equinox", 2026).iter().all(|v| !v.electric()));
        assert!(models_of("General Motors", "Silverado HD", 2026).is_empty());
    }
    #[test]
    fn lineups_by_parent() {
        let l = lineups(2026);
        let gm = l.iter().find(|x| x.parent == "General Motors").unwrap();
        assert!(gm.makes.contains(&"Chevrolet") && gm.models > 50);
        assert!(l.iter().any(|x| x.parent == "Toyota" && x.listing == Some("TM")));
    }
}
