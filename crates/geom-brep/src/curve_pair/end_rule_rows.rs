//! **The end rule at the curve-pair reader** ([`super::meet`]), on the
//! rows the rule's home (`span_rows`) and the curve × face reader
//! (`curve_face::end_rule_rows`) read: a line `b` crosses the span of the
//! `x` axis from the origin a stated number of zero bands along, at a
//! stated slope, so the span's start stands a stated number of zero
//! bands off `b`.
//!
//! `meet` reads each span's ends against the other span before anything
//! else, and a candidate nearer a found meeting than the band's
//! escalation is not read again, so its object for the rule's run is the
//! other span, read through the end's own contact.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::Curve3;
use geom_core::{Band, Interval, Point3, Tol, UnitVec3, Vec3};

use super::span::SpanRead;
use super::{Hit, MeetFault, MeetRefusal, Span, SpanEnd, meet};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The band's zero, `ε`.
fn eps() -> f64 {
    band().zero()
}

/// The band's escalation in zero bands, `K`.
fn k() -> f64 {
    band().k()
}

/// `meet` of the `x` axis from `from` zero bands along with a line
/// crossing it `along` zero bands along at `sin`, and the same pair in
/// the other order: the first span's hits, or the refusal's predicate.
fn read(along: f64, sin: f64, from: f64) -> [Result<Vec<Hit<f64>>, geom_core::Predicate>; 2] {
    let a = Curve3::line(Point3::origin(), UnitVec3::along(Vec3::unit_x()));
    let cos = f64::sqrt(1.0 - sin * sin);
    let b = Curve3::line(
        Point3::new(along * eps(), 0.0, 0.0),
        UnitVec3::along(Vec3::new(cos, sin, 0.0)),
    );
    let (sa, sb) = (
        Span::new(&a, (from * eps(), 1.0)),
        Span::new(&b, (-1.0, 1.0)),
    );
    let why = |refusal: MeetRefusal<f64>| match refusal.fault {
        MeetFault::Escalated(diag) => diag.predicate,
        other => panic!("refused otherwise than in band: {other:?}"),
    };
    [
        meet(&sa, &sb, band())
            .map(|m| m.points.iter().map(|p| p.on_a).collect())
            .map_err(why),
        meet(&sb, &sa, band())
            .map(|m| m.points.iter().map(|p| p.on_b).collect())
            .map_err(why),
    ]
}

/// **A root joined to the end by an in-band run is the end's**: the
/// start `0.5ε` off the other line, the crossing `K/2·ε` along inside the
/// span, and `K/2·ε` and `5K·ε` along past its start. One meeting, at the
/// start, in either order.
#[test]
fn a_root_joined_to_the_end_by_an_in_band_run_is_the_ends() {
    for (along, from) in [(0.5 * k(), 0.0), (0.5 * k(), k()), (5.0 * k(), 10.0 * k())] {
        for got in read(along, 0.5 / along, from) {
            assert!(
                matches!(got.as_deref(), Ok([Hit::End(SpanEnd::Start)])),
                "a crossing {along}ε along, the span from {from}ε: {got:?}"
            );
        }
    }
}

/// **A root near an end no run joins it to refuses**: the start
/// `0.3K·ε`, `(K − ½)ε` and `0.15K·ε` off the other line, the crossing
/// `0.3K·ε` or `(K − ½)ε` along. The start's own reading on the other
/// span is in the band's gap, so nothing is decided on it and the pair
/// escalates there.
#[test]
fn a_root_near_an_end_no_run_joins_it_to_refuses() {
    for (along, sin) in [(0.3 * k(), 1.0), (k() - 0.5, 1.0), (0.3 * k(), 0.5)] {
        for got in read(along, sin, 0.0) {
            assert_eq!(
                got,
                Err(geom::CarrierRead::Gap.erased()),
                "a crossing {along}ε along at {sin}"
            );
        }
    }
}

