//! **A run about an end of one curve, all along in the zero of the other, is
//! one question** (`curve_face::EndRunRead::Throughout`): [`meet`] of a short
//! arc that lies in the zero of a long one, or of a long line, at the scalar
//! that a leaf is certified at and at members of its box.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, StoresFoot};
use geom_core::k_stats::{Bracket, Role};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{
    Band, Interval, Point3, Predicate, Sign, Size, Sym, SymBudget, SymRetry, SymRules, UnitVec3,
    Vec3,
};
use test_utils::fuzz;

use super::{Hit, Span, SpanEnd, meet};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The curve that the short arc lies along, over ±0.5 of its parameter.
#[derive(Clone, Copy, Debug)]
enum Long {
    Line,
    /// An arc about its top, of this radius.
    Arc(f64),
}

/// What moves over the box, and by how much either way.
#[derive(Clone, Copy, Debug)]
enum Moves {
    /// The long arc, turned about its centre.
    Turned(f64),
    /// The long curve, along `x` and `y`.
    Long(f64, f64),
    /// The short arc, along `x` and `y`.
    Short(f64, f64),
}

/// A short arc of the unit circle about the origin, from `arc.0` to `arc.1`
/// (radians, from `+y` towards `-x`), against a long curve in its plane whose
/// top is `depth` below the circle's.
#[derive(Clone, Copy, Debug)]
struct Pair {
    long: Long,
    depth: f64,
    arc: (f64, f64),
    moves: Moves,
    /// Whether [`meet`] is given the short arc first.
    short_first: bool,
}

/// What [`meet`] says of a pair, with the ends its points name, and all that
/// it leaves on the record.
#[derive(Debug, PartialEq)]
struct Left {
    met: Option<(bool, Vec<[Option<SpanEnd>; 2]>)>,
    verdicts: Vec<(Predicate, Sign, Role)>,
    open: Vec<Predicate>,
}

impl Pair {
    /// The pair read with what moves at `x` and `y` of its reach, each -1 to 1.
    fn read<T: StoresFoot>(&self, x: T, y: T) -> Left {
        let k = T::from_f64;
        let v = |x: T, y: T| Vec3::new(x, y, k(0.0));
        let none = (k(0.0), k(0.0));
        let by = |(wx, wy): (f64, f64)| (x * k(wx), y * k(wy));
        let (turn, long, short) = match self.moves {
            Moves::Turned(w) => (x * k(w), none, none),
            Moves::Long(wx, wy) => (k(0.0), by((wx, wy)), none),
            Moves::Short(wx, wy) => (k(0.0), none, by((wx, wy))),
        };
        let circle = |at: (T, T), r: f64, zero: Vec3<T>| {
            let axis = Vec3::new(k(0.0), k(0.0), k(1.0));
            let centre = Point3::new(at.0, at.1, k(0.0));
            Curve3::circle(centre, axis, Size::fixture(k(r)), zero)
        };
        let top = k(1.0 - self.depth) + long.1;
        let long = match self.long {
            Long::Line => Curve3::Line(geom::Line {
                origin: Point3::new(long.0, top, k(0.0)),
                dir: UnitVec3::exact_x(),
            }),
            Long::Arc(r) => {
                let zero = match self.moves {
                    Moves::Turned(_) => v(-turn.sin(), turn.cos()),
                    _ => v(k(0.0), k(1.0)),
                };
                circle((long.0, k(1.0 - self.depth - r) + long.1), r, zero)
            }
        };
        let short = circle(short, 1.0, v(k(0.0), k(1.0)));
        let along = Span::new(&long, (k(-0.5), k(0.5)));
        let arc = Span::new(&short, (k(self.arc.0), k(self.arc.1)));
        let bracket = Bracket::open();
        let met = if self.short_first {
            meet(&arc, &along, band())
        } else {
            meet(&along, &arc, band())
        };
        let record = bracket.finish();
        let end = |hit: Hit<T>| match hit {
            Hit::On { .. } => None,
            Hit::End(end) => Some(end),
        };
        Left {
            met: met.ok().map(|met| {
                let ends = met.points.iter().map(|m| [end(m.on_a), end(m.on_b)]);
                (met.shared.is_some(), ends.collect())
            }),
            verdicts: (record.verdicts.iter())
                .map(|v| (v.predicate, v.sign, v.role))
                .collect(),
            open: (record.escalations.iter()).map(|e| e.predicate()).collect(),
        }
    }

