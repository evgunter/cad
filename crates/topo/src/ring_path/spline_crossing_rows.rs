//! **A piece's meetings with a spline arc are counted by what each is**
//! (`certified_crossings`): a crossing flips the path's parity, and a touch,
//! or a meeting no reading decided, leaves the path saying nothing.
//!
//! The cubic rows cross a straight piece at the origin by a spline whose
//! offset from the piece is `s·v + K·v³`: it meets the piece once, at the
//! sine `s`.

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};

use super::spline_wall::IsoPiece;
use super::{CertifiedArc, Piece, PieceSpan, certified_crossings, crossings_of};

/// The steepness of the spline's cubic term: past the band within a few
/// hundredths of the meeting.
const K: f64 = 10.0;

/// The spline's half-span in `v`.
const HALF: f64 = 0.1;

/// The band every row reads at.
fn band() -> Band {
    Band::new(1e-6, 1e-5).unwrap()
}

/// The cubic Bézier spline over `u ∈ [0, 1]` whose point at
/// `v = HALF·(2u − 1)` is `at(v)`, each coordinate a cubic in `v` given
/// by its coefficients `[c0, c1, c2, c3]`.
fn cubic(coeffs: [[f64; 4]; 3]) -> CertifiedArc<f64> {
    // `v` in `u`: `v = −HALF + 2·HALF·u`; each coordinate's power basis
    // in `u`, then its Bézier ordinates.
    let (a, b) = (-HALF, 2.0 * HALF);
    let ordinates = |[c0, c1, c2, c3]: [f64; 4]| {
        // f(v) = c0 + c1 v + c2 v² + c3 v³ at v = a + b u.
        let p0 = c0 + c1 * a + c2 * a * a + c3 * a * a * a;
        let p1 = c1 * b + 2.0 * c2 * a * b + 3.0 * c3 * a * a * b;
        let p2 = c2 * b * b + 3.0 * c3 * a * b * b;
        let p3 = c3 * b * b * b;
        [
            p0,
            p0 + p1 / 3.0,
            p0 + 2.0 * p1 / 3.0 + p2 / 3.0,
            p0 + p1 + p2 + p3,
        ]
    };
    let [x, y, z] = coeffs.map(ordinates);
    let points = (0..4).map(|i| Point3::new(x[i], y[i], z[i])).collect();
    let net = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap(),
        points,
        vec![1.0; 4],
    )
    .unwrap();
    CertifiedArc::unproven(&Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0)).unwrap()
}

/// The spline crossing the `x̂` axis at the origin at the sine `s`, in
/// the `xy` plane: `(v, s·v + K·v³, 0)`.
fn across_the_axis(s: f64) -> CertifiedArc<f64> {
    cubic([[0.0, 1.0, 0.0, 0.0], [0.0, s, 0.0, K], [0.0; 4]])
}

/// What `certified_crossings` reads of `piece` against `arc`.
fn crossings(piece: PieceSpan<f64>, arc: &CertifiedArc<f64>) -> String {
    match certified_crossings(piece, arc, false, band()) {
        Ok(n) => format!("Ok({n:?})"),
        Err(d) => format!("Err({:?})", d.predicate),
    }
}

/// The straight line along `x̂` from `x = −1` to `x = 3`: met at the
/// origin it reaches 3, its chord 4.
fn ruling() -> PieceSpan<f64> {
    Piece::Ruling {
        from: Point3::new(-1.0, 0.0, 0.0),
        to: Point3::new(3.0, 0.0, 0.0),
    }
    .spanned(0.0)
}

/// The same line as an iso piece of a spline wall: a degree-one spline.
fn iso_line() -> PieceSpan<f64> {
    let net = geom::NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![Point3::new(-1.0, 0.0, 0.0), Point3::new(3.0, 0.0, 0.0)],
        vec![1.0, 1.0],
    )
    .unwrap();
    IsoPiece {
        curve: std::sync::Arc::new(net),
        span: (0.0, 1.0),
        forward: true,
    }
    .spanned()
}

