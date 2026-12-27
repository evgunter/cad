//! **Two cylinders on parallel axes, either of them elliptic, on the section
//! value**: they meet in the rulings through the common points of their
//! sections, none, two or four, and a pair that touches refuses by name.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::Surface;
use geom_brep::{ClassCarrier, ExtentBall, PairSection, SectionError, SectionRead};
use geom_core::test_support::RawEnds;
use geom_core::{Band, Decide, Dual, Interval, Point3, Real, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A wall by its section's centre in the plane square to the axes, the turn of
/// its longer axis there, and its semi-axes; round where they are one.
#[derive(Clone, Copy, Debug)]
struct Wall {
    at: [f64; 2],
    turn: f64,
    semi: [f64; 2],
}

const fn wall(at: [f64; 2], turn: f64, semi: [f64; 2]) -> Wall {
    Wall { at, turn, semi }
}

/// The axes' direction, and the two that the sections are placed along.
fn axes<T: Real>() -> [Vec3<T>; 3] {
    let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z).map(T::from_f64);
    let a = v(0.3, 0.1, 1.0).normalize();
    let x = v(1.0, 0.4, 0.0);
    let x = (x - a * a.dot(x)).normalize();
    [a, x, a.cross(x)]
}

impl Wall {
    /// The wall at `T`, its frame `up` along the axis, `back` running down it,
    /// its centre moved by `by` along the first direction.
    fn at<T: Decide>(self, up: f64, back: bool, by: T) -> Surface<T> {
        let [a, x, y] = axes::<T>();
        let of = T::from_f64;
        let (s, c) = of(self.turn).sin_cos();
        let origin = Point3::new(of(0.05), of(-0.02), of(0.1))
            + x * (of(self.at[0]) + by)
            + y * of(self.at[1])
            + a * of(up);
        let axis = if back { T::zero() - T::one() } else { T::one() };
        let frame = geom::Frame::new(origin, a * axis, x * c + y * s);
        let [semi_u, semi_v] = self.semi.map(of);
        if self.semi[0].to_bits() == self.semi[1].to_bits() {
            return Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(semi_u, Tol::witness()),
            };
        }
        Surface::EllipticCylinder {
            frame,
            section: geom::SectionAxes::fixture(semi_u, semi_v, Tol::witness()),
        }
    }

    /// The section's form at the point `(x, y)` of the plane.
    fn form(self, [x, y]: [f64; 2]) -> f64 {
        let (s, c) = self.turn.sin_cos();
        let (dx, dy) = (x - self.at[0], y - self.at[1]);
        ((dx * c + dy * s) / self.semi[0]).powi(2) + ((dy * c - dx * s) / self.semi[1]).powi(2)
            - 1.0
    }

    fn point(self, t: f64) -> [f64; 2] {
        let ((s, c), (st, ct)) = (self.turn.sin_cos(), t.sin_cos());
        let (p, q) = (self.semi[0] * ct, self.semi[1] * st);
        [self.at[0] + p * c - q * s, self.at[1] + p * s + q * c]
    }

    /// **Where this section crosses `other`**, off the two alone: the sign
    /// changes of the other's form round this one, each bisected.
    fn crossings(self, other: Self) -> Vec<[f64; 2]> {
        let n = 100_003;
        let read = |t: f64| other.form(self.point(t));
        let at = |k: u32| 0.123 + TAU * f64::from(k) / f64::from(n);
        (0..n)
            .filter(|&k| (read(at(k)) < 0.0) != (read(at(k + 1)) < 0.0))
            .map(|k| {
                let (mut lo, mut hi) = (at(k), at(k + 1));
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if (read(mid) < 0.0) == (read(lo) < 0.0) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                self.point(0.5 * (lo + hi))
            })
            .collect()
    }
}

fn read_pair<T: Decide>(a: &Surface<T>, b: &Surface<T>) -> Result<PairSection<T>, SectionError> {
    let region = ExtentBall::fixture(Point3::origin(), T::from_f64(2.0));
    match geom_brep::pair_section(a, b, Some(region), None::<geom_core::NoLane>, band())? {
        SectionRead::Built(section) => Ok(section),
        SectionRead::Elsewhere(door) => panic!("read elsewhere: {door:?}"),
    }
}