    /// The pair read over its box, at the scalar a leaf is certified at.
    fn boxed(&self) -> Left {
        type Leaf = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let unit = |n: u64| {
            Leaf::param_over(
                ParamSymbol::new(n),
                Interval::from_bounds(-1.0, 1.0),
                -1.0,
                1.0,
            )
        };
        let read = || self.read(unit(1), unit(2));
        with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
    }

    /// Why the box is no certificate, if it is none: something it leaves open,
    /// or a member that leaves another record. `None` too where the box does
    /// not answer.
    fn parts(&self) -> Option<String> {
        let over = self.boxed();
        over.met.as_ref()?;
        if !over.open.is_empty() {
            return Some(format!("{self:?} leaves {:?} open", over.open));
        }
        let at = [
            (-1.0, -1.0),
            (-1.0, 1.0),
            (0.0, 0.0),
            (1.0, -1.0),
            (1.0, 1.0),
        ];
        at.into_iter().find_map(|(x, y)| {
            let member = self.read::<f64>(x, y);
            let same = (member.verdicts.iter())
                .zip(&over.verdicts)
                .take_while(|(a, b)| a == b);
            let to = same.count();
            (member != over).then(|| {
                format!(
                    "{self:?}, the member at ({x}, {y}): {:?} to {:?}, open {:?}, from verdict {to}: \
                     {:?} to {:?}",
                    member.met,
                    over.met,
                    member.open,
                    member.verdicts.get(to),
                    over.verdicts.get(to)
                )
            })
        })
    }
}

/// **A box whose members all decide an end's run decides it as they do**: the
/// long arc turned, or the short one slid, by so much that a bound of the run
/// lies in the band's gap over the box and past it at no member. The box halves
/// the run there and no member does. Red where a definite answer leaves the bounds
/// that were halved open.
#[test]
fn a_run_that_a_box_halves_and_no_member_does_is_answered_as_theirs() {
    use Moves::{Short, Turned};
    let poses = [
        (
            0.5,
            2.1518806443769484e-10,
            (-1.080290e-05, 1.375694e-05),
            Turned(5.154522477809607e-6),
            true,
        ),
        (
            2.0,
            -4.107501316251164e-11,
            (-3.113179e-05, 1.409392e-05),
            Turned(8.624178474699935e-6),
            false,
        ),
        (
            2.0,
            1.4392591006797813e-11,
            (-3.420150e-05, -1.223333e-05),
            Short(2.8018954663990565e-5, 1.1679687485686046e-11),
            true,
        ),
        (
            0.5,
            2.682336479172604e-10,
            (-1.574153e-05, 1.474217e-05),
            Turned(1.3595244327991559e-5),
            true,
        ),
        (
            2.0,
            5.092645766781027e-11,
            (-1.311066e-05, 2.951624e-05),
            Short(1.795552919332878e-5, 0.0),
            false,
        ),
        (
            2.0,
            -1.2132311687667092e-10,
            (3.094238e-06, 3.933410e-05),
            Turned(4.551581148346042e-6),
            false,
        ),
        (
            0.5,
            -2.2742421650575395e-10,
            (-8.600496e-06, 2.035089e-05),
            Turned(7.306883718716331e-6),
            true,
        ),
        (
            2.0,
            6.343087986829372e-11,
            (-2.455668e-05, 1.691545e-05),
            Turned(1.2873504419050747e-5),
            true,
        ),
    ];
    for (radius, depth, arc, moves, short_first) in poses {
        let pair = Pair {
            long: Long::Arc(radius),
            depth,
            arc,
            moves,
            short_first,
        };
        assert!(pair.boxed().met.is_some(), "{pair:?} is answered");
        assert_eq!(pair.parts(), None);
    }
}

