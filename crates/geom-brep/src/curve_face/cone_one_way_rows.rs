//! **A line that goes one way across a cone over its run**
//! (`EdgeFacePose::ConeAcross`, `line_quadric::one_way`), parallel to a
//! generator or not: its one root against the cone's quadric form in exact
//! arithmetic, and over a box against its members.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::test_support::RawEnds;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Interval, Point3, Real, Tol, UnitVec3, Vec3};

use super::OnSpan;
use super::line_quadric::{
    ConeRoots, ConeWay, cone_factor, cone_stand_off, line_cone_quadratic, line_cone_roots, one_way,
};
use crate::exact_q::Q;
use crate::roots::Unsettled;

/// A pose of the one question: a line, a cone and a run.
#[derive(Clone, Copy, Debug)]
struct Asked {
    line: geom::Line<f64>,
    cone: geom::Line<f64>,
    slope: f64,
    run: (f64, f64),
}

impl Asked {
    fn read(&self, band: Band) -> Option<Result<ConeRoots<f64>, Unsettled>> {
        let slope = geom::ConeSlope::fixture(self.slope);
        line_cone_roots(self.line, (self.cone, slope), self.run, band).ok()
    }

    /// The line's point at `t` less the apex, its direction and the axis, in
    /// exact arithmetic on the numbers held.
    fn exact(&self, t: f64) -> [[Q; 3]; 3] {
        let q = |v: [f64; 3]| v.map(Q::of);
        let from = q(self.line.origin.to_array());
        let along = q(self.line.dir.get().to_array());
        let apex = q(self.cone.origin.to_array());
        let t = Q::of(t);
        let w = [0, 1, 2].map(|i| from[i].add(&along[i].mul(&t)).sub(&apex[i]));
        [w, along, q(self.cone.dir.get().to_array())]
    }

    /// `(x·k)(y·k)(1 + s²)` and `(x·y)|k|²`, whose difference is the cone's
    /// quadric form for the axis `k` and the slope `s`.
    fn form(&self, [x, y, k]: [&[Q; 3]; 3]) -> [Q; 2] {
        let dot = |a: &[Q; 3], b: &[Q; 3]| {
            let by = |i: usize| a[i].mul(&b[i]);
            by(0).add(&by(1)).add(&by(2))
        };
        let s = Q::of(self.slope);
        let wide = Q::of(1.0).add(&s.mul(&s));
        [
            dot(x, k).mul(&dot(y, k)).mul(&wide),
            dot(x, y).mul(&dot(k, k)),
        ]
    }

    /// Whether the line at `t` is inside either nappe.
    fn inside(&self, t: f64) -> bool {
        let [w, _, k] = self.exact(t);
        let [along, whole] = self.form([&w, &w, &k]);
        !along.le(&whole)
    }

    /// Whether the line at `t` is going inward.
    fn inward(&self, t: f64) -> bool {
        let [w, d, k] = self.exact(t);
        let [along, whole] = self.form([&w, &d, &k]);
        !along.le(&whole)
    }
}

/// The band of half-width `eps`, `K = 10`.
fn band(eps: f64) -> Band {
    Band::new(eps, 10.0 * eps).unwrap()
}

/// The line through the point of the cone `slope` about `axis` at the
/// `slant` along the generator at azimuth 0, its direction the generator's at
/// `azimuth`, turned `off` radians from it toward the axis. At `off = 0` it is
/// parallel to that generator, and the quadratic's lead is zero. Parameter 0 is
/// the point.
fn across(
    (apex, axis): (Point3<f64>, Vec3<f64>),
    slope: f64,
    (slant, azimuth, off): (f64, f64, f64),
) -> geom::Line<f64> {
    let (u, v) = axis.orthonormal_basis();
    let half = slope.atan();
    let generator = |azimuth: f64, half: f64| {
        axis * half.cos() + (u * azimuth.cos() + v * azimuth.sin()) * half.sin()
    };
    geom::Line {
        origin: apex + generator(0.0, half) * slant,
        dir: UnitVec3::along(generator(azimuth, half - off)),
    }
}

