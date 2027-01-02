//! **A recorded radial points at its own vertex**: for every line×line
//! fillet and endpoint-free leg, the centre plus the stored radius along
//! each recorded radial is the vertex that radial is recorded for, on
//! both handednesses, at a reflex corner, and at turns near 0 and near
//! π, at `f64` and at `Sym<Interval>`; and a recorded director runs
//! along its segment.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::float_cmp,
    clippy::type_complexity
)]

use geom_core::sym::with_session_rules;
use geom_core::{Decide, Interval, ParamSymbol, Point2, Real, Sign, Sym, SymBudget, SymRules, Tol};
use profile::{
    ArcCarrierScalar, ArcSweep, ConstructedLoop, ConstructedProfile, ConstructedSegment, Open,
    PathError, SegmentKind, SketchPlane, Start, start,
};

type Lane = Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

fn in_session<R>(rules: SymRules, f: impl FnOnce() -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, rules, f).0
}

fn param(name: &str, c: f64, h: f64) -> Lane {
    Sym::param(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
    )
}

/// A closed polygon through `pts` (in order), each side spelled as a
/// point on it and its angle, every corner filleted at `r`.
fn filleted<T: ArcCarrierScalar>(
    pts: &[(f64, f64)],
    r: T,
    lift: &dyn Fn(f64, usize) -> T,
) -> Result<ConstructedLoop<T>, PathError<T>> {
    let t = tol();
    let n = pts.len();
    let side = |k: usize| {
        let (a, b) = (pts[k % n], pts[(k + 1) % n]);
        let mid = Point2::new(
            lift(0.5 * (a.0 + b.0), 2 * k),
            lift(0.5 * (a.1 + b.1), 2 * k + 1),
        );
        (mid, T::from_f64(Real::atan2(b.1 - a.1, b.0 - a.0)))
    };
    let (m0, a0) = side(0);
    let mut path = start(m0).angle(a0, t)?.fillet(r, t)?;
    for k in 1..n {
        let (m, a) = side(k);
        path = path.at(m, t)?.angle(a, t)?.fillet(r, t)?;
    }
    Ok(path.to(Start, t)?.loop_)
}

