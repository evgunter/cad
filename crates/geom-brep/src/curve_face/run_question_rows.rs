//! **A run in the zero of a wall is one question on the record**
//! (`EndRunRead::Throughout`), whichever reader walks it: the end rule
//! ([`run_reading`]) and the stretch between two places ([`between`]). A definite
//! answer over a box leaves the record that its members leave.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Curve3, StoresFoot, Surface};
use geom_core::k_stats::{Bracket, Role};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{
    Band, Interval, Point3, Predicate, Sign, Size, Sym, SymBudget, SymRetry, SymRules, Tol,
    UnitVec3, Vec3,
};
use test_utils::fuzz;

use super::carrier_distance::{Between, EndRunRead, Root, Run, RunReading, between, run_reading};

pub(crate) fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// All that a reading leaves on the record: its verdicts, and the questions
/// left open.
pub(crate) type Record = (Vec<(Predicate, Sign, Role)>, Vec<Predicate>);

/// `read`, and its record.
pub(crate) fn recorded<R>(read: impl FnOnce() -> R) -> (R, Record) {
    let bracket = Bracket::open();
    let out = read();
    let left = bracket.finish();
    let verdicts = left.verdicts.iter();
    let verdicts = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
    let open = left.escalations.iter().map(|e| e.predicate()).collect();
    (out, (verdicts, open))
}

/// `read` at two symbols that are each -1 to 1, at the scalar that a leaf is
/// certified at.
pub(crate) fn boxed<R>(read: impl Fn(Sym<Interval>, Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let unit = |n: u64| {
        let over = Interval::from_bounds(-1.0, 1.0);
        Sym::param_over(ParamSymbol::new(n), over, -1.0, 1.0)
    };
    let read = || read(unit(1), unit(2));
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), read).0
}

/// The members of such a box that a row reads: its middle and its corners.
pub(crate) const MEMBERS: [(f64, f64); 5] = [
    (-1.0, -1.0),
    (-1.0, 1.0),
    (0.0, 0.0),
    (1.0, -1.0),
    (1.0, 1.0),
];

/// A curve in the plane `z = 0` that touches a wall of radius 1 about the
/// origin at its top, or stands `depth` below it there, over `run` metres either
/// side of the top.
#[derive(Clone, Copy, Debug)]
struct Posed {
    /// The radius of the curve, a circle, or `None` for a line.
    radius: Option<f64>,
    /// The wall is a sphere, or a cylinder about `z`.
    sphere: bool,
    depth: f64,
    run: (f64, f64),
    /// How far the box moves the curve along `x` and `y`.
    moves: (f64, f64),
    /// Which reader walks the run.
    by: By,
}

#[derive(Clone, Copy, Debug)]
enum By {
    EndRule,
    Between(Root),
}

/// An answer: on the wall all along, off it somewhere, or neither shown.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    On,
    Off,
    Neither,
}

/// An answer, and all that the reading leaves on the record.
#[derive(Debug, PartialEq)]
struct Left {
    says: Says,
    record: Record,
}

