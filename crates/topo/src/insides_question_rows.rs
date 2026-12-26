//! **Where a witness of one shell stands among the others, a box against its
//! members** ([`super::insides_at`]): a point about the walls of three blocks,
//! one of them read as a cavity.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Interval, Point3, Tol};

use super::{ShellRead, Witness, insides_at};
use crate::Body;
use crate::entity::ShellKey;
use crate::props::{AtRestPolicy, ShellRole};
use crate::solid_contain::SolidFaces;
use crate::test_support_fixtures::brick;

/// Three blocks: from the wall `x = 0`, from the wall `y = 0`, and one round
/// both, which is read as a cavity where the pose says so.
fn blocks<T: AtRestPolicy>() -> (Body<T>, Vec<ShellKey>) {
    let tol = Tol::witness();
    let (wide, high) = ((-2.0, 2.0), (-1.0, 1.0));
    let mut body = brick::<T>((0.0, 2.0), wide, high, tol);
    for (x, y) in [(wide, (0.0, 2.0)), ((-3.0, 3.0), (-3.0, 3.0))] {
        let next = brick::<T>(x, y, (-1.5, 1.5), tol);
        crate::graft_disjoint_all_keyed(&mut body, &next).unwrap();
    }
    let shells = body.shells().map(|(shell, _)| shell).collect();
    (body, shells)
}

/// A witness's place, the order the shells are read in, and whether the block
/// round the others is a cavity.
type Pose = ([Off; 2], [usize; 3], bool);

/// What the witness reads: on a shell, or per shell whether it is inside.
fn read<T: AtRestPolicy>(
    (body, shells): &(Body<T>, Vec<ShellKey>),
    p: T,
    (at, order, cavity): &Pose,
) -> Option<Option<Vec<bool>>> {
    let role = |k| match (k, cavity) {
        (2, true) => ShellRole::Void,
        _ => ShellRole::Outer,
    };
    let of = |k: usize| ShellRead {
        shell: shells[k],
        role: role(k),
        sel: SolidFaces::of_shell(body, shells[k]).with_role(role(k)),
    };
    // The shell whose witness it is comes first, and is not read.
    let reads: Vec<_> = std::iter::once(of(order[0]))
        .chain(order.iter().map(|&k| of(k)))
        .collect();
    let [x, y] = at.map(|o| off(p, o));
    let q = Point3::new(x, y, T::from_f64(0.25));
    let tol = Tol::witness();
    match insides_at(0, &reads, &|_| true, q, members::band(tol), tol) {
        Ok(Witness::On) => Some(None),
        Ok(Witness::Side(inside)) => Some(Some(inside)),
        Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) => None,
    }
}