/// **The one root of a drawn run is where the exact form changes sign**: cones
/// from a needle to a nearly flat one, at sizes from a millimetre to a thousand
/// kilometres, on either nappe, by lines whose lead runs from nothing past the
/// band's edge to either side, at the three ε. The form changes sign within
/// `32u` of the apex's distance of the root, over the slope that it crosses at,
/// and an end of the run that the root is past has the sign of the other end. A
/// miss has one sign wherever it is read. The root's way is the exact form's over
/// the run, and its place in the two that a longer run of the line reads.
///
/// Mutants: the root read off the far arm; the root divided by the lead; the
/// quadratic formed in the square of the apex's distance.
#[test]
fn the_one_root_of_a_drawn_run_is_where_the_exact_form_changes_sign() {
    let mut r = test_utils::fuzz::start("the one root of a line across a cone");
    let (mut one, mut on_the_run, mut past, mut parallel, mut missed) = (0, 0, 0, 0, 0);
    let mut both = 0;
    for n in 0..test_utils::fuzz::scaled(6000) {
        let eps = [1e-6, 1e-9, 1.37e-12][n % 3];
        let size = r.log_uniform(1e-3, 1e6);
        let slope = r.log_uniform(1e-2, 1e2);
        let axis = UnitVec3::along(Vec3::new(
            r.range(-1.0, 1.0),
            r.range(-1.0, 1.0),
            r.range(0.1, 1.0),
        ));
        let apex = Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let length = size * r.log_uniform(1e-2, 3.0);
        // The lead over the run in multiples of the zero, or a turn of no small
        // size.
        let off = match r.below(4) {
            0 => 0.0,
            1 => r.range(-12.0, 12.0) * eps / length,
            2 => r.range(-1e3, 1e3) * eps / length,
            _ => r.range(-0.2, 0.2),
        };
        let slant = if r.below(3) == 0 { -size } else { size };
        let azimuth = r.range(0.05, core::f64::consts::PI);
        let from = -length * r.range(-0.4, 1.4);
        let asked = Asked {
            line: across((apex, axis.get()), slope, (slant, azimuth, off)),
            cone: geom::Line {
                origin: apex,
                dir: axis,
            },
            slope,
            run: (from, from + length),
        };
        let (t, goes) = match asked.read(band(eps)) {
            Some(Ok(ConeRoots::One(root, way))) => (root, way),
            Some(Ok(ConeRoots::Miss)) => {
                missed += 1;
                let (lo, hi) = asked.run;
                let at = |k: u32| asked.inside(lo + (hi - lo) * f64::from(k) / 8.0);
                assert!((1..=8).all(|k| at(k) == at(0)), "{asked:?} ε {eps}: a miss");
                continue;
            }
            _ => continue,
        };
        one += 1;
        parallel += usize::from(off == 0.0);
        let (lo, hi) = asked.run;
        // The least that the residual falls by along the line at a root.
        let cone = (asked.cone, geom::ConeSlope::fixture(asked.slope));
        let way = one_way(
            &line_cone_quadratic(asked.line, cone.0, cone.1, asked.run),
            asked.run,
            1.0,
        );
        let falls = 2.0 * way.least / cone_factor(asked.line, cone, asked.run);
        let reach = (asked.line.origin - asked.cone.origin).norm() + t.abs();
        let by = 32.0 * geom_core::UNIT_ROUNDOFF * reach / falls;
        let label = format!("{asked:?} ε {eps}: root {t}, within {by:e}");
        assert_eq!(asked.inward(lo), asked.inward(hi), "{label}");
        assert_eq!(goes == ConeWay::In, asked.inward(lo), "{label}: {goes:?}");
        if t > lo - by && t < hi + by {
            on_the_run += 1;
            assert_ne!(asked.inside(t - by), asked.inside(t + by), "{label}");
            let longer = Asked {
                run: (lo - 40.0 * length, hi + 40.0 * length),
                ..asked
            };
            if let Some(Ok(ConeRoots::Two(ts))) = longer.read(band(eps)) {
                both += 1;
                let nearer = (ts[1] - t).abs() < (ts[0] - t).abs();
                assert_eq!(usize::from(nearer), goes as usize, "{label}: of {ts:?}");
            }
        } else {
            past += 1;
            assert_eq!(asked.inside(lo), asked.inside(hi), "{label}");
        }
    }
    let floor = test_utils::fuzz::scaled(6000) / 20;
    assert!(
        one > 5 * floor
            && on_the_run > 5 * floor
            && missed > 5 * floor
            && parallel > floor
            && both > floor,
        "{one} one-way runs, {on_the_run} with the root on them, {past} past an end, {parallel} \
         parallel to a generator, {both} read with the other on a longer run, and {missed} \
         misses"
    );
}

