//! **The one-sided cover on cylinder pairs tangent along a ruling**
//! (`crates/topo/README.md`, the crossing layer's one-sided cover),
//! measured and pinned.
//!
//! A plate whose outline runs a big arc into a small one, tangent at
//! the joint, is extruded: its two walls are cylinders tangent along a
//! ruling, and the edge between them is described
//! `TangentIntersection`: the small arc is authored as the big one's
//! tangent continuation (`.tangent()`), as the rounded stack's fillets
//! are. Two such plates are stacked, as the rounded stack of
//! `reach_continuation` is. The lower plate's tangent ruling ends on the
//! upper plate's continued wall, and the cover the glue door's tangency
//! along that ruling gives is what lets that endpoint through the
//! crossing layer; the edge's own description is no source. Three
//! stacks, in both member orders: the small arc inside the big one's
//! circle, and outside it (an S), each on a plate of its own outline;
//! and the inside joint under a plate cut back to the big arc alone,
//! which has no tangent edge of its own.
//!
//! The rows pin the outcome: every stack unions at its closed form and
//! where its point probes say, its difference is its minuend and its
//! intersection nothing. The one-profile capsule's joint, a circle
//! between its tube and half ball, met by a coaxial rod continuing its
//! wall, unions at its closed form in both member orders, save the rod
//! starting from the joint, which refuses at the crossing layer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom::SurfaceKind;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{ArcSweep, Center, End, Open, ProfileLoop, Start};
use sweep::test_support::{extruded, finished, sketch_at};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// One profile segment's start and the arc leaving it: `None` for a
/// line, else the arc's centre, radius and signed sweep.
type Leg = ((f64, f64), Option<((f64, f64), f64, f64)>);

/// The big arc's radius, about the origin from −60° to 60°.
const BIG: f64 = 2.0;
/// The small arc's radius, tangent to the big one at 60°.
const SMALL: f64 = 0.5;

fn at(c: (f64, f64), r: f64, deg: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (c.0 + r * a.cos(), c.1 + r * a.sin())
}

/// Which outline a plate has.
#[derive(Clone, Copy, Debug)]
enum Outline {
    /// The small arc inside the big arc's circle.
    Inside,
    /// The small arc outside it, turning the other way: an S.
    S,
    /// [`Outline::Inside`] cut back to the big arc alone: from the
    /// joint straight down to the small arc's far end's height, so its
    /// big-arc wall ends on the joint's ruling and it has no tangent edge.
    CutBack,
}

/// The outline as legs: the big arc counter-clockwise from −60° to
/// 60°, the small arc tangent to it there (its centre on the big arc's
/// radius at 60°, inside the big circle or outside it and running
/// clockwise), then straight back round by `x = −1`.
fn legs(outline: Outline) -> Vec<Leg> {
    let (p0, p1) = (at((0.0, 0.0), BIG, -60.0), at((0.0, 0.0), BIG, 60.0));
    let big = Some(((0.0, 0.0), BIG, 120.0));
    let (centre, from, sweep) = match outline {
        Outline::Inside | Outline::CutBack => (at((0.0, 0.0), BIG - SMALL, 60.0), 60.0, 90.0),
        Outline::S => (at((0.0, 0.0), BIG + SMALL, 60.0), 240.0, -90.0),
    };
    let p2 = at(centre, SMALL, from + sweep);
    let mut l = vec![(p0, big)];
    match outline {
        Outline::CutBack => l.extend([(p1, None), ((p1.0, p2.1), None)]),
        Outline::Inside | Outline::S => {
            l.extend([(p1, Some((centre, SMALL, sweep))), (p2, None)]);
        }
    }
    l.extend([((-1.0, p2.1), None), ((-1.0, p0.1), None)]);
    l
}

/// [`legs`] authored as a user would: the big arc by its centre, the
/// small arc as the tangent continuation of it (the joint constructed,
/// D10), and lines.
fn outline(outline: Outline) -> ProfileLoop<f64> {
    let t = tol();
    let l = legs(outline);
    let pt = |i: usize| Point2::new(l[i].0.0, l[i].0.1);
    let mut path = Open
        .at(pt(0))
        .arc_to(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: pt(1),
            },
            t,
        )
        .expect("the big arc authors");
    path = match l[1].1 {
        Some(_) => path
            .tangent()
            .arc_to(End { p: pt(2) }, t)
            .expect("the small arc continues it tangent"),
        None => path.line_to(pt(2), t).expect("the cut back"),
    };
    path.line_to(pt(3), t)
        .expect("across the top")
        .line_to(pt(4), t)
        .expect("down the west side")
        .line_to(Start, t)
        .expect("back to the big arc")
        .into()
}

