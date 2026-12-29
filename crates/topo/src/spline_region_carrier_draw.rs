//! A draw, not a row: what each kind of reading leaves beside an answer of
//! the walk, and what each rule for it would certify.
use super::*;
use crate::chain_parity::Side;
use crate::spline_region::{CELL_DEPTH, SplineRegionRead};
use crate::validate::decide_reported;
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decided, Margin, Predicate, Sign};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Floor,
    Cell,
    Middle,
    Foot,
}
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ans {
    In((f64, f64)),
    Out,
    Off,
}

fn logged<R>(log: &mut Vec<(Kind, Recorded)>, kind: Kind, read: impl FnOnce() -> R) -> R {
    let b = Bracket::open();
    let out = read();
    log.push((kind, b.finish()));
    out
}

/// `carrier_walk`, each reading's record kept apart by its kind.
fn walk<S: Decide<Value = S>>(
    moves: (usize, bool),
    p: S,
    q: [f64; 3],
) -> (Option<Ans>, Vec<(Kind, Recorded)>) {
    let band = band(Tol::witness());
    let (chart, trim) = (moved(moves, p), trim::<S>());
    let cells = bezier_cells(&chart).unwrap();
    let place = |r| trim.place(&cells, r, band);
    let q = at::<S>(q);
    let mut log = Vec::new();
    let mut queue: VecDeque<(Patch<S>, Option<bool>, usize)> =
        cells.iter().map(|c| (c.clone(), None, 0)).collect();
    let (mut leaf, mut foot, mut open, mut visits) = (false, false, false, 0);
    while let Some((cell, known, depth)) = queue.pop_front() {
        let floor = logged(&mut log, Kind::Floor, || {
            decide_reported(SplineRegionRead::Carrier, cell.floor(q), band)
        });
        if matches!(
            floor,
            Ok(Decided {
                sign: Sign::Positive,
                ..
            })
        ) {
            continue;
        }
        visits += 1;
        if visits > Caps::READ.cells {
            return (None, log);
        }
        let extent = cell.extent();
        let inside = known.or_else(|| {
            if !(extent > band.escalate()) {
                return None;
            }
            match logged(&mut log, Kind::Cell, || place(cell.rect)) {
                Side::In => Some(true),
                Side::Out => Some(false),
                Side::Near(_) => None,
            }
        });
        if inside == Some(false) && foot {
            leaf = true;
            continue;
        }
        let (cu, cv) = cell.rect.centre();
        let off = Margin::of((chart.eval_at(cu, cv) - q).norm());
        if let Ok(Decided {
            sign: Sign::Zero, ..
        }) = logged(&mut log, Kind::Middle, || {
            decide_reported(SplineRegionRead::Carrier, off, band)
        }) {
            foot = true;
            let placed = inside.or_else(|| {
                match logged(&mut log, Kind::Foot, || place(Rect::point(cu, cv))) {
                    Side::In => Some(true),
                    _ => None,
                }
            });
            if placed == Some(true) {
                return (Some(Ans::In((cu, cv))), log);
            }
            if inside == Some(false) {
                leaf = true;
                continue;
            }
        }
        if depth == CELL_DEPTH || extent.is_nan() || extent <= band.zero() * 0.5 {
            leaf = true;
            open |= inside != Some(false);
            continue;
        }
        let ((a, b), (c, d)) = cell.quartered();
        queue.extend([a, b, c, d].map(|x| (x, inside, depth + 1)));
    }
    (
        match (foot, leaf, open) {
            (false, false, _) => Some(Ans::Off),
            (true, _, false) => Some(Ans::Out),
            _ => None,
        },
        log,
    )
}

/// What a rule leaves of a run beside `ans`: how many open, and the verdicts.
fn left(rule: usize, ans: Ans, log: &[(Kind, Recorded)]) -> (usize, Vec<(Predicate, Sign)>) {
    let mids = matches!(ans, Ans::In(_)) || rule < 3;
    let (mut open, mut said) = (0, Vec::new());
    for (kind, r) in log {
        let keeps = match kind {
            Kind::Floor => rule < 1,
            Kind::Cell => rule < 2,
            _ => mids,
        };
        if keeps {
            open += r.escalations.len();
        }
        // Rule 4: the answer alone is said, and no verdict of a reading.
        let verdicts = match kind {
            Kind::Floor => rule < 1,
            Kind::Cell => rule < 2,
            _ => rule < 4 && mids,
        };
        if verdicts {
            said.extend(r.verdicts.iter().map(|v| (v.predicate, v.sign)));
        }
    }
    (open, said)
}