/// **A joined root past the band's escalation from its end is the end's**:
/// the start `0.5ε` off, the crossing `5K·ε` along inside the span. The
/// run from the start to the crossing is certified on the other span
/// ([`crate::curve_face::carrier_distance::run_on_curve`]), so `meet`
/// reads the crossing as the end's one meeting, as the curve × face lane
/// does.
#[test]
fn a_joined_root_past_the_escalation_is_the_ends() {
    for got in read(5.0 * k(), 0.1 / k(), 0.0) {
        assert_eq!(got, Ok(vec![Hit::End(SpanEnd::Start)]), "{got:?}");
    }
}

/// **A run between the other span's two ends is on that span, or over its
/// gap.** A line ends at a point of a circle and runs back from it along the
/// tangent, in the zero of the circle for microns. Against an arc that starts
/// there and comes round to a gap short of it, the line meets the arc's stop
/// too, over the gap: two meetings, and a refusal where the gap's middle is
/// undecided. Against the short arc that lies where the gap was, the same
/// two ends bound one stretch, and it is one meeting, however short. A line
/// that goes on into the arc meets its start and its stop alike. The line's
/// stop is the end at the arc's start throughout, and it is long. Either
/// order. Red where a run on the carrier is joined without asking whether the
/// span is there, and where that is asked of the run's middle, which on a
/// sliver is in the gap of the sliver's ends.
#[test]
fn a_run_over_the_other_spans_gap_joins_nothing() {
    let r = 0.875;
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    );
    let l = Curve3::line(
        Point3::new(r, 0.0, 0.0),
        UnitVec3::along(Vec3::new(0.0, 1.0, 0.0)),
    );
    let read = |arc: (f64, f64), past: f64| {
        let back = Span::new(&l, (-0.5, past * eps()));
        let arc = Span::new(&c, arc);
        [meet(&arc, &back, band()), meet(&back, &arc, band())]
            .map(|met| met.ok().map(|m| m.points.len()))
    };
    let count = |arc| read(arc, 0.0);
    let turn = core::f64::consts::TAU;
    for gap in [3.0 * k(), 9.0 * k(), 30.0 * k()] {
        let gap = gap * eps() / r;
        assert_eq!(count((0.0, turn - gap)), [Some(2); 2], "over a gap");
        for past in [1.5 * k(), 100.0 * k()] {
            let met = read((0.0, turn - gap), past);
            assert_eq!(met, [Some(2); 2], "over a gap, from {past} inside the arc");
        }
        assert_eq!(count((-gap, 0.0)), [Some(1); 2], "along an arc");
    }
    let narrow = 1.5 * k() * eps() / r;
    assert_eq!(count((0.0, turn - narrow)), [None; 2], "a narrow gap");
    assert_eq!(count((-narrow, 0.0)), [Some(1); 2], "along a sliver");
}

/// **Two arcs that nearly close, each over the other's gap, meet three
/// times.** Two circles touch from inside where one arc starts. The other
/// starts `into` inside it, runs back over its gap, and comes round to stop
/// `stop` inside it: a stretch about the first arc's start, its stop, and the
/// second's stop. Red where one end's joins are read over a list that another
/// end's have been taken from.
#[test]
fn two_arcs_over_each_others_gaps_meet_three_times() {
    let turn = core::f64::consts::TAU;
    let about = |x: f64, axis: Vec3<f64>, r: f64| {
        let size = geom_core::Size::fixture(r);
        Curve3::circle(Point3::new(x, 0.0, 0.0), axis, size, Vec3::unit_x())
    };
    let one = about(0.0, Vec3::unit_z(), 1.0);
    let k = k() * eps();
    for (into, stop, gap) in [(3.0, 80.0, 30.0), (10.0, 100.0, 100.0), (30.0, 40.0, 30.0)] {
        for r in [2.0, 0.5] {
            let two = about(1.0 - r, -Vec3::unit_z(), r);
            let a = Span::new(&one, (0.0, turn - gap * k));
            let b = Span::new(&two, (-into * k / r, turn - stop * k / r));
            for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
                let read = met.unwrap().points.len();
                assert_eq!(read, 3, "from {into}, to {stop}, gap {gap}, radius {r}");
            }
        }
    }
}