/// The outline's area in closed form: the shoelace over its vertices
/// plus each arc's circular segment, signed by its sweep.
fn area(outline: Outline) -> f64 {
    let l = legs(outline);
    let shoelace: f64 = (0..l.len())
        .map(|i| {
            let (a, b) = (l[i].0, l[(i + 1) % l.len()].0);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        / 2.0;
    let segments: f64 = l
        .iter()
        .filter_map(|&(_, arc)| arc)
        .map(|(_, r, sweep)| {
            let t = sweep.to_radians();
            r * r / 2.0 * (t - t.sin())
        })
        .sum();
    shoelace + segments
}

/// Whether `(x, y)` is inside the outline, and its distance to the
/// outline's boundary, read off a fine polyline of the segments' own
/// data (each arc in 2000 chords, whose sagitta is below 1e-6).
fn in_outline(outline: Outline, x: f64, y: f64) -> (bool, f64) {
    let l = legs(outline);
    let (mut winding, mut clearance) = (0.0_f64, f64::INFINITY);
    for (i, &(a, arc)) in l.iter().enumerate() {
        let b = l[(i + 1) % l.len()].0;
        let n = if arc.is_some() { 2000 } else { 1 };
        let point = |k: usize| match arc {
            None => (
                a.0 + (b.0 - a.0) * k as f64 / n as f64,
                a.1 + (b.1 - a.1) * k as f64 / n as f64,
            ),
            Some((c, r, sweep)) => {
                let from = (a.1 - c.1).atan2(a.0 - c.0).to_degrees();
                at(c, r, from + sweep * k as f64 / n as f64)
            }
        };
        for k in 0..n {
            let (p, q) = (point(k), point(k + 1));
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let s = (((x - p.0) * dx + (y - p.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            clearance = clearance.min((x - p.0 - s * dx).hypot(y - p.1 - s * dy));
            let cross = (p.0 - x) * (q.1 - y) - (q.0 - x) * (p.1 - y);
            winding += cross.atan2((p.0 - x) * (q.0 - x) + (p.1 - y) * (q.1 - y));
        }
    }
    (winding.abs() > PI, clearance)
}

fn plate(shape: Outline, z0: f64) -> AtRestBody<f64> {
    finished(
        "the plate",
        extruded(sketch_at(z0), vec![outline(shape)], 1.0, tol()),
        tol(),
    )
}

/// The `TangentIntersection` edges of `b`, as the kinds of the two
/// faces each one bounds.
fn tangent_edge_kinds(b: &Body<f64>) -> Vec<(SurfaceKind, SurfaceKind)> {
    let kind = |he| {
        let f = b.face_of_half_edge(he).unwrap();
        b.face_surface(f).unwrap().kind()
    };
    b.edges()
        .filter(|(_, e)| {
            matches!(
                b.get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.description()),
                Some(geom_brep::EdgeDescription::TangentIntersection { .. })
            )
        })
        .map(|(_, e)| (kind(e.he_plus), kind(e.he_minus)))
        .collect()
}

/// The generalized winding number of the closed triangle mesh about
/// `p`: 1 inside, 0 outside, read from the triangles alone.
fn winding(mesh: &mesh::Mesh, p: [f64; 3]) -> f64 {
    let v = |i: u32| {
        let q = mesh.positions[i as usize];
        [q.x - p[0], q.y - p[1], q.z - p[2]]
    };
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let norm = |a: [f64; 3]| dot(a, a).sqrt();
    let solid: f64 = mesh
        .patches
        .iter()
        .flat_map(|patch| patch.triangles.iter())
        .map(|&[i, j, k]| {
            let (a, b, c) = (v(i), v(j), v(k));
            let cross = [
                b[1] * c[2] - b[2] * c[1],
                b[2] * c[0] - b[0] * c[2],
                b[0] * c[1] - b[1] * c[0],
            ];
            let (la, lb, lc) = (norm(a), norm(b), norm(c));
            let den = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
            2.0 * dot(a, cross).atan2(den)
        })
        .sum();
    solid / (4.0 * PI)
}

/// The stacks: the lower plate's outline and the upper's, the lower on
/// `z ∈ [0, 1]` and the upper on `z ∈ [1, 2]`.
const STACKS: [(Outline, Outline); 3] = [
    (Outline::Inside, Outline::Inside),
    (Outline::S, Outline::S),
    (Outline::Inside, Outline::CutBack),
];

/// One stack united in both member orders:
/// each order's label and its body, valid at tier 3 and 3′.
fn stacks(lower: Outline, upper: Outline) -> Vec<(String, topo::BooleanBody<f64>)> {
    let (p, q) = (plate(lower, 0.0), plate(upper, 1.0));
    assert_eq!(
        tangent_edge_kinds(&p),
        [(SurfaceKind::Cylinder, SurfaceKind::Cylinder)],
        "{lower:?}: the plate's one tangent edge, between its two walls"
    );
    [("P ∪ Q", &p, &q), ("Q ∪ P", &q, &p)]
        .into_iter()
        .map(|(order, a, b)| {
            let label = format!("{lower:?} under {upper:?}, {order}");
            let out = topo::union(a, b, tol()).unwrap_or_else(|e| panic!("{label}: builds: {e:?}"));
            let BooleanResult::Body(bb) = out else {
                panic!("{label}: a stack is not empty");
            };
            assert_eq!(
                topo::validate_geometric(&bb.body, tol()),
                Ok(()),
                "{label}: tier 3"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
                Ok(()),
                "{label}: tier 3′"
            );
            (label, bb)
        })
        .collect()
}

/// **Every arc-joint stack builds every op**, in both member orders:
/// the lower plate's tangent ruling ends on the upper plate's continued
/// wall, and the cover takes each op past the crossing layer. The union
/// builds ([`two_cylinders_tangent_along_a_ruling_cover_the_stack`]
/// meters it). The difference is its minuend and the intersection is
/// nothing: the no-crossings path defers the continued walls' settled
/// pairs, and each plate's side (`Out` the other) stands. Each difference is valid
/// at tier 3 and 3′ at its outline's closed-form area.
#[test]
fn the_arc_joint_stacks_build_every_op() {
    for (lower, upper) in STACKS {
        let (p, q) = (plate(lower, 0.0), plate(upper, 1.0));
        assert_eq!(
            tangent_edge_kinds(&p),
            [(SurfaceKind::Cylinder, SurfaceKind::Cylinder)],
            "{lower:?}: the plate's one tangent edge, between its two walls"
        );
        for (order, a, b, minuend) in [("P, Q", &p, &q, lower), ("Q, P", &q, &p, upper)] {
            let label = format!("{lower:?} under {upper:?}, {order}");
            let r = topo::union(a, b, tol());
            assert!(
                matches!(r, Ok(BooleanResult::Body(_))),
                "{label}, ∪: builds: {r:?}"
            );
            let r = topo::intersect(a, b, tol());
            assert!(
                matches!(r, Ok(BooleanResult::Empty)),
                "{label}, ∩: nothing: {r:?}"
            );
            let r = topo::subtract(a, b, tol());
            let Ok(BooleanResult::Body(bb)) = r else {
                panic!("{label}, ∖: builds: {r:?}");
            };
            assert_eq!(
                topo::validate_geometric(&bb.body, tol()),
                Ok(()),
                "{label}, ∖: tier 3"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
                Ok(()),
                "{label}, ∖: tier 3′"
            );
            let want = area(minuend);
            let v = topo::test_support::pinned_volume("the difference", &bb.body, tol()).volume;
            assert!(
                (v - want).abs() <= 1e-9 * want,
                "{label}, ∖: volume {v} against the minuend's {want}"
            );
        }
    }
}

/// **Two cylinders tangent along a ruling cover the stack**, in every
/// stack and both member orders: the union builds, valid at tier 3 and
/// 3′, at the two outlines' closed-form areas summed. The lower plate
/// carries its tangent edge, one ruling between two cylinders, and
/// nothing else tangent.
#[test]
fn two_cylinders_tangent_along_a_ruling_cover_the_stack() {
    for (lower, upper) in STACKS {
        let want = area(lower) + area(upper);
        for (label, bb) in stacks(lower, upper) {
            let v = topo::test_support::pinned_volume("the measured body", &bb.body, tol()).volume;
            assert!(
                (v - want).abs() <= 1e-12 * want,
                "{label}: the stack's volume {v} against the closed form {want}"
            );
        }
    }
}

/// **The covered stack is where its point probes say**: every probe the
/// outlines' own segments place at least 0.05 inside or outside the
/// plate at its height, at the plates' mid-heights, beside the mating
/// plane and above and below the stack, is where the winding number of
/// the union's watertight mesh puts it, in every stack and both member
/// orders.
#[test]
fn the_covered_stack_meets_its_point_probes() {
    for (lower, upper) in STACKS {
        for (label, bb) in stacks(lower, upper) {
            let mesh = mesh::tessellate(&bb.body, 5e-3, tol()).expect("tessellates");
            mesh::validate::check_mesh(&mesh).expect("watertight");
            let mut probed = [0_usize; 2];
            for (z, plate) in [
                (0.5, Some(lower)),
                (0.97, Some(lower)),
                (1.03, Some(upper)),
                (1.5, Some(upper)),
                (-0.1, None),
                (2.1, None),
            ] {
                for i in 0..=12 {
                    for j in 0..=12 {
                        let (x, y) = (-1.5 + 0.3 * f64::from(i), -2.5 + 0.44 * f64::from(j));
                        let (truth, clearance) =
                            plate.map_or((false, f64::INFINITY), |shape| in_outline(shape, x, y));
                        if clearance < 0.05 {
                            continue;
                        }
                        let w = winding(&mesh, [x, y, z]);
                        assert!(
                            (w - if truth { 1.0 } else { 0.0 }).abs() < 1e-6,
                            "{label}: ({x}, {y}, {z}) winds {w}, inside {truth}"
                        );
                        probed[usize::from(truth)] += 1;
                    }
                }
            }
            assert!(
                probed.iter().all(|&n| n > 50),
                "{label}: probes on both sides {probed:?}"
            );
        }
    }
}

const R: f64 = 0.5;
const H: f64 = 2.0;

/// The capsule revolved from one profile: a tube of radius [`R`] on
/// `z ∈ [0, H]` and a half ball on it, the ball's quarter arc authored
/// as the side's tangent continuation and its joint minted
/// `TangentIntersection` (one closed circle).
fn capsule() -> AtRestBody<f64> {
    let t = tol();
    let lp: ProfileLoop<f64> = Open
        .at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(R, 0.0), t)
        .expect("the floor")
        .line_to(Point2::new(R, H), t)
        .expect("the side")
        .tangent()
        .arc_to(
            End {
                p: Point2::new(0.0, H + R),
            },
            t,
        )
        .expect("the quarter arc continues the side tangent")
        .line_to(Start, t)
        .expect("down the axis")
        .into();
    let pr = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
        .validate(t)
        .unwrap();
    let axis = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let at0 = sweep::revolve(&pr, axis, Revolution::Full, t).unwrap().body;
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0);
    let mut c = topo::transform_rigid(&at0, &geom_core::test_support::rigid(&turn, t)).unwrap();
    c.merge_coplanar_faces(t).unwrap();
    finished("the capsule", c, t)
}

/// A rod of radius [`R`] on the capsule's axis, `z ∈ [z0, z0 + len]`.
fn rod(z0: f64, len: f64) -> AtRestBody<f64> {
    let t = tol();
    let lp = profile::circle(Point2::new(0.0, 0.0), R, t).unwrap();
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(t)
        .unwrap();
    let rod = extrude(
        &p,
        Extrusion::Distance {
            depth: len,
            side: ExtrudeSide::Along,
        },
        t,
    )
    .unwrap()
    .body;
    finished("the rod", rod, t)
}

/// **A rod continuing the capsule's wall past its joint builds**: its
/// wall is a continuation of the capsule's tube, and the glue door glues
/// the half ball and the rod's wall tangent along the joint circle, the
/// pair's coaxial tangency (`geom_brep::coaxial_tangent`). A rod of the
/// capsule's radius ending on the joint, or reaching past the whole
/// ball, unions in both member orders at its
/// closed form, tier 3 and 3′ valid: the half ball lies inside the rod
/// past the joint, so the rod's wall runs on through the circle and the
/// union carries no record. A rod reaching into the half ball has its top
/// rim within one parting radius of the joint circle, so the glue door
/// glues no circle there (`glue::decided_glue`) and it refuses as main
/// does; so does a rod starting from the joint, its bottom rim on the
/// capsule's joint edge, at the crossing layer
/// (`CurvedPierceUnsupported`, or `ArcCylinderRoots` escalated). A rod
/// stopping short of the joint, which no cover is asked about, builds at
/// its closed form.
#[test]
fn a_rod_continuing_the_capsules_wall_past_its_joint_builds_but_from_it() {
    let cap = capsule();
    let joint = tangent_edge_kinds(&cap);
    assert!(
        joint.len() == 1
            && joint.iter().all(|&(x, y)| {
                [x, y].contains(&SurfaceKind::Cylinder) && [x, y].contains(&SurfaceKind::Sphere)
            }),
        "the capsule's joint, one circle between its tube and half ball: {joint:?}"
    );
    let capsule_volume = PI * R * R * H + 2.0 / 3.0 * PI * R.powi(3);
    // The rod's piece past the joint less the half ball's below its top,
    // a segment of height `h`: `πh³/3`.
    let past = |h: f64| PI * h.powi(3) / 3.0;
    for (pose, z0, len, want) in [
        (
            "ending on the joint",
            -1.0,
            1.0 + H,
            capsule_volume + PI * R * R,
        ),
        (
            "into the half ball",
            -1.0,
            1.0 + H + R / 2.0,
            capsule_volume + PI * R * R + past(R / 2.0),
        ),
        (
            "over the half ball",
            H / 2.0,
            H / 2.0 + 2.0 * R,
            PI * R * R * (H + 2.0 * R),
        ),
        ("from the joint", H, 2.0 * R, PI * R * R * (H + 2.0 * R)),
    ] {
        let rod = rod(z0, len);
        for (order, a, b) in [("capsule, rod", &cap, &rod), ("rod, capsule", &rod, &cap)] {
            let label = format!("{pose}, {order}");
            let got = topo::union(a, b, tol());
            if pose == "from the joint" || pose == "into the half ball" {
                assert!(
                    matches!(
                        got,
                        Err(BooleanError::CurvedPierceUnsupported { .. }
                            | BooleanError::CurvedPierceEscalated {
                                decision: topo::BooleanDecision::ArcCylinderRoots,
                                ..
                            })
                    ),
                    "{label}: refuses at the crossing layer, got {got:?}"
                );
                continue;
            }
            let Ok(BooleanResult::Body(bb)) = &got else {
                panic!("{label}: builds: {got:?}");
            };
            let v = topo::test_support::pinned_volume("the measured body", &bb.body, tol()).volume;
            assert!(
                (v - want).abs() <= 1e-12 * want,
                "{label}: {v} against {want}"
            );
            assert_eq!(
                topo::validate_geometric(&bb.body, tol()),
                Ok(()),
                "{label}: tier 3"
            );
            assert_eq!(
                topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
                Ok(()),
                "{label}: tier 3′"
            );
            assert!(bb.contacts().is_empty(), "{label}: no record");
        }
    }
    let rod = rod(-1.0, 1.0 + H / 2.0);
    let want = PI * R * R * (H + 1.0) + 2.0 / 3.0 * PI * R.powi(3);
    for (order, a, b) in [("capsule, rod", &cap, &rod), ("rod, capsule", &rod, &cap)] {
        let r = topo::union(a, b, tol());
        let Ok(BooleanResult::Body(bb)) = r else {
            panic!("short of the joint, {order}: builds: {r:?}");
        };
        let v = topo::test_support::pinned_volume("the measured body", &bb.body, tol()).volume;
        assert!(
            (v - want).abs() <= 1e-12 * want,
            "short of the joint, {order}: {v} against {want}"
        );
    }
}

/// Every edge of `b` whose box (its cover's, at the sweep's pad) is not
/// inside the box of a face it bounds, with both boxes.
pub(crate) fn edge_boxes_outside_their_faces(b: &Body<f64>) -> Vec<String> {
    let band = geom_core::Band::linear(tol()).unwrap();
    let pad = band.escalate() + 2.0 * band.zero();
    let mut out = Vec::new();
    for (ek, e) in b.edges() {
        let eb = topo::edge_cover(b, ek).map(|c| c.aabb(pad));
        for he in [e.he_plus, e.he_minus] {
            let f = b.face_of_half_edge(he).unwrap();
            let fb = topo::face_cover(b, f, band).map(|c| c.aabb(pad));
            let inside = match (&eb, &fb) {
                (Ok(e), Ok(f)) => {
                    e.min_x >= f.min_x
                        && e.min_y >= f.min_y
                        && e.min_z >= f.min_z
                        && e.max_x <= f.max_x
                        && e.max_y <= f.max_y
                        && e.max_z <= f.max_z
                }
                _ => false,
            };
            if !inside {
                out.push(format!("{ek:?} in {f:?}: {eb:?} against {fb:?}"));
            }
        }
    }
    out
}

/// **An edge's box lies inside each face it bounds**, at the sweep's
/// pad, on the arc-joint plates and the capsule (the rounded stack's
/// plates: `reach_continuation`). Wherever the sweep meets an edge
/// against a face of the other operand, the boxes of the edge's own
/// faces meet that face too, so the glue door is asked about each pair
/// the edge's touch could need.
#[test]
fn an_edges_box_lies_inside_its_faces_boxes() {
    for (what, b) in [
        ("the inside plate", plate(Outline::Inside, 0.0)),
        ("the S plate", plate(Outline::S, 1.0)),
        ("the cut-back plate", plate(Outline::CutBack, 1.0)),
        ("the capsule", capsule()),
    ] {
        let outside = edge_boxes_outside_their_faces(&b);
        assert!(outside.is_empty(), "{what}: {outside:#?}");
    }
}