/// **The verdicts of the bounds that were halved do not stand either**: a short
/// arc against a line, which the box reads through its ends (`EndRunRead::At`)
/// where a member's first bound decides it (`EndRunRead::Run`). Red where a
/// definite answer drops only what was left open on the way to it.
#[test]
fn a_run_that_a_box_reads_in_halves_leaves_its_members_record() {
    let along_a_line = |depth, arc, moves, short_first| Pair {
        long: Long::Line,
        depth,
        arc,
        moves,
        short_first,
    };
    for pair in [
        along_a_line(
            2.9019765808536516e-10,
            (-7.895770316090522e-6, 2.0374263977616738e-5),
            Moves::Short(0.0, 3.8904031679880784e-10),
            false,
        ),
        along_a_line(
            2.4434134722407505e-10,
            (-4.0440174331417174e-5, 5.0733216212824785e-6),
            Moves::Short(8.191431516848544e-6, 9.995865352210637e-11),
            true,
        ),
    ] {
        assert!(pair.boxed().met.is_some(), "{pair:?} is answered");
        assert_eq!(pair.parts(), None);
    }
}

/// **A member leaves nothing open where it answers**, though it halves the run
/// itself: two circles nearly in one plane, at the middle of a box that closes.
/// Red where the bounds that were halved stay open.
#[test]
fn a_member_that_halves_an_ends_run_leaves_nothing_open() {
    let point = |x, y, z| Point3::new(x, y, z);
    let v = |x, y, z| Vec3::new(x, y, z);
    let radius = || Size::fixture(1.003218893195643);
    let one = Curve3::circle(
        point(
            -0.061939236447135934,
            -0.9780580017066176,
            0.16159753117016984,
        ),
        v(-0.3039748440821503, 0.17396167921619105, 0.9366624943540311),
        radius(),
        v(0.946956565830461, 0.16278361165814478, 0.27708258372931044),
    );
    let other = Curve3::circle(
        point(0.04580392156327484, 0.9977850614504076, -0.1704002544898111),
        v(
            -0.30397483837842093,
            0.17396178381377644,
            0.9366624767786643,
        ),
        radius(),
        v(
            -0.0536987824431527,
            -0.9847524042988313,
            0.16546644068146885,
        ),
    );
    let one = Span::new(&one, (1.4035439837993628, 1.4059159818585947));
    let other = Span::new(&other, (-0.001185999029115759, 0.0011859990301157518));
    for (a, b) in [(&one, &other), (&other, &one)] {
        let bracket = Bracket::open();
        let met = meet(a, b, band());
        let open = bracket.finish().escalations;
        assert!(met.is_ok() && open.is_empty(), "{met:?}, open {open:?}");
    }
}

/// A drawn pair: a short arc in the zero of a long line or arc, one of the
/// two sliding or turning.
fn drawn(rng: &mut fuzz::Rng) -> Pair {
    let radius = if rng.unit() < 0.5 { 2.0 } else { 0.5 };
    let line = rng.unit() < 0.5;
    let bend = if line {
        1.0
    } else {
        f64::abs(1.0 - 1.0 / radius)
    };
    // How far from the touch the short arc leaves the zero.
    let reach = (2.0 * band().zero() / bend).sqrt();
    let mut end = || reach * rng.range(-0.5, 1.1);
    let (a, b) = (end(), -end());
    let arc = (a.min(b), a.max(b));
    let slide = (arc.1 - arc.0) * rng.log_uniform(1e-2, 1e1);
    let (x, y) = match rng.below(3) {
        0 => (slide, 0.0),
        1 => (0.0, rng.log_uniform(1e-16, 1e-9)),
        _ => (slide, rng.log_uniform(1e-16, 1e-10)),
    };
    let moves = match rng.below(3) {
        0 if !line => Moves::Turned(slide),
        1 => Moves::Long(x, y),
        _ => Moves::Short(x, y),
    };
    Pair {
        long: if line { Long::Line } else { Long::Arc(radius) },
        depth: rng.range(-3e-10, 3e-10),
        arc,
        moves,
        short_first: rng.unit() < 0.5,
    }
}

/// **Every answered box of a draw is a certificate**: it leaves nothing open,
/// and each member tried leaves its record. Red where a definite answer leaves
/// open the bounds that were halved on the way, and where it leaves their
/// verdicts, which a member that halves elsewhere has not.
#[test]
fn a_drawn_run_about_an_end_is_answered_as_every_members() {
    let mut rng = fuzz::pinned_sweep("end_run", 0x6104_4990_bc9b_b839);
    let parted: Vec<_> = (0..2500).filter_map(|_| drawn(&mut rng).parts()).collect();
    assert!(
        parted.is_empty(),
        "{} parted: {:#?}",
        parted.len(),
        &parted[..parted.len().min(6)]
    );
}