/// **A segment over an arc's gap with an end on the arc either side meets it
/// twice**, in either order. Red where the point halfway between two meetings
/// is asked between the ends that stand for their stretches, and not between
/// the stretches' own edges: on a long segment that point is on the arc.
#[test]
fn a_segment_with_an_end_either_side_of_a_gap_meets_twice() {
    let r = 0.875;
    let size = geom_core::Size::fixture(r);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let up = UnitVec3::along(Vec3::unit_y());
    let l = Curve3::line(Point3::new(r, 0.0, 0.0), up);
    for (gap, long) in [
        (3.0, 5.0),
        (3.0, 100.0),
        (10.0, 12.0),
        (10.0, 30.0),
        (10.0, 100.0),
    ] {
        let [gap, long] = [gap, long].map(|x: f64| x * k() * eps());
        let arc = Span::new(&c, (0.0, core::f64::consts::TAU - gap / r));
        let back = Span::new(&l, (-long, 0.0));
        for met in [meet(&arc, &back, band()), meet(&back, &arc, band())] {
            assert_eq!(met.unwrap().points.len(), 2, "gap {gap:e}, {long:e} long");
        }
    }
}

/// **The question is asked from either end of the runner**: a line whose start
/// is at the arc, where the row above has its stop. Red where it is asked from
/// the stop alone.
#[test]
fn a_run_from_the_runners_start_over_a_gap_joins_nothing() {
    let r = 0.875;
    let size = geom_core::Size::fixture(r);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let l = Curve3::line(
        Point3::new(r, 0.0, 0.0),
        UnitVec3::along(Vec3::new(0.0, -1.0, 0.0)),
    );
    let gap = 30.0 * k() * eps() / r;
    let arc = Span::new(&c, (0.0, core::f64::consts::TAU - gap));
    for past in [0.0, 100.0 * k()] {
        let back = Span::new(&l, (-past * eps(), 0.5));
        for met in [meet(&arc, &back, band()), meet(&back, &arc, band())] {
            assert_eq!(met.unwrap().points.len(), 2, "from {past} inside the arc");
        }
    }
}

/// **Two ends apart in one ring are refused**, whichever of them reads in the
/// gap and whichever in the zero. The seam of a closed circle inside a short
/// arc of it, `0.98 K·ε` from one end and `0.9 ε` from the other. Red where a
/// meeting is let stand for two ends that read apart.
#[test]
fn two_ends_apart_in_one_ring_refuse_on_the_one_in_the_gap() {
    let size = geom_core::Size::fixture(0.5);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let whole = Span::new(&c, (0.0, core::f64::consts::TAU));
    let (near, far) = (0.9 * eps() / 0.5, 0.98 * k() * eps() / 0.5);
    for short in [(-far, near), (-near, far)] {
        let short = Span::new(&c, short);
        for met in [meet(&whole, &short, band()), meet(&short, &whole, band())] {
            let fault = met.unwrap_err().fault;
            assert!(matches!(fault, MeetFault::Escalated(_)), "{fault:?}");
        }
    }
}

/// **Over a box the gap is read where every member reads alike, and a
/// comparison left open joins nothing.** A line ends at an arc's end, in the
/// tangent there: the arc comes round to a gap boxed over `(lo, hi)`
/// escalations, or lies where the gap is. Boxed from just past the escalation
/// to ten times that, the arc's middle may lie farther from the line's than
/// the two ends are apart, as far as the enclosures tell. Red where that is
/// read as a run along the arc. The two meet once there, as at every member:
/// at the end of whichever is read first, the other's end taken into the
/// meeting, and that the gap may be over the escalation's stays open.
#[test]
fn a_gap_is_read_over_a_box_and_an_open_one_joins_nothing() {
    let f = <Interval as geom_core::Real>::from_f64;
    let r = f(0.875);
    let c = Curve3::circle(
        Point3::new(f(0.0), f(0.0), f(0.0)),
        Vec3::unit_z(),
        geom_core::Size::fixture(r),
        Vec3::unit_x(),
    );
    let l = Curve3::line(
        Point3::new(r, f(0.0), f(0.0)),
        UnitVec3::along(Vec3::unit_y()),
    );
    let back = Span::new(&l, (f(-0.5), f(0.0)));
    let read = |(lo, hi): (f64, f64), round: bool| {
        let gap = Interval::from_bounds(lo * k() * eps(), hi * k() * eps());
        let arc = if round {
            (f(0.0), f(core::f64::consts::TAU) - gap / r)
        } else {
            (f(0.0) - gap / r, f(0.0))
        };
        let (near, far) = if round {
            (arc.0, arc.1)
        } else {
            (arc.1, arc.0)
        };
        let arc = Span::new(&c, arc);
        let met = [meet(&arc, &back, band()), meet(&back, &arc, band())];
        let run = [(f(0.0), near), (f(0.0) - gap, far)];
        let joins = super::run_joins(&back, &arc, run, band());
        (met.map(|met| met.ok().map(|m| m.points.len())), joins)
    };
    for (lo, hi) in [(3.0, 3.05), (30.0, 30.05)] {
        assert_eq!(read((lo, hi), true), ([Some(2); 2], false), "from {lo}");
        assert_eq!(read((lo, hi), false), ([Some(1); 2], true), "from {lo}");
    }
    assert_eq!(
        read((1.2, 12.0), false),
        ([Some(1); 2], false),
        "over the box"
    );
}