/// **A slope of rounding is not read to go one way** (`line_quadric::one_way`):
/// lines along a cone's own generator, turned off it by about its rounding and
/// stated up to a thousand kilometres from the run that they are read over.
/// Where the reading clears the least ε's band, the exact slope has one sign at
/// the run's two ends.
#[test]
fn a_slope_of_rounding_is_not_read_to_go_one_way() {
    let mut r = test_utils::fuzz::start("a generator read against its cone from afar");
    for _ in 0..test_utils::fuzz::scaled(4000) {
        let far = r.log_uniform(1e3, 1e6);
        let size = r.log_uniform(1e-1, 1e2);
        let slope = r.log_uniform(1e-1, 1e1);
        let axis = UnitVec3::along(Vec3::new(
            r.range(-1.0, 1.0),
            r.range(-1.0, 1.0),
            r.range(0.1, 1.0),
        ));
        let apex = Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let off = r.range(-1.0, 1.0) * f64::EPSILON * far / size;
        let from = size * r.range(0.1, 2.0) - far;
        let asked = Asked {
            line: across((apex, axis.get()), slope, (far, 0.0, off)),
            cone: geom::Line {
                origin: apex,
                dir: axis,
            },
            slope,
            run: (from, from + size),
        };
        let (lo, hi) = asked.run;
        let held = geom::ConeSlope::fixture(slope);
        let centred = line_cone_quadratic(asked.line, asked.cone, held, asked.run);
        let factor = cone_factor(asked.line, (asked.cone, held), asked.run);
        let read = one_way(&centred, asked.run, factor);
        if read.clear > 1.37e-11 {
            assert_eq!(
                asked.inward(lo),
                asked.inward(hi),
                "{asked:?}: {}",
                read.clear
            );
        }
    }
}

/// The right cone about `+z` from the origin.
const RIGHT: f64 = 1.0;

fn upright() -> geom::Line<f64> {
    geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_z(),
    }
}

fn segment(origin: [f64; 3], dir: [f64; 3], run: (f64, f64), slope: f64) -> Asked {
    Asked {
        line: geom::Line {
            origin: Point3::from_array(origin),
            dir: UnitVec3::along(Vec3::from_array(dir)),
        },
        cone: upright(),
        slope,
        run,
    }
}

/// **Where a parallel line's one root is, and where it has none.** The line
/// `(1/2 + z, 0, z)` is parallel to the right cone's generator and crosses the
/// double cone once, at `z = −1/4`, on the nappe below the apex:
///
/// - over a run that holds the place, the root is there: which nappe it is on is
///   the reader's to ask of the point;
/// - over the runs beside it, the line stands clear;
/// - over a run from the place on, it is at the run's end;
/// - a parallel line in the generator's own tangent plane goes no way across it,
///   and misses it, as one beside its own nappe does by the same distance all
///   along;
/// - a generator itself is not answered.
#[test]
fn a_line_parallel_to_a_generator_crosses_the_double_cone_once() {
    let b = Band::linear(Tol::witness()).unwrap();
    let s = core::f64::consts::FRAC_1_SQRT_2;
    let at = -0.25 / s;
    for run in [(0.0, 2.0), (-3.0, -1.0)] {
        let got = segment([0.5, 0.0, 0.0], [1.0, 0.0, 1.0], run, RIGHT).read(b);
        assert!(
            matches!(got, Some(Ok(ConeRoots::Miss))),
            "over {run:?}: {got:?}"
        );
    }
    for run in [(-2.0, 2.0), (at, 1.0), (-1.0, at), (-1e3, 1e3)] {
        let got = segment([0.5, 0.0, 0.0], [1.0, 0.0, 1.0], run, RIGHT).read(b);
        let Some(Ok(ConeRoots::One(t, _))) = got else {
            panic!("over {run:?}: {got:?}");
        };
        assert!((t - at).abs() < 1e-12, "over {run:?}: {t}, not {at}");
    }
    let along = |from| segment(from, [1.0, 0.0, 1.0], (0.0, 2.0), RIGHT).read(b);
    let got = along([0.0, 0.5, 0.0]);
    assert!(
        matches!(got, Some(Ok(ConeRoots::Miss))),
        "in the tangent plane: {got:?}"
    );
    let got = along([1.0, 0.0, 1.0]);
    assert!(
        matches!(got, Some(Err(Unsettled::Degenerate))),
        "a generator: {got:?}"
    );
}

