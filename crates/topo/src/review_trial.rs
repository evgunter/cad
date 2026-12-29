//! Review only, not for merging: a site's boxes read as this branch does and as
//! its base did, each against many members, and what a leaf makes of each.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::{Bracket, Recorded, review};
use geom_core::test_support::members::Draw;
use geom_core::{Interval, Tol};

#[derive(Default, Debug)]
pub(crate) struct Side {
    pub boxes: usize,
    pub closed: usize,
    pub certified: usize,
    pub wrong: usize,
    pub refused: usize,
    pub parted: usize,
    /// Left open as terminal by its first escalation, though a member answers.
    pub false_sliver: usize,
    /// Refused with nothing on the record that says so.
    pub silent: usize,
    /// Of the members that answer with nothing in band, those that leave
    /// `Unanswered`.
    pub f64_unanswered: usize,
    pub shown: Vec<String>,
}

fn read<O>(base: bool, f: impl FnOnce() -> Option<O>) -> (Option<O>, Recorded) {
    review::BASE.with(|b| b.set(base));
    let bracket = Bracket::open();
    let got = f();
    let log = bracket.finish();
    review::BASE.with(|b| b.set(false));
    (got, log)
}

/// Both sides of a site over `count` poses. `lost`: boxes the base certifies
/// and this branch does not.
pub(crate) fn both<P: core::fmt::Debug, O: PartialEq + core::fmt::Debug>(
    site: &str,
    (seed, count): (u64, usize),
    widths: &[f64],
    mut pose: impl FnMut(&mut Draw, f64) -> P,
    over: impl Fn(Interval, &P) -> Option<O>,
    at: impl Fn(f64, &P) -> Option<O>,
) -> [Side; 2] {
    let tol = Tol::witness();
    let eps = tol.eps();
    let mut draw = Draw(seed);
    let mut sides = [Side::default(), Side::default()];
    let (mut lost, mut gained, mut f64_differs) = (0, 0, 0);
    let mut shown_lost = None;
    for _ in 0..count {
        let half = draw.pick(widths) * eps;
        let pose = pose(&mut draw, half);
        // Members: the edges, even ones, and places about each band edge.
        let mut ps: Vec<f64> = (-8..=8).map(|k| half * f64::from(k) / 8.0).collect();
        for _ in 0..12 {
            let u = (draw.word() >> 11) as f64 / (1u64 << 53) as f64;
            ps.push(half * (2.0 * u - 1.0));
        }
        for e in [0.9999, 1.0001, 9.999, 10.001] {
            for c in [0.0, 0.5, 2.0, 5.0, 9.0, 11.0] {
                ps.extend([e - c, c - e, e + c, -e - c].map(|n| n * eps).iter().filter(|p| p.abs() <= half));
            }
        }
        let mut certs = [false; 2];
        for (side, base) in sides.iter_mut().zip([false, true]) {
            side.boxes += 1;
            let (got, log) = read(base, || over(Interval::from_bounds(-half, half), &pose));
            let (mid, midlog) = read(base, || at(0.0, &pose));
            if got.is_none() && !log.left_open().any() {
                side.silent += 1;
            }
            let cert = got.is_some() && !log.left_open().any() && got == mid && midlog.verdicts == log.verdicts;
            certs[usize::from(base)] = cert;
            side.certified += usize::from(cert);
            let closed = got.is_some() && !log.left_open().any();
            side.closed += usize::from(closed);
            let sliver = log.escalations.first().is_some_and(|e| e.source.terminal_sliver);
            let (mut w, mut r, mut pt, mut fs, mut un) = (false, false, false, false, false);
            let mut first = None;
            for &p in &ps {
                let (one, own) = read(base, || at(p, &pose));
                let answers = one.is_some() && !own.left_open().any();
                un |= one.is_some() && own.escalations.is_empty() && own.left_open().unanswered;
                let bad = if closed {
                    let bads = [one.is_none(), one.is_some() && one != got, one.is_some() && own.verdicts != log.verdicts];
                    r |= bads[0];
                    w |= bads[1];
                    pt |= bads[2];
                    bads[0] || bads[1] || (bads[2] && !base)
                } else {
                    fs |= sliver && answers;
                    sliver && answers
                };
                if bad && first.is_none() {
                    first = Some(format!("base {base} {pose:?} ±{half:e} at {p:e}: {got:?} {:?} {:?} / {one:?} {:?} {:?}", log.verdicts, log.escalations, own.verdicts, own.escalations));
                }
            }
            side.wrong += usize::from(w);
            side.refused += usize::from(r);
            side.parted += usize::from(pt);
            side.false_sliver += usize::from(fs);
            side.f64_unanswered += usize::from(un);
            if side.shown.len() < 2 {
                side.shown.extend(first);
            }
        }
        lost += usize::from(certs[1] && !certs[0]);
        gained += usize::from(certs[0] && !certs[1]);
        if certs[1] && !certs[0] && shown_lost.is_none() {
            shown_lost = Some(format!("{pose:?} ±{half:e}"));
        }
        for &p in &ps {
            f64_differs += usize::from(read(false, || at(p, &pose)).0 != read(true, || at(p, &pose)).0);
        }
    }
    let [new, old] = &sides;
    eprintln!("REVIEW {site} eps {eps:e}: lost {lost} gained {gained} f64-answers-differ {f64_differs}\n  new {new:?}\n  old {old:?}\n  first lost {shown_lost:?}");
    sides
}

pub(crate) const WIDTHS: [f64; 9] = [0.02, 0.1, 0.45, 0.6, 2.0, 5.0, 10.0, 1e3, 1e6];

/// A place about the band's edges of `at`.
pub(crate) fn by(draw: &mut Draw, at: f64) -> (f64, f64, f64) {
    let eps = Tol::witness().eps();
    let n = draw.pick(&[0.0, 0.0, 0.5, 0.9, 0.999, 1.001, 1.5, 5.0, 5.0, 9.0, 9.999, 10.001, 11.0, 50.0]);
    let sign = draw.pick(&[-1.0, 1.0]);
    (at, sign * n * eps, draw.pick(&[0.0, 1.0, -1.0, 0.3, 2.0]))
}
