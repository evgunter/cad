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