/// **A line beside a needle's generator is read off it**: a tapered tube's two
/// walls, a tenth of a metre apart and all but upright, their cones' apexes tens
/// of metres to hundreds of kilometres away, at the coarsest ε. The bore's
/// ruling crosses the outside's double cone far past the run, if the taper lets
/// that be told, and misses it on the run. Red where the readings are taken on
/// the apex's distance.
#[test]
fn a_ruling_beside_a_needles_wall_does_not_meet_it() {
    let b = band(1e-6);
    for taper in [1e-2, 1e-3, 1e-4, 1e-5, 1e-6] {
        let (bore, outside, height) = (0.3, 0.4, 0.5);
        let asked = Asked {
            line: geom::Line {
                origin: Point3::new(bore, 0.0, 0.0),
                dir: UnitVec3::along(Vec3::new(taper, 0.0, 1.0)),
            },
            cone: geom::Line {
                origin: Point3::new(0.0, 0.0, -outside / taper),
                dir: UnitVec3::exact_z(),
            },
            slope: taper,
            run: (0.0, height),
        };
        match asked.read(b) {
            Some(Ok(ConeRoots::Miss)) => {}
            Some(Ok(ConeRoots::One(t, _))) => assert!(!(-0.1..=0.6).contains(&t), "{taper}: {t}"),
            got => panic!("{taper}: {got:?}"),
        }
    }
}

/// **A run past a cone that the line turns back from misses it**: a line square
/// to the axis beside the cone, read over a run past its nearest, where it goes
/// one way and never meets the cone, so the discriminant is negative. It stands
/// clear, which is asked first.
#[test]
fn a_run_past_a_lines_nearest_misses_the_cone() {
    let b = Band::linear(Tol::witness()).unwrap();
    // Nearest the cone at parameter 0, a tenth outside it, and going away.
    let asked = segment([0.0, 1.1, 1.0], [1.0, 0.0, 0.0], (1.0, 1.2), RIGHT);
    let got = asked.read(b);
    assert!(matches!(got, Some(Ok(ConeRoots::Miss))), "{got:?}");
    assert!(!asked.inside(1.0) && !asked.inside(1.2) && !asked.inside(0.0));
}

/// **A short edge is not taken for a parallel one**: tenth-millimetre edges
/// across a cone of a millimetre's size at `ε = 10⁻⁶`, turned up to 15° off a
/// generator, where the lead over so short a run is in the band. Each has its
/// one root, at the place it was drawn through.
#[test]
fn a_short_edge_near_a_generators_direction_has_its_root() {
    let b = band(1e-6);
    let (mut asked, mut leads) = (0, 0);
    for azimuth in [1.6, 2.4, 3.1] {
        for step in -15..=15 {
            let off = f64::from(step).to_radians();
            let line = across(
                (Point3::origin(), Vec3::unit_z()),
                RIGHT,
                (1e-3, azimuth, off),
            );
            let pose = Asked {
                line,
                cone: upright(),
                slope: RIGHT,
                run: (-4e-5, 6e-5),
            };
            let lead = (line.dir.get().z.powi(2) - 0.5).abs() * 6e-5;
            leads += usize::from(lead < 1e-5);
            asked += 1;
            let got = pose.read(b);
            let Some(Ok(ConeRoots::One(t, _))) = got else {
                panic!("azimuth {azimuth}, {step}° off: {got:?}");
            };
            assert!(t.abs() < 1e-15, "azimuth {azimuth}, {step}° off: {t:e}");
        }
    }
    assert!(leads > asked / 2, "{leads} of {asked} leads in the band");
}

