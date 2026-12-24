//! **The rests against the closed-form distance** (`docs/DESIGN.md`
//! `[topology.tiers]`, the rest of an edge that meets what two faces
//! share): on bodies whose faces are all plane polygons the distance from
//! a point to a face as trimmed is closed form at `f64` (the foot on the
//! plane where it falls in the polygon, else the nearest side), so every
//! head and every rest the census reads is sampled against it, at `f64`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real as _, Tol};

use crate::clearance::{Read, RestLine, STALL_CUTS, Split, head_level, rest_census};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, FaceKey};

pub(crate) type V = [f64; 3];

fn tol() -> Tol {
    Tol::witness()
}

pub(crate) fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// **The level a head's every point is within, read off the band here**:
/// the band to ε, `K·ε + ε`, as `[topology.tiers]`'s means states it.
/// The rows hold the reading's own level to it.
fn level() -> f64 {
    band().escalate() + band().zero()
}

/// What rounding may add to a distance rebuilt at `f64` from points of
/// the body: a head point past the level by more is a point the reading
/// wrongly claimed.
pub(crate) const ROUNDING: f64 = 1e-14;

fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm(a: V) -> f64 {
    dot(a, a).sqrt()
}

/// The corners of `f`, a face of one loop, in loop order.
fn polygon(body: &Body<f64>, f: FaceKey) -> Vec<V> {
    let cycles = crate::test_support_meeting::cycles_of(body, f);
    assert_eq!(cycles.len(), 1, "{f:?}: one loop");
    cycles[0]
        .iter()
        .map(|&he| {
            let p = body.half_edge_start_point(he).unwrap();
            [p.x, p.y, p.z]
        })
        .collect()
}

/// The distance from `p` to the segment `ab`.
fn to_segment(p: V, a: V, b: V) -> f64 {
    let d = sub(b, a);
    let f = (dot(sub(p, a), d) / dot(d, d)).clamp(0.0, 1.0);
    norm(sub(p, [a[0] + d[0] * f, a[1] + d[1] * f, a[2] + d[2] * f]))
}

/// **The distance from `p` to the plane polygon `poly`**: to its plane
/// where the foot falls inside it (by crossings, in the coordinate plane
/// the normal is least oblique to), else to its nearest side.
fn to_polygon(p: V, poly: &[V]) -> f64 {
    let n = poly.len();
    let mut nrm = [0.0; 3];
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        nrm[0] += (a[1] - b[1]) * (a[2] + b[2]);
        nrm[1] += (a[2] - b[2]) * (a[0] + b[0]);
        nrm[2] += (a[0] - b[0]) * (a[1] + b[1]);
    }
    let len = norm(nrm);
    let nrm = [nrm[0] / len, nrm[1] / len, nrm[2] / len];
    let h = dot(sub(p, poly[0]), nrm);
    let q = [p[0] - nrm[0] * h, p[1] - nrm[1] * h, p[2] - nrm[2] * h];
    let drop = (0..3)
        .max_by(|&i, &j| nrm[i].abs().total_cmp(&nrm[j].abs()))
        .unwrap();
    let (i, j) = ((drop + 1) % 3, (drop + 2) % 3);
    let mut inside = false;
    for k in 0..n {
        let (a, b) = (poly[k], poly[(k + 1) % n]);
        if (a[j] > q[j]) != (b[j] > q[j])
            && q[i] < a[i] + (q[j] - a[j]) / (b[j] - a[j]) * (b[i] - a[i])
        {
            inside = !inside;
        }
    }
    let side = (0..n)
        .map(|k| to_segment(p, poly[k], poly[(k + 1) % n]))
        .fold(f64::INFINITY, f64::min);
    if inside { h.abs().min(side) } else { side }
}

/// Fractions of `[0, 1]`: `n` even steps, and halvings toward each end.
fn samples(n: u32) -> Vec<f64> {
    let mut s: Vec<f64> = (0..=n).map(|k| f64::from(k) / f64::from(n)).collect();
    for k in 1..50 {
        let t = 0.5f64.powi(k);
        s.extend([t, 1.0 - t]);
    }
    s
}