impl Posed {
    /// The reading with the curve at `x` and `y` of its reach, each -1 to 1.
    fn read<T: StoresFoot>(&self, x: T, y: T) -> Left {
        let k = T::from_f64;
        let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
        let (x, y) = (x * k(self.moves.0), y * k(self.moves.1));
        let frame = geom::Frame::new(Point3::origin(), v(0.0, 0.0, 1.0), v(1.0, 0.0, 0.0));
        let radius = geom::Radius::fixture(k(1.0), Tol::witness());
        let wall = if self.sphere {
            Surface::Sphere { frame, radius }
        } else {
            Surface::Cylinder { frame, radius }
        };
        let top = k(1.0 - self.depth) + y;
        let curve = match self.radius {
            None => Curve3::Line(geom::Line {
                origin: Point3::new(x, top, k(0.0)),
                dir: UnitVec3::exact_x(),
            }),
            Some(r) => Curve3::circle(
                Point3::new(x, k(1.0 - self.depth - r) + y, k(0.0)),
                v(0.0, 0.0, 1.0),
                Size::fixture(k(r)),
                v(0.0, 1.0, 0.0),
            ),
        };
        let along = |at: f64| k(at / self.radius.unwrap_or(1.0));
        let (root, end) = (along(self.run.0), along(self.run.1));
        let (says, record) = recorded(|| match self.by {
            By::EndRule => match run_reading(&wall, &curve, Run { root, end }, band()) {
                RunReading::On => Says::On,
                RunReading::Off => Says::Off,
                RunReading::EndInGap(_) | RunReading::Uncertified(_) | RunReading::Unread => {
                    Says::Neither
                }
            },
            By::Between(on) => match between(&wall, &curve, (root, end), on, band()) {
                Between::Stays => Says::On,
                Between::Leaves => Says::Off,
                Between::Undecided(_) => Says::Neither,
            },
        });
        Left { says, record }
    }

    /// How far the run's root is off the wall, at `x` and `y` as in
    /// [`Self::read`].
    fn root_off(&self, x: f64, y: f64) -> f64 {
        self.off_at(self.run.0, x, y)
    }

    /// The farthest off the wall that a point of the run is, of 65 along it.
    fn farthest(&self, x: f64, y: f64) -> f64 {
        let (from, to) = self.run;
        let at = |k: u32| from + (to - from) * f64::from(k) / 64.0;
        (0..=64)
            .map(|k| self.off_at(at(k), x, y))
            .fold(0.0, f64::max)
    }

    /// How far off the wall the curve is, `along` metres from its top.
    fn off_at(&self, along: f64, x: f64, y: f64) -> f64 {
        let (x, top) = (x * self.moves.0, 1.0 - self.depth + y * self.moves.1);
        let (from, down) = self.radius.map_or((along, 0.0), |r| {
            let turn = along / r;
            (-r * turn.sin(), r * (1.0 - turn.cos()))
        });
        ((x + from).hypot(top - down) - 1.0).abs()
    }

    /// Why a definite answer over the box is no certificate, if it is none:
    /// something it leaves open, a member that answers and leaves another
    /// record, or one whose run is not as it says. A reader holds its run's root
    /// on the wall, so a member whose root is off it is none of these.
    fn parts(&self) -> Option<String> {
        let over = boxed(|x, y| self.read(x, y));
        if over.says == Says::Neither {
            return None;
        }
        if !over.record.1.is_empty() {
            return Some(format!("{self:?} leaves {:?} open", over.record.1));
        }
        MEMBERS.into_iter().find_map(|(x, y)| {
            if self.root_off(x, y) > band().zero() {
                return None;
            }
            let member = self.read::<f64>(x, y);
            let most = self.farthest(x, y);
            let wrong = match member.says {
                Says::On => most > band().escalate(),
                Says::Off => most < band().zero(),
                Says::Neither => return None,
            };
            (wrong || member != over).then(|| {
                format!("{self:?}, the member at ({x}, {y}), {most:e} off: {member:?} to {over:?}")
            })
        })
    }
}