/// The rulings' places in the plane of the sections, each the line listed for
/// it, which runs along the axes.
fn places<T: Decide>(section: &PairSection<T>) -> Vec<[T; 2]> {
    let [a, x, y] = axes::<T>();
    let foot = Point3::new(T::from_f64(0.05), T::from_f64(-0.02), T::from_f64(0.1));
    section
        .counted()
        .expect("counted")
        .iter()
        .map(|c| {
            let ClassCarrier::Span { curve, span } = &c.carrier else {
                panic!("a ruling: {c:?}")
            };
            let line = curve.as_line().expect("a line");
            let off = line.dir.get().cross(a).norm();
            assert!(!(off - T::from_f64(1e-12)).is_poison());
            let w = curve.eval(span.0) - foot;
            [w.dot(x), w.dot(y)]
        })
        .collect()
}

/// The pairs, and how many rulings each meets in.
fn pairs() -> Vec<(&'static str, Wall, Wall, usize)> {
    let slim = wall([0.0, 0.0], 0.3, [0.5, 0.2]);
    vec![
        ("clear", slim, wall([0.9, 0.1], 1.0, [0.3, 0.2]), 0),
        ("one inside", slim, wall([0.1, 0.03], 0.8, [0.12, 0.05]), 0),
        (
            "about one axis, one inside",
            slim,
            wall([0.0, 0.0], 0.3, [0.6, 0.3]),
            0,
        ),
        ("overlapping", slim, wall([0.4, 0.1], 1.0, [0.3, 0.2]), 2),
        (
            "a round one across the end",
            slim,
            wall([0.45, 0.1], 0.0, [0.2, 0.2]),
            2,
        ),
        (
            "a round one across the middle",
            slim,
            wall([0.0, 0.0], 0.0, [0.3, 0.3]),
            4,
        ),
        (
            "across each other",
            slim,
            wall([0.02, 0.01], 0.3 + 0.5 * PI, [0.45, 0.25]),
            4,
        ),
        (
            "across the end of the longer axis",
            wall([0.0, 0.0], 0.0, [0.5, 0.2]),
            wall([0.5, 0.3], 0.0, [0.3, 0.3]),
            2,
        ),
        (
            "turned a little",
            slim,
            wall([0.0, 0.0], 0.31, [0.5, 0.2]),
            4,
        ),
        (
            "overlapping but for a cap",
            slim,
            wall([0.0, 0.25], 0.3, [0.45, 0.4]),
            2,
        ),
        (
            "a slender one",
            wall([0.0, 0.0], 0.3, [1.0, 0.02]),
            wall([0.2, 0.0], 1.2, [0.4, 0.3]),
            4,
        ),
        (
            "nearly a round one's",
            wall([0.0, 0.0], 0.3, [0.5, 0.499]),
            wall([0.0, 0.0], 0.0, [0.4995, 0.4995]),
            4,
        ),
    ]
}

/// **The rulings are the sections' common points**, against each section's own
/// equation sampled round the other, in either order of the two, with either
/// frame anywhere along its axis and running either way.
///
/// Mutant: the second section cut where its own frame stands and not at the
/// region's foot on its axis.
#[test]
fn parallel_walls_meet_where_their_sections_cross() {
    for (what, one, two, count) in pairs() {
        let want = one.crossings(two);
        assert_eq!(want.len(), count, "{what}: the sections cross");
        for (up, back) in [(0.0, false), (0.7, true)] {
            let (a, b) = (one.at::<f64>(0.0, false, 0.0), two.at::<f64>(up, back, 0.0));
            for (a, b) in [(&a, &b), (&b, &a)] {
                let got = read_pair(a, b).unwrap_or_else(|e| panic!("{what}: {e}"));
                assert!(got.tangency().is_none(), "{what}: transverse");
                let got = places(&got);
                assert_eq!(got.len(), count, "{what}");
                for w in &want {
                    let near = got
                        .iter()
                        .map(|p| (p[0] - w[0]).hypot(p[1] - w[1]))
                        .fold(f64::INFINITY, f64::min);
                    assert!(near < 1e-11, "{what}: {w:?} is {near:e} off every ruling");
                }
            }
        }
    }
}

