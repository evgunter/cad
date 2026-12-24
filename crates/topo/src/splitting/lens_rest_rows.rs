//! **The rests of a sliver bounded by a circle, an ellipse and, re-carried,
//! a spline**, against their closed-form distances
//! ([`crate::rest_rows::oracle::oracle`]): the sliver whose wall closes a lens at one
//! vertex ([`crate::lens_fixture`]). Its rim circle leaves the section
//! plane at the vertex, tangent to the section's own edge, an ellipse, and
//! its feet on that plane fall outside it: past the vertex's reach the
//! ellipse is the only stratum of the section near the rim.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::{Interval, Point3, Tol, Vec3};

use crate::clearance::{RestLine, STALL_CUTS, rest_census};
use crate::lens_fixture::{HEIGHT, LEAN, Pose, Posed, RADIUS, every_pose, sliver};
use crate::rest_rows::oracle::{ROUNDING, V, band, oracle};
use crate::{AtRestPolicy, Body, FaceKey, FinishedBody as _};

/// The piece of `drum` above the plane through `origin` square to `normal`.
fn above<T: AtRestPolicy>(
    drum: &T::Finished,
    origin: Point3<T>,
    normal: Vec3<T>,
) -> Result<Body<T>, String> {
    let plane = crate::test_support::split_plane(origin, normal, Tol::witness());
    let cut = super::split(drum, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    let body = cut.above.body().expect("material above");
    Ok(body.clone().into_body())
}

/// The sliver's three faces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    /// The drum's top, the disc the rim bounds.
    Cap,
    /// The cutting plane, the ellipse where it meets the wall.
    Section,
    /// The wall between the two.
    Wall,
}

/// The section's height over the plane `z = 0` at `x`, as built.
fn section_z(x: f64) -> f64 {
    HEIGHT + (x - RADIUS) * LEAN.tan()
}

/// The distance from `p` to the ellipse where the cutting plane meets the
/// wall, by Newton on its angle from `p`'s own.
fn to_ellipse([x, y, z]: V) -> f64 {
    let slope = LEAN.tan();
    let mut s = y.atan2(x);
    let off = |s: f64| {
        let (sin, cos) = s.sin_cos();
        let q = [RADIUS * cos, RADIUS * sin];
        (
            [x - q[0], y - q[1], z - section_z(q[0])],
            [-q[1], q[0], -q[1] * slope],
            [-q[0], -q[1], -q[0] * slope],
        )
    };
    let dot = |a: V, b: V| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    for _ in 0..12 {
        let (d, e1, e2) = off(s);
        s += dot(d, e1) / (dot(e1, e1) - dot(d, e2));
    }
    let (d, ..) = off(s);
    dot(d, d).sqrt()
}

/// The distance from `p`, as built, to a face as trimmed.
fn far(side: Side, [x, y, z]: V) -> f64 {
    let rho = x.hypot(y);
    match side {
        Side::Cap => (rho - RADIUS).max(0.0).hypot(z - HEIGHT),
        Side::Section => {
            let (sin, cos) = LEAN.sin_cos();
            let h = (z - section_z(x)) * cos;
            if (x + h * sin).hypot(y) <= RADIUS {
                h.abs()
            } else {
                to_ellipse([x, y, z])
            }
        }
        Side::Wall => {
            if (section_z(RADIUS * x / rho)..=HEIGHT).contains(&z) {
                (rho - RADIUS).abs()
            } else {
                to_ellipse([x, y, z]).min((rho - RADIUS).hypot(z - HEIGHT))
            }
        }
    }
}

/// Which side each face is: the wall by its kind, the cap the plane whose
/// normal, as built, is the drum's axis.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: a fixture's reading of its own
// planes' places; no bracket is branched on past which of two planes a face is
fn sides<T: AtRestPolicy + geom_core::CertifiedBounds>(
    p: &Posed<T>,
    body: &Body<T>,
) -> BTreeMap<FaceKey, Side> {
    body.faces()
        .map(|(f, _)| f)
        .map(|f| {
            let side = match body.proven_face(f).surface().unwrap() {
                geom::Surface::Plane { frame } => {
                    let n = p
                        .back
                        .transform_vec(frame.axis_unit().get().map(|x| x.lo()));
                    if n.z.abs() > 0.5 * (1.0 + LEAN.cos()) {
                        Side::Cap
                    } else {
                        Side::Section
                    }
                }
                _ => Side::Wall,
            };
            (f, side)
        })
        .collect()
}

/// `lines` against the closed forms in the pose `p`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: carries `sides`' bound alone
fn holds<T: AtRestPolicy + geom_core::CertifiedBounds>(
    p: &Posed<T>,
    body: &Body<T>,
    lines: Vec<RestLine>,
) -> BTreeMap<&'static str, usize> {
    let sides = sides(p, body);
    let of = |f: FaceKey, q: V| {
        let q = p.back.transform_point(Point3::new(q[0], q[1], q[2]));
        far(sides[&f], [q.x, q.y, q.z])
    };
    // A pose's coordinates, and so its points' rounding, are as large as
    // its vertex is far.
    let reach = p.origin.map(|x| x.lo().abs());
    let rounding = ROUNDING * (1.0 + reach.x + reach.y + reach.z);
    oracle(&p.what, lines, &of, rounding)
}

