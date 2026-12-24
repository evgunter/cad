//! **A closed rim blends whichever two coaxial surfaces of revolution
//! meet in it**, a torus among them, on both sides of the material.
//!
//! Every body here is a turned part: a closed meridian profile of lines
//! and arcs revolved whole about `y`, so an arc centred off the axis is a
//! torus, one centred on it a sphere, and each corner of the profile one
//! closed rim ([`parts`]).
//!
//! The oracle ([`oracle`]) knows the profile and the definition of a
//! blend, and none of the kernel's closed forms: the ball is carried from
//! radius zero to the asked one in small steps, each a Newton solve
//! seeded with the last, so its centre is the crossing the edge grows
//! into; a chamfer's foot is walked along the profile until its straight
//! distance from the corner is the setback. The volume the blend moves is
//! `2π∮(x²/2)dy` about the region between the corner, the two feet and
//! the band, by quadrature.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Bounds, CertifiedBounds, Decide, Indeterminate, Interval, Point2, Point3, Tol, Vec3,
};
use sweep::blend::{BlendDecision, BlendError, Blended, PairMiss};
use sweep::test_support::{RevolvedBody, assert_naming_totality, at_rest, keyed};
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The profile side of a blend, with none of the kernel in it.
mod oracle {
    use core::f64::consts::{PI, TAU};

    pub(super) type P = (f64, f64);

    /// The verb.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(super) enum Verb {
        Fillet,
        Chamfer,
    }

    /// One wall's trace: a line by a point and its unit direction, or a
    /// circle and whether it runs counterclockwise.
    #[derive(Clone, Copy, Debug)]
    pub(super) enum Trace {
        Line(P, P),
        Arc(P, f64, bool),
    }

    fn sub(a: P, b: P) -> P {
        (a.0 - b.0, a.1 - b.1)
    }
    fn along(p: P, d: P, t: f64) -> P {
        (p.0 + d.0 * t, p.1 + d.1 * t)
    }
    fn length(a: P) -> f64 {
        a.0.hypot(a.1)
    }

    impl Trace {
        /// The wall from `a` to `b` at `bulge`, the tangent of a quarter of
        /// the angle it turns through, counterclockwise positive.
        pub(super) fn between(a: P, b: P, bulge: f64) -> Self {
            let chord = sub(b, a);
            let d = (chord.0 / length(chord), chord.1 / length(chord));
            if bulge == 0.0 {
                return Self::Line(a, d);
            }
            let half = 2.0 * bulge.atan();
            let r = length(chord) / (2.0 * half.sin());
            let mid = along(a, chord, 0.5);
            Self::Arc(
                along(mid, (-d.1, d.0), r * half.cos()),
                r.abs(),
                bulge > 0.0,
            )
        }

        /// The signed distance of `q` to the wall's left, and its gradient.
        fn left(self, q: P) -> (f64, P) {
            match self {
                Self::Line(a, d) => {
                    let n = (-d.1, d.0);
                    let x = sub(q, a);
                    (x.0 * n.0 + x.1 * n.1, n)
                }
                Self::Arc(c, r, ccw) => {
                    let x = sub(q, c);
                    let s = if ccw { -1.0 } else { 1.0 };
                    let l = length(x);
                    (s * (l - r), (s * x.0 / l, s * x.1 / l))
                }
            }
        }

        /// The nearest point of the wall's carrier to `q`.
        fn foot(self, q: P) -> P {
            let (s, g) = self.left(q);
            along(q, g, -s)
        }

        /// The point `d` from `p` in a straight line along the wall, ahead
        /// of `p` or behind it.
        fn walked(self, p: P, d: f64, ahead: bool) -> P {
            let way = if ahead { 1.0 } else { -1.0 };
            match self {
                Self::Line(_, u) => along(p, u, way * d),
                Self::Arc(c, r, ccw) => {
                    let way = if ccw { way } else { -way };
                    let (mut lo, mut hi) = (0.0, PI);
                    let at = |t: f64| {
                        let (s, k) = (way * t).sin_cos();
                        let x = sub(p, c);
                        (c.0 + x.0 * k - x.1 * s, c.1 + x.0 * s + x.1 * k)
                    };
                    assert!(d < 2.0 * r, "the setback leaves the circle");
                    for _ in 0..200 {
                        let t = 0.5 * (lo + hi);
                        if length(sub(at(t), p)) < d {
                            lo = t;
                        } else {
                            hi = t;
                        }
                    }
                    at(0.5 * (lo + hi))
                }
            }
        }

        /// `∫(x²/2)dy` along the wall from `a` to `b`, the short way.
        fn moment(self, a: P, b: P) -> f64 {
            match self {
                Self::Line(..) => (b.1 - a.1) * (a.0 * a.0 + a.0 * b.0 + b.0 * b.0) / 6.0,
                Self::Arc(c, r, _) => arc_moment(c, r, a, b),
            }
        }
    }

    /// `∫(x²/2)dy` along the short arc about `c` from `a` to `b`, by
    /// Simpson's rule.
    fn arc_moment(c: P, r: f64, a: P, b: P) -> f64 {
        let angle = |q: P| (q.1 - c.1).atan2(q.0 - c.0);
        let (t0, mut t1) = (angle(a), angle(b));
        if t1 - t0 > PI {
            t1 -= TAU;
        } else if t0 - t1 > PI {
            t1 += TAU;
        }
        let n = 2000;
        let h = (t1 - t0) / f64::from(n);
        let f = |i: i32| {
            let k = (t0 + h * f64::from(i)).cos();
            0.5 * (c.0 + r * k).powi(2) * r * k
        };
        let inner: f64 = (1..n)
            .map(|i| f(i) * if i % 2 == 1 { 4.0 } else { 2.0 })
            .sum();
        (f(0) + inner + f(n)) * h / 3.0
    }

    /// One blend of a profile's corner.
    pub(super) struct Blend {
        /// The feet on the wall before the corner and the one after it.
        pub(super) feet: [P; 2],
        /// What the blend adds to the revolved volume.
        pub(super) moves: f64,
        /// Whether the corner is convex.
        pub(super) convex: bool,
    }

    /// The blend of corner `i` of the closed profile `verts`, whose
    /// interior lies on its left.
    pub(super) fn blend(verts: &[(f64, f64, f64)], i: usize, verb: Verb, size: f64) -> Blend {
        let n = verts.len();
        let at = |k: usize| (verts[k % n].0, verts[k % n].1);
        let p = at(i);
        let before = Trace::between(at(i + n - 1), p, verts[(i + n - 1) % n].2);
        let after = Trace::between(p, at(i + 1), verts[i].2);
        let ((_, ga), (_, gb)) = (before.left(p), after.left(p));
        // The left normals turn left at a convex corner.
        let convex = ga.0 * gb.1 - ga.1 * gb.0 > 0.0;
        let side = if convex { 1.0 } else { -1.0 };
        let (feet, centre) = match verb {
            Verb::Chamfer => (
                [before.walked(p, size, false), after.walked(p, size, true)],
                None,
            ),
            Verb::Fillet => {
                let steps = 400;
                let mut c = p;
                for k in 1..=steps {
                    let t = side * size * f64::from(k) / f64::from(steps);
                    for _ in 0..8 {
                        let ((sa, ga), (sb, gb)) = (before.left(c), after.left(c));
                        let (ea, eb) = (t - sa, t - sb);
                        let det = ga.0 * gb.1 - ga.1 * gb.0;
                        c = (
                            c.0 + (ea * gb.1 - eb * ga.1) / det,
                            c.1 + (ga.0 * eb - gb.0 * ea) / det,
                        );
                    }
                }
                ([before.foot(c), after.foot(c)], Some(c))
            }
        };
        let band = match centre {
            Some(c) => arc_moment(c, size, feet[0], feet[1]),
            None => Trace::Line(p, p).moment(feet[0], feet[1]),
        };
        let round = before.moment(p, feet[0]) + band + after.moment(feet[1], p);
        Blend {
            feet,
            moves: -side * (TAU * round).abs(),
            convex,
        }
    }
}

