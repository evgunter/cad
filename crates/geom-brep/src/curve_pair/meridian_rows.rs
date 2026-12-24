//! **A revolved flower's meridians, pair by pair, through
//! [`InOnePlane::in_sketch`]**: a disc line, a neck cone, a belly, a
//! pucker cone, a lip line and the axis close, and the same with no neck.
//! The belly is an ellipse arc, a circle's stretched along the axis; its
//! vertices are stored numbers and its sweep is computed at the scalar, as
//! an authored leg's is.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/geom-brep/src/mapped.rs",
    "crates/geom-core/src/arc/ellipse.rs",
    "crates/geom/src/curves/conic.rs",
];

use geom::StoresFoot;
use geom_core::sym::{self, Sym, SymBudget};
use geom_core::{Band, Ellipse2, Interval, Point2, UnitVec2};

use super::{Hit, InOnePlane, MeetingKind, SketchSpan, SpanEnd};
use crate::{SketchLine, SketchSegment};

/// A meridian's numbers.
#[derive(Clone, Copy)]
struct Meridian {
    globe: f64,
    top: f64,
    mouth: f64,
    lip: (f64, f64),
    /// The throat's radius and the neck cone's half-angle in degrees.
    neck: Option<(f64, f64)>,
}

const BUD: Meridian = Meridian {
    globe: 0.125,
    top: 0.113,
    mouth: 0.095,
    lip: (0.014, 0.22),
    neck: None,
};

impl Meridian {
    /// The loop's segments with their far vertices, the belly stretched by
    /// `factor`; the ellipse's principal direction is along the axis where
    /// `along`, else across it.
    fn spans<T: StoresFoot>(self, factor: f64, along: bool) -> Vec<SketchSpan<T>> {
        let f = T::from_f64;
        let p = |x: f64, y: f64| Point2::new(f(x), f(y));
        let r_top = (self.globe.powi(2) - self.top.powi(2)).sqrt();
        let r_mouth = (self.globe.powi(2) - self.mouth.powi(2)).sqrt();
        let shoulder = self
            .neck
            .map_or(0.0, |(r, deg)| (r_top - r) / deg.to_radians().tan());
        let centre = shoulder + factor * self.top;
        let mouth = centre + factor * self.mouth;
        let end = mouth + self.lip.1;
        let mut corners = vec![(0.0, 0.0)];
        corners.extend(self.neck.map(|(r, _)| (r, 0.0)));
        let belly = corners.len();
        corners.extend([
            (r_top, shoulder),
            (r_mouth, mouth),
            (self.lip.0, end),
            (0.0, end),
        ]);
        let n = corners.len();
        (0..n)
            .map(|k| {
                let (a, b) = (corners[k], corners[(k + 1) % n]);
                let (a, b) = (p(a.0, a.1), p(b.0, b.1));
                let segment = if k == belly {
                    let c = p(0.0, centre);
                    let (across, lengthwise) = (f(self.globe), f(self.globe) * f(factor));
                    let phase =
                        |q: Point2<T>| ((q.y - c.y) / lengthwise).atan2((q.x - c.x) / across);
                    let (principal, semi_u, semi_v) = if along {
                        (UnitVec2::exact_y(), lengthwise, across)
                    } else {
                        (UnitVec2::exact_x(), across, lengthwise)
                    };
                    let ellipse = Ellipse2 {
                        centre: c,
                        principal,
                        semi_u,
                        semi_v,
                        sweep: phase(b) - phase(a),
                    };
                    SketchSegment::Ellipse { a, b, ellipse }
                } else {
                    SketchSegment::Line(SketchLine::through(a, b).unwrap())
                };
                SketchSpan::of(&segment, b).unwrap()
            })
            .collect()
    }

    /// Each pair of the loop read at ε `zero`: every answer that is not
    /// what a simple loop's pair gives.
    fn faults<T: StoresFoot>(self, factor: f64, along: bool, zero: f64) -> Vec<String> {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let spans = self.spans::<T>(factor, along);
        let n = spans.len();
        let mut out = Vec::new();
        for i in 0..n {
            for j in 0..n {
                if i == j {
                    continue;
                }
                let got = InOnePlane::in_sketch(spans[i].clone(), spans[j].clone()).meet(band);
                let want = if (i + 1) % n == j {
                    vec!["stop start end"]
                } else if (j + 1) % n == i {
                    vec!["start stop end"]
                } else {
                    vec![]
                };
                let said = match &got {
                    Ok(m) => m
                        .points
                        .iter()
                        .map(|p| {
                            let on = |h: Hit<T>| match h {
                                Hit::On { .. } => "on",
                                Hit::End(SpanEnd::Start) => "start",
                                Hit::End(SpanEnd::Stop) => "stop",
                            };
                            let kind = match p.kind {
                                MeetingKind::AtEnd => "end",
                                _ => "other",
                            };
                            format!("{} {} {kind}", on(p.on_a), on(p.on_b))
                        })
                        .collect::<Vec<_>>(),
                    Err(r) => vec![format!("{:?}", r.fault)],
                };
                let shared = got.as_ref().is_ok_and(|m| m.shared.is_some());
                if said != want || shared {
                    out.push(format!("{i} x {j}: {said:?}, shared {shared}"));
                }
            }
        }
        out
    }
}

const LANTERN: Meridian = Meridian {
    globe: 0.44,
    top: 0.40,
    mouth: 0.36,
    lip: (0.09, 0.16),
    neck: Some((0.052, 70.0)),
};

/// **Every pair of a flower's meridian reads as a simple loop's**: a
/// neighbour at the shared vertex alone, any other nowhere.
#[test]
fn every_pair_of_a_meridian_reads_as_a_simple_loops() {
    for (name, m) in [("bud", BUD), ("lantern", LANTERN)] {
        for (factor, along) in [(0.7, false), (1.01, true), (1.6, true), (1.6, false)] {
            for zero in [1e-6, 1e-9, 1e-12] {
                let none = Vec::<String>::new();
                let at = format!("{name} by {factor}, along {along}, at {zero:e}");
                assert_eq!(m.faults::<f64>(factor, along, zero), none, "{at}, f64");
                assert_eq!(
                    m.faults::<Interval>(factor, along, zero),
                    none,
                    "{at}, Interval"
                );
            }
        }
    }
}

/// The bud's over symbols, at the tightest band.
#[test]
fn every_pair_of_the_buds_meridian_reads_so_over_symbols() {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 16,
    };
    let (faults, _) = sym::with_session(budget, || BUD.faults::<Sym<Interval>>(1.6, true, 1e-12));
    assert_eq!(faults, Vec::<String>::new());
}