/// **A box answers as its members do, with their record**: the plate's cone
/// `1.1 − 0.1 z` and a ruling of the disc's, `0.9 + 0.1 z`, from the bottom past
/// the circle where they meet, whose lead is zero, with a radius, a slope or a
/// height moving by a thousandth and by a millionth, and by the band. Every root
/// a member reads is in the box's. Red where the lead is read first: it is
/// undecided over the box and decided at its ends.
#[test]
fn a_box_about_a_parallel_line_reads_as_its_members() {
    fn read<T: crate::ScalarLanes>(p: T, moves: usize) -> Option<ConeRoots<T>> {
        let f = T::from_f64;
        let by = |k: usize| if k == moves { p } else { T::zero() };
        // The cone of slope `s` down from its apex at height 11, and the line
        // up from radius 0.9 at the bottom to 1 at the top.
        let slope = geom::ConeSlope::fixture(f(0.1) + by(0));
        let foot = Point3::new(f(0.9) + by(1), T::zero(), T::zero());
        let top = Point3::new(f(1.0) + by(2), T::zero(), f(1.0) + by(3));
        let along = top - foot;
        let line = geom::Line {
            origin: foot,
            dir: UnitVec3::along(along),
        };
        let cone = geom::Line {
            origin: Point3::new(T::zero(), T::zero(), f(11.0) + by(4)),
            dir: UnitVec3::exact_z(),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        line_cone_roots(
            line,
            (cone, slope),
            (T::zero(), along.norm() * f(1.5)),
            band,
        )
        .ok()?
        .ok()
    }
    let tol = Tol::witness();
    let mut tally = Tally::default();
    for moves in 0..5 {
        for half in [1e-3, 1e-6, 10.0 * tol.eps(), tol.eps()] {
            let held = core::cell::Cell::new(None);
            trial(
                &mut tally,
                (half, tol),
                |p| match read(p, moves)? {
                    ConeRoots::One(t, way) => {
                        held.set(Some((t, way)));
                        Some("one")
                    }
                    ConeRoots::Two(_) => Some("two"),
                    ConeRoots::Miss => Some("miss"),
                    ConeRoots::Apex(_) => Some("apex"),
                },
                |p| {
                    let ConeRoots::One(t, way) = read(p, moves)? else {
                        return Some("another");
                    };
                    let (over, goes): (Interval, _) = held.get().unwrap();
                    assert_eq!(way, goes, "{moves} at {p:e}");
                    let (lo, hi) = (over.lo(), over.hi());
                    assert!(lo <= t && t <= hi, "{moves} at {p:e}: {t} off [{lo}, {hi}]");
                    Some("one")
                },
                || format!("the {moves}th length ±{half:e}"),
            );
        }
    }
    tally.holds("a line across a cone over a box", 20);
}

/// **A box near a generator's direction reads a root as near as its members
/// do**: lines a hundredth to a ten-thousandth of a radian off a generator of a
/// right cone, crossing it a metre from its apex, with a coordinate of either end
/// moved by a millionth. The root on the run holds every member's, and is as
/// wide as they stand apart, to a factor of ten, or as the coordinate moves:
/// across the plane of the line and the axis the members' root moves by less.
/// Red where no root is read again at its own place: the first reading's roots
/// are over the leading term, whose box is wide against its size there.
#[test]
fn a_box_near_a_generators_direction_reads_a_root_as_its_members_do() {
    /// The roots on the run, two metres of the line about its crossing.
    fn read<T: crate::ScalarLanes>(
        (off, turn): (f64, f64),
        (moves, by): (usize, T),
    ) -> Option<Vec<T>> {
        let f = T::from_f64;
        let add = |k: usize, x: f64| if k == moves { f(x) + by } else { f(x) };
        let s = core::f64::consts::FRAC_1_SQRT_2;
        // Off the generator through `(s, 0, s)`: across the wall, and round it.
        let d = [s - off * s, turn * off, s + off * s];
        let from = [s - d[0], -d[1], s - d[2]];
        let to = [s + d[0], d[1], s + d[2]];
        let foot = Point3::new(add(0, from[0]), add(1, from[1]), add(2, from[2]));
        let head = Point3::new(add(3, to[0]), add(4, to[1]), add(5, to[2]));
        let along = head - foot;
        let line = geom::Line {
            origin: foot,
            dir: UnitVec3::along(along),
        };
        let cone = geom::Line {
            origin: Point3::new(T::zero(), T::zero(), T::zero()),
            dir: UnitVec3::exact_z(),
        };
        let band = Band::new(1e-9, 1e-8).unwrap();
        let slope = geom::ConeSlope::fixture(f(1.0));
        match line_cone_roots(line, (cone, slope), (T::zero(), along.norm()), band) {
            Ok(Ok(ConeRoots::Two(ts))) => Some(ts.to_vec()),
            Ok(Ok(ConeRoots::One(t, _))) => Some(vec![t]),
            _ => None,
        }
    }
    let half = 1e-6;
    let (mut judged, mut wide) = (0, Vec::new());
    for off in [1e-2, 1e-3, 1e-4] {
        for turn in [0.0, 0.5, 2.0] {
            for moves in 0..6 {
                let pose = (off, turn);
                let Some(over) = read(pose, (moves, Interval::from_bounds(-half, half))) else {
                    continue;
                };
                // The crossing a metre along the run.
                let near = |t: &f64| (t - 1.0).abs() < 0.3;
                let members: Vec<f64> = [-1.0, -0.5, 0.0, 0.5, 1.0]
                    .into_iter()
                    .filter_map(|k| read(pose, (moves, k * half))?.into_iter().find(near))
                    .collect();
                let held = |t: f64| over.iter().find(|o| o.lo() <= t && t <= o.hi());
                let Some(root) = held(members[0]) else {
                    panic!("the box holds its members' root")
                };
                for &t in &members {
                    assert!(root.lo() <= t && t <= root.hi(), "{pose:?} {moves}: {t}");
                }
                let apart = members.iter().fold(f64::MIN, |a, t| a.max(*t))
                    - members.iter().fold(f64::MAX, |a, t| a.min(*t));
                judged += 1;
                if root.hi() - root.lo() > 10.0 * apart + 4.0 * half {
                    wide.push((pose, moves, root.hi() - root.lo(), apart));
                }
            }
        }
    }
    assert!(judged >= 30, "the boxes are answered: {judged}");
    assert!(wide.is_empty(), "roots wider than their members: {wide:?}");
}

/// Which turn a box is laid over: of the test that the run goes one way, or of
/// the one that it stands clear.
#[derive(Clone, Copy, Debug)]
enum Turn {
    Way,
    Clear,
}

/// **A box laid over a turn leaves its members' record, or an open one**: drawn
/// lines across and beside drawn cones, each run cut at the length where a test
/// ahead of the cone's rungs turns, and the length, or where the line stands,
/// moving across it. Most such boxes hold no other turn, so the rungs answer over
/// the whole of one, and it leaves nothing open.
///
/// Red where a run shown to go one way, or to stand clear, leaves another record
/// than the rungs do for the same answer.
#[test]
fn a_box_over_a_turn_leaves_its_members_record() {
    fn read<T: crate::ScalarLanes>(asked: &Asked, p: T, moves: usize) -> Option<Vec<Met>> {
        let f = T::from_f64;
        let by = |k: usize| if k == moves { p } else { T::zero() };
        let from = asked.line.origin;
        let line = geom::Line {
            origin: Point3::new(f(from.x) + by(1), f(from.y), f(from.z)),
            dir: UnitVec3::along(asked.line.dir.get().map(f)),
        };
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture(f(asked.slope)),
        ));
        let carrier = geom::Curve3::Line(line);
        let run = (f(asked.run.0), f(asked.run.1) + by(0));
        let span = crate::curve_pair::Span::new(&carrier, run);
        let found = super::cross(&span, &cone, Band::linear(Tol::witness()).unwrap()).ok()?;
        let met = |m: &super::Meeting<T>| match m.on_span {
            OnSpan::Inside => Met::Inside,
            OnSpan::End(end) => Met::End(end),
            OnSpan::Joined { end, .. } => Met::Joined(end),
        };
        Some(found.meetings.iter().map(met).collect())
    }

    let tol = Tol::witness();
    let least = 10.0 * tol.eps();
    let mut r = test_utils::fuzz::start("boxes over a turn of the line and cone tests");
    let mut tallies = [Tally::default(), Tally::default()];
    for n in 0..test_utils::fuzz::scaled(4000) {
        let turn = [Turn::Way, Turn::Clear][n % 2];
        let mut at = || [r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0)];
        let (from, along) = (at(), at());
        let slope = r.log_uniform(0.1, 10.0);
        // How far a run of `length` clears the turn.
        let past = |length: f64| {
            let asked = segment(from, along, (0.0, length), slope);
            let held = geom::ConeSlope::fixture(slope);
            match turn {
                Turn::Way => {
                    let centred = line_cone_quadratic(asked.line, asked.cone, held, asked.run);
                    let factor = cone_factor(asked.line, (asked.cone, held), asked.run);
                    one_way(&centred, asked.run, factor).clear - least
                }
                Turn::Clear => cone_stand_off(asked.line, (asked.cone, held), asked.run) - least,
            }
        };
        let lengths: Vec<f64> = (1..=40).map(|k| f64::from(k) * 0.1).collect();
        let Some(ends) = lengths
            .windows(2)
            .find(|w| (past(w[0]) > 0.0) != (past(w[1]) > 0.0))
        else {
            continue;
        };
        let (mut lo, mut hi) = (ends[0], ends[1]);
        for _ in 0..60 {
            let mid = f64::midpoint(lo, hi);
            if (past(mid) > 0.0) == (past(lo) > 0.0) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        let asked = segment(from, along, (0.0, lo), slope);
        for half in [1e-3, 1e-6] {
            for moves in 0..2 {
                trial(
                    &mut tallies[n % 2],
                    (half, tol),
                    |p| read(&asked, p, moves),
                    |p| read(&asked, p, moves),
                    || format!("{turn:?} {asked:?}, the {moves}th moving by {half:e}"),
                );
            }
        }
    }
    for tally in &tallies {
        // The rungs answer nearly every one, so the test left open would show here.
        assert!(tally.open * 50 < tally.answered, "{tally:?}");
    }
    // A run that stops being shown clear has an end in the band's gap, which most
    // boxes about it refuse.
    let least = test_utils::fuzz::scaled(4000) / 16;
    tallies[0].holds("a run cut where it stops being shown one way", 4 * least);
    tallies[1].holds("a run cut where it stops being shown clear", least);
}