/// **The stop of an arc that all but closes is its start where the two are
/// within the zero, and is itself past that**, a chord in the band's gap
/// included, which stays on the record. A line crosses the arc at its stop or
/// beside it, and the arc's start is in the gap from that line, so the stop
/// alone is read on it.
#[test]
fn a_stop_is_the_start_only_within_the_zero_of_it() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(R),
        Vec3::unit_x(),
    );
    // The gap and the line's place below the start, in zeros.
    for (gap, below, end) in [(0.8, 1.5, SpanEnd::Start), (3.0, 3.0, SpanEnd::Stop)] {
        let arc = Span::new(&c, (0.0, core::f64::consts::TAU - gap * eps() / R));
        let l = Curve3::line(Point3::new(0.0, -below * eps(), 0.0), UnitVec3::exact_x());
        let line = Span::new(&l, (0.5, 1.5));
        let met = |a, b| {
            let bracket = geom_core::k_stats::Bracket::open();
            let points = meet(a, b, band()).unwrap().points;
            let left = bracket.finish().escalations;
            let chords = left
                .iter()
                .filter(|e| e.predicate() == SpanRead::EndChord.erased());
            assert_eq!(chords.count(), usize::from(gap > 1.0), "{gap}: {left:?}");
            points
        };
        let (first, second) = (met(&arc, &line), met(&line, &arc));
        let hits: Vec<_> = first.iter().map(|m| m.on_a).collect();
        assert!(
            matches!(hits[..], [Hit::End(e)] if e == end),
            "{gap}: {hits:?}"
        );
        let hits: Vec<_> = second.iter().map(|m| m.on_b).collect();
        assert!(
            matches!(hits[..], [Hit::End(e)] if e == end),
            "{gap}: {hits:?}"
        );
    }
}

/// **A line clear of an arc leaves nothing open over a box as wide as the line
/// is long**: which of its ends an end is matters to no answer off the other
/// span. Red where the chord between a span's own ends is asked there.
#[test]
fn an_end_off_the_other_span_is_not_asked_which_it_is() {
    let f = <Interval as geom_core::Real>::from_f64;
    let c = Curve3::circle(
        Point3::new(f(0.0), f(0.0), f(0.0)),
        Vec3::unit_z(),
        geom_core::Size::fixture(f(R)),
        Vec3::unit_x(),
    );
    let arc = Span::new(&c, (f(0.0), f(1.0)));
    let l = Curve3::line(Point3::new(f(3.0), f(0.5), f(0.0)), UnitVec3::exact_x());
    let line = Span::new(&l, (f(0.0), Interval::from_bounds(0.0, 0.1)));
    for (a, b) in [(&arc, &line), (&line, &arc)] {
        let bracket = geom_core::k_stats::Bracket::open();
        let met = meet(a, b, band()).unwrap();
        let left = bracket.finish().escalations;
        assert!(met.points.is_empty() && left.is_empty(), "{left:?}");
    }
}