#[test]
fn zz_carrier_draw() {
    let tol = Tol::witness();
    let seeds = std::env::var("ZZ_N")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(40);
    let mut draw = Draw(0x51_0001);
    const RULES: [&str; 5] = [
        "main",
        "floors",
        "floors+cells",
        "+middles but In",
        "+answer alone",
    ];
    let name = |a: Option<Ans>| match a {
        Some(Ans::In(_)) => "in",
        Some(Ans::Out) => "out",
        Some(Ans::Off) => "off",
        None => "none",
    };
    // per answer: boxes, member other answer, member refuses, another foot
    let mut all = std::collections::BTreeMap::<&str, [usize; 4]>::new();
    // per (rule, answer): clean box, + clean witness, + certified, certified wrong, certified refused, certified other foot, clean and parted
    let mut by = std::collections::BTreeMap::<(usize, &str), [usize; 7]>::new();
    let mut kinds = std::collections::BTreeMap::<(&str, &str, String), [usize; 2]>::new();
    for moves in MOVES {
        for n in 0..seeds {
            let (u, v) = spot(&mut draw, tol);
            let s = wall(moves.0).eval(u, v);
            let q = [s.x, s.y, s.z + draw.near(tol)];
            let (mut half, _) = reach(n, &mut draw, tol, |p| placed(moves, p, q));
            if n % 3 == 0 {
                half *= draw.pick(&[1e-3, 1e-2, 0.1]);
            }
            let (witness, wlog) = walk::<f64>(moves, 0.0, q);
            let (boxed, blog) = walk::<Interval>(moves, Interval::from_bounds(-half, half), q);
            assert_eq!(
                name(boxed),
                placed(moves, Interval::from_bounds(-half, half), q).unwrap_or("none")
            );
            for (lane, a, log) in [("f64", witness, &wlog), ("box", boxed, &blog)] {
                if a.is_none() {
                    continue;
                }
                for (k, r) in log {
                    let e = kinds.entry((lane, name(a), format!("{k:?}"))).or_default();
                    e[0] += usize::from(!r.escalations.is_empty());
                }
                for k in [Kind::Floor, Kind::Cell, Kind::Middle, Kind::Foot] {
                    let any = log
                        .iter()
                        .any(|(x, r)| *x == k && !r.escalations.is_empty());
                    kinds.entry((lane, name(a), format!("{k:?}"))).or_default()[1] +=
                        usize::from(any);
                }
            }
            let Some(b) = boxed else { continue };
            let members: Vec<_> = (0..25)
                .map(|i| half * (f64::from(i) / 12.0 - 1.0))
                .map(|p| walk::<f64>(moves, p, q).0)
                .collect();
            let wrong = members
                .iter()
                .filter(|m| m.is_some() && name(**m) != name(boxed))
                .count()
                > 0;
            let refused = members.iter().any(Option::is_none);
            let foot = members
                .iter()
                .any(|m| m.is_some() && name(*m) == name(boxed) && *m != Some(b));
            let row = all.entry(name(boxed)).or_default();
            for (slot, on) in row.iter_mut().zip([true, wrong, refused, foot]) {
                *slot += usize::from(on);
            }
            for rule in 0..RULES.len() {
                let (open, said) = left(rule, b, &blog);
                let row = by.entry((rule, name(boxed))).or_default();
                if open > 0 {
                    continue;
                }
                row[0] += 1;
                let Some(w) = witness else { continue };
                let (wopen, wsaid) = left(rule, w, &wlog);
                if wopen > 0 {
                    continue;
                }
                row[1] += 1;
                let cert = said == wsaid && name(witness) == name(boxed);
                row[6] += usize::from(!cert);
                if cert {
                    for (slot, on) in row[2..6].iter_mut().zip([true, wrong, refused, foot]) {
                        *slot += usize::from(on);
                    }
                }
            }
        }
    }
    eprintln!(
        "ZW eps {:e} boxes {all:?} (n, wrong, refused, other foot)",
        tol.eps()
    );
    for ((rule, a), r) in &by {
        eprintln!(
            "ZW {:<16} {a:<4} clean {} +witness {} certified {} [wrong {} refused {} foot {}] parted {}",
            RULES[*rule], r[0], r[1], r[2], r[3], r[4], r[5], r[6]
        );
    }
    for ((lane, a, k), n) in &kinds {
        eprintln!(
            "ZW open {lane} {a:<4} {k:<7} readings {} in runs {}",
            n[0], n[1]
        );
    }
}