/// What a run answers of one meeting.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Met {
    Inside,
    End(crate::curve_pair::SpanEnd),
    Joined(crate::curve_pair::SpanEnd),
}

/// **A box that the lead refuses at every width is refused on the test that a
/// narrower one shows**: a line three zeros of the band off parallel to a
/// generator, half a metre to one side of the axis and `w` along the generator's
/// own way. The lead is in the band whatever `w` is. Over `w` from −1 to 0 some
/// members stand clear and others go one way, so what is left open first is a test
/// ahead of the lead, and a narrower box that shows its own test answers.
///
/// Red where the rungs' refusal goes on the record first.
#[test]
fn a_lead_in_the_band_is_left_open_behind_the_test_a_split_shows() {
    let tol = Tol::witness();
    let read = |(lo, hi): (f64, f64)| {
        let k = Interval::from_f64;
        let from = Point3::new(Interval::from_bounds(lo, hi), k(0.5), k(0.0));
        let half = core::f64::consts::FRAC_PI_4 + 3.0 * tol.eps();
        let line = geom::Curve3::Line(geom::Line {
            origin: from,
            dir: UnitVec3::along(Vec3::new(k(half.sin()), k(0.0), k(half.cos()))),
        });
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom::ConeSlope::fixture(k(RIGHT)),
        ));
        let span = crate::curve_pair::Span::new(&line, (k(0.0), k(1.0)));
        let bracket = geom_core::k_stats::Bracket::open();
        let got = super::cross(&span, &cone, Band::linear(tol).unwrap());
        let log = bracket.finish();
        let open: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
        (got.is_ok(), open)
    };
    let lead = super::pose::EdgeFacePose::ConeLead.erased();
    let across = super::pose::EdgeFacePose::ConeAcross.erased();
    let (answered, open) = read((-1.0, 0.0));
    let at = |row| open.iter().position(|&p| p == row);
    assert!(!answered && at(across).is_some(), "{open:?}");
    assert!(at(across) < at(lead) && at(lead).is_some(), "{open:?}");
    for part in [(-0.01, 0.0), (-0.75, -0.7)] {
        assert_eq!(read(part), (true, Vec::new()), "{part:?}");
    }
}

