//! cargo run -p shakespeare --example play -- "Ham." [citation]
//! A play's lines per scene, as read from pg100; with a citation, its text.
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let name = args.first().map(String::as_str).unwrap_or("Ham.");
    let Some(play) = shakespeare::PLAYS.iter().find(|p| p.abbr == name || p.name == name) else {
        eprintln!("no play {name}");
        std::process::exit(1);
    };
    for (a, act) in play.text().iter().enumerate() {
        let scenes: Vec<String> = act.iter().map(|s| s.len().to_string()).collect();
        println!("{} act {}: {}", play.name, a + 1, scenes.join(" "));
    }
    if let Some(cite) = args.get(1) {
        match cite.parse::<shakespeare::Line>() {
            Ok(line) => println!("{line}: {:?}", line.text()),
            Err(e) => eprintln!("{cite}: {e:?}"),
        }
    }
}