/// **One body's rests against the closed form**, asserted line by line,
/// and its readings by kind: `Clear`, `InBand`, `AtBand`, `Undecided`,
/// or `NoRest`.
///
/// - Every sampled point of every head is within the level, to
///   `rounding`: `far` is the closed-form distance from a point to a face
///   as trimmed.
/// - A head that stopped reached at least `0.99` of its true leave, the
///   first place along the edge from its end past the level: so a head is
///   read out to the level `K·ε + ε` and not to the band alone.
/// - The split is the heads': the rest runs from where each head reached
///   (or the edge's end with no head) and carries each head's stop; with
///   no rest, the heads cover the edge and every point of it is within
///   the level.
/// - A rest read clear has every sampled point past the band.
pub(crate) fn oracle(
    name: &str,
    lines: Vec<RestLine>,
    far: &dyn Fn(FaceKey, V) -> f64,
    rounding: f64,
) -> BTreeMap<&'static str, usize> {
    let (k, level) = (band().escalate(), level());
    let mut kinds = BTreeMap::new();
    for l in lines {
        let RestLine {
            faces,
            edge,
            ref carrier,
            span,
            heads,
            split,
            rest,
            ..
        } = l;
        let what = format!("{name}: {edge:?} against {:?}", faces.1);
        // from_f64: concrete — a parameter place, an exact f64
        let at = |t: f64| {
            carrier
                .eval(Interval::from_f64(t))
                .map(|x| 0.5 * (x.lo() + x.hi()))
        };
        let d = |t: f64| {
            let p = at(t);
            far(faces.1, [p.x, p.y, p.z])
        };
        let over =
            |(a, b): (f64, f64), n: u32| samples(n).into_iter().map(move |f| a + (b - a) * f);
        let mut cut = [span.0, span.1];
        for (end, head) in heads.iter().enumerate() {
            let Some(head) = head else { continue };
            let from = cut[end];
            for t in over((from, head.reached), 400) {
                assert!(
                    d(t) <= level + rounding,
                    "{what}: a head point at {t} is {:e} from the face, past the level {level:e}",
                    d(t)
                );
            }
            if head.stop.is_some() {
                // The true leave, on a geometric ladder from the end.
                let whole = span.1 - span.0;
                let mut s = 1e-12 * whole;
                let toward = |s: f64| if end == 0 { span.0 + s } else { span.1 - s };
                while s < whole && d(toward(s)) <= level {
                    s *= 1.0005;
                }
                let reached = (head.reached - from).abs();
                assert!(
                    reached >= 0.99 * s.min(whole),
                    "{what}: the head from end {end} stopped at {reached:e} along, short of the \
                     true leave {s:e}: {head:?}"
                );
            }
            cut[end] = head.reached;
        }
        let kind = match split {
            Split::NoRest => {
                assert!(
                    cut[0] >= cut[1],
                    "{what}: no rest, the heads {heads:?} apart"
                );
                assert!(rest.is_none(), "{what}: no rest, yet one read");
                for t in over(span, 2000) {
                    assert!(
                        d(t) <= level + rounding,
                        "{what}: no rest, yet the point at {t} is {:e} from the face",
                        d(t)
                    );
                }
                "NoRest"
            }
            Split::Rest {
                span: rest_span,
                stops,
            } => {
                assert_eq!(
                    (rest_span, stops),
                    ((cut[0], cut[1]), heads.map(|h| h.and_then(|h| h.stop))),
                    "{what}: the rest runs between the heads and carries their stops"
                );
                match rest {
                    Some(Read::Clear) => {
                        let least = over(rest_span, 2000).map(d).fold(f64::INFINITY, f64::min);
                        assert!(
                            least > k,
                            "{what}: read clear, a point {least:e} from the face"
                        );
                        "Clear"
                    }
                    Some(Read::InBand(_)) => "InBand",
                    Some(Read::AtBand(_)) => "AtBand",
                    Some(Read::Undecided(..)) => "Undecided",
                    None => panic!("{what}: a rest, not read"),
                }
            }
        };
        *kinds.entry(kind).or_default() += 1;
    }
    kinds
}

/// [`oracle`] on a body of plane polygons, each face read by its corners.
fn planar_oracle(
    name: &str,
    body: &Body<f64>,
    lines: Vec<RestLine>,
) -> BTreeMap<&'static str, usize> {
    let polygons: BTreeMap<FaceKey, Vec<V>> =
        body.faces().map(|(f, _)| (f, polygon(body, f))).collect();
    let far = |f: FaceKey, p: V| to_polygon(p, &polygons[&f]);
    oracle(name, lines, &far, ROUNDING)
}