/// **At the enclosure scalar the count is the same and each ruling's place
/// holds the crossing.**
#[test]
fn parallel_walls_meet_alike_at_an_enclosure() {
    for (what, one, two, count) in pairs() {
        let zero = Interval::from_f64(0.0);
        let (a, b) = (one.at(0.0, false, zero), two.at(0.4, false, zero));
        let got = read_pair::<Interval>(&a, &b).unwrap_or_else(|e| panic!("{what}: {e}"));
        let got = places(&got);
        assert_eq!(got.len(), count, "{what}");
        for w in one.crossings(two) {
            let held = got.iter().any(|p| {
                p.iter().zip(w).all(|(p, w)| {
                    p.lo() - 1e-13 <= w && w <= p.hi() + 1e-13 && p.hi() - p.lo() < 1e-9
                })
            });
            assert!(held, "{what}: {w:?} in none of {got:?}");
        }
    }
}

/// **Two walls of one section stand apart by their centres alone**: moved a
/// clear distance, they are no one surface, and meet where the sections do.
///
/// Mutant, red: the distance between the centres left out of how far apart two
/// sections stand, which tells the two one surface.
#[test]
fn one_section_moved_is_another_wall() {
    for semi in [[0.5, 0.2], [0.5, 0.02], [0.5, 0.499]] {
        for (at, count) in [
            ([0.3, 0.0], 2),
            ([0.0, 0.01], 2),
            ([1e-3, 1e-3], 2),
            ([-0.2, 0.004], 2),
            ([1.1, 0.0], 0),
            ([0.9, 0.9], 0),
        ] {
            for turn in [0.0, 0.7, 2.0] {
                let what = format!("{semi:?} by {at:?} at {turn}");
                let (s, c) = f64::sin_cos(turn);
                let moved = [at[0] * c - at[1] * s, at[0] * s + at[1] * c];
                let (one, two) = (wall([0.0; 2], turn, semi), wall(moved, turn, semi));
                let (a, b) = (one.at::<f64>(0.0, false, 0.0), two.at(0.3, true, 0.0));
                for (a, b) in [(&a, &b), (&b, &a)] {
                    let got = read_pair(a, b).unwrap_or_else(|e| panic!("{what}: {e}"));
                    let got = places(&got);
                    assert_eq!(got.len(), count, "{what}");
                    for p in got {
                        for w in [one, two] {
                            assert!(w.form(p).abs() < 1e-9, "{what}: {p:?}");
                        }
                    }
                }
            }
        }
    }
}

/// **A ruling moves as the crossing does** when one wall slides across the
/// other: its derivative against the crossings a hair either way.
///
/// Mutant: the step to the meeting dropped, which leaves the bracket's own
/// place, with no derivative.
#[test]
fn a_parallel_walls_ruling_moves_with_the_walls() {
    let h = 1e-6;
    for (what, one, two, count) in pairs() {
        if count == 0 {
            continue;
        }
        let zero = Dual::<f64, f64>::from_f64(0.0);
        let by = Dual::new(0.0, 1.0);
        let got = read_pair(&one.at(0.0, false, zero), &two.at(0.0, false, by)).unwrap();
        let slid = |by: f64| {
            let two = Wall {
                at: [two.at[0] + by, two.at[1]],
                ..two
            };
            one.crossings(two)
        };
        let (back, on) = (slid(-h), slid(h));
        for p in places(&got) {
            let near = |at: &[[f64; 2]]| {
                *at.iter()
                    .min_by(|a, b| {
                        let d = |q: &[f64; 2]| (q[0] - p[0].value).hypot(q[1] - p[1].value);
                        d(a).total_cmp(&d(b))
                    })
                    .unwrap()
            };
            let (b, f) = (near(&back), near(&on));
            for i in 0..2 {
                let want = (f[i] - b[i]) / (2.0 * h);
                let got = p[i].deriv;
                let slack = 1e-4 * (1.0 + want.abs());
                assert!((got - want).abs() < slack, "{what}: {got} for {want}");
            }
        }
    }
}