/// **An end is offered at its own parameter on its span and at its foot's on
/// the other**, under its own name, whichever span holds it.
#[test]
fn an_end_is_offered_at_its_own_parameter_and_its_foot() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(R),
        Vec3::unit_x(),
    );
    let l = Curve3::line(Point3::new(2.0, 0.0, 0.0), UnitVec3::exact_y());
    let (arc, line) = (Span::new(&c, (0.3, 1.1)), Span::new(&l, (-0.7, 0.4)));
    for (a, b) in [(&arc, &line), (&line, &arc)] {
        let ends = super::pose::end_candidates(a, b, &[], band());
        let named: Vec<_> = ends.iter().map(|e| (e.of_second, e.end)).collect();
        let (start, stop) = (SpanEnd::Start, SpanEnd::Stop);
        assert_eq!(
            named,
            [(false, start), (false, stop), (true, start), (true, stop)]
        );
        for e in &ends {
            let (own, other, at, foot) = if e.of_second {
                (b, a, e.at.tb, e.at.ta)
            } else {
                (a, b, e.at.ta, e.at.tb)
            };
            let (t, point) = own.end(e.end);
            assert!(at == t && e.at.point.equals_exactly(point), "{e:?}");
            let off = point - other.carrier().eval(foot);
            let along = off.dot(other.carrier().deriv(foot));
            assert!(along.abs() < 1e-12, "no foot: {e:?}");
        }
    }
}

/// A circle or a line that touches the circle of radius `R` about the origin
/// at `(R, 0)`, along `-y` from there, by the metres along it.
struct Runner {
    /// The circle's signed curvature, `0` a line: positive on `R`'s own side.
    bend: f64,
    /// Its span, in metres from the touch.
    span: (f64, f64),
}

/// The radius of the arc that has a gap.
const R: f64 = 0.875;

impl Runner {
    fn carrier(&self) -> Curve3<f64> {
        if self.bend == 0.0 {
            let down = UnitVec3::along(-Vec3::unit_y());
            return Curve3::line(Point3::new(R, 0.0, 0.0), down);
        }
        let r = 1.0 / self.bend.abs();
        let side = self.bend.signum();
        Curve3::circle(
            Point3::new(R - side * r, 0.0, 0.0),
            Vec3::unit_z() * -side,
            geom_core::Size::fixture(r),
            Vec3::unit_x() * side,
        )
    }

    /// The parameter `s` metres along.
    fn param(&self, s: f64) -> f64 {
        if self.bend == 0.0 {
            s
        } else {
            s * self.bend.abs()
        }
    }

    fn at(&self, s: f64) -> Point3<f64> {
        self.carrier().eval(self.param(s))
    }

    /// **The stretches in which it is near the arc** that comes round to `gap`
    /// metres short of `(R, 0)`: within the escalation of it, each its first and
    /// its last metre and the least distance between. Read by a point's distance
    /// from the arc, taken densely about every end of either.
    fn stretches(&self, gap: f64) -> Vec<((f64, f64), f64)> {
        let c = Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(R),
            Vec3::unit_x(),
        );
        let round = core::f64::consts::TAU - gap / R;
        let ends = [0.0, round].map(|t| c.eval(t));
        let off = |q: Point3<f64>| {
            let turn = q.y.atan2(q.x).rem_euclid(core::f64::consts::TAU);
            if turn <= round {
                (q.x.hypot(q.y) - R).abs()
            } else {
                (q - ends[0]).norm().min((q - ends[1]).norm())
            }
        };
        let once = |at: f64| {
            if self.bend == 0.0 {
                at
            } else {
                at + core::f64::consts::TAU / self.bend.abs()
            }
        };
        let mut metres = Vec::new();
        for end in [0.0, gap, once(0.0), once(gap), self.span.0, self.span.1] {
            metres.push(end);
            for i in 0..=400 {
                let step = eps() * 10_f64.powf(-0.5 + f64::from(i) / 50.0);
                metres.extend([end - step, end + step]);
            }
        }
        metres.retain(|s| (self.span.0..=self.span.1).contains(s));
        metres.sort_by(f64::total_cmp);
        let mut out: Vec<((f64, f64), f64)> = Vec::new();
        let mut near = false;
        for s in metres {
            let d = off(self.at(s));
            let is_near = d < k() * eps();
            match out.last_mut() {
                Some((run, least)) if near && is_near => {
                    run.1 = s;
                    *least = least.min(d);
                }
                _ if is_near => out.push(((s, s), d)),
                _ => {}
            }
            near = is_near;
        }
        out
    }
}