#[test]
fn a_witness_among_shells_records_what_every_member_records() {
    let tol = Tol::witness();
    let (over, point) = (blocks::<Interval>(), blocks::<f64>());
    let mut draw = Draw(0x1125_4005);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..2_000 {
        let mut place = || {
            let near = [0.0, 0.0, 0.5, 0.97, 1.03, 5.0, 9.95, 10.05].map(|n| n * tol.eps());
            let near = draw.pick(&near);
            let by = draw.pick(&[near, near, near, 0.5]);
            let way = draw.pick(&[-1.0, 1.0]);
            (0.0, way * by, draw.pick(&[0.0, 1.0, -1.0]))
        };
        let at = [place(), place()];
        let order = draw.pick(&[[0, 1, 2], [1, 0, 2], [2, 1, 0], [2, 0, 1]]);
        let pose: Pose = (at, order, draw.pick(&[true, false]));
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(&over, p, &pose);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read(&point, p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("insides: {said:?} {tally:?}");
    tally.holds("insides_at", 500);
}

/// **A witness on one shell is on it, past another that did not decide**, the
/// pin of [`insides_at`]'s ladder.
#[test]
fn a_witness_on_a_shell_answers_past_one_in_band() {
    let blocks = blocks::<f64>();
    let band = members::band(Tol::witness());
    let gap = f64::midpoint(band.zero(), band.escalate());
    let still = |x: f64| (x, 0.0, 0.0);
    let on = |at| read(&blocks, 0.0, &(at, [0, 1, 2], false));
    assert_eq!(on([still(gap), still(0.0)]), Some(None));
    assert_eq!(on([still(gap), still(0.5)]), None, "on none, it refuses");
}

/// Review: the same about a drum's side `x = 1`, a block's wall through it and
/// another's across, inside a shell round all three, which nests them.
#[test]
#[ignore = "a measurement"]
fn review_a_witness_about_a_drum_and_two_walls() {
    fn shells<T: AtRestPolicy>() -> (Body<T>, Vec<ShellKey>) {
        let tol = Tol::witness();
        let mut body = crate::test_support_fixtures::seamless_drum::<T>(1.0, 1.0, tol);
        for (x, y, z) in [
            ((1.0, 3.0), (-2.0, 2.0), (-1.0, 2.0)),
            ((-2.0, 3.0), (0.0, 2.5), (-1.5, 2.5)),
            ((-4.0, 4.0), (-4.0, 4.0), (-4.0, 4.0)),
        ] {
            crate::graft_disjoint_all_keyed(&mut body, &brick::<T>(x, y, z, tol)).unwrap();
        }
        let shells = body.shells().map(|(shell, _)| shell).collect();
        (body, shells)
    }
    type Pose = ([Off; 2], [usize; 4], bool);
    fn read<T: AtRestPolicy>(
        (body, shells): &(Body<T>, Vec<ShellKey>),
        p: T,
        (at, order, cavity): &Pose,
    ) -> Option<Option<Vec<bool>>> {
        let of = |k: usize| {
            let role = if k == 3 && *cavity { ShellRole::Void } else { ShellRole::Outer };
            ShellRead {
                shell: shells[k],
                role,
                sel: SolidFaces::of_shell(body, shells[k]).with_role(role),
            }
        };
        let reads: Vec<_> = std::iter::once(of(order[0]))
            .chain(order.iter().map(|&k| of(k)))
            .collect();
        let q = Point3::new(T::one() + off(p, at[0]), off(p, at[1]), T::from_f64(0.25));
        let tol = Tol::witness();
        match insides_at(0, &reads, &|_| true, q, members::band(tol), tol) {
            Ok(Witness::On) => Some(None),
            Ok(Witness::Side(inside)) => Some(Some(inside)),
            Ok(Witness::Blocked(_) | Witness::InBand(_)) | Err(_) => None,
        }
    }
    let tol = Tol::witness();
    let (over, point) = (shells::<Interval>(), shells::<f64>());
    let mut draw = Draw(0x4_2001);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..1_500 {
        let at = [draw.moved(0.0, tol), draw.moved(0.0, tol)];
        let order = draw.pick(&[[0, 1, 2, 3], [1, 0, 2, 3], [3, 2, 1, 0], [2, 3, 0, 1]]);
        let pose: Pose = (at, order, draw.pick(&[true, false]));
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read(&over, p, &pose);
                *said.entry(format!("{got:?}")).or_insert(0) += 1;
                got
            },
            |p| read(&point, p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    eprintln!("REVIEW insides by a drum: {said:?} {tally:#?}");
    tally.holds("insides_at, by a drum", 100);
}

/// Review: **a witness on a shell leaves no other shell's name beside its
/// answer**. A shell in band ahead of the one it lies on is a reading that the
/// answer went past, and on a margin, so the reader door drops it (`k_stats`,
/// `read_in_turn_with`). `Tally` reads verdicts and escalations, and no mark.
#[test]
fn review_a_witness_on_a_shell_leaves_no_name_of_one_in_band() {
    use geom_core::k_stats::{Bracket, CandidateRead, MarkItem};
    fn names<T: AtRestPolicy>(p: T, at: [Off; 2]) -> (bool, Vec<CandidateRead>, usize) {
        let blocks = blocks::<T>();
        let bracket = Bracket::open();
        let got = read(&blocks, p, &(at, [0, 1, 2], false));
        let log = bracket.finish();
        let names = log.marks.iter().filter_map(|m| match m.item {
            MarkItem::Named(read, _) => Some(read),
            _ => None,
        });
        (got == Some(None), names.collect(), log.escalations.len())
    }
    let tol = Tol::witness();
    let eps = tol.eps();
    let still = |x: f64| (x, 0.0, 0.0);
    let point = names::<f64>(0.0, [still(5.0 * eps), still(0.0)]);
    let over = Interval::from_bounds(-0.1 * eps, 0.1 * eps);
    let over = names::<Interval>(over, [(1.0 * eps, 0.0, 1.0), still(0.0)]);
    eprintln!("REVIEW marks: at a point {point:?}, over a box {over:?}");
    assert_eq!((point, over), ((true, vec![], 0), (true, vec![], 0)));
}