/// **A box that holds a miss beside its crossings reads the root of every member
/// that has one**: a line square to the axis at height 1, off the axis by 0.9 to
/// 1.02, over a run from 0.3 to 0.5 past its nearest. It goes one way there at
/// every member. The nearer ones cross the cone on the run, and the ones past 1
/// never meet it, their discriminant negative.
///
/// Red where the root is read off a discriminant with no floor, whose
/// enclosure is then the whole line.
#[test]
fn a_box_with_a_miss_in_it_reads_its_crossings_root() {
    fn read<T: crate::ScalarLanes>(off: T) -> Option<Result<ConeRoots<T>, Unsettled>> {
        let f = T::from_f64;
        let line = geom::Line {
            origin: Point3::new(T::zero(), off, T::one()),
            dir: UnitVec3::along(Vec3::unit_x()),
        };
        let cone = geom::Line {
            origin: Point3::origin(),
            dir: UnitVec3::exact_z(),
        };
        let band = Band::linear(Tol::witness()).unwrap();
        let slope = geom::ConeSlope::fixture(f(RIGHT));
        line_cone_roots(line, (cone, slope), (f(0.3), f(0.5)), band).ok()
    }
    let got = read(Interval::from_bounds(0.9, 1.02));
    let Some(Ok(ConeRoots::One(t, _))) = got else {
        panic!("{got:?}");
    };
    for k in 0..=12 {
        let off = 0.9 + 0.01 * f64::from(k);
        match read(off) {
            Some(Ok(ConeRoots::One(at, _))) => {
                assert!(t.hi() - t.lo() < 1.0, "a root of no use: {t:?}");
                assert!(t.lo() <= at && at <= t.hi(), "at {off}: {at} off {t:?}");
            }
            Some(Ok(ConeRoots::Miss)) => {}
            one => panic!("at {off}: {one:?}"),
        }
    }
}

