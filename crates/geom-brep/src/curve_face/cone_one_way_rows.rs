//! **A line that goes one way across a cone over its run**
//! (`EdgeFacePose::ConeAcross`, `line_quadric::ConeRun::one_way`), parallel to a
//! generator or not: its one root against the cone's quadric form in exact
//! arithmetic, and over a box against its members.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom_core::test_support::RawEnds;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Interval, Margin, Point3, Real, Tol, UnitVec3, Vec3};

use super::OnSpan;
use super::line_quadric::{ConeRoots, ConeRun, PastTheRun, line_cone_roots};
use super::pose::EdgeFacePose;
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
        line_cone_roots(
            self.line,
            (self.cone, slope),
            self.run,
            PastTheRun::IsClear,
            band,
        )
        .ok()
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
/// band's edge to either side, at the three ε. The form changes sign within the
/// slack that the root is read with, and an end of the run that the root is past
/// has the sign of the other end. A miss has one sign wherever it is read.
///
/// Mutants: the root read off the far arm; the root divided by the lead; the
/// slack a hundredth of its own.
#[test]
fn the_one_root_of_a_drawn_run_is_where_the_exact_form_changes_sign() {
    let mut r = test_utils::fuzz::start("the one root of a line across a cone");
    let (mut one, mut on_the_run, mut past, mut parallel, mut missed) = (0, 0, 0, 0, 0);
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
        let (t, slack) = match asked.read(band(eps)) {
            Some(Ok(ConeRoots::One(root))) => root,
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
        let label = format!("{asked:?} ε {eps}: root {t}, slack {slack:e}");
        let (lo, hi) = asked.run;
        assert!(slack >= 0.0, "{label}");
        assert_eq!(asked.inward(lo), asked.inward(hi), "{label}");
        // A slack under the parameter's own spacing rounds away.
        let by = slack.max(2.0 * f64::EPSILON * t.abs());
        if t > lo - slack && t < hi + slack {
            on_the_run += 1;
            assert_ne!(asked.inside(t - by), asked.inside(t + by), "{label}");
        } else {
            past += 1;
            assert_eq!(asked.inside(lo), asked.inside(hi), "{label}");
        }
    }
    let floor = test_utils::fuzz::scaled(6000) / 20;
    assert!(
        one > 5 * floor && on_the_run > 5 * floor && missed > 5 * floor && parallel > floor,
        "{one} one-way runs, {on_the_run} with the root on them, {past} past an end, {parallel} \
         parallel to a generator, and {missed} misses"
    );
}

