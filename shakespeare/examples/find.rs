//! cargo run -p shakespeare --example find -- "Ham." "To be, or not to be" ["Mac." "Out, damned spot" ...]
//! Where a phrase stands in a play, in this crate's lineation
//! (act.scene.line, counted within each scene from pg100).
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    for pair in args.chunks(2) {
        let [name, phrase] = pair else { break };
        let Some(play) = shakespeare::PLAYS.iter().find(|p| p.abbr == name.as_str() || p.name == name.as_str()) else {
            println!("{name}: no such play");
            continue;
        };
        let mut found = false;
        for (a, act) in play.text().iter().enumerate() {
            for (s, scene) in act.iter().enumerate() {
                for (l, line) in scene.iter().enumerate() {
                    if line.contains(phrase.as_str()) {
                        println!("{} {}.{}.{}\t{}", play.abbr, a + 1, s + 1, l + 1, line);
                        found = true;
                    }
                }
            }
        }
        if !found {
            println!("{name} {phrase:?}: not found");
        }
    }
}
