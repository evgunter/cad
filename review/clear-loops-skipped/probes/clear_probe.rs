//! Review probe: each door as the change has it (`head`), against the same
//! door with no edge's cover to read and nothing placed (`base`: the merge
//! base's reading), and against `head` beside points already placed.
use super::*;
use geom_core::k_stats::{Bracket, Recorded};
use std::collections::BTreeMap;
use std::fmt::Write as _;

pub(crate) type Answer = Result<Option<bool>, RegionRefusal>;

pub(crate) fn class(a: &Answer) -> String {
    match a {
        Ok(None) => "on".into(),
        Ok(Some(true)) => "in".into(),
        Ok(Some(false)) => "out".into(),
        Err(RegionRefusal::Escalated(d)) => format!("esc:{:?}", d.predicate),
        Err(RegionRefusal::RayExhausted) => "exhausted".into(),
        Err(RegionRefusal::CrossingUnread { .. }) => "crossing-unread".into(),
        Err(RegionRefusal::Unreadable(_)) => "unreadable".into(),
        Err(_) => "other".into(),
    }
}

fn kind(a: &Answer) -> &'static str {
    match a {
        Ok(_) => "answer",
        Err(RegionRefusal::Escalated(_)) => "escalated",
        Err(RegionRefusal::RayExhausted) => "exhausted",
        Err(_) => "blocked",
    }
}

fn escs(r: &Recorded) -> Vec<String> {
    r.escalations.iter().map(|e| format!("{:?}", e.predicate())).collect()
}

#[derive(Default)]
pub(crate) struct Tally {
    pub(crate) n: BTreeMap<String, usize>,
    pub(crate) shown: String,
}

impl Tally {
    fn add(&mut self, what: &str) -> usize {
        let n = self.n.entry(what.to_owned()).or_default();
        *n += 1;
        *n
    }
    fn event(&mut self, what: &str, say: impl FnOnce() -> String) {
        if self.add(what) <= 4 {
            let _ = writeln!(self.shown, "  {what}: {}", say());
        }
    }
    pub(crate) fn print(&self, what: &str) {
        println!("== {what}");
        for (k, n) in &self.n {
            println!("   {k:<44} {n}");
        }
        print!("{}", self.shown);
    }
}

/// One region's points, each its position and its side where that is known
/// clear of the boundary.
pub(crate) fn compare<T: geom_brep::ScalarLanes, R>(
    what: &str,
    tally: &mut Tally,
    (head, base): (&R, &R),
    ask: impl Fn(&R, Point3<T>, &[Placed<T>], Band) -> Answer,
    points: &[(Point3<T>, Option<bool>)],
    band: Band,
) {
    let read = |r: &R, p, placed: &[Placed<T>]| {
        let b = Bracket::open();
        let got = ask(r, p, placed, band);
        (got, b.finish())
    };
    let mut placed: Vec<Placed<T>> = Vec::new();
    for &(p, truth) in points {
        let (b, br) = read(base, p, &[]);
        let (h, hr) = read(head, p, &[]);
        let (j, jr) = read(head, p, &placed);
        tally.add("points");
        tally.add(&format!("base {}", kind(&b)));
        for (who, a, r) in [("head", &h, &hr), ("joined", &j, &jr)] {
            let say = || {
                format!("{what} at {p:?} placed {placed:?} truth {truth:?}: base {} {who} {} (base esc {:?}, {who} esc {:?})",
                    class(&b), class(a), escs(&br), escs(r))
            };
            match (&b, a) {
                (Ok(x), Ok(y)) if x == y => { tally.add(&format!("{who} same")); }
                (Ok(_), Ok(_)) => tally.event(&format!("{who} FLIPPED"), say),
                (Ok(_), Err(_)) => tally.event(&format!("{who} LOST"), say),
                (Err(_), Ok(_)) => tally.event(&format!("{who} gained"), say),
                (Err(_), Err(_)) if class(&b) == class(a) => { tally.add(&format!("{who} same refusal")); }
                (Err(_), Err(_)) if kind(&b) == kind(a) => tally.event(&format!("{who} other predicate"), say),
                (Err(_), Err(_)) => tally.event(&format!("{who} REFUSAL {} to {}", kind(&b), kind(a)), say),
            }
            if let (Ok(Some(got)), Some(t)) = (a, truth) {
                if *got != t {
                    tally.event(&format!("{who} WRONG"), say);
                }
            }
            if a.is_ok() && b.is_ok() {
                match (br.escalations.is_empty(), r.escalations.is_empty()) {
                    (true, false) => tally.event(&format!("{who} CLEAN ANSWER TO ESCALATED"), say),
                    (false, true) => { tally.add(&format!("{who} escalated answer to clean")); }
                    _ => {}
                }
            }
            if r.escalations.len() > br.escalations.len() {
                tally.event(&format!("{who} MORE escalations"), say);
            } else if r.escalations.len() < br.escalations.len() {
                tally.event(&format!("{who} fewer escalations"), say);
            }
        }
        if let (Ok(Some(got)), Some(t)) = (&b, truth) {
            if *got != t {
                tally.event("base wrong", || format!("{what} at {p:?}"));
            }
        }
        if let Ok(Some(inside)) = j {
            if placed.len() < 4 {
                placed.push(Placed { at: p, side: Strict::of_inside(inside) });
            }
        }
    }
}

pub(crate) fn bare<T: Decide>(edges: &[RegionEdge<T>]) -> Vec<RegionEdge<T>> {
    edges.iter().map(uncovered).collect()
}

/// The band's own hard distances, and roomy ones.
pub(crate) fn offset(rng: &mut test_utils::fuzz::Rng) -> f64 {
    let s = if rng.below(2) == 0 { 1.0 } else { -1.0 };
    s * match rng.below(4) {
        0 => rng.log_uniform(1.1e-8, 6e-8),
        1 => rng.log_uniform(1e-9, 1e-6),
        2 => rng.log_uniform(1e-6, 1e-2),
        _ => rng.log_uniform(1e-2, 1.0),
    }
}
