//! **A piece's meetings with a spline arc are counted by what each is**
//! (`spline_crossings`): a crossing flips the path's parity, and a touch,
//! or a meeting no reading decided, leaves the path saying nothing.
//!
//! The cubic rows cross a straight piece at the origin by a spline whose
//! offset from the piece is `s·v + K·v³`: it meets the piece once, at the
//! sine `s`.

use geom::Curve3;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3};

use super::spline_wall::IsoPiece;
use super::{Piece, PieceSpan, SplineArc, crossings_of, spline_crossings};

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
fn cubic(coeffs: [[f64; 4]; 3]) -> SplineArc<f64> {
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
    SplineArc::on_by_construction(&Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0)).unwrap()
}

/// The spline crossing the `x̂` axis at the origin at the sine `s`, in
/// the `xy` plane: `(v, s·v + K·v³, 0)`.
fn across_the_axis(s: f64) -> SplineArc<f64> {
    cubic([[0.0, 1.0, 0.0, 0.0], [0.0, s, 0.0, K], [0.0; 4]])
}

/// What `spline_crossings` reads of `piece` against `arc`.
fn crossings(piece: PieceSpan<f64>, arc: &SplineArc<f64>) -> String {
    match spline_crossings(piece, arc, false, band()) {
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

/// `piece`, met at the origin by the spline at three sines: at `0.5` and
/// `0.2` it is one crossing; at `0.01` the cubic turns within the band's
/// reach of the meeting as a touch does, no reading decides it a crossing,
/// and the path says nothing.
fn counts_what_is_decided(what: &str, piece: fn() -> PieceSpan<f64>) {
    for (s, want) in [
        (0.5, "Ok(Some(1))"),
        (0.2, "Ok(Some(1))"),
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

/// **A touch never flips the parity, whichever point of its arc is
/// reported.** The line `y = 0` and the parabola `y = x²` meet in a touch
/// whose arc runs `√ε` either way. The meeting is handed to the count with
/// its point at the vertex and at either end of that arc, as a touch and as
/// a meeting no reading decided: the path says nothing each time. The sine
/// of the two at an arc's end is `2√ε`, definite over the piece (asserted),
/// so a count that read it would flip. A crossing at the same place counts
/// one, and the arrival's end none.
#[test]
fn a_touch_never_flips_the_parity_whichever_point_is_reported() {
    use geom_brep::curve_pair::{Hit, Meeting, MeetingKind, SpanEnd, TouchArc};
    let half = band().zero().sqrt();
    let on = |t| Hit::On {
        t,
        margin: geom_core::MarginDiag::value(0.0),
    };
    let arc = TouchArc {
        ends: [(-5.0 * half, -5.0 * half), (5.0 * half, 5.0 * half)],
    };
    for x in [-half, 0.0, half] {
        let sine = 2.0 * x.abs() / (1.0 + 4.0 * x * x).sqrt();
        assert!(x == 0.0 || sine > band().escalate(), "definite at {x:e}");
        let read = |kind| {
            let met = Meeting {
                point: Point3::new(x, 0.0, 0.0),
                on_a: on(x),
                on_b: on(x),
                kind,
            };
            crossings_of(&[met], None)
        };
        assert_eq!(read(MeetingKind::Touch { arc }), None, "a touch at {x:e}");
        assert_eq!(read(MeetingKind::Undecided), None, "undecided at {x:e}");
        assert_eq!(read(MeetingKind::Crossing), Some(1), "a crossing at {x:e}");
    }
    let arrives = |arrival| {
        let met = Meeting {
            point: Point3::origin(),
            on_a: Hit::End(SpanEnd::Stop),
            on_b: on(0.0),
            kind: MeetingKind::AtEnd,
        };
        crossings_of::<f64>(&[met], arrival)
    };
    assert_eq!(arrives(Some(SpanEnd::Stop)), Some(0), "the arrival");
    assert_eq!(arrives(Some(SpanEnd::Start)), None, "the other end");
    assert_eq!(arrives(None), None, "no arrival");
}

mod review_probe {
    #![allow(clippy::all, clippy::pedantic, clippy::print_stdout)]
    use super::*;
    use geom_brep::curve_pair::{Hit, MeetingKind, Span, meet};
    use std::collections::BTreeMap;

    fn sp(pts: &[[f64; 2]], inner: &[f64]) -> Curve3<f64> {
        let mut k = vec![0.0; 4];
        k.extend_from_slice(inner);
        k.extend([1.0; 4]);
        let p: Vec<_> = pts.iter().map(|p| Point3::new(p[0], p[1], 0.0)).collect();
        let w = vec![1.0; p.len()];
        Curve3::Nurbs(std::sync::Arc::new(geom::NurbsCurve3::new(KnotVector::clamped(k, 3).unwrap(), p, w).unwrap()))
    }

    /// What the count was before: every on-on meeting whose sine over the reach is definite.
    fn old(piece: &Curve3<f64>, params: (f64, f64), arc: &Curve3<f64>, b: Band) -> String {
        match meet(&Span::new(piece, params), &Span::new(arc, (0.0, 1.0)), b) {
            Err(e) => format!("refused {:?}", e.fault).chars().take(30).collect(),
            Ok(m) => {
                let mut n = 0;
                for m in m.points {
                    let (Hit::On { t: s, .. }, Hit::On { t, .. }) = (m.on_a, m.on_b) else { return "None".into() };
                    let sine = piece.deriv(s).normalize().cross(arc.deriv(t).normalize()).norm();
                    let reach = (piece.eval(params.0) - piece.eval(s)).norm().max((piece.eval(params.1) - piece.eval(s)).norm());
                    if sine * reach < b.zero() { return "None".into() }
                    if sine * reach < b.escalate() { return "Err".into() }
                    n += 1;
                }
                format!("Some({n})")
            }
        }
    }

    #[test]
    fn rp_example() {
        let b = Band::new(1e-3, 1e-2).unwrap();
        let k = 100.0;
        for s in [5e-4, 3e-3, 6e-3, 0.1, 0.5, 1.0, 2.0] {
            let arc = cubic([[0.0, 1.0, 0.0, 0.0], [0.0, s, 0.0, k], [0.0; 4]]);
            for (what, piece) in [("ruling", ruling as fn() -> PieceSpan<f64>), ("iso", iso_line)] {
                println!("RP example {what} sine {s}: now {:?}", spline_crossings(piece(), &arc, false, b));
            }
        }
    }

    #[test]
    fn rp_folded_splines() {
        let b = band();
        let shapes = [
            ("graph", sp(&[[0.0, 0.0], [1.0, 0.3], [2.0, -0.3], [3.0, 0.0]], &[])),
            ("U one span", sp(&[[0.0, 1.0], [0.0, -1.0], [1.0, -1.0], [1.0, 1.0]], &[])),
            ("deep U", sp(&[[0.0, 2.0], [-0.5, -1.0], [1.5, -1.0], [1.0, 2.0]], &[])),
            ("S 3 spans", sp(&[[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [0.0, 1.0], [0.0, 2.0], [2.0, 2.0]], &[1.0 / 3.0, 2.0 / 3.0])),
            ("closed 5 spans", sp(&[[1.0, 0.0], [1.0, 0.6], [0.0, 1.2], [-1.2, 0.6], [-1.2, -0.6], [0.0, -1.2], [1.0, -0.6], [1.0, 0.0]], &[0.2, 0.4, 0.6, 0.8])),
            ("teardrop 1 span", sp(&[[0.0, 0.0], [3.0, 1.0], [-2.0, 1.0], [1.0, 0.0]], &[])),
        ];
        for (what, c) in shapes {
            let arc = SplineArc::on_by_construction(&c, (0.0, 1.0)).unwrap();
            let mut tab: BTreeMap<(String, String), u32> = BTreeMap::new();
            let mut seed = 7u64;
            let mut r = || { seed ^= seed << 13; seed ^= seed >> 7; seed ^= seed << 17; (seed >> 11) as f64 / (1u64 << 53) as f64 };
            for _ in 0..400 {
                let at = c.eval(0.05 + 0.9 * r());
                let th = r() * 6.283185307179586;
                let from = Point3::new(at.x - 5.0 * th.cos(), at.y - 5.0 * th.sin(), 0.0);
                let to = Point3::new(at.x + 5.0 * th.cos(), at.y + 5.0 * th.sin(), 0.0);
                let ps = Piece::Ruling { from, to }.spanned(0.0);
                let before = old(&ps.curve, ps.params, &c, b);
                let ps = Piece::Ruling { from, to }.spanned(0.0);
                let now = match spline_crossings(ps, &arc, false, b) { Ok(n) => format!("{n:?}"), Err(_) => "Err".into() };
                *tab.entry((before, now)).or_insert(0) += 1;
            }
            println!("RP folded {what}: floor {:e} (before, now) {tab:?}", geom::carrier_speed::speed_range(&c).0.get());
        }
        let _ = MeetingKind::<f64>::AtEnd;
    }
}