/// The fixtures: name, polygon, fillet radius.
fn fixtures() -> Vec<(&'static str, Vec<(f64, f64)>, f64)> {
    vec![
        (
            "ccw square",
            vec![(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
            0.25,
        ),
        (
            "cw square",
            vec![(-1.0, -1.0), (-1.0, 1.0), (1.0, 1.0), (1.0, -1.0)],
            0.25,
        ),
        (
            "ccw skew triangle",
            vec![(0.0, 0.0), (3.1, 0.4), (0.7, 2.3)],
            0.2,
        ),
        (
            "cw skew triangle",
            vec![(0.0, 0.0), (0.7, 2.3), (3.1, 0.4)],
            0.2,
        ),
        // One reflex (clockwise) corner in a counterclockwise loop.
        (
            "ccw L with a reflex corner",
            vec![
                (0.0, 0.0),
                (3.0, 0.0),
                (3.0, 1.0),
                (1.0, 1.1),
                (1.2, 3.0),
                (0.0, 3.0),
            ],
            0.15,
        ),
        // A hairpin: the apex turns through about π − 0.08.
        (
            "hairpin triangle",
            vec![(0.0, 0.0), (5.0, -0.2), (5.0, 0.2)],
            0.01,
        ),
        // A corner turning through about 0.02 rad, at a radius whose
        // sagitta (`r·θ²/8`, 2.5e-5) clears the band at every ε row.
        (
            "nearly straight corner",
            vec![(0.0, 0.0), (2.0, 0.0), (4.0, 0.04), (4.0, 2.0), (0.0, 2.0)],
            0.5,
        ),
    ]
}

fn swept_leg<T: ArcCarrierScalar>(
    r: T,
    angle: T,
    side: profile::ArcSide,
) -> Result<ConstructedLoop<T>, PathError<T>> {
    let t = tol();
    let z = T::from_f64(0.0);
    Ok(start(Point2::new(z, z))
        .angle(T::from_f64(0.3), t)?
        .arc_to(profile::Sweep { r, side, angle }, t)?
        .line_to(Start, t)?
        .loop_)
}

fn arc_side<T: ArcCarrierScalar>(r: T) -> Result<ConstructedLoop<T>, PathError<T>> {
    let t = tol();
    let l = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(l(x), l(y));
    Ok(Open
        .arc_fillet(
            profile::Center {
                c: p(0.0, 0.0),
                winding: ArcSweep::Cw,
                p: p(0.0, 2.0),
            },
            r,
            t,
        )?
        .toward(l(1.0), l(0.0), t)?
        .to(p(4.0, 0.0), t)?
        .line_to(p(4.0, 3.0), t)?
        .line_to(p(-1.0, 3.0), t)?
        .line_to(Start, t)?
        .loop_)
}

fn all_loops<T: ArcCarrierScalar>(
    r_of: &dyn Fn(f64, &str) -> T,
    lift: &dyn Fn(f64, usize) -> T,
) -> Vec<(String, Result<ConstructedLoop<T>, PathError<T>>)> {
    let mut out: Vec<(String, _)> = fixtures()
        .into_iter()
        .map(|(name, pts, r)| (name.to_owned(), filleted(&pts, r_of(r, name), lift)))
        .collect();
    out.push((
        "swept leg left".into(),
        swept_leg(r_of(1.5, "sl"), T::from_f64(1.0), profile::ArcSide::Left),
    ));
    out.push((
        "swept leg right".into(),
        swept_leg(r_of(1.5, "sr"), T::from_f64(1.0), profile::ArcSide::Right),
    ));
    // The sweep over the box too (`all_loops`'s `lift` boxes its first two).
    out.push((
        "swept leg with its sweep over the box".into(),
        swept_leg(r_of(1.5, "sb"), lift(1.0, 0), profile::ArcSide::Left),
    ));
    out.push(("arc fillet side".into(), arc_side(r_of(0.5, "af"))));
    out
}

/// Each arc of `lp` that records its radials, with its two vertices.
fn recorded<T: Real>(
    lp: &ConstructedLoop<T>,
) -> Vec<(
    usize,
    geom_core::Arc2<T>,
    [geom_core::UnitVec2<T>; 2],
    [Point2<T>; 2],
)> {
    let (segs, verts) = (lp.segments(), lp.vertices());
    (0..segs.len())
        .filter_map(|k| match segs[k] {
            ConstructedSegment::Arc {
                arc,
                radials: Some(radials),
            } => Some((k, arc, radials, [verts[k], verts[(k + 1) % verts.len()]])),
            _ => None,
        })
        .collect()
}

/// **A recorded radial points at its own vertex, at `f64`**: the
/// centre plus the stored radius along it is that vertex to a few ulps
/// of the loop's size, on both handednesses, at a reflex corner, at a
/// hairpin and at a nearly straight corner; and every line×line fillet
/// and every swept leg records.
///
/// Red under: the two radials swapped; a radial left unturned (the
/// director itself) or turned the wrong way (the turn sense dropped);
/// a `reversed()` that keeps the pair in place (the clockwise fixtures
/// are reversed at canonicalisation only at validation, so this row
/// sees the construction, and the validated row below sees the rest).
#[test]
fn a_recorded_radial_points_at_its_own_vertex_at_f64() {
    for (name, lp) in all_loops::<f64>(&|r, _| r, &|x, _| x) {
        let lp = lp.unwrap_or_else(|e| panic!("{name}: refused {e:?}"));
        let arcs = recorded(&lp);
        if name != "arc fillet side" {
            let all = lp
                .segments()
                .iter()
                .filter(|s| matches!(s, ConstructedSegment::Arc { .. }))
                .count();
            assert_eq!(arcs.len(), all, "{name}: every arc records its radials");
            assert!(all > 0, "{name}: premise, the loop has arcs");
        }
        for (k, arc, radials, ends) in arcs {
            for (which, (d, v)) in radials.into_iter().zip(ends).enumerate() {
                let miss = (arc.on_radial(d) - v).norm();
                assert!(
                    miss <= 64.0 * f64::EPSILON * 8.0,
                    "{name}: segment {k} radial {which} misses its vertex by {miss:e}"
                );
                let len = d.get().norm();
                assert!(
                    (len - 1.0).abs() <= 4.0 * f64::EPSILON,
                    "{name}: unit {len}"
                );
            }
        }
        // A recorded director runs from its segment's start to its end.
        let (segs, verts) = (lp.segments(), lp.vertices());
        for k in 0..segs.len() {
            if let ConstructedSegment::Line { stride } = segs[k] {
                let d = stride.director();
                let chord = (verts[(k + 1) % verts.len()] - verts[k]).normalize();
                let off = (d.get() - chord).norm();
                assert!(
                    off <= 1.0e-12,
                    "{name}: segment {k}'s director is off its chord by {off:e}"
                );
            }
        }
        // And validation reads the same radial for each end, whichever
        // way canonicalisation turned the loop.
        let vp = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
            .validate(tol())
            .unwrap_or_else(|e| panic!("{name}: validation refused {e:?}"));
        for (k, s) in vp.regions()[0].outer().segments().iter().enumerate() {
            if let SegmentKind::Arc { arc, radials, .. } = s.kind {
                for (which, (d, v)) in radials.into_iter().zip([s.start, s.end]).enumerate() {
                    let miss = (arc.on_radial(d) - v).norm();
                    assert!(
                        miss <= 64.0 * f64::EPSILON * 8.0,
                        "{name}: validated segment {k} radial {which} misses by {miss:e}"
                    );
                }
            }
        }
    }
}

/// How each recorded radial's identity reads at `Sym<Interval>` under
/// `rules`: per fixture, per recorded arc end, whether `on_radial −
/// vertex` decides `Zero` in both components.
fn sym_identity(rules: SymRules) -> Vec<(String, usize, usize, bool, String)> {
    in_session(rules, || {
        let h = 1.0e-4;
        let band = geom_core::Band::linear(tol()).unwrap();
        let loops = all_loops::<Lane>(&|r, name| param(&format!("r {name}"), r, h * r), &|x, k| {
            if k < 2 {
                param(&format!("p{k}"), x, h)
            } else {
                Lane::from_f64(x)
            }
        });
        let mut rows = Vec::new();
        for (name, lp) in loops {
            // A corner too flat to place over this box is not this
            // row's: its fixture reads at `f64` above.
            let Ok(lp) = lp else {
                assert_eq!(name, "nearly straight corner", "refused over the box");
                continue;
            };
            for (k, arc, radials, ends) in recorded(&lp) {
                for (which, (d, v)) in radials.into_iter().zip(ends).enumerate() {
                    let miss = arc.on_radial(d) - v;
                    let zero = [miss.x, miss.y]
                        .into_iter()
                        .all(|c| c.sign_within(band).map(|d| d.sign).ok() == Some(Sign::Zero));
                    let form = geom_core::sym::report::render_of(miss.x.node())
                        .expect("the tier is on, so the node renders");
                    rows.push((name.clone(), k, which, zero, form));
                }
            }
        }
        rows
    })
}

/// **A recorded radial's identity decides `Zero` at `Sym<Interval>`**
/// over a box on the first side's anchor and the radius, with the shipped
/// rules (its registration included). A radial at a vertex the centre
/// is spelled from is the zero form with no registration read: a fillet's
/// centre is its end `t2` moved along the arrival's normal, and a swept
/// leg's is its start moved along the departure's. A swept leg's END
/// radial is not the zero form: its end is the start moved along the
/// chord, a half-angle from the radial, and the difference closes through
/// the registered end, with the sweep over the box too. A
/// fillet's START radial is not the zero form, and takes no root: its
/// tangent point is the corner moved back along the incoming leg's held
/// director by the setback, on the incoming ray by its algebra, and the
/// difference closes through the registered tangency (the setback's
/// `tan(φ/2)` is a `select` between two quotients). Spelling `t1` as
/// the centre moved back along the incoming normal makes this form `0`
/// too, but takes `t1` off the incoming ray's algebra, and the stored
/// form's joint check between the run in and the arc then escalates
/// over the box (the boxed rounded square of `recorded_directions`
/// refuses, `PathFilletJointTurn`).
///
/// The forms are read through the renderer (`render_of`), the one
/// public reader of a node's structure: `sqrt` is its spelling of the
/// root (`geom_core::sym`'s `SymOp::Sqrt`).
///
/// Red under: the two radials swapped; the turn sense dropped at the
/// fillet (every clockwise and reflex corner); a radial left unturned;
/// a fillet or a leg that records nothing (the premise count); an end
/// radial minted from its vertex (not the zero form).
#[test]
fn a_recorded_radial_points_at_its_own_vertex_at_the_symbolic_scalar() {
    let rows = sym_identity(SymRules::shipped());
    assert!(
        rows.len() >= 40,
        "premise: the fixtures record ({})",
        rows.len()
    );
    for (name, k, which, zero, form) in rows {
        assert!(
            zero,
            "{name}: segment {k} radial {which} is not Zero: {}",
            form.chars().take(60).collect::<String>()
        );
        if (which == 1) != name.starts_with("swept leg") {
            assert_eq!(
                form, "0",
                "{name}: segment {k} radial {which} is not the zero form"
            );
        } else {
            assert!(
                !form.contains("sqrt"),
                "{name}: segment {k}'s radial {which} takes a root: {}",
                form.chars().take(60).collect::<String>()
            );
        }
    }
}