/// The sliver with the section's edge re-carried on the rational
/// quadratic spline that is that ellipse, over `[0, 1]`. The curve is
/// written straight into its slot: the spline is creased at its double
/// knots, which `set_edge_curve` and tier 3 both refuse, and the rests read
/// the carrier alone.
fn on_a_spline(body: &Body<f64>) -> Body<f64> {
    use geom::Curve3;
    use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
    let mut body = body.clone();
    let (stored, (carrier, (t0, t1))) = body
        .edges()
        .find_map(|(k, e)| {
            let curve = body.proven_edge(k).certified()?;
            matches!(curve.carrier(), Curve3::Ellipse(_))
                .then(|| (e.clone(), (curve.carrier().clone(), curve.params())))
        })
        .expect("the section's ellipse");
    let [a, b] = [stored.he_plus, stored.he_minus].map(|he| {
        let f = body.face_of_half_edge(he).unwrap();
        body.get_face(f).unwrap().surface
    });
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(a, b),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: crate::region::fixture_spline_of_conic(&carrier, (t0, t1)),
        param_start: 0.0,
        param_end: 1.0,
    };
    let vertex = carrier.eval(t0);
    let curve = geom_brep::EdgeCurve::certify(
        spec,
        vertex,
        vertex,
        |key| body.resolve_surface(key),
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(2.0 * RADIUS)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .expect("the ellipse certifies on its spline over the section's width");
    *body.curves.get_mut(stored.curve).unwrap() = crate::null::CurveGeom::Certified(curve);
    body
}

/// **Every rest of the sliver holds against its closed-form distance, and
/// clears**: at `f64` as built, turned, a hundred units out and mirrored,
/// and as built with the section's ellipse re-carried on a spline; at
/// `Interval` as built and a hundred units out, the split refusing the
/// drum turned off its axis
/// (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`).
/// By the oracle's assertions no sampled point of a head is past the
/// level, and each head reaches `0.99` of its leave: the rim's, against
/// the section, near a chord of `2.4e-4`.
/// Red where the edge stratum does not read an ellipse or a spline (that
/// head stops at the vertex's reach, `1.1e-8`), and where it reads one
/// from below.
#[test]
fn every_rest_of_a_sliver_beside_an_ellipse_or_a_spline_holds_against_the_closed_form() {
    let clear = BTreeMap::from([("Clear", 4)]);
    let tol = Tol::witness();
    let mut read = 0;
    for p in every_pose::<f64>("f64", tol) {
        let body = sliver(&p, false, above).expect("every f64 pose builds");
        let got = holds(&p, &body, rest_census(&body, band(), STALL_CUTS));
        assert_eq!(got, clear, "{}", p.what);
        if p.pose == Pose::AsBuilt {
            let spline = on_a_spline(&body);
            let got = holds(&p, &spline, rest_census(&spline, band(), STALL_CUTS));
            assert_eq!(got, clear, "{}, on a spline", p.what);
        }
        read += 1;
    }
    for p in every_pose::<Interval>("Interval", tol) {
        if p.pose.turns_the_axis() {
            continue;
        }
        let body = sliver(&p, false, above).expect("this pose builds");
        let got = holds(&p, &body, rest_census(&body, band(), STALL_CUTS));
        assert_eq!(got, clear, "{}", p.what);
        read += 1;
    }
    assert_eq!(read, 6, "four poses at f64 and two at Interval");
}

/// **A line leaving the section beside its ellipse at an ordinary angle is
/// read out to where its distance to the ellipse leaves the level**: from
/// the sliver's vertex, at a sine of 0.3, 0.6 and 0.9 to the ellipse there,
/// outward, in the section's plane and lifted off it by a third of its
/// length, its feet off the face throughout; the ellipse as built and
/// re-carried on a spline. The leave is the closed form's
/// ([`to_ellipse`]). Red where the edge stratum does not read the ellipse
/// (the head stops at the vertex's reach, the sine times its leave or
/// less), or reads past the leave.
#[test]
fn a_line_leaving_an_ellipse_trim_at_an_angle_is_read_out_to_its_leave() {
    let p = &every_pose::<f64>("f64", Tol::witness())[0];
    let body = sliver(p, false, above).expect("this pose builds");
    let section = |body: &Body<f64>| {
        let found = sides(p, body)
            .into_iter()
            .find(|(_, s)| *s == Side::Section);
        found.expect("the section").0
    };
    let level = crate::clearance::head_level(band());
    let (sin, cos) = LEAN.sin_cos();
    let (out, up) = (Vec3::new(cos, 0.0, sin), Vec3::new(-sin, 0.0, cos));
    for (what, body) in [("ellipse", body.clone()), ("spline", on_a_spline(&body))] {
        for q in [0.3, 0.6, 0.9] {
            for lift in [0.0, 1.0 / 3.0] {
                let flat = out * q + Vec3::unit_y() * f64::sqrt(1.0 - q * q);
                let dir = (flat + up * lift) / f64::sqrt(1.0 + lift * lift);
                let at = |t: f64| p.origin + dir * t;
                let xyz = |p: Point3<f64>| [p.x, p.y, p.z];
                let (line, _) =
                    crate::test_support_fixtures::exact_segment(xyz(at(0.0)), xyz(at(0.1)));
                let head =
                    crate::clearance::head_on(&body, section(&body), &line, (0.0, 0.1), band())
                        .unwrap();
                let (mut lo, mut hi) = (0.0, 0.1);
                for _ in 0..80 {
                    let mid = 0.5 * (lo + hi);
                    if far(Side::Section, xyz(at(mid))) <= level {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                assert!(
                    (0.99 * lo..=lo + 10.0 * ROUNDING).contains(&head.reached),
                    "{what}, sine {q}, lifted {lift}: the head reached {:e} of a leave at {lo:e}: \
                     {head:?}",
                    head.reached
                );
            }
        }
    }
}