/// `piece`, met at the origin by the spline at four sines: at `0.5` and
/// `0.025` it is one crossing. At `0.018` and `0.01` the cubic turns within
/// the band's reach of the meeting as a touch does, no reading decides it a
/// crossing, and the path says nothing. The two in the middle are a fifth
/// either side of where the proof stops, so a looser one or a stricter one
/// is seen.
fn counts_what_is_decided(what: &str, piece: fn() -> PieceSpan<f64>) {
    for (s, want) in [
        (0.5, "Ok(Some(1))"),
        (0.025, "Ok(Some(1))"),
        (0.018, "Ok(None)"),
        (0.01, "Ok(None)"),
    ] {
        let got = crossings(piece(), &across_the_axis(s));
        assert_eq!(got, want, "{what} at the sine {s}");
    }
}

/// **A ruling or segment piece counts the crossings decided.** Red where
/// an undecided meeting counts.
#[test]
fn a_ruling_counts_the_crossings_decided() {
    counts_what_is_decided("the ruling", ruling);
}

/// **An iso piece of a spline wall counts the crossings decided.**
#[test]
fn an_iso_piece_counts_the_crossings_decided() {
    counts_what_is_decided("the iso piece", iso_line);
}

/// **A path that grazes a spline arc gets no count**, wherever along the
/// piece it does: the ruling `y = 0` and the parabola `y = h + (v − v₀)²`,
/// its vertex on the line or half the band's zero to either side. The
/// meeting refuses each, so `certified_crossings` escalates. Clear of the band
/// the path crosses nothing. Red where a graze is answered from the
/// directions at whatever point of it the walk stops at.
#[test]
fn a_graze_of_a_spline_arc_is_never_counted() {
    let zero = band().zero();
    for v0 in [-0.031, 0.0, 0.017, 0.04] {
        let graze = |h: f64| {
            let height = [h + v0 * v0, -2.0 * v0, 1.0, 0.0];
            cubic([[0.0, 1.0, 0.0, 0.0], height, [0.0; 4]])
        };
        for h in [-0.5 * zero, 0.0, 0.5 * zero] {
            let got = crossings(ruling(), &graze(h));
            assert!(got.starts_with("Err"), "a vertex at {v0}, {h:e} up: {got}");
        }
        let clear = crossings(ruling(), &graze(1e-3));
        assert_eq!(clear, "Ok(Some(0))", "a vertex at {v0}, clear");
    }
}

/// **What each meeting counts for** (`crossings_of`): a crossing one, the
/// arrival's end nothing, and anything else leaves the path unsaid.
#[test]
fn only_crossings_count() {
    use geom_brep::curve_pair::{Flank, Hit, Meeting, MeetingKind, Parting, SpanEnd};
    let on = Hit::On {
        t: 0.0,
        margin: geom_core::MarginDiag::value(0.0),
        members: geom_brep::curve_pair::Members::Enclosed,
    };
    let read = |on_a, kind, arrival| {
        let point = Point3::<f64>::origin();
        let met = Meeting {
            point,
            on_a,
            on_b: on,
            kind,
        };
        crossings_of(&[met], arrival)
    };
    let parting = Parting {
        normal: geom_core::Vec3::unit_z(),
        of_first: Flank::Left,
        of_second: Flank::Right,
        ends: [(-1.0, -1.0), (1.0, 1.0)],
    };
    assert_eq!(read(on, MeetingKind::Crossing, None), Some(1));
    for kind in [
        MeetingKind::Touch { parting },
        MeetingKind::Undecided,
        MeetingKind::Along,
    ] {
        assert_eq!(read(on, kind, None), None, "{kind:?}");
    }
    let end = Hit::End(SpanEnd::Stop);
    for (arrival, want) in [
        (Some(SpanEnd::Stop), Some(0)),
        (Some(SpanEnd::Start), None),
        (None, None),
    ] {
        assert_eq!(read(end, MeetingKind::AtEnd, arrival), want, "{arrival:?}");
    }
}