/// **Two roots answered over a box are two roots**: a line that passes 0.1 µm from
/// a cone's apex, all but along its wall, the apex moving along the axis by a
/// micrometre either way. The box of the discriminant formed by the apex reaches
/// zero, and the one that the depth was decided on does not. Red where the roots
/// are read without the decided one: a divisor then holds zero, and a root has no
/// place.
#[test]
fn a_box_of_two_roots_answers_neither_with_poison() {
    let f = Interval::from_f64;
    let asked =
        |origin: [f64; 3], dir: [f64; 3], slope: f64, run: (f64, f64), half: f64, eps: f64| {
            let line = geom::Line {
                origin: Point3::new(f(origin[0]), f(origin[1]), f(origin[2])),
                dir: UnitVec3::along(Vec3::new(f(dir[0]), f(dir[1]), f(dir[2]))),
            };
            let cone = geom::Line {
                origin: Point3::new(f(0.0), f(0.0), Interval::from_bounds(-half, half)),
                dir: UnitVec3::exact_z(),
            };
            let band = Band::new(eps, 10.0 * eps).unwrap();
            line_cone_roots(
                line,
                (cone, geom::ConeSlope::fixture(f(slope))),
                (f(run.0), f(run.1)),
                band,
            )
        };
    let got = asked(
        [-1.072_528_724_087_359_2e-7, 6.277_559_159_562_673e-9, 0.0],
        [0.016_695_690_502_906_653, 0.0, 0.999_860_617_245_539_5],
        0.069_546_776_455_880_25,
        (0.0, 0.402_925_613_053_123_47),
        1e-6,
        1e-9,
    );
    let Ok(Ok(ConeRoots::Two(ts))) = got else {
        panic!("two roots: {got:?}");
    };
    for t in ts {
        assert!(
            t.lo().is_finite() && t.hi().is_finite(),
            "a root with no place: {ts:?}"
        );
    }
}

/// **The one root answered over a box is a root too**: a run two metres long
/// down a narrow cone's wall, its start moving by two micrometres either way. The
/// slope is shown to keep its sign over the run, and its box at the run's start,
/// where the root is read from, reaches zero. Red where the root is read without
/// the slope that was shown: both its divisors then hold zero.
#[test]
fn a_box_of_one_root_answers_it_with_a_place() {
    let f = Interval::from_f64;
    let (from, to) = (
        [-2.3418893940837915, 2.977634978518263, -7.619630932503551],
        [-2.6257649349403103, 3.335269147637193, -8.509300802951028],
    );
    let apex = [
        -0.1433124771822274,
        0.20793721410964316,
        -0.7297274125877065,
    ];
    let axis = [-0.290647409409365, 0.33946963609995057, -0.8945861890113171];
    let point = |p: [f64; 3]| Point3::new(f(p[0]), f(p[1]), f(p[2]));
    let line = geom::Line {
        origin: point(from),
        dir: UnitVec3::along(point(to) - point(from)),
    };
    let cone = geom::Line {
        origin: point(apex),
        dir: UnitVec3::along(Vec3::new(f(axis[0]), f(axis[1]), f(axis[2]))),
    };
    let half = 2.245711979782564e-6;
    let got = line_cone_roots(
        line,
        (cone, geom::ConeSlope::fixture(f(0.020002667093402423))),
        (Interval::from_bounds(-half, half), f(2.3953019356191563)),
        band(1e-9),
    );
    let Ok(Ok(ConeRoots::One(t, _))) = got else {
        panic!("one root: {got:?}");
    };
    // The root at the run's start, its middle and its end.
    assert!(t.lo() < 1.19756316 && 1.19756318 < t.hi(), "{t:?}");
    assert!(t.lo().is_finite() && t.hi().is_finite(), "{t:?}");
}