/// **Every stretch of two spans has its meeting, whichever has the gap and in
/// whichever order**: a line or a circle in the tangent of an arc at its start,
/// over the arc's gap, or two arcs each over the other's, against a dense
/// reading of the distance between them. A count alone does not say so: two
/// lists of two can name different meetings of three.
#[test]
fn each_stretch_about_a_gap_has_its_meeting() {
    let mut r = test_utils::fuzz::Rng::from_seed(10191);
    let (mut answered, mut asked) = (0, 0);
    for draw in 0..300 {
        // No farther than the two stay in each other's zero.
        let mut far = |past: f64| r.log_uniform(past * k() * eps(), 0.5 * eps().sqrt());
        let gap = far(2.5);
        let into = [0.0, far(1.5)][draw % 2];
        let short = far(1.5);
        let bend = [0.0, r.range(0.1, 1.0) / R, r.range(1.2, 5.0) / R, -1.0][draw % 4];
        // Round again to stop inside itself or the arc, or a segment.
        let stop = match draw % 3 {
            0 if bend != 0.0 => core::f64::consts::TAU / bend.abs() - into - short,
            1 => gap + short,
            _ => 0.3,
        };
        let run = Runner {
            bend,
            span: (-into, stop),
        };
        let stretches = run.stretches(gap);
        let (c, l) = (
            Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(R),
                Vec3::unit_x(),
            ),
            run.carrier(),
        );
        let arc = Span::new(&c, (0.0, core::f64::consts::TAU - gap / R));
        let own = Span::new(&l, (run.param(-into), run.param(stop)));
        let label = format!("draw {draw}: {bend} over {gap:e}, from {into:e} to {stop:e}");
        for met in [meet(&arc, &own, band()), meet(&own, &arc, band())] {
            asked += 1;
            let Ok(met) = met else { continue };
            answered += 1;
            let well = stretches.iter().filter(|(_, least)| *least < 0.85 * eps());
            for &((lo, hi), _) in well {
                let near = |s: f64, m: Point3<f64>| (run.at(s) - m).norm() < 1.2 * k() * eps();
                let holds = |m: Point3<f64>| {
                    let mid = run.at(0.5 * (lo + hi));
                    let half = (run.at(lo) - mid).norm().max((run.at(hi) - mid).norm());
                    near(lo, m) || near(hi, m) || (m - mid).norm() < half
                };
                assert!(
                    met.points.iter().any(|m| holds(m.point)),
                    "{label}: none at {lo:e} to {hi:e}, of {:?}",
                    met.points
                );
            }
            assert!(
                met.points.len()
                    <= stretches
                        .iter()
                        .filter(|(_, least)| *least < 1.1 * eps())
                        .count(),
                "{label}: {:?} of {stretches:?}",
                met.points
            );
        }
    }
    assert!(answered * 10 >= asked * 9, "{answered} of {asked} answer");
}

/// **A gap that the band cannot tell from none parts nothing.** An arc comes
/// round to `0.3` and `0.7` of the escalation short of its start, and a line in
/// the tangent there lies along it on both sides: one meeting, in either order.
/// Red where every step past an arc's two ends is read as over a gap.
#[test]
fn a_run_over_a_gap_short_of_the_escalation_is_one_meeting() {
    let size = geom_core::Size::fixture(R);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let up = UnitVec3::along(Vec3::unit_y());
    let l = Curve3::line(Point3::new(R, 0.0, 0.0), up);
    for gap in [0.3, 0.7].map(|gap| gap * k() * eps()) {
        let arc = Span::new(&c, (0.0, core::f64::consts::TAU - gap / R));
        for (from, to) in [(-0.1, 0.0), (-0.3 * eps().sqrt(), 3.0 * k() * eps())] {
            let line = Span::new(&l, (from, to));
            for met in [meet(&arc, &line, band()), meet(&line, &arc, band())] {
                assert_eq!(met.unwrap().points.len(), 1, "{gap:e} from {from:e}");
            }
        }
    }
}