/// **A slope of rounding is not read to go one way** (`line_quadric::ConeRun::one_way`):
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
        let clear = ConeRun::of(asked.line, (asked.cone, held), asked.run).one_way();
        if clear > 1.37e-11 {
            assert_eq!(asked.inward(lo), asked.inward(hi), "{asked:?}: {clear}");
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
        let Some(Ok(ConeRoots::One((t, _)))) = got else {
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
            Some(Ok(ConeRoots::One((t, _)))) => assert!(!(-0.1..=0.6).contains(&t), "{taper}: {t}"),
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
            let Some(Ok(ConeRoots::One((t, _)))) = got else {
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
            PastTheRun::IsClear,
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
                    ConeRoots::One((t, _)) => {
                        held.set(Some(t));
                        Some("one")
                    }
                    ConeRoots::Two(_) => Some("two"),
                    ConeRoots::Miss => Some("miss"),
                    ConeRoots::Apex(_) => Some("apex"),
                },
                |p| {
                    let ConeRoots::One((t, _)) = read(p, moves)? else {
                        return Some("another");
                    };
                    let over: Interval = held.get().unwrap();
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
            let run = ConeRun::of(asked.line, (asked.cone, held), asked.run);
            match turn {
                Turn::Way => run.one_way() - least,
                Turn::Clear => run.stand_off() - least,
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
    let lead = EdgeFacePose::ConeLead.erased();
    let across = EdgeFacePose::ConeAcross.erased();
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
/// Red where the root is read off a discriminant with no floor, whose slack is
/// then no length the meter can place.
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
        line_cone_roots(
            line,
            (cone, slope),
            (f(0.3), f(0.5)),
            PastTheRun::IsClear,
            band,
        )
        .ok()
    }
    let got = read(Interval::from_bounds(0.9, 1.02));
    let Some(Ok(ConeRoots::One((t, _)))) = got else {
        panic!("{got:?}");
    };
    for k in 0..=12 {
        let off = 0.9 + 0.01 * f64::from(k);
        match read(off) {
            Some(Ok(ConeRoots::One((at, _)))) => {
                assert!(t.lo() <= at && at <= t.hi(), "at {off}: {at} off {t:?}");
            }
            Some(Ok(ConeRoots::Miss)) => {}
            one => panic!("at {off}: {one:?}"),
        }
    }
}

/// **A narrow wall is met where it is crossed, however far its apex**: runs a metre
/// long that cross a needle's wall, by slopes from a tenth to a millionth with the
/// apex up to ten kilometres off, about axes of any direction. Each run has thirty
/// zeros of the band inside the wall and thirty outside, at the least ε: across it
/// from end to end, or into it at the middle and out again. None is read to miss, and
/// a crossing answered is on the run. A shallow one refuses, where the slack of its
/// root is past the band.
///
/// Red where a run's end is read off its distance from the apex, whose square
/// rounds by far more than the wall is off.
#[test]
fn a_needles_wall_is_met_however_far_its_apex() {
    let eps = 1.37e-12;
    let deep = 30.0 * eps;
    let mut r = test_utils::fuzz::start("runs through a needle's wall");
    for decade in 1..=6 {
        for n in 0..test_utils::fuzz::scaled(400) {
            let slope = 10f64.powi(-decade) * r.log_uniform(0.8, 1.25);
            let height = (0.4 / slope).min(1e4);
            let axis = UnitVec3::along(Vec3::new(
                r.range(-1.0, 1.0),
                r.range(-1.0, 1.0),
                r.range(0.1, 1.0),
            ));
            let (u, v) = axis.get().orthonormal_basis();
            let half = slope.atan();
            let along = axis.get() * half.cos() + u * half.sin();
            let out = u * half.cos() - axis.get() * half.sin();
            let on = Point3::origin() + along * (height / half.cos());
            let pair = n % 2 == 0;
            // The chord that dips `deep` into the wall from as far outside it.
            let aside = (4.0 * deep * height * slope).sqrt();
            let (from, to) = if pair {
                let middle = on - out * deep;
                (middle - v * aside - along, middle + v * aside + along)
            } else {
                (on - out * deep, on + out * deep + along)
            };
            let asked = Asked {
                line: geom::Line {
                    origin: from,
                    dir: UnitVec3::along(to - from),
                },
                cone: geom::Line {
                    origin: Point3::origin(),
                    dir: axis,
                },
                slope,
                run: (0.0, (to - from).norm()),
            };
            let inside = |t: f64| asked.inside(t);
            let (lo, hi) = asked.run;
            let mid = f64::midpoint(lo, hi);
            assert!(if pair {
                inside(mid)
            } else {
                inside(lo) && !inside(hi)
            });
            match asked.read(band(eps)) {
                Some(Ok(ConeRoots::Miss)) => {
                    panic!("slope {slope:e}, pair {pair}: missed {asked:?}")
                }
                Some(Ok(ConeRoots::One((t, _)))) => {
                    assert!(lo <= t && t <= hi, "slope {slope:e}: {t} off {asked:?}");
                }
                _ => {}
            }
        }
    }
}

/// **A run stands off a cone by no more than is read of it**: drawn runs across,
/// beside and along drawn cones, on either nappe and past the apex, each read to
/// stand off by `d` at the least. The residual `ρ cos α − |h| sin α`, read at 65
/// places of the run, is nowhere less than `d` in size.
///
/// Red where the form's factor leaves out a term, which is then half of it beside
/// the wall, and where the dip about a vertex on the run is left out.
#[test]
fn a_run_stands_off_by_no_less_than_it_is_read_to() {
    let mut r = test_utils::fuzz::start("runs that stand off a cone");
    let mut beside = 0;
    for _ in 0..test_utils::fuzz::scaled(4000) {
        let slope = r.log_uniform(1e-1, 1e1);
        let half = slope.atan();
        let mut within = |by: f64| Vec3::new(r.range(-by, by), r.range(-by, by), r.range(-by, by));
        // Half of them start by the wall, and run about its generator.
        let wall = Vec3::new(half.sin(), 0.0, half.cos());
        let near = within(0.3);
        let (from, along) = if near.x > 0.0 {
            (wall * 2.0 + near, wall + within(0.3))
        } else {
            (within(2.0), within(1.0))
        };
        let run = (0.0, 0.5 + near.z.abs());
        let asked = segment(from.to_array(), along.to_array(), run, slope);
        let held = geom::ConeSlope::fixture(slope);
        let read = ConeRun::of(asked.line, (asked.cone, held), asked.run).stand_off();
        if read <= 0.0 {
            continue;
        }
        let residual = |k: u32| {
            let p = asked.line.at(run.1 * f64::from(k) / 64.0);
            (p.x.hypot(p.y) * half.cos() - p.z.abs() * half.sin()).abs()
        };
        let least = (0..=64).map(residual).fold(f64::INFINITY, f64::min);
        assert!(read <= least + 1e-12, "{asked:?}: read {read}, {least}");
        beside += usize::from(read > 0.7 * least);
    }
    assert!(beside > test_utils::fuzz::scaled(4000) / 20, "{beside}");
}

/// **An answer that the rungs left something open beside is not said once**: a
/// clearance undecided over a box, in front of a reading that finds the same and
/// leaves a question of its own. Both stay open on the record.
#[test]
fn an_answer_with_a_question_open_beside_it_is_not_closed() {
    use super::pose::{Answers, off_the_cone, past_a_clearance};
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let k = Interval::from_f64;
    // Beside the cone at its left end, and across it at its right.
    let line = geom::Line {
        origin: Point3::new(Interval::from_bounds(0.9, 1.2), k(0.0), k(1.0)),
        dir: UnitVec3::along(Vec3::unit_y()),
    };
    let cone = geom::Line {
        origin: Point3::origin(),
        dir: UnitVec3::exact_z(),
    };
    let slope = geom::ConeSlope::fixture(k(RIGHT));
    let bracket = geom_core::k_stats::Bracket::open();
    let clear = off_the_cone(line, (cone, slope), (k(0.0), k(0.1)), band);
    let half = Interval::from_bounds(0.0, 1.0);
    let read =
        || geom_core::k_stats::decide(EdgeFacePose::ConeLead, Margin::of(half), band).is_ok();
    past_a_clearance(clear, || true, read, |_| Answers::Shown);
    let log = bracket.finish();
    let open: Vec<_> = log.escalations.iter().map(|e| e.source.predicate).collect();
    let both = [EdgeFacePose::Clearance, EdgeFacePose::ConeLead].map(|row| row.erased());
    assert_eq!(open, both);
}