use oracle::Verb;

/// A turned part: its profile as `(radius, height, bulge)`, walked with
/// the material on the left, and the corners a row blends.
struct Part {
    name: &'static str,
    profile: Vec<(f64, f64, f64)>,
    /// `(corner, whether the oracle reads it convex)`.
    corners: Vec<(usize, bool)>,
}

/// The bulge of an arc turning through `deg` degrees.
fn arc(deg: f64) -> f64 {
    (deg.to_radians() / 4.0).tan()
}

/// A washer's profile, its outer wall and top `top`: a bore of radius
/// 0.5 and a base of radius 2 on the flat `y = 0`.
fn washer(top: Vec<(f64, f64, f64)>) -> Vec<(f64, f64, f64)> {
    let mut p = vec![(0.5, 0.0, 0.0), (2.0, 0.0, 0.0)];
    p.extend(top);
    p
}

/// The parts: every pair of kinds that meets round an axis, each torus on
/// the material side of its tube and on the other.
fn parts() -> Vec<Part> {
    // The bulge of the arc about `(0, y0)` from `a` to `b`: a sphere's.
    let zone = |y0: f64, a: (f64, f64), b: (f64, f64)| {
        let at = |q: (f64, f64)| (q.1 - y0).atan2(q.0);
        ((at(b) - at(a)) / 4.0).tan()
    };
    vec![
        Part {
            name: "cylinders joined by a cone",
            profile: washer(vec![
                (2.0, 0.4, 0.0),
                (1.5, 0.8, 0.0),
                (1.5, 1.2, 0.0),
                (0.5, 1.2, 0.0),
            ]),
            corners: vec![(2, true), (3, false), (4, true)],
        },
        Part {
            name: "a sphere, a cylinder, a sphere and a flat",
            profile: vec![
                (0.5, 0.0, 0.0),
                (2.0, 0.0, zone(0.0, (2.0, 0.0), (1.6, 1.2))),
                (1.6, 1.2, 0.0),
                (1.6, 1.6, zone(0.4, (1.6, 1.6), (1.2, 2.0))),
                (1.2, 2.0, 0.0),
                (0.5, 2.0, 0.0),
            ],
            corners: vec![(1, true), (2, false), (3, true), (4, true)],
        },
        Part {
            name: "two spheres at a waist, and a cone",
            profile: vec![
                (0.5, 0.0, 0.0),
                (2.0, 0.0, zone(0.0, (2.0, 0.0), (1.6, 1.2))),
                (1.6, 1.2, zone(2.4, (1.6, 1.2), (2.0, 2.4))),
                (2.0, 2.4, 0.0),
                (1.4, 2.8, 0.0),
                (0.5, 2.8, 0.0),
            ],
            corners: vec![(2, false), (3, true)],
        },
        Part {
            name: "a washer with an O-ring groove in its top, square to the flat",
            profile: washer(vec![
                (2.0, 1.0, 0.0),
                (1.4, 1.0, arc(-180.0)),
                (1.0, 1.0, 0.0),
                (0.5, 1.0, 0.0),
            ]),
            corners: vec![(3, true), (4, true)],
        },
        Part {
            name: "a washer with a shallow groove in its top",
            profile: washer(vec![
                (2.0, 1.0, 0.0),
                (1.4, 1.0, arc(-110.0)),
                (1.0, 1.0, 0.0),
                (0.5, 1.0, 0.0),
            ]),
            corners: vec![(3, true), (4, true)],
        },
        Part {
            name: "a washer with a bead on its top",
            profile: washer(vec![
                (2.0, 1.0, 0.0),
                (1.4, 1.0, arc(130.0)),
                (1.0, 1.0, 0.0),
                (0.5, 1.0, 0.0),
            ]),
            corners: vec![(3, false), (4, false)],
        },
        Part {
            name: "a washer with an O-ring groove round its rim",
            profile: washer(vec![
                (2.0, 0.3, arc(-160.0)),
                (2.0, 0.7, 0.0),
                (2.0, 1.0, 0.0),
                (0.5, 1.0, 0.0),
            ]),
            corners: vec![(2, true), (3, true)],
        },
        Part {
            name: "a washer with a bead round its rim",
            profile: washer(vec![
                (2.0, 0.3, arc(120.0)),
                (2.0, 0.7, 0.0),
                (2.0, 1.0, 0.0),
                (0.5, 1.0, 0.0),
            ]),
            corners: vec![(2, false), (3, false)],
        },
        Part {
            name: "a cone running into a torus shoulder",
            profile: washer(vec![
                (1.6, 0.6, arc(-70.0)),
                (1.1, 1.1, 0.0),
                (0.5, 1.1, 0.0),
            ]),
            corners: vec![(2, true), (3, true)],
        },
        Part {
            name: "a bead at the head of a cone",
            profile: washer(vec![
                (1.6, 0.6, arc(120.0)),
                (1.2, 0.8, 0.0),
                (0.5, 0.8, 0.0),
            ]),
            corners: vec![(2, false), (3, false)],
        },
        Part {
            name: "two tori meeting in a crest",
            profile: washer(vec![
                (2.0, 0.6, arc(60.0)),
                (1.4, 1.0, arc(-60.0)),
                (0.9, 1.2, 0.0),
                (0.5, 1.2, 0.0),
            ]),
            corners: vec![(2, true), (3, true), (4, true)],
        },
        Part {
            name: "two tori meeting in a valley",
            profile: washer(vec![
                (2.0, 0.6, arc(100.0)),
                (1.4, 1.0, arc(100.0)),
                (0.9, 1.2, 0.0),
                (0.5, 1.2, 0.0),
            ]),
            corners: vec![(3, false), (4, false)],
        },
        Part {
            name: "a sphere running into a torus",
            profile: vec![
                (0.5, 0.0, 0.0),
                (2.0, 0.0, zone(0.0, (2.0, 0.0), (1.6, 1.2))),
                (1.6, 1.2, arc(-60.0)),
                (1.0, 1.5, 0.0),
                (0.5, 1.5, 0.0),
            ],
            corners: vec![(2, true), (3, true)],
        },
    ]
}