/// **Walls that touch are told by the band, and never counted wrong**: slid
/// along the line of their centres through a touch from outside, one from
/// inside, and one beside two crossings, by `gap`. A thousand ε off it the count
/// is the sections' own; on it the pose refuses as a tangency; and nothing
/// between counts what the sections do not have.
///
/// Mutant: the stretches that the walk leaves unread passed over.
#[test]
fn parallel_walls_that_touch_refuse_by_name() {
    let slim = wall([0.0, 0.0], 0.0, [0.5, 0.2]);
    let round = |x: f64, r: f64| wall([x, 0.0], 0.0, [r, r]);
    let eps = Tol::witness().eps();
    for (what, at, r, counts) in [
        ("from outside", 0.7, 0.2, [2, 0]),
        ("from inside", 0.45, 0.05, [0, 2]),
        // The round one holds the slim one's end and touches it at `x = 0.5`.
        ("beside two crossings", 0.2, 0.3, [4, 2]),
    ] {
        let one = slim.at::<f64>(0.0, false, 0.0);
        let read = |gap: f64| read_pair(&one, &round(at + gap, r).at::<f64>(0.0, false, 0.0));
        for gap in [0.0, 1.0, 3.0, 10.0, 30.0, 100.0, 1e3] {
            for (side, count) in [-1.0, 1.0].into_iter().zip(counts) {
                let by = side * gap * eps;
                match read(by) {
                    Ok(section) => {
                        assert!(gap > 0.0, "{what}: a touch is counted");
                        let got = section.counted().unwrap().len();
                        assert_eq!(got, count, "{what}, {by:e}");
                    }
                    Err(e) => {
                        assert!(gap < 1e3, "{what}, {by:e}: {e}");
                        let named = matches!(e, SectionError::Pinched { .. });
                        let band = matches!(e, SectionError::Escalated(_));
                        assert!(named || (band && gap > 0.0), "{what}, {by:e}: {e}");
                    }
                }
            }
        }
        // At the enclosure scalar alike.
        let of = |gap: f64| {
            let zero = Interval::from_f64(0.0);
            let two = round(at + gap, r).at(0.0, false, zero);
            read_pair(&slim.at(0.0, false, zero), &two)
        };
        let touching = of(0.0);
        assert!(
            touching.is_err(),
            "{what}: an enclosure of a touch is counted"
        );
        for (side, count) in [-1.0, 1.0].into_iter().zip(counts) {
            let section = of(side * 1e3 * eps).unwrap_or_else(|e| panic!("{what}: {e}"));
            assert_eq!(section.counted().unwrap().len(), count, "{what}, {side}");
        }
    }
}

/// **One wall stated twice is one surface**: from another origin on its axis,
/// run the other way, and with its axes exchanged.
///
/// Mutant: the second section's turn not set the first's way.
#[test]
fn a_wall_beside_itself_is_one_surface() {
    let slim = wall([0.0, 0.0], 0.3, [0.5, 0.2]);
    let across = wall([0.0, 0.0], 0.3 + 0.5 * PI, [0.2, 0.5]);
    let one = slim.at::<f64>(0.0, false, 0.0);
    for (what, two) in [
        ("along", slim.at::<f64>(0.6, false, 0.0)),
        ("back", slim.at::<f64>(0.6, true, 0.0)),
        ("across", across.at::<f64>(0.0, false, 0.0)),
        ("across, back", across.at::<f64>(0.0, true, 0.0)),
    ] {
        let got = read_pair(&one, &two);
        assert!(
            matches!(got, Err(SectionError::CoincidentSurfaces)),
            "{what}: {got:?}"
        );
    }
}