fn prism(profile: &[(f64, f64)]) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let _ = prism_ops(
        &mut body,
        profile,
        (0.0, 1.0),
        Point3::new,
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    body
}

/// A triangle's prism whose apex stands `m` bands over its base, half a
/// unit long (its walls' dihedral at the base, about `4m·K·ε`, is then
/// decided at every ε): its caps' long edges stay within the level of
/// the long walls over most of their length.
fn thin_triangle(m: f64) -> Body<f64> {
    prism(&[(0.0, 0.0), (0.5, 0.0), (0.25, m * band().escalate())])
}

fn cube() -> Body<f64> {
    let mut cube = crate::test_support_fixtures::geometric_cube::<f64>(tol()).body;
    describe_as_intersections(&mut cube, tol());
    cube
}

/// **The rests of two pairs of the cube's faces hold against the
/// closed-form distance** (the fast cut of
/// [`every_rest_of_the_planar_bodies_holds_against_the_closed_form_distance`]):
/// the top against two walls, its eight rests, each head read out to
/// the level `K·ε + ε` and no further, and each rest clear. Red where a head claims a point past
/// the level, stops short of its leave, a rest is placed off its heads,
/// an edge is read with no rest, or a rest read clear is not.
#[test]
fn the_cubes_rests_hold_against_the_closed_form_distance() {
    use crate::clearance::RestsOf as _;
    assert_eq!(
        head_level(band()),
        level(),
        "the head's level is the band to ε"
    );
    let cube = cube();
    let facing = |n: [f64; 3]| {
        cube.faces()
            .map(|(k, _)| k)
            .find(|&k| {
                matches!(crate::face_normal::face_carrier_desc(&cube, k),
                    Some(geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. }))
                        if dot([normal.x, normal.y, normal.z], n) > 0.99)
            })
            .unwrap()
    };
    let top = facing([0.0, 0.0, 1.0]);
    let mut lines = Vec::new();
    for wall in [facing([1.0, 0.0, 0.0]), facing([0.0, 1.0, 0.0])] {
        lines.extend(
            cube.rests_of([top, wall], band())
                .unwrap()
                .into_iter()
                .flatten(),
        );
    }
    assert_eq!(
        planar_oracle("cube", &cube, lines),
        BTreeMap::from([("Clear", 8)]),
        "the cube's top against two walls"
    );
}

/// **Every rest of the planar bodies holds against the closed-form
/// distance**: the cube, the slotted pyramid at half-widths `1e-3` to
/// `1e-6` (each over a thousand ε), and thin triangles' prisms with the
/// apex `0.5` to `30` bands over the base, by [`oracle`]'s assertions,
/// each body's readings by kind pinned:
/// - every rest clear, but on a narrow-slotted pyramid, where four rests
///   coplanar with the base and parted from it only through its trim may
///   run to their cuts (`Undecided`; which slots is the floats', 1e-5 at
///   ε 1e-9);
/// - a triangle whose apex stands within the level of its base has its
///   caps' long edges within the level of the long walls end to end,
///   eight edges with no rest; past the level, none.
///
/// Every rest is read as the ask reads it, with its own stall
/// (`part_distance::STALL_CUTS`), and none stops at the band (no kind
/// above is `AtBand`). No reading here cuts a cell, so the row says
/// nothing of the stall's margin.
#[test]
fn every_rest_of_the_planar_bodies_holds_against_the_closed_form_distance() {
    let pyramid = |s: f64| -> Body<f64> {
        (*crate::test_support_meeting::posed_pyramid_at::<f64>(
            &crate::rest_rows::slotted_base(s),
            [0.0, 0.0, 1.0],
            &crate::test_support_meeting::Pose::rest(),
            tol(),
        ))
        .clone()
    };
    let clear = |n| BTreeMap::from([("Clear", n)]);
    let mut bodies = vec![("cube".to_owned(), cube(), vec![clear(48)])];
    for s in [1e-3, 1e-4, 1e-5, 1e-6]
        .into_iter()
        .filter(|&s| s >= 1e3 * tol().eps())
    {
        // Which narrow slots leave the four coplanar rests at their cuts
        // is the floats' at each ε; nothing else is not clear.
        let want = vec![
            clear(144),
            BTreeMap::from([("Clear", 140), ("Undecided", 4)]),
        ];
        bodies.push((format!("pyramid s = {s:e}"), pyramid(s), want));
    }
    for m in [0.5, 1.05, 1.5, 3.0, 30.0] {
        let want = if m * band().escalate() <= level() {
            BTreeMap::from([("Clear", 28), ("NoRest", 8)])
        } else {
            clear(36)
        };
        bodies.push((
            format!("thin triangle at {m} band"),
            thin_triangle(m),
            vec![want],
        ));
    }
    for (name, body, want) in &bodies {
        let got = planar_oracle(name, body, rest_census(body, band(), STALL_CUTS()));
        assert!(want.contains(&got), "{name}: {got:?}, not one of {want:?}");
    }
}

