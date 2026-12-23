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
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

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
fn read(along: f64, sin: f64, from: f64) -> [Result<Vec<Hit<f64>>, Option<&'static str>>; 2] {
    let a = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::unit_x()));
    let cos = f64::sqrt(1.0 - sin * sin);
    let b = Curve3::line(
        Point3::new(along * eps(), 0.0, 0.0),
        UnitVec3::squared(Vec3::new(cos, sin, 0.0)),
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
                Err(Some(geom::CarrierRead::Gap.key())),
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
/// that goes on into the arc meets its start and its stop alike. Either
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
        UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0)),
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
/// second's stop. Red at 18755dab8 in both orders, each `Ok` with two, and not
/// the same two: the first span's pass puts its own end's meeting out for the
/// one at the second's end, so the second's pass steps over the first's gap
/// from a meeting that is not at the gap's edge, and nothing asks.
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
                // A refusal is no wrong answer.
                let read = met.map_or(3, |m| m.points.len());
                assert_eq!(read, 3, "from {into}, to {stop}, gap {gap}, radius {r}");
            }
        }
    }
}

/// **The question is asked from either end of the runner.** The row above
/// with the line's start at the arc, where that row has its stop. Red where
/// it is asked from the stop alone, which no other row was at 18755dab8.
#[test]
fn a_run_from_the_runners_start_over_a_gap_joins_nothing() {
    let r = 0.875;
    let size = geom_core::Size::fixture(r);
    let c = Curve3::circle(Point3::origin(), Vec3::unit_z(), size, Vec3::unit_x());
    let l = Curve3::line(
        Point3::new(r, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(0.0, -1.0, 0.0)),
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

/// **At `K` under 2 two ends in one meeting's zero can read apart, and that
/// is the band's and no kernel fault.** The run admits such a `K`
/// (`work/onecopy/ks-admitted-floor-rises-above-2.md`). A closed circle's seam
/// stands inside a short arc of it, `0.9 ε` from each end. Red at 18755dab8,
/// where it is `MeetFault::Contradiction`, which aborts a ladder; main
/// escalates.
#[test]
fn two_ends_in_one_zero_are_no_contradiction_at_a_low_k() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.5),
        Vec3::unit_x(),
    );
    let low = Band::new(eps(), 1.5 * eps()).unwrap();
    let half = 0.9 * eps() / 0.5;
    let whole = Span::new(&c, (0.0, core::f64::consts::TAU));
    let short = Span::new(&c, (-half, half));
    for met in [meet(&whole, &short, low), meet(&short, &whole, low)] {
        let fault = met.unwrap_err().fault;
        assert!(matches!(fault, MeetFault::Escalated(_)), "{fault:?}");
    }
}

/// **Two ends apart in one ring are refused on whichever of them read in the
/// gap.** The seam of a closed circle inside a short arc of it, `0.98 K·ε`
/// from one end and `0.9 ε` from the other. Red where only the later end's
/// reading is carried: that end read zero, and the pair would be a kernel
/// fault. No other row was red for it at 18755dab8.
#[test]
fn two_ends_apart_in_one_ring_refuse_on_the_one_in_the_gap() {
    let c = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(0.5),
        Vec3::unit_x(),
    );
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
