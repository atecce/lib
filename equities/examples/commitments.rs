//! The commitments graph (equities::commitments): what each party is owed
//! and owes, contracts only, each payer's largest stated commitment.
fn main() {
    let b = |v: f64| format!("{:.1}", v / 1e9);
    let e = equities::commitments::edges();
    println!("{} statements ({} with the direction as stated, {} read from roles, {} unread)\n", e.len(),
             e.iter().filter(|x| x.direction_stated).count(), e.iter().filter(|x| !x.direction_stated && x.payer.is_some()).count(),
             e.iter().filter(|x| x.payer.is_none()).count());
    for (name, _) in equities::commitments::parties() {
        let (to, by) = (equities::commitments::owed_to(name), equities::commitments::owed_by(name));
        if to.is_empty() && by.is_empty() { continue }
        println!("{name}");
        if !to.is_empty() { println!("  owed by:  {}", to.iter().map(|(p, v)| format!("{p} ${}bn", b(*v))).collect::<Vec<_>>().join(", ")) }
        if !by.is_empty() { println!("  owes:     {}", by.iter().map(|(p, v)| format!("{p} ${}bn", b(*v))).collect::<Vec<_>>().join(", ")) }
    }
}
