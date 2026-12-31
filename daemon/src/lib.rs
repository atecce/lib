uniffi::setup_scaffolding!();

use std::sync::Arc;

pub use citation::{Citation, Citations, NONE};
use name::Name;

/// A being judged by its words and its deeds: a god, a hero, a man. Its
/// words and deeds cite any tradition ([`Citation`]s behind one trait),
/// so Alexander can cite Arrian and Homer, and a deed can name gods of
/// one tradition and men of another.
#[derive(Clone, Copy, Debug)]
pub struct Daemon<'a> {
    pub names: &'a [Name],
    pub words: &'a dyn Citations,
    pub deeds: &'a [Deed<'a>],

    pub father: Option<&'a Daemon<'a>>,
    pub mother: Option<&'a Daemon<'a>>,
    pub teacher: Option<&'a Daemon<'a>>,

    pub predecessor: Option<&'a Daemon<'a>>,
}

/// Something done, as the sources tell it, and the other daemons it
/// touched: the gods sacrificed to, the heroes honoured (Alexander's bull
/// to Poseidon mid-Hellespont, his garland on Achilles' tomb).
#[derive(Clone, Copy, Debug)]
pub struct Deed<'a> {
    pub desc: &'a str,
    pub srcs: &'a dyn Citations,
    pub daemons: &'a [&'a Daemon<'a>],
}

/// A daemon as Swift (or any uniffi language) sees it: a handle into the
/// constant graph, not a copy of it. Its father, its deeds' daemons are
/// handles too, made as they're asked for; one daemon reached two ways
/// (Zeus, Athena's father and Heracles') is the same daemon.
#[derive(Debug, uniffi::Object)]
pub struct DaemonRef(pub &'static Daemon<'static>);

/// A deed, for Swift: what was done, where it's told, whom it touched.
#[derive(Debug, uniffi::Record)]
pub struct DeedRecord {
    pub desc: String,
    pub srcs: Vec<String>,
    pub daemons: Vec<Arc<DaemonRef>>,
}

impl Daemon<'static> {
    pub fn handle(&'static self) -> Arc<DaemonRef> {
        Arc::new(DaemonRef(self))
    }
}

fn cites(c: &dyn Citations) -> Vec<String> {
    c.each().iter().map(|c| c.to_string()).collect()
}

#[uniffi::export]
impl DaemonRef {
    pub fn names(&self) -> Vec<Name> {
        self.0.names.to_vec()
    }
    /// What was said, each with where.
    pub fn words(&self) -> Vec<String> {
        cites(self.0.words)
    }
    pub fn deeds(&self) -> Vec<DeedRecord> {
        self.0
            .deeds
            .iter()
            .map(|d| DeedRecord { desc: d.desc.to_string(), srcs: cites(d.srcs), daemons: d.daemons.iter().map(|&x| x.handle()).collect() })
            .collect()
    }
    pub fn father(&self) -> Option<Arc<DaemonRef>> {
        self.0.father.map(Daemon::handle)
    }
    pub fn mother(&self) -> Option<Arc<DaemonRef>> {
        self.0.mother.map(Daemon::handle)
    }
    pub fn teacher(&self) -> Option<Arc<DaemonRef>> {
        self.0.teacher.map(Daemon::handle)
    }
    pub fn predecessor(&self) -> Option<Arc<DaemonRef>> {
        self.0.predecessor.map(Daemon::handle)
    }
}