/// **A stretch over a closed curve's seam is one**: a line `0.4 ε` inside a
/// whole circle, along the tangent at its seam or a little to either side, that
/// ends past where it crosses out. The line's end and its other crossing are
/// one meeting, all between them in the zero, and next to each other over the
/// seam. Red where two meetings that one stands for are asked for the point
/// between them there.
#[test]
fn a_joined_stretch_over_a_seam_is_one_meeting() {
    let size = geom_core::Size::fixture(R);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let whole = Span::new(&c, (0.0, core::f64::consts::TAU)).endless();
    // Half the chord of the line, and how far on its end is still in the zero.
    let half = (0.8 * eps() * R).sqrt();
    for turn in [-0.5, 0.0, 0.5].map(|x| x * half / R) {
        let along = UnitVec3::along(Vec3::new(-turn.sin(), turn.cos(), 0.0));
        let inward = Point3::origin() - c.eval(turn);
        let l = Curve3::line(c.eval(turn) + inward * (0.4 * eps() / R), along);
        let line = Span::new(&l, (-0.5, 1.3 * half));
        for met in [meet(&whole, &line, band()), meet(&line, &whole, band())] {
            assert_eq!(met.unwrap().points.len(), 1, "turned {turn:e}");
        }
    }
}

/// **The first span's end stands for a stretch that holds one.** A line starts
/// where an ellipse touches it, and the ellipse's arc stops a little past the
/// touch. A run is certified on a circle or a line only, so the arc's run to the
/// line's start makes the join and the line's own makes none. Still the line's
/// start is listed where the line comes first, and the arc's stop where the arc
/// does. Red where the end whose run made the join stands for it.
#[test]
fn the_first_spans_end_stands_for_its_stretch() {
    let l = Curve3::line(Point3::origin(), UnitVec3::along(Vec3::unit_x()));
    let [a, b] = [1.0, 0.8].map(geom_core::Size::fixture);
    let centre = Point3::new(0.0, 0.8, 0.0);
    let e = Curve3::ellipse(centre, Vec3::unit_z(), a, b, Vec3::unit_x()).unwrap();
    let foot = -core::f64::consts::FRAC_PI_2;
    let line = Span::new(&l, (0.0, 0.5));
    // The last as far as leaves the two well in each other's zero.
    for past in [2.0 * k() * eps(), 20.0 * k() * eps(), 0.5 * eps().sqrt()] {
        let arc = Span::new(&e, (foot - 2.0, foot + past));
        let ends = [(&line, &arc, SpanEnd::Start), (&arc, &line, SpanEnd::Stop)];
        for (first, second, end) in ends {
            let points = meet(first, second, band()).unwrap().points;
            let [m] = &*points else {
                panic!("one stretch, {past:e} past: {points:?}")
            };
            assert_eq!(m.on_a, Hit::End(end), "{past:e} past");
        }
    }
}

/// **A short arc wholly in the other curve's zero meets it once**, its two ends
/// one stretch: beside a line, and a circle on either side, that touch it at an
/// end, between its ends, or a little past one. In either order, and the arc's
/// own start is listed where it comes first. Red where a run is asked of what
/// lies inside its span alone, which leaves the two ends two meetings of one
/// stretch, and refuses.
#[test]
fn a_short_arc_in_the_others_zero_meets_it_once() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(R),
        Vec3::unit_x(),
    );
    let long = 0.4 * eps().sqrt();
    for bend in [0.0, 0.5 / R, 3.0 / R, -1.0] {
        let own = Runner {
            bend,
            span: (-0.1, 0.1),
        };
        let l = own.carrier();
        let own = Span::new(&l, (own.param(-0.1), own.param(0.1)));
        for (from, to) in [(0.0, 1.0), (-0.5, 0.5), (-1.0, 0.0), (0.1, 1.0)] {
            let arc = Span::new(&c, (from * long / R, to * long / R));
            for (first, second, short) in [(&arc, &own, true), (&own, &arc, false)] {
                let met = meet(first, second, band()).unwrap();
                let [m] = &*met.points else {
                    panic!("bend {bend}, from {from} to {to}: {:?}", met.points)
                };
                let at = if short { m.on_a } else { m.on_b };
                assert_eq!(at, Hit::End(SpanEnd::Start), "bend {bend}, from {from}");
            }
        }
    }
}