/// **A definite answer leaves one verdict**, whatever was halved on the way to
/// it, over a box as at its members, by either reader. Red where the readings on
/// the way stay, open or decided.
#[test]
fn a_run_on_a_wall_is_one_verdict() {
    let throughout = EndRunRead::Throughout.erased();
    for by in [
        By::Between(Root::Read),
        By::Between(Root::Held),
        By::EndRule,
    ] {
        for (radius, depth, run, moves) in [
            (
                2.0,
                1.0866410123363362e-10,
                (-4.42500116675812e-5, 3.54348432231833e-5),
                (1.11934901566060e-5, 1.33e-14),
            ),
            (
                0.5,
                -1.2893981166497628e-10,
                (-4.26019620542141e-5, 3.80756594849374e-5),
                (8.87077833504316e-7, 9.2e-12),
            ),
        ] {
            let posed = Posed {
                radius: Some(radius),
                sphere: true,
                depth,
                run,
                moves,
                by,
            };
            assert_eq!(posed.parts(), None);
            // A run that meets the wall at its ends alone, 2e-8 off between.
            let bend = f64::abs(1.0 - 1.0 / radius);
            let end = (2.0 * 2e-8 / bend).sqrt();
            let leaves = Posed {
                depth: if radius > 1.0 { 2e-8 } else { -2e-8 },
                run: (-end, end),
                moves: (0.0, 0.0),
                by,
                ..posed
            };
            for (posed, says, sign) in [
                (posed, Says::On, Sign::Zero),
                (leaves, Says::Off, Sign::Positive),
            ] {
                let left = posed.read::<f64>(0.0, 0.0);
                let last = left.record.0.last().map(|v| (v.0, v.1));
                assert_eq!(
                    (left.says, last),
                    (says, Some((throughout, sign))),
                    "{posed:?}"
                );
            }
        }
    }
}

/// **An undecided run is no answer, and what it read stands**: a circle whose
/// run passes through the band's gap. [`between`] leaves the readings and what
/// they left open; the end rule, which refuses on what it is handed, leaves the
/// readings alone. Neither names the question that has no answer.
#[test]
fn an_undecided_run_leaves_what_it_read() {
    let throughout = EndRunRead::Throughout.erased();
    for by in [By::Between(Root::Read), By::EndRule] {
        let posed = Posed {
            radius: Some(0.5),
            sphere: true,
            depth: 0.0,
            run: (0.0, 7e-5),
            moves: (0.0, 0.0),
            by,
        };
        let left = posed.read::<f64>(0.0, 0.0);
        assert_eq!(left.says, Says::Neither, "{left:?}");
        assert!(!left.record.0.is_empty(), "{by:?}: {left:?}");
        assert!(left.record.0.iter().all(|v| v.0 != throughout), "{left:?}");
        if matches!(by, By::Between(_)) {
            assert!(!left.record.1.is_empty(), "{left:?}");
        }
    }
}

fn drawn(rng: &mut fuzz::Rng) -> Posed {
    let radius = [None, Some(2.0), Some(0.5)][rng.below(3)];
    let bend = radius.map_or(1.0, |r| f64::abs(1.0 - 1.0 / r));
    // How far from the touch the curve leaves the zero.
    let reach = (2.0 * band().zero() / bend).sqrt() * if rng.unit() < 0.8 { 1.0 } else { 4.0 };
    let run = (-reach * rng.range(-0.5, 1.1), reach * rng.range(-0.5, 1.1));
    let slide = f64::abs(run.1 - run.0) * rng.log_uniform(1e-2, 1e1);
    Posed {
        radius,
        sphere: rng.unit() < 0.5,
        depth: rng.range(-4e-10, 4e-10),
        run,
        moves: match rng.below(3) {
            0 => (slide, 0.0),
            1 => (0.0, rng.log_uniform(1e-14, 1e-9)),
            _ => (slide, rng.log_uniform(1e-14, 1e-10)),
        },
        by: match rng.below(3) {
            0 => By::Between(Root::Held),
            1 => By::Between(Root::Read),
            _ => By::EndRule,
        },
    }
}

/// **Every definite answer of a draw is a certificate**: it leaves nothing
/// open, and no closed member that answers leaves another record. Red where
/// the bounds that were halved on the way stay, open or decided: a box halves a
/// run where a member's bound decides it.
#[test]
fn a_drawn_run_on_a_wall_is_answered_as_every_members() {
    let mut rng = fuzz::pinned_sweep("run_on_a_wall", 0x6104_4990_bc9b_b839);
    let parted: Vec<_> = (0..4000).filter_map(|_| drawn(&mut rng).parts()).collect();
    let shown = &parted[..parted.len().min(6)];
    assert!(parted.is_empty(), "{} parted: {shown:#?}", parted.len());
}
