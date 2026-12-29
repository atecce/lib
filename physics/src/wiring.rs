//! A building's branch circuits as arithmetic: a run's resistance and the
//! voltage it drops under a load, a circuit's load against its breaker
//! and its conductor's ampacity, and the magnetic field beside a cable at
//! the mains frequency. For modelling and seeing a house's wiring; the work
//! on it (opening a panel, running or replacing cable) is a licensed
//! electrician's, under the local code (in the US, NFPA 70, the National
//! Electrical Code). Nothing here instructs live work.
//!
//! Lengths in metres, resistance per length in ohms a metre, currents in
//! amperes, power in watts, fields in teslas (RMS where the current is).

use std::f64::consts::PI;

use crate::em::MU_0;

/// A run's resistance, out and back (ohms): a branch circuit's current
/// goes out on the hot conductor and returns on the neutral, so a cable
/// `length` metres long puts twice that of conductor in the loop.
pub fn loop_resistance(ohms_per_metre: f64, length: f64) -> f64 { 2.0 * ohms_per_metre * length }

/// The voltage dropped along a run (volts) carrying `amps`: Ohm's law over
/// the loop, V = I R (resistive loads; a power factor below one drops less
/// in phase with the source, ignored here).
pub fn voltage_drop(ohms_per_metre: f64, length: f64, amps: f64) -> f64 {
    amps * loop_resistance(ohms_per_metre, length)
}

/// That drop as a fraction of the nominal voltage (0.03 = 3%). The NEC's
/// informational notes suggest at most 3% on a branch circuit, 5% with the
/// feeder: a recommendation, not a rule.
pub fn drop_fraction(ohms_per_metre: f64, length: f64, amps: f64, nominal: f64) -> f64 {
    voltage_drop(ohms_per_metre, length, amps) / nominal
}

/// A circuit's current from its loads' watts at `volts` (resistive: I = P/V).
pub fn load_amps(watts: &[f64], volts: f64) -> f64 { watts.iter().sum::<f64>() / volts }

/// A circuit's load against what limits it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loading {
    /// Amperes drawn.
    pub amps: f64,
    /// The lesser of the breaker's rating and the conductor's ampacity.
    pub limit: f64,
    /// amps / limit.
    pub fraction: f64,
    /// Over 80% of the limit: the NEC's ceiling for a continuous load (on
    /// three hours or more) on a standard breaker.
    pub over_continuous: bool,
    /// Over the limit itself.
    pub over: bool,
}

/// A circuit's loads (watts, at `volts`) against its breaker (amperes) and
/// its conductor's ampacity (amperes).
pub fn loading(watts: &[f64], volts: f64, breaker: f64, ampacity: f64) -> Loading {
    let amps = load_amps(watts, volts);
    let limit = breaker.min(ampacity);
    let fraction = amps / limit;
    Loading { amps, limit, fraction, over_continuous: fraction > 0.8, over: fraction > 1.0 }
}

/// B at distance `r` (metres) from a long straight wire carrying `amps`
/// (teslas): μ₀I/(2πr), Ampère's law around it (Feynman, Lectures II, 14-1).
pub fn wire_field(amps: f64, r: f64) -> f64 { MU_0 * amps / (2.0 * PI * r) }

/// B at distance `r` from a cable whose two conductors, `separation`
/// metres apart, carry `amps` in opposite directions, far from it
/// (r ≫ separation) and on the line through both: the two wires' fields
/// nearly cancel, leaving a dipole's, μ₀ I d / (2π r²), smaller than one
/// wire's by d/r. So a healthy cable is quiet a short way off, and a
/// circuit whose hot and neutral run apart (miswired, or split between
/// cables) is loud.
pub fn cable_field(amps: f64, separation: f64, r: f64) -> f64 {
    MU_0 * amps * separation / (2.0 * PI * r * r)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Invented: copper of about 14 AWG, 8.3 mΩ a metre; a 15 m run.
    const OHMS: f64 = 0.0083;

    #[test]
    fn a_run_out_and_back() {
        assert!((loop_resistance(OHMS, 15.0) - 0.249).abs() < 1e-12);
        // 10 A over it drops 2.49 V, about 2.1% of 120 V.
        assert!((voltage_drop(OHMS, 15.0, 10.0) - 2.49).abs() < 1e-12);
        assert!((drop_fraction(OHMS, 15.0, 10.0, 120.0) - 0.02075).abs() < 1e-12);
    }

    #[test]
    fn loads_against_breaker_and_ampacity() {
        // 1500 W heater and a 300 W lamp at 120 V: 15 A on a 15 A breaker.
        let l = loading(&[1500.0, 300.0], 120.0, 15.0, 15.0);
        assert!((l.amps - 15.0).abs() < 1e-12);
        assert!(l.over_continuous && !l.over);
        // A 20 A breaker on wire good for 15: the wire limits.
        let l = loading(&[600.0], 120.0, 20.0, 15.0);
        assert_eq!(l.limit, 15.0);
        assert!(!l.over_continuous);
        assert!(loading(&[2400.0], 120.0, 15.0, 15.0).over);
    }

    #[test]
    fn a_cable_is_quieter_than_a_wire() {
        // 10 A at 1 m: one wire 2 μT; a cable with its conductors 6 mm
        // apart, 0.012 μT, d/r of it.
        assert!((wire_field(10.0, 1.0) - 2.0e-6).abs() < 1e-12);
        let cable = cable_field(10.0, 0.006, 1.0);
        assert!((cable / wire_field(10.0, 1.0) - 0.006).abs() < 1e-12);
        // And it falls as 1/r², the wire as 1/r.
        assert!((cable_field(10.0, 0.006, 2.0) * 4.0 - cable).abs() < 1e-18);
    }
}
