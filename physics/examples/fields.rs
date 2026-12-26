//! The fields of a wire and of the 12 V model line (Feynman's), printed:
//! B at 1 cm from 1 A, and E, B and S between the model's two conductors.
use physics::em::{Segment, TwoWireLine};
use physics::Vec3;

fn main() {
    let wire = Segment { a: Vec3::new(0.0, 0.0, -100.0), b: Vec3::new(0.0, 0.0, 100.0), current: 1.0, charge: 0.0 };
    let b = wire.magnetic(Vec3::new(0.01, 0.0, 0.0));
    println!("a long wire, 1 A: B at 1 cm = {:.2} µT", b.norm() * 1e6);

    // The tabletop model: 12 V, 0.5 A, 30 cm of line, conductors 2 cm
    // apart, 0.5 mm in radius (about 18 AWG).
    let line = TwoWireLine { from: Vec3::new(-0.15, 0.0, 0.0), to: Vec3::new(0.15, 0.0, 0.0), across: Vec3::Y, separation: 0.02, radius: 0.0005, volts: 12.0, amps: 0.5 };
    println!("the 12 V model: {:.1} W, {:.2} pC/m on each conductor", line.power(), line.charge() * 1e12);
    for p in [Vec3::ZERO, Vec3::new(0.0, 0.0, 0.01), Vec3::new(0.0, 0.0, 0.03), Vec3::new(0.0, 0.02, 0.0)] {
        let (e, b, s) = (line.electric(p), line.magnetic(p), line.poynting(p));
        println!("  at ({:+.2}, {:+.2}, {:+.2}) m: E {:7.1} V/m, B {:6.2} µT, S {:8.2} W/m² toward ({:+.2}, {:+.2}, {:+.2})",
                 p.x, p.y, p.z, e.norm(), b.norm() * 1e6, s.norm(), s.unit().x, s.unit().y, s.unit().z);
    }
}