fn body<T: Decide + topo::AtRestPolicy>(profile: &[(f64, f64, f64)]) -> RevolvedBody<T> {
    keyed::revolved_about_y_at(
        profile
            .iter()
            .map(|&(x, y, b)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b)))
            .collect(),
        sweep::Revolution::Full,
        tol(),
    )
}

fn blended<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &Body<T>,
    edges: &[EdgeKey],
    verb: Verb,
    size: f64,
) -> Result<Blended<T>, BlendError> {
    let body = at_rest(body, tol());
    let size = T::from_f64(size);
    match verb {
        Verb::Fillet => sweep::fillet::fillet_edges(&body, edges, size, tol()),
        Verb::Chamfer => sweep::chamfer::chamfer_edges(&body, edges, size, tol()),
    }
    .map_err(|r| r.error)
}

fn volume<T: CertifiedBounds + topo::CertifiedPolicy>(body: &Body<T>) -> T {
    let p = topo::mass_properties(
        &topo::test_support::finished("the measured body", Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("mass properties");
    assert_eq!(p.enclosure.volume_pad, 0.0, "closed-form faces only");
    p.enclosure.volume
}

/// `part`'s `corners` blended in one call: tier-3 valid, its birth
/// records total, one band per rim, each through the oracle's feet (and
/// about its ball), and the volume moved by what the oracle says.
fn builds<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(
    part: &Part,
    corners: &[(usize, bool)],
    verb: Verb,
    size: f64,
) -> Blended<T> {
    let what = format!("{}, {verb:?} {size} at {corners:?}", part.name);
    let source = body::<T>(&part.profile);
    let rims: Vec<EdgeKey> = corners
        .iter()
        .map(|&(i, _)| source.one_edge_rim(0, i))
        .collect();
    let out = blended(&source.body, &rims, verb, size)
        .unwrap_or_else(|e| panic!("{what}: builds, got {e}\n{e:?}"));
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier-3, {e:?}"));
    assert_eq!(out.band_faces.len(), rims.len(), "{what}: one band per rim");
    assert_naming_totality(&source.body, &out, &rims, &what);
    let mut moves = 0.0;
    for &(i, convex) in corners {
        let want = oracle::blend(&part.profile, i, verb, size);
        assert_eq!(want.convex, convex, "{what}: corner {i}'s side");
        moves += want.moves;
        // The band face whose boundary holds the oracle's two feet.
        let on = |f: &topo::FaceKey| {
            let circles: Vec<(f64, f64)> = sweep::test_support::face_edges(&out.body, *f)
                .into_iter()
                .filter_map(|e| {
                    let (a, b) = out.body.edge_vertices(e)?;
                    (a == b).then_some(())?;
                    let p = out.body.get_point(out.body.get_vertex(a)?.point)?;
                    let mid = |x: T| 0.5 * (x.lo() + x.hi());
                    Some((mid(p.x).hypot(mid(p.z)), mid(p.y)))
                })
                .collect();
            want.feet
                .iter()
                .all(|w| circles.iter().any(|c| (c.0 - w.0).hypot(c.1 - w.1) < 1e-10))
        };
        assert!(
            out.band_faces.iter().any(on),
            "{what}: a band runs through the feet {:?} of corner {i}",
            want.feet
        );
    }
    let (v0, v1) = (volume(&source.body), volume(&out.body));
    let truth = 0.5 * (v0.lo() + v0.hi()) + moves;
    assert!(
        v1.lo() - 1e-11 <= truth && truth <= v1.hi() + 1e-11 && v1.hi() - v1.lo() < 1e-8,
        "{what}: V1 = [{}, {}] against V0 + dV = {truth} (dV = {moves})",
        v1.lo(),
        v1.hi()
    );
    out
}

const VERBS: [Verb; 2] = [Verb::Fillet, Verb::Chamfer];

/// One part, one rim, both verbs: the quick row of the tables below.
#[test]
fn an_o_ring_groove_meets_a_flat_in_a_fillet_and_a_chamfer() {
    let part = Part {
        name: "a flat with an O-ring groove",
        profile: washer(vec![
            (2.0, 1.0, 0.0),
            (1.4, 1.0, arc(-180.0)),
            (1.0, 1.0, 0.0),
            (0.5, 1.0, 0.0),
        ]),
        corners: vec![],
    };
    for verb in VERBS {
        builds::<f64>(&part, &[(3, true)], verb, 0.05);
    }
}

/// All of a part's rims in one call, each to its closed form, so a band
/// carves a support an earlier one has cut already.
fn each_part_whole(verb: Verb) {
    for part in parts() {
        meshes(&builds::<f64>(&part, &part.corners, verb, 0.08).body);
    }
}

/// The blended part meshes watertight, its bands with it.
fn meshes(body: &Body<f64>) {
    let body = topo::test_support::finished("the blended part", body.clone(), tol());
    let mesh = mesh::tessellate(&body, 1e-2, tol()).expect("meshes");
    mesh::validate::check_mesh(&mesh).expect("watertight");
}

#[test]
fn a_parts_rims_fillet_in_one_call() {
    each_part_whole(Verb::Fillet);
}

#[test]
fn a_parts_rims_chamfer_in_one_call() {
    each_part_whole(Verb::Chamfer);
}

/// What each finding of a refusal could not decide, where the readings'
/// enclosures are all that stops it: every one straddles a threshold of the
/// band, and none lies in the band whole. `None` for any other refusal.
fn too_wide(e: &BlendError) -> Option<Vec<Indeterminate>> {
    use geom_brep::chart_singularity::{SideUnread, Undecided};
    use geom_brep::props::PropsError;
    use geom_brep::{CertifyError, PcurveCertifyError};
    use topo::{EulerOpError, MassPropsError, PcurveMintError, ValidationError};
    let causes: Option<Vec<Indeterminate>> = match e {
        BlendError::Op { source, .. } => match **source {
            EulerOpError::DescriptionUncertified {
                error: CertifyError::Escalated { cause, .. },
                ..
            } => Some(vec![cause]),
            _ => None,
        },
        BlendError::NotFinished { findings } => findings
            .as_slice()
            .iter()
            .map(|f| match f {
                ValidationError::Pcurve {
                    finding:
                        PcurveMintError::Certify {
                            error: PcurveCertifyError::Escalated { cause, .. },
                            ..
                        },
                }
                | ValidationError::EdgeCertification {
                    error: CertifyError::Escalated { cause, .. },
                    ..
                }
                | ValidationError::ChartSingularityUndecided {
                    reading: Undecided::Side(SideUnread::Banded(cause)),
                    ..
                }
                | ValidationError::VolumeUncomputable {
                    source:
                        MassPropsError::Face {
                            source: PropsError::Escalated { cause, .. },
                            ..
                        },
                    ..
                } => Some(*cause),
                _ => None,
            })
            .collect(),
        _ => None,
    };
    causes.filter(|c| {
        c.iter()
            .all(|c| !c.terminal_sliver && !c.margin.is_invalid())
    })
}

/// Every part at `Interval`. Below `ε = 1e-11` an enclosure can be wider
/// than the band's zero threshold. The blend then refuses, typed, on what
/// it cannot decide, and that part stands down, named with the enclosures
/// read. Any part it builds is held to the same closed form.
fn each_part_at_interval(verb: Verb) {
    for part in parts() {
        let source = body::<Interval>(&part.profile);
        let rims: Vec<EdgeKey> = part
            .corners
            .iter()
            .map(|&(i, _)| source.one_edge_rim(0, i))
            .collect();
        if tol().eps() < 1e-11
            && let Err(e) = blended(&source.body, &rims, verb, 0.04)
            && let Some(causes) = too_wide(&e)
        {
            let read: Vec<_> = causes.iter().map(|c| c.margin).collect();
            test_utils::vacuity::stood_down(
                &format!("{}, {verb:?} at Interval, eps {}", part.name, tol().eps()),
                &format!("that its rims blend in one call: enclosures too wide, {read:?}"),
            );
            continue;
        }
        builds::<Interval>(&part, &part.corners, verb, 0.04);
    }
}

#[test]
fn a_parts_rims_fillet_at_interval() {
    each_part_at_interval(Verb::Fillet);
}

#[test]
fn a_parts_rims_chamfer_at_interval() {
    each_part_at_interval(Verb::Chamfer);
}

/// **A chamfer goes on past where its support's circle comes back behind
/// the edge.** At a gentle crest the generator soon runs outside the
/// circle a convex face is a stretch of, but only where the circle has
/// gone on past the edge and the face has not, so nothing has stopped it.
/// The wall under a crest `o` off smooth meets the circle again
/// `2R·sin o` from the edge; one setback is short of that and two past it.
#[test]
fn a_chamfer_runs_behind_a_gentle_crest() {
    let (r, off, turn) = (0.6f64, 10f64.to_radians(), 1.9f64);
    let round = |from: f64| {
        let centre = (2.0 - r * from.cos(), 1.2 - r * from.sin());
        let top = from + turn;
        (centre.0 + r * top.cos(), centre.1 + r * top.sin())
    };
    let end = round(off);
    let under_a_wall = Part {
        name: "a post rounded at its head",
        profile: vec![
            (0.5, 0.0, 0.0),
            (2.0, 0.0, 0.0),
            (2.0, 1.2, (turn / 4.0).tan()),
            (end.0, end.1, 0.0),
            (0.5, end.1, 0.0),
        ],
        corners: vec![(2, true)],
    };
    // The second round the first's mirror image in the edge's own height,
    // so both circles are left at once and the band is a cylinder.
    let end = round(0.5 * off);
    let under_a_round = Part {
        name: "two rounds in a gentle crest",
        profile: vec![
            (0.5, 2.4 - end.1, 0.0),
            (end.0, 2.4 - end.1, (turn / 4.0).tan()),
            (2.0, 1.2, (turn / 4.0).tan()),
            (end.0, end.1, 0.0),
            (0.5, end.1, 0.0),
        ],
        corners: vec![(2, true)],
    };
    let back = 2.0 * r * off.sin();
    for part in [under_a_wall, under_a_round] {
        for size in [0.95 * back, 1.05 * back, 0.5] {
            builds::<f64>(&part, &part.corners, Verb::Chamfer, size);
        }
    }
}

/// The parts whose chamfer is no cone: two faces that leave the edge at
/// one angle to the horizontal put the two feet at one height, and at one
/// angle to the axis at one radius.
fn flattened() -> Vec<(Part, SurfaceKind)> {
    let top = |name, apex: (f64, f64, f64), bulge: f64, convex| {
        (
            Part {
                name,
                profile: washer(vec![
                    (2.0, 1.0, 0.0),
                    (1.6, 1.0, bulge),
                    (apex.0, apex.1, apex.2),
                    (1.0, 1.0, 0.0),
                    (0.5, 1.0, 0.0),
                ]),
                corners: vec![(4, convex)],
            },
            SurfaceKind::Plane,
        )
    };
    let side = |name, apex: (f64, f64, f64), bulge: f64, convex| {
        (
            Part {
                name,
                profile: washer(vec![
                    (2.0, 0.3, bulge),
                    (apex.0, apex.1, apex.2),
                    (2.0, 0.9, 0.0),
                    (2.0, 1.2, 0.0),
                    (0.5, 1.2, 0.0),
                ]),
                corners: vec![(3, convex)],
            },
            SurfaceKind::Cylinder,
        )
    };
    vec![
        top("a ridge of two cones", (1.3, 1.3, 0.0), 0.0, true),
        top("a V groove", (1.3, 0.7, 0.0), 0.0, false),
        top(
            "a crest of two tori",
            (1.3, 1.3, arc(40.0)),
            arc(40.0),
            true,
        ),
        side("a ridge round the rim", (2.3, 0.6, 0.0), 0.0, true),
        side("a V groove round the rim", (1.7, 0.6, 0.0), 0.0, false),
        side(
            "two tori round the rim",
            (1.7, 0.6, arc(-40.0)),
            arc(-40.0),
            false,
        ),
    ]
}

fn flattened_builds<T: Decide + CertifiedBounds + topo::CertifiedPolicy>(
    inspect: impl Fn(&Body<T>),
) {
    for (part, kind) in flattened() {
        let out = builds::<T>(&part, &part.corners, Verb::Chamfer, 0.07);
        let band = out.band_faces[0];
        assert_eq!(
            out.body.face_surface(band).unwrap().kind(),
            kind,
            "{}: the band's surface",
            part.name
        );
        // A plane annulus has its inner edge as a ring and no slit.
        let rings = out.body.get_face(band).unwrap().rings.len();
        assert_eq!(
            rings,
            usize::from(kind == SurfaceKind::Plane),
            "{}",
            part.name
        );
        inspect(&out.body);
    }
}

#[test]
fn a_chamfer_whose_feet_are_level_or_plumb_is_a_plane_or_a_cylinder() {
    flattened_builds::<f64>(meshes);
}

#[test]
fn a_flattened_chamfer_builds_at_interval() {
    flattened_builds::<Interval>(|_| ());
}

/// **A flat chamfer round a rim of two arcs**: a ball with a smaller one
/// bitten out of it, joined from two half turns, so the rim has a vertex
/// on each joint. The bite's radius is the one that puts the two feet at
/// one height. The band is one flat annulus and cuts what one rim's would.
#[test]
fn a_ridge_whose_rim_is_two_arcs_chamfers_to_a_flat() {
    use core::f64::consts::{FRAC_PI_4, PI};
    let d = 0.07f64;
    let reach = FRAC_PI_4.cos();
    // The ball's chord falls `asin(d/2)` more steeply than its wall leaves
    // the rim, and the bite's `asin(d/2R)` less.
    let steep = (0..50).fold(FRAC_PI_4, |steep, _| {
        FRAC_PI_4 + (0.5 * d).asin() + (0.5 * d * steep.sin() / reach).asin()
    });
    let bite = reach / steep.sin();
    let meridian = [
        (0.0, -1.0, arc(135.0)),
        (reach, reach, arc(-steep.to_degrees())),
        (0.0, reach + bite * steep.cos() - bite, 0.0),
    ];
    let half = |turn: f64| {
        let corners = meridian.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
        let turn = sweep::Revolution::Partial(turn);
        keyed::revolved_about_y_at::<f64>(corners.collect(), turn, tol()).body
    };
    let part = sweep::test_support::realized(topo::BooleanOp::Union, &half(PI), &half(-PI), tol());
    let on_ridge = |v| {
        let p = topo::readback::vertex_point(&part, v).unwrap();
        (p.x.hypot(p.z) - reach).abs() < 1e-9 && (p.y - reach).abs() < 1e-9
    };
    let rim: Vec<EdgeKey> = topo::query::all_edges(&part)
        .into_iter()
        .filter(|&e| {
            let (a, b) = part.edge_vertices(e).unwrap();
            on_ridge(a) && on_ridge(b)
        })
        .collect();
    assert_eq!(rim.len(), 2, "each joint puts a vertex on the ridge");
    let out = blended(&part, &rim, Verb::Chamfer, d).unwrap_or_else(|e| panic!("{e}"));
    validate_geometric(&out.body, tol()).expect("tier-3 valid");
    let [band] = out.band_faces[..] else {
        panic!("one band, not {}", out.band_faces.len())
    };
    let kind = out.body.face_surface(band).unwrap().kind();
    assert_eq!(kind, SurfaceKind::Plane);
    assert_eq!(out.body.get_face(band).unwrap().rings.len(), 1);
    let want = oracle::blend(&meridian, 1, Verb::Chamfer, d).moves;
    let moved = volume(&out.body) - volume(&part);
    assert!((moved - want).abs() < 1e-10, "moved {moved}, oracle {want}");
}

/// **A chamfer between flat and cone is not built as either**: a ridge
/// whose feet stand a few bands apart in height, inside the undecided
/// range, escalates on the form; clear of it, the cone builds, as thin as
/// it is.
#[test]
fn a_chamfer_in_the_band_between_plane_and_cone_escalates() {
    let zero = geom_core::Band::linear(tol()).unwrap().zero();
    // Lifting the inner foot of the ridge by `x` turns its wall by
    // `x / (2·0.3√2)`, which lifts the foot at setback 0.07 by a
    // fraction of `x`; the scale sets that fraction to one.
    let ridge = |rise: f64| Part {
        name: "a ridge almost level",
        profile: washer(vec![
            (2.0, 1.0, 0.0),
            (1.6, 1.0, 0.0),
            (1.3, 1.3, 0.0),
            (1.0, 1.0 + rise * 0.6 / 0.07, 0.0),
            (0.5, 1.0 + rise * 0.6 / 0.07, 0.0),
        ]),
        corners: vec![(4, true)],
    };
    let source = body::<f64>(&ridge(4.0 * zero).profile);
    let refused = blended(
        &source.body,
        &[source.one_edge_rim(0, 4)],
        Verb::Chamfer,
        0.07,
    );
    assert!(
        matches!(
            refused,
            Err(BlendError::Escalated {
                decision: BlendDecision::ChamferForm,
                ..
            })
        ),
        "{:?}",
        refused.map(|_| ())
    );
    let thin = ridge(40.0 * zero);
    let out = builds::<f64>(&thin, &thin.corners, Verb::Chamfer, 0.07);
    assert_eq!(
        out.body.face_surface(out.band_faces[0]).unwrap().kind(),
        SurfaceKind::Cone
    );
}

/// **A pip's rim chamfers to a cone**: a ball bitten out of a slab's top
/// leaves a rim on a flat with an outer edge of its own. The setback runs
/// `d` along the flat and the chord `d` on the ball, so the cut is the ring
/// between the cone frustum and the ball's zone.
#[test]
fn a_pip_chamfers_to_a_cone() {
    let (r, depth, d) = (0.5f64, 0.3f64, 0.06f64);
    let slab = crate::common::operands::slab();
    let ball = sweep::test_support::ball_poled(
        r,
        Vec3::new(2.0, 2.0, 1.0 + r - depth),
        Vec3::new(0.0, 0.0, 1.0),
        tol(),
    );
    let pipped = sweep::test_support::realized(topo::BooleanOp::Subtract, &slab, &ball, tol());
    let rim: Vec<EdgeKey> = topo::query::all_edges(&pipped)
        .into_iter()
        .filter(|&e| {
            let sides = topo::readback::edge_sides(&pipped, e).unwrap();
            let kind = |f| pipped.face_surface(f).unwrap().kind();
            kind(sides.plus.face) != kind(sides.minus.face)
                && [kind(sides.plus.face), kind(sides.minus.face)].contains(&SurfaceKind::Sphere)
        })
        .collect();
    assert!(!rim.is_empty(), "the pip has a rim");
    let out = blended(&pipped, &rim, Verb::Chamfer, d).unwrap_or_else(|e| panic!("{e}"));
    validate_geometric(&out.body, tol()).expect("tier-3 valid");
    // The profile of the cut, about the pip's axis: the rim's radius, the
    // flat's foot, and the ball's at the chord `d` below the rim.
    let a = (r * r - (r - depth).powi(2)).sqrt();
    let down = 2.0 * (d / (2.0 * r)).asin();
    let start = (-(r - depth)).atan2(a);
    let foot = start - down;
    let (fx, fy) = (r * foot.cos(), r * foot.sin() + (r - depth));
    // `π∮x²dy` over flat foot → ball foot → rim along the ball.
    let cone = -fy * ((a + d).powi(2) + (a + d) * fx + fx * fx) / 3.0;
    let y = |x: f64| x - (r - depth);
    let zone = |y: f64| r * r * y - y.powi(3) / 3.0;
    let ball_part = zone(y(0.0)) - zone(y(fy));
    let want = core::f64::consts::PI * (cone - ball_part);
    let moved = volume(&out.body) - volume(&pipped);
    assert!(
        (moved + want).abs() < 1e-10,
        "moved {moved}, closed form -{want}"
    );
}

/// The margin a refusal was decided on, by its value.
fn read(margin: &sweep::blend::ClassifiedMargin) -> f64 {
    margin
        .reading
        .diagnostic_f64_for_error_text()
        .value()
        .expect("a value reading")
}

/// **Growth stops where the supports say it does.** Each body builds at
/// a size below its stop and refuses above it, on the decision that names
/// the stop, at the margin its geometry gives.
#[test]
fn a_blend_past_where_its_edge_can_grow_refuses_typed() {
    // A half-round bead of tube radius 1/2 on its own flat: the ball on
    // the flat inside the tube closes on the tube's centre at half its
    // radius.
    let bead = vec![(1.0, 0.0, 0.0), (2.0, 0.0, arc(180.0))];
    let part = Part {
        name: "a half-round ring",
        profile: bead.clone(),
        corners: vec![(1, true)],
    };
    builds::<f64>(&part, &part.corners, Verb::Fillet, 0.2);
    let refused = |profile: &[(f64, f64, f64)], corner: usize, verb, size| {
        let source = body::<f64>(profile);
        let rim = source.one_edge_rim(0, corner);
        blended(&source.body, &[rim], verb, size).expect_err("past the stop")
    };
    match refused(&bead, 1, Verb::Fillet, 0.3) {
        BlendError::BallDoesNotFit { margin, .. } => {
            assert!(
                (read(&margin) - (0.5 - 2.0 * 0.3)).abs() < 1e-12,
                "{margin}"
            );
        }
        other => panic!("the ball does not fit the half round: {other:?}"),
    }
    // The chamfer's foot on the tube runs out of circle at its diameter.
    match refused(&bead, 1, Verb::Chamfer, 1.1) {
        BlendError::SetbackDoesNotFit { margin, .. } => {
            assert!((read(&margin) - (1.0 - 1.1)).abs() < 1e-12, "{margin}");
        }
        other => panic!("no point of the tube is so far: {other:?}"),
    }

    // A half-round groove of radius 1/5: the chamfer between the flat and
    // the groove touches the groove at its own foot once the setback is
    // the radius, and past it would cut into the groove.
    let groove = washer(vec![
        (2.0, 1.0, 0.0),
        (1.4, 1.0, arc(-180.0)),
        (1.0, 1.0, 0.0),
        (0.5, 1.0, 0.0),
    ]);
    let part = Part {
        name: "a half-round groove",
        profile: groove.clone(),
        corners: vec![(3, true)],
    };
    builds::<f64>(&part, &part.corners, Verb::Chamfer, 0.15);
    let d: f64 = 0.25;
    match refused(&groove, 3, Verb::Chamfer, d) {
        BlendError::SetbackDoesNotFit { margin, .. } => {
            let turn = 2.0 * (d / 0.4).asin();
            let want = (0.2 + d) * turn.cos() - 0.2;
            assert!(
                (read(&margin) - want).abs() < 1e-12,
                "{margin} against {want}"
            );
        }
        other => panic!("the chamfer enters the groove: {other:?}"),
    }

    // A bead inside a bore of radius 1/2: the ball between them runs
    // about the axis at `1/2 − r`, which is no ring once that is `r`.
    let bore = vec![
        (0.5, 0.0, 0.0),
        (2.0, 0.0, 0.0),
        (2.0, 1.5, 0.0),
        (0.5, 1.5, 0.0),
        (0.5, 1.0, arc(180.0)),
        (0.5, 0.6, 0.0),
    ];
    let part = Part {
        name: "a bead in a bore",
        profile: bore.clone(),
        corners: vec![(4, false)],
    };
    builds::<f64>(&part, &part.corners, Verb::Fillet, 0.1);
    let r = 0.26;
    match refused(&bore, 4, Verb::Fillet, r) {
        BlendError::SpineIrregular { margin, .. } => {
            let want = (1.0 - r / (0.5 - r)) * r;
            assert!(
                (read(&margin) - want).abs() < 1e-12,
                "{margin} against {want}"
            );
        }
        other => panic!("the band is no ring torus: {other:?}"),
    }

    // A dome of radius 1 on its flat: a setback of the radius takes the
    // whole flat, and its foot stands on the axis.
    let dome = keyed::dome(1.0, tol());
    let rim = dome.one_edge_rim(0, sweep::test_support::dome_rims::EQUATOR);
    for d in [1.0, 1.1] {
        match blended(&dome.body, &[rim], Verb::Chamfer, d) {
            Err(BlendError::FaceClearanceUncertified { margin, .. }) => {
                assert!((read(&margin) - (1.0 - d)).abs() < 1e-12, "{margin}");
            }
            other => panic!("a chamfer of the dome's flat: {:?}", other.map(|_| ())),
        }
    }
}

/// **The arm is chosen by the supports' pose and not by the edge's
/// shape.** A partly turned bead ends in flats that hold the axis, and
/// each meets the torus in its meridian, a circle as good as the rims'.
/// The offsets do not meet in one there, so neither verb has a closed
/// form and both refuse: the pair shares no axis.
#[test]
fn a_torus_and_a_plane_through_its_axis_refuse_though_they_meet_in_a_circle() {
    let ring = sweep::test_support::spool(sweep::Revolution::Partial(1.0), tol());
    let ends: Vec<EdgeKey> = topo::query::all_edges(&ring)
        .into_iter()
        .filter(|&e| {
            let faces = topo::readback::edge_sides(&ring, e).unwrap();
            let kind = |f| ring.face_surface(f).unwrap().kind();
            let on_axis = |f| match ring.face_surface(f).unwrap() {
                geom::Surface::Plane { frame } => frame.axis().y.abs() < 1e-9,
                _ => false,
            };
            let (p, m) = (faces.plus.face, faces.minus.face);
            (kind(p) == SurfaceKind::Torus && on_axis(m))
                || (kind(m) == SurfaceKind::Torus && on_axis(p))
        })
        .collect();
    assert_eq!(ends.len(), 2, "one meridian on each end");
    for e in ends {
        for verb in VERBS {
            let miss = match blended(&ring, &[e], verb, 0.05) {
                Err(
                    BlendError::SpineUnsupported { miss, .. }
                    | BlendError::ChamferArmUnsupported { miss, .. },
                ) => miss,
                other => panic!("{verb:?}: refuses typed, got {:?}", other.map(|_| ())),
            };
            assert!(
                matches!(miss, PairMiss::NotCoaxial(_)),
                "{verb:?}: {miss:?}"
            );
        }
    }
}

/// **A spindle sheet is no torus support.** A shoulder whose arc centre
/// is nearer the axis than its radius revolves to one sheet of a spindle,
/// which the arms do not trace: both verbs refuse it on kind.
#[test]
fn a_spindle_sheets_rims_refuse_on_kind() {
    let post = sweep::test_support::crowned_post(tol());
    for corner in [2, 3] {
        for verb in VERBS {
            let rim = post.one_edge_rim(0, corner);
            let (supports, miss) = match blended(&post.body, &[rim], verb, 0.05) {
                Err(
                    BlendError::SpineUnsupported { supports, miss, .. }
                    | BlendError::ChamferArmUnsupported { supports, miss, .. },
                ) => (supports, miss),
                other => panic!("{verb:?}: refuses typed, got {:?}", other.map(|_| ())),
            };
            assert_eq!(miss, PairMiss::Kinds, "{verb:?} at corner {corner}");
            assert!(supports.contains("spindle"), "{verb:?}: {supports}");
        }
    }
}

/// **A chamfer's room, once lost, stays lost** as the setback grows, over
/// every pairing of a line and circles curving into the wedge or away
/// from it: so a setback with room is one the edge grew to. Both walls
/// leave the rim at the origin, the first along `+x`, the second at
/// `wedge` above it.
#[test]
fn a_chamfers_room_does_not_come_back_once_it_is_lost() {
    use geom_brep::SurfaceSide::{Inner, Outer};
    use sweep::blend::arms::{SupportTrace, setback_room};
    let p = Point3::new(0.0, 0.0, 0.0);
    // `into` is the unit normal into the wedge, on the ball's side.
    let walls = |into: Vec3<f64>| {
        let mut all = vec![SupportTrace::Straight {
            normal: -into,
            side: Inner,
        }];
        for radius in [0.2, 0.5, 1.0, 5.0] {
            for (side, toward) in [(Inner, 1.0), (Outer, -1.0)] {
                all.push(SupportTrace::Round {
                    center: p + into * (toward * radius),
                    radius,
                    side,
                });
            }
        }
        all
    };
    let mut lost_somewhere = 0;
    for step in 1..18 {
        let wedge = f64::from(step) * core::f64::consts::PI / 18.0;
        let (s, c) = wedge.sin_cos();
        let (ta, tb) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(c, s, 0.0));
        for a in walls(Vec3::new(0.0, 1.0, 0.0)) {
            for b in walls(Vec3::new(s, -c, 0.0)) {
                let mut lost = None;
                for k in 1..=300 {
                    let d = f64::from(k) * 0.01;
                    let room = setback_room(p, [(a, ta), (b, tb)], d);
                    if room < -1e-12 {
                        lost.get_or_insert(d);
                    }
                    assert!(
                        lost.is_none() || room < 1e-12,
                        "{a:?} and {b:?} at {wedge}: lost at {lost:?}, {room} at {d}"
                    );
                }
                lost_somewhere += u32::from(lost.is_some());
            }
        }
    }
    assert!(lost_somewhere > 100, "the sample reaches the stops");
}

mod pairs {
    use super::*;

    fn halves(profile: &[(f64, f64, f64)], n: u32) -> Body<f64> {
        if n == 1 {
            return body::<f64>(profile).body;
        }
        let half = |turn: f64| {
            let corners = profile.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
            let turn = sweep::Revolution::Partial(turn);
            keyed::revolved_about_y_at::<f64>(corners.collect(), turn, tol()).body
        };
        let pi = core::f64::consts::PI;
        sweep::test_support::realized(topo::BooleanOp::Union, &half(pi), &half(-pi), tol())
    }

    /// The edges of the circle through `at` about the axis.
    fn rim(part: &Body<f64>, at: (f64, f64)) -> Vec<EdgeKey> {
        let on = |v| {
            let p = topo::readback::vertex_point(part, v).unwrap();
            (p.x.hypot(p.z) - at.0).abs() < 1e-9 && (p.y - at.1).abs() < 1e-9
        };
        topo::query::all_edges(part)
            .into_iter()
            .filter(|&e| {
                let (a, b) = part.edge_vertices(e).unwrap();
                on(a) && on(b)
            })
            .collect()
    }

    fn count(b: &Body<f64>) -> (usize, usize, usize) {
        (b.faces().count(), b.edges().count(), b.vertices().count())
    }

    fn compare(
        what: &str,
        part: &Body<f64>,
        rims: &[Vec<EdgeKey>],
        verb: Verb,
        size: f64,
        dv: f64,
    ) -> Result<(), String> {
        let all = rims.concat();
        let whole = |b: &Body<f64>, what: &str| -> Result<f64, String> {
            validate_geometric(b, tol()).map_err(|e| format!("{what}: tier3 {e:?}"))?;
            meshes(b);
            Ok(volume(b))
        };
        let v0 = volume(part);
        let one = blended(part, &all, verb, size).map_err(|e| format!("one call: {e}"))?;
        assert_naming_totality(part, &one, &all, what);
        let v1 = whole(&one.body, "one")?;
        let mut reversed = all.clone();
        reversed.reverse();
        let r = blended(part, &reversed, verb, size).map_err(|e| format!("reversed: {e}"))?;
        if count(&r.body) != count(&one.body) || (volume(&r.body) - v1).abs() > 1e-11 {
            return Err("order of request changes the body".into());
        }
        if (v1 - v0 - dv).abs() > 1e-10 {
            return Err(format!("one call moved {} want {dv}", v1 - v0));
        }
        for order in [false, true] {
            let mut rims = rims.to_vec();
            if order {
                rims.reverse();
            }
            let mut b = part.clone();
            for r in &rims {
                b = Body::clone(
                    &blended(&b, r, verb, size)
                        .map_err(|e| format!("calls: {e}"))?
                        .body,
                );
            }
            let v2 = whole(&b, "two")?;
            if count(&b) != count(&one.body) || (v2 - v1).abs() > 1e-11 {
                return Err(format!(
                    "calls {:?} {v2} one {:?} {v1}",
                    count(&b),
                    count(&one.body)
                ));
            }
        }
        Ok(())
    }

    fn said(rows: Vec<(String, Result<(), String>)>) {
        let t: Vec<String> = rows
            .into_iter()
            .map(|(w, r)| {
                format!(
                    "PAIR {w}: {}",
                    r.map_or_else(
                        |e| e.chars().take(300).collect::<String>(),
                        |()| String::from("SAME")
                    )
                )
            })
            .collect();
        panic!("\n{}", t.join("\n"));
    }

    /// A post with a torus wall, `bulge` its arc, out of a plate's top at
    /// `y = 0`: its foot a plate rim, its top a flat's rim.
    fn post(bulge: f64, n: u32, round: bool) -> (Body<f64>, Vec<(f64, f64, f64)>) {
        // the arc from (a, -0.2) to (b, 1): split where it crosses y = 0
        let (p, q) = ((1.0f64, -0.2f64), (0.9f64, 1.0f64));
        let turn = 4.0 * bulge.atan();
        let (cx, cy) = (q.0 - p.0, q.1 - p.1);
        let h = 0.5 / (turn / 2.0).tan();
        let c = (0.5 * (p.0 + q.0) - cy * h, 0.5 * (p.1 + q.1) + cx * h);
        let r = (p.0 - c.0).hypot(p.1 - c.1);
        let s = if p.0 > c.0 { 1.0 } else { -1.0 };
        let foot = (c.0 + s * (r * r - c.1 * c.1).sqrt(), 0.0);
        let at = |x: (f64, f64)| (x.1 - c.1).atan2(x.0 - c.0);
        let mut rest = at(q) - at(foot);
        while rest > core::f64::consts::PI {
            rest -= core::f64::consts::TAU;
        }
        while rest < -core::f64::consts::PI {
            rest += core::f64::consts::TAU;
        }
        let profile = vec![
            (0.0, -0.5, 0.0),
            (2.0, -0.5, 0.0),
            (2.0, 0.0, 0.0),
            (foot.0, 0.0, (rest / 4.0).tan()),
            (q.0, q.1, 0.0),
            (0.0, 1.0, 0.0),
        ];
        let post = halves(
            &[
                (0.0, p.1, 0.0),
                (p.0, p.1, bulge),
                (q.0, q.1, 0.0),
                (0.0, 1.0, 0.0),
            ],
            n,
        );
        let plate = if round {
            body::<f64>(&[
                (0.0, -0.5, 0.0),
                (2.0, -0.5, 0.0),
                (2.0, 0.0, 0.0),
                (0.0, 0.0, 0.0),
            ])
            .body
        } else {
            let sq = [(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)];
            let at = geom_core::RigidMotion::axes_zx(Point3::new(0.0, -0.5, 0.0));
            sweep::test_support::extruded(
                profile::SketchPlane::from_frame(at),
                vec![profile::test_support::bulge_loop(
                    sq.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
                )],
                0.5,
                tol(),
            )
        };
        (
            sweep::test_support::realized(topo::BooleanOp::Union, &plate, &post, tol()),
            profile,
        )
    }

    #[test]
    fn q1_posts() {
        let mut rows = Vec::new();
        for (deg, n, round) in [
            (150.0, 1, true),
            (-40.0, 1, true),
            (150.0, 2, true),
            (-40.0, 2, true),
            (150.0, 1, false),
            (-40.0, 1, false),
            (150.0, 2, false),
            (-40.0, 2, false),
        ] {
            let made = std::panic::catch_unwind(|| post(arc(deg), n, round));
            let Ok((part, profile)) = made else {
                rows.push((
                    format!("post {deg} {n} {round}"),
                    Err("does not union".into()),
                ));
                continue;
            };
            let foot = rim(&part, (profile[3].0, 0.0));
            let top = rim(&part, (profile[4].0, 1.0));
            for verb in [Verb::Fillet, Verb::Chamfer] {
                let dv: f64 = [3, 4]
                    .map(|i| oracle::blend(&profile, i, verb, 0.08).moves)
                    .iter()
                    .sum();
                let what = format!(
                    "post {deg} round {round} arcs {}+{} {verb:?}",
                    foot.len(),
                    top.len()
                );
                let got = std::panic::catch_unwind(|| {
                    compare(&what, &part, &[foot.clone(), top.clone()], verb, 0.08, dv)
                })
                .unwrap_or_else(|_| Err("panicked".into()));
                rows.push((what, got));
            }
        }
        said(rows);
    }

    #[test]
    fn q4_two_half_turns_join() {
        let mut rows = Vec::new();
        for deg in [40.0, 60.0, 90.0, 120.0, 150.0] {
            let arcs = [
                (0.0, -0.2, 0.0),
                (1.0, -0.2, arc(deg)),
                (0.9, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ];
            let kind = body::<f64>(&arcs)
                .body
                .faces()
                .map(|(_, f)| {
                    format!(
                        "{:?}",
                        body::<f64>(&arcs)
                            .body
                            .get_surface(f.surface)
                            .map(|s| s.kind())
                            .ok()
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            let half = |turn: f64| {
                let c = arcs.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
                keyed::revolved_about_y_at::<f64>(
                    c.collect(),
                    sweep::Revolution::Partial(turn),
                    tol(),
                )
                .body
            };
            let pi = core::f64::consts::PI;
            let (a, b) = (half(pi), half(-pi));
            let got = std::panic::catch_unwind(|| {
                topo::union(
                    &topo::test_support::finished("a", a.clone(), tol()),
                    &topo::test_support::finished("b", b.clone(), tol()),
                    tol(),
                )
                .map(|_| ())
                .map_err(|e| format!("{e}"))
            })
            .unwrap_or_else(|p| Err(format!("PANIC {:?}", p.downcast_ref::<String>())));
            rows.push((format!("join {deg} {kind}"), got));
        }
        said(rows);
    }

    #[test]
    fn q2_flat_bands_between_others() {
        let mut rows = Vec::new();
        for (part, _) in flattened() {
            let i = part.corners[0].0;
            for with in [vec![i - 1, i], vec![i, i + 1], vec![i - 1, i, i + 1]] {
                for n in [1, 2] {
                    let made = std::panic::catch_unwind(|| halves(&part.profile, n));
                    let Ok(b) = made else {
                        rows.push((format!("{} {n}", part.name), Err("does not build".into())));
                        continue;
                    };
                    let rims: Vec<_> = with
                        .iter()
                        .map(|&k| rim(&b, (part.profile[k].0, part.profile[k].1)))
                        .collect();
                    let dv: f64 = with
                        .iter()
                        .map(|&k| oracle::blend(&part.profile, k, Verb::Chamfer, 0.07).moves)
                        .sum();
                    let what = format!("{} {with:?} of {n} arcs {}", part.name, rims[0].len());
                    let got = std::panic::catch_unwind(|| {
                        compare(&what, &b, &rims, Verb::Chamfer, 0.07, dv)
                    })
                    .unwrap_or_else(|_| Err("panicked".into()));
                    rows.push((what, got));
                }
            }
        }
        said(rows);
    }

    #[test]
    fn q3_every_neighbouring_pair() {
        let mut rows = Vec::new();
        for part in parts() {
            for w in part.corners.windows(2).filter(|w| w[1].0 == w[0].0 + 1) {
                for n in [1, 2] {
                    let made = std::panic::catch_unwind(|| halves(&part.profile, n));
                    let Ok(b) = made else {
                        rows.push((format!("{} {n}", part.name), Err("does not build".into())));
                        continue;
                    };
                    for verb in [Verb::Fillet, Verb::Chamfer] {
                        let ks = [w[0].0, w[1].0];
                        let rims = ks.map(|k| rim(&b, (part.profile[k].0, part.profile[k].1)));
                        let dv: f64 = ks
                            .map(|k| oracle::blend(&part.profile, k, verb, 0.08).moves)
                            .iter()
                            .sum();
                        let what = format!("{} {ks:?} arcs {} {verb:?}", part.name, rims[0].len());
                        let got =
                            std::panic::catch_unwind(|| compare(&what, &b, &rims, verb, 0.08, dv))
                                .unwrap_or_else(|_| Err("panicked".into()));
                        rows.push((what, got));
                    }
                }
            }
        }
        said(rows);
    }
}