/// **Every sampled point of every head of `lines` stands within the level
/// of a point found on the face it is read against**, on faces and edges
/// of any kind; how many were sampled. The point is a point of an edge of
/// the face, searched from three starts apart from the reading, or the
/// point's foot on the face's surface where the point door
/// ([`crate::cell_region::station_region`]) places it in the face. That
/// door is one the reading asks too, about a piece's middle, so a station
/// it wrongly places is not caught here.
fn heads_hold(name: &str, body: &Body<f64>, lines: &[RestLine]) -> usize {
    let arcs: BTreeMap<FaceKey, Vec<_>> = body
        .faces()
        .map(|(f, _)| {
            let cycles = crate::test_support_meeting::cycles_of(body, f);
            let arcs = cycles.into_iter().flatten().filter_map(|he| {
                let edge = body.get_half_edge(he).unwrap().edge;
                let curve = body.proven_edge(edge).certified()?;
                Some((curve.carrier().clone(), curve.params()))
            });
            (f, arcs.collect())
        })
        .collect();
    let near = |f: FaceKey, p: Point3<f64>| {
        let within = |d: f64| d <= level() + ROUNDING;
        let surface = body.face(f).unwrap().surface().unwrap();
        let foot = surface.chart_point(p, band()).ok().filter(|c| !c.singular);
        let in_face = foot.is_some_and(|c| {
            within((surface.eval(c.uv.x, c.uv.y) - p).norm())
                && crate::cell_region::station_region(body, f, (c.uv.x, c.uv.y), band())
                    == Some(crate::FaceContainment::In)
        });
        in_face
            || arcs[&f].iter().any(|(c, (t0, t1))| {
                // A line's or a circle's foot runs on past the arc.
                c.distance_within(p, (*t0, *t1)).map_or_else(
                    || {
                        [0.0, 0.5, 1.0].iter().any(|x| {
                            let start = t0 + (t1 - t0) * x;
                            within(c.foot_within(p, (*t0, *t1), start, band()).gap())
                        })
                    },
                    within,
                )
            })
    };
    let mut read = 0;
    for l in lines {
        for (end, head) in l.heads.iter().enumerate() {
            let Some(head) = head else { continue };
            let from = if end == 0 { l.span.0 } else { l.span.1 };
            for x in samples(16) {
                let t = from + (head.reached - from) * x;
                // from_f64: concrete — a parameter place, an exact f64
                let p = l.carrier.eval(Interval::from_f64(t));
                let p = p.map(|x| 0.5 * (x.lo() + x.hi()));
                assert!(
                    near(l.faces.1, p),
                    "{name}: {:?} against {:?}: the head point at {t} is within the level of no \
                     point found: {head:?}",
                    l.edge,
                    l.faces.1
                );
                read += 1;
            }
        }
    }
    read
}

/// **No head of a curved body, or of a thin tongue, claims a point past
/// the level** ([`heads_hold`]): the neck prism in band and clear, its
/// wall a cylinder and its caps' edges arcs, and the control tongue; every
/// one of their 180 heads sampled 115 times. Red where a head reads past its
/// leave.
#[test]
fn no_head_of_a_neck_or_a_tongue_claims_a_point_past_the_level() {
    let k = band().escalate();
    let bodies = [
        (
            "the neck clear",
            crate::rest_rows::neck::neck::<f64>(100.0 * k).body,
        ),
        (
            "the neck in band",
            crate::rest_rows::neck::neck::<f64>(0.5 * k).body,
        ),
        (
            "the tongue",
            crate::tongue_rows::at_f64::rows::the_tongue(5.0 * k, 1e-2, 0.2, 1.5).body,
        ),
    ];
    let read: usize = bodies
        .iter()
        .map(|(name, body)| heads_hold(name, body, &rest_census(body, band(), STALL_CUTS())))
        .sum();
    assert_eq!(read, (48 + 48 + 84) * 115, "every head's points");
}
