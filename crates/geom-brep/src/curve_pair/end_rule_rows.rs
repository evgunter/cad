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
use geom_core::{Band, Point3, UnitVec3, Vec3};

use super::{Hit, MeetFault, MeetRefusal, Span, SpanEnd, meet};

const ZERO: f64 = 1e-9;

fn band() -> Band {
    Band::new(ZERO, 10.0 * ZERO).unwrap()
}

/// `meet` of the `x` axis from `from` zero bands along with a line
/// crossing it `along` zero bands along at `sin`, and the same pair in
/// the other order: the first span's hits, or the refusal's predicate.
fn read(along: f64, sin: f64, from: f64) -> [Result<Vec<Hit<f64>>, Option<&'static str>>; 2] {
    let a = Curve3::line(Point3::origin(), UnitVec3::squared(Vec3::unit_x()));
    let cos = f64::sqrt(1.0 - sin * sin);
    let b = Curve3::line(
        Point3::new(along * ZERO, 0.0, 0.0),
        UnitVec3::squared(Vec3::new(cos, sin, 0.0)),
    );
    let (sa, sb) = (
        Span::new(&a, (from * ZERO, 1.0)),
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
/// start `0.5ε` off the other line, the crossing `5ε` along inside the
/// span, and `5ε` and `50ε` along past its start. One meeting, at the
/// start, in either order.
#[test]
fn a_root_joined_to_the_end_by_an_in_band_run_is_the_ends() {
    for (along, sin, from) in [(5.0, 0.1, 0.0), (5.0, 0.1, 10.0), (50.0, 0.01, 100.0)] {
        for got in read(along, sin, from) {
            assert!(
                matches!(got.as_deref(), Ok([Hit::End(SpanEnd::Start)])),
                "a crossing {along}ε along, the span from {from}ε: {got:?}"
            );
        }
    }
}

/// **A root near an end no run joins it to refuses**: the start `3ε`,
/// `9.5ε` and `1.5ε` off the other line, the crossing `3ε` or `9.5ε`
/// along. The start's own reading on the other span is in the band's
/// gap, so nothing is decided on it and the pair escalates there.
#[test]
fn a_root_near_an_end_no_run_joins_it_to_refuses() {
    for (along, sin) in [(3.0, 1.0), (9.5, 1.0), (3.0, 0.5)] {
        for got in read(along, sin, 0.0) {
            assert_eq!(
                got,
                Err(Some("curve_carrier_gap")),
                "a crossing {along}ε along at {sin}"
            );
        }
    }
}

/// **A joined root past the band's escalation from its end is not yet
/// read as the end's here**: the start `0.5ε` off, the crossing `50ε`
/// along inside the span. `meet` finds the end's meeting and the
/// crossing, reads the point between them on the other span, and
/// escalates on the stretch (`curve_pair_meet_stretch`), where the rule
/// gives the crossing to the end
/// (`work/splice/a-root-joined-to-an-end-past-the-escalation-refuses-in-the-curve-pair-reader.md`).
/// The pin is the refusal: it reads no second meeting.
#[test]
fn a_joined_root_past_the_escalation_refuses_on_its_stretch() {
    for got in read(50.0, 0.01, 0.0) {
        assert_eq!(got, Err(Some("curve_pair_meet_stretch")), "{got:?}");
    }
}
