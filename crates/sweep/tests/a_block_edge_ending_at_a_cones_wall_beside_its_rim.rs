//! **A block whose edge ends within the zero band of a cone's wall, at or
//! past the wall's rim, is read against it.** The frustum is 1 m in radius
//! at `y = 0`, a metre tall, its wall leaning in, and the block's edge,
//! 0.4 m long, comes down the wall to the bottom rim. The edge's line
//! crosses the wall's cone near that end, so the crossing is the end's by
//! its run (C5's end rule), and the run is read against the face's
//! boundary on the cone.
//!
//! **The oracle reads no kernel code**: the overlap is the block's chords
//! along the edge clipped by the frustum, which is convex, by a midpoint
//! rule over the block's section.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanError, BooleanResult};

/// The block's section and its edge's length.
const SIDE: f64 = 0.3;
const LENGTH: f64 = 0.4;

/// The frustum's radius at height `y`, its wall leaning in by `lean`.
fn radius(lean: f64, y: f64) -> f64 {
    1.0 - y * lean.tan()
}

/// How the block stands to a wall leaning in by `lean` radians: its edge
/// comes down the wall at `sine` to it, `yaw` round from the ruling, and
/// ends `over` zero bands outside the wall, `past` the rim by that many
/// times its run from the crossing; `turn` quarter turns about the edge.
#[derive(Clone, Copy, Debug)]
struct Stand {
    lean: f64,
    past: f64,
    sine: f64,
    yaw: f64,
    over: f64,
    turn: u8,
}

/// The block's frame: its section's axes, its edge's direction and the
/// edge's end.
fn placed(at: Stand) -> (Vec3<f64>, Vec3<f64>, Vec3<f64>, Point3<f64>) {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let (sin, cos) = at.lean.sin_cos();
    let (down, out) = (Vec3::new(sin, -cos, 0.0), Vec3::new(cos, sin, 0.0));
    let run = 0.5 * zero / at.sine;
    let end = Point3::new(1.0, 0.0, 0.0) + down * (at.past * run) + out * (at.over * zero);
    let along = (down * at.yaw.cos() + Vec3::unit_z() * at.yaw.sin()).normalize();
    let d = (along + out * (at.sine * at.over.signum())).normalize();
    let y = d.cross(out).normalize();
    let x = y.cross(d);
    let turn = f64::from(at.turn) * core::f64::consts::FRAC_PI_2 + 0.4;
    let u = x * turn.cos() + y * turn.sin();
    (u, d.cross(u), d, end)
}

fn operands(at: Stand, tol: Tol) -> [AtRestBody<f64>; 2] {
    let corners = |of: &[(f64, f64)]| {
        of.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect::<Vec<_>>()
    };
    let moved = |body, by: Affine3<f64>| {
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&by, tol)).unwrap()
    };
    let wall = corners(&[
        (0.0, 0.0),
        (1.0, 0.0),
        (radius(at.lean, 1.0), 1.0),
        (0.0, 1.0),
    ]);
    // The wall's seam stands clear of the block.
    let seam = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.9);
    let section = corners(&[(0.0, 0.0), (SIDE, 0.0), (SIDE, SIDE), (0.0, SIDE)]);
    let (u, v, d, end) = placed(at);
    let stand = Affine3 {
        linear: Mat3::from_cols(u, v, d),
        translation: end - Point3::origin(),
    };
    [
        finished(
            "the frustum",
            moved(revolved_about_y(wall, Revolution::Full, tol), seam),
            tol,
        ),
        finished(
            "the block",
            moved(prism_at(section, -LENGTH, LENGTH, tol), stand),
            tol,
        ),
    ]
}

/// `|frustum ∩ block|`, by the block's chords along its edge.
fn overlap(at: Stand) -> f64 {
    const N: u32 = 60;
    let (u, v, d, end) = placed(at);
    // How far a point is outside the frustum: convex along a chord.
    let outside = |p: Point3<f64>| {
        (p.x.hypot(p.z) - radius(at.lean, p.y))
            .max(-p.y)
            .max(p.y - 1.0)
    };
    let mid = |i: u32| SIDE * (f64::from(i) + 0.5) / f64::from(N);
    let mut sum = 0.0;
    for (i, j) in (0..N).flat_map(|i| (0..N).map(move |j| (i, j))) {
        let from = end + u * mid(i) + v * mid(j);
        let f = |t: f64| outside(from + d * t);
        let (mut a, mut b) = (-LENGTH, 0.0);
        for _ in 0..60 {
            let third = (b - a) / 3.0;
            if f(a + third) < f(b - third) {
                b -= third;
            } else {
                a += third;
            }
        }
        let least = 0.5 * (a + b);
        if f(least) >= 0.0 {
            continue;
        }
        let edge = |far: f64| {
            let (mut inside, mut out) = (least, far);
            if f(far) <= 0.0 {
                return far;
            }
            for _ in 0..50 {
                let half = 0.5 * (inside + out);
                if f(half) <= 0.0 {
                    inside = half;
                } else {
                    out = half;
                }
            }
            inside
        };
        sum += edge(0.0) - edge(-LENGTH);
    }
    sum * (SIDE / f64::from(N)).powi(2)
}

/// `A ∪ B`, `A ∖ B`, `B ∖ A` and `A ∩ B`, each its volume or the refusal.
fn volumes(at: Stand, tol: Tol) -> [Result<f64, BooleanError>; 4] {
    volumes_of(operands(at, tol), tol)
}

fn volumes_of([a, b]: [AtRestBody<f64>; 2], tol: Tol) -> [Result<f64, BooleanError>; 4] {
    let volume = |got: Result<BooleanResult<f64>, BooleanError>| {
        got.map(|got| match got {
            BooleanResult::Body(got) => {
                topo::mass_properties(&got.body, tol, topo::test_support::resolution(1e-6))
                    .unwrap()
                    .met()
                    .unwrap()
                    .volume
            }
            BooleanResult::Empty => 0.0,
        })
    };
    [
        topo::union(&a, &b, tol),
        topo::subtract(&a, &b, tol),
        topo::subtract(&b, &a, tol),
        topo::intersect(&a, &b, tol),
    ]
    .map(volume)
}

/// What the four operations hold.
fn owed(at: Stand) -> [f64; 4] {
    let (r, overlap) = (radius(at.lean, 1.0), overlap(at));
    let (a, b) = (
        core::f64::consts::PI / 3.0 * (1.0 + r + r * r),
        SIDE * SIDE * LENGTH,
    );
    [a + b - overlap, a - overlap, b - overlap, overlap]
}

/// The four operations each build, and hold what they owe.
fn assert_all_four_build(at: Stand, tol: Tol) {
    for (got, owed) in volumes(at, tol).into_iter().zip(owed(at)) {
        let got = got.unwrap_or_else(|why| panic!("{at:?}: {why:?}"));
        assert!((got - owed).abs() < 1e-6, "{at:?}: {got}, not {owed}");
    }
}

/// **The edge's end on the rim's own circle, within the zero band**: the
/// four operations build, the edge coming down the ruling and turned 0.3 rad
/// from it, from inside the wall and from outside.
///
/// Red where a cone gives a run no foot or no reach.
#[test]
fn a_block_whose_edge_ends_on_the_rim_builds_in_every_operation() {
    let (tol, lean, past, sine) = (Tol::witness(), 0.2, 0.0, 0.1);
    for (yaw, over, turn) in [(0.0, 0.5, 1), (0.3, 0.5, 1), (0.3, -0.5, 2)] {
        assert_all_four_build(
            Stand {
                lean,
                past,
                sine,
                yaw,
                over,
                turn,
            },
            tol,
        );
    }
}

/// **An edge that runs past the rim before its line crosses the wall, clear
/// of the frustum**: at ε 1e-9 the four operations build. At any other ε
/// the pose's own readings differ (the run is ε over the sine), and the
/// four refuse at the crossing, typed.
#[test]
fn a_block_whose_edge_passes_the_rim_beside_its_crossing_builds_clear_of_it() {
    let tol = Tol::witness();
    let at = Stand {
        lean: 0.2,
        past: 1.0,
        sine: 1e-3,
        yaw: 0.3,
        over: -0.5,
        turn: 3,
    };
    if test_utils::eps_row(Band::linear(tol).unwrap().zero()) == "1e-9" {
        assert_all_four_build(at, tol);
        return;
    }
    for got in volumes(at, tol) {
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedPierceUnsupported { .. }
                    | BooleanError::CurvedPierceEscalated { .. })
            ),
            "{got:?}"
        );
    }
}

/// **An edge that passes the rim on the run between its end and its line's
/// crossing of the wall meets the rim there**: the end half a zero band
/// outside the wall or inside it, and as far past the rim as it runs from the
/// crossing. At ε 1e-9 the four operations build and hold what they owe, on a
/// cone and, the wall leaning by nothing, on a cylinder. At any other ε the
/// pose's own readings differ, and an operation holds what it owes or refuses
/// typed.
///
/// Red (`B ∖ A`) where a run with the rim on it refuses as unbuilt. It does
/// not show the edge split at the rim: the operations build as well where no
/// joined run is read, the rim's own reading of the block bringing the event.
#[test]
fn a_rim_between_the_crossing_and_the_edges_end_is_met() {
    let tol = Tol::witness();
    let settled = test_utils::eps_row(Band::linear(tol).unwrap().zero()) == "1e-9";
    for (lean, sine) in [
        (0.0, 1e-2),
        (0.0, 1e-3),
        (0.2, 1e-3),
        (0.7, 1e-2),
        (0.7, 1e-3),
    ] {
        for (over, turn) in [(0.5, 1), (-0.5, 3)] {
            let at = Stand {
                lean,
                past: 1.0,
                sine,
                yaw: 0.0,
                over,
                turn,
            };
            if settled {
                assert_all_four_build(at, tol);
                continue;
            }
            for (got, owed) in volumes(at, tol).into_iter().zip(owed(at)) {
                match got {
                    Ok(got) => assert!((got - owed).abs() < 1e-6, "{at:?}: {got}, not {owed}"),
                    Err(why) => assert!(
                        matches!(
                            why,
                            BooleanError::CurvedPierceUnsupported { .. }
                                | BooleanError::CurvedPierceEscalated { .. }
                                | BooleanError::CurvedSectorSideUnsupported { .. }
                                | BooleanError::Escalated(..)
                        ),
                        "{at:?}: {why:?}"
                    ),
                }
            }
        }
    }
}

/// [`operands`] for an edge ending high on the wall, the wall's own seam turned
/// under it: the edge passes over the seam `part` times as far from its end as
/// its line crosses the wall.
fn over_the_seam(at: Stand, part: f64, tol: Tol) -> [AtRestBody<f64>; 2] {
    let (_, _, d, end) = placed(at);
    let run = 0.5 * Band::linear(tol).unwrap().zero() / at.sine;
    let seam = end - d * (part * run);
    let corners = [
        (0.0, 0.0),
        (1.0, 0.0),
        (radius(at.lean, 1.0), 1.0),
        (0.0, 1.0),
    ]
    .map(|(x, y)| (Point2::new(x, y), 0.0));
    let wall = revolved_about_y(corners.to_vec(), Revolution::Full, tol);
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), (-seam.z).atan2(seam.x));
    let wall = topo::transform_rigid(&wall, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    let [_, block] = operands(at, tol);
    [finished("the frustum", wall, tol), block]
}

/// What the four operations over the seam give: each what it owes, or, away
/// from ε 1e-9, that or a typed refusal. [`overlap`]'s rule is off by up to
/// `1.9e-6` on these blocks, which stand deep in the wall, and by a sixteenth of
/// that at four times the chords.
fn builds_over_the_seam(poses: &[(f64, f64, f64, f64, f64, u8)]) {
    let tol = Tol::witness();
    let settled = test_utils::eps_row(Band::linear(tol).unwrap().zero()) == "1e-9";
    for &(lean, sine, yaw, over, part, turn) in poses {
        let at = Stand {
            lean,
            past: -400.0,
            sine,
            yaw,
            over,
            turn,
        };
        let got = volumes_of(over_the_seam(at, part, tol), tol);
        for ((op, got), owed) in ["A+B", "A-B", "B-A", "A.B"].iter().zip(got).zip(owed(at)) {
            match got {
                Ok(got) => assert!(
                    (got - owed).abs() < 3e-6,
                    "{at:?}, {part}, {op}: {got}, not {owed}"
                ),
                Err(
                    BooleanError::CurvedPierceUnsupported { .. }
                    | BooleanError::CurvedPierceEscalated { .. },
                ) if !settled => {}
                Err(why) => panic!("{at:?}, {part}, {op}: {why:?}"),
            }
        }
    }
}

/// **An edge that lies in a wall from its end to the wall's seam is in the face
/// for that stretch, and its one edge goes on off it** (C5): the four operations
/// build. The seam stands between the end and the crossing, or at the crossing.
///
/// Red (`A ∪ B`, the first; `A ∖ B`, the second) where a record of the edge in
/// the wall is confirmed over the whole edge alone; and red (`A ∖ B`,
/// `A ∩ B`, the third) where the piece, `50ε` long, is placed in the wall by its
/// middle alone; and red (`A ∪ B`, `A ∖ B`, the fourth) where the census does not
/// read a short arc, on the wall from end to end, as outside the piece beside it.
#[test]
fn a_block_edge_that_lies_in_a_wall_as_far_as_its_seam_builds() {
    builds_over_the_seam(&[
        (0.2, 1e-3, 0.3, -0.5, 0.5, 3),
        (0.2, 1e-2, -0.3, -0.5, 1.0, 3),
        (0.0, 1e-2, 0.3, -0.5, 1.0, 1),
        (0.2, 1e-3, -0.3, 0.5, 0.5, 0),
    ]);
}

/// **Where the block is cut from the wall along such an edge, the wall is slit
/// there**: the material about the edge is two wedges, each between the wall and
/// one of the edge's faces, and the volume is what it was.
///
/// Red (`A ∖ B`) where a curved face takes no slit; the first where a side that
/// one bound decides refuses on the other's; the second and third where only a
/// whole edge is divided where it leaves the wall; the second where a corner
/// within the band of a half turn refuses a side both its bounds agree on; and
/// the third where a cone's straight sides have to be generators.
#[test]
fn a_block_cut_from_a_wall_along_an_edge_that_lies_in_it_slits_the_wall() {
    builds_over_the_seam(&[
        (0.0, 1e-3, 0.3, -0.5, 0.5, 1),
        (0.0, 1e-3, 0.3, 0.5, 0.5, 1),
        (0.2, 1e-2, 1.2, 0.5, 1.0, 1),
        (0.0, 1e-2, 0.3, 0.5, 1.0, 1),
    ]);
}

/// **The slit wall meshes**: the mesh closes and holds the body's volume. The
/// slit's parted end is one point at two vertices of the wall's outline, which
/// the mesher reads at two chart places an ulp apart where the two sides' images
/// round apart, and it then refuses the loop as touching itself, or the face
/// (`work/splice/a-slits-parted-end-read-at-two-chart-places-refuses-as-a-self-touching-loop.md`).
/// So no pose may refuse any other way, and some pose meshes.
#[test]
fn a_wall_slit_along_a_block_edge_meshes() {
    let tol = Tol::witness();
    let mut meshed = 0;
    for past in [-400.0, -390.0, -380.0, -370.0] {
        let at = Stand {
            lean: 0.0,
            past,
            sine: 1e-2,
            yaw: 0.3,
            over: -0.5,
            turn: 1,
        };
        let [a, b] = over_the_seam(at, 1.0, tol);
        let BooleanResult::Body(cut) = topo::subtract(&a, &b, tol).unwrap() else {
            panic!("a block no larger than the wall leaves some of it");
        };
        let delta = 5e-3;
        let mesh = match mesh::tessellate(&cut.body, delta, tol) {
            Err(
                mesh::TessellateError::SelfTouchingTrimLoop { .. }
                | mesh::TessellateError::Triangulation { .. },
            ) => continue,
            mesh => mesh.unwrap_or_else(|e| panic!("{past}: {e:?}")),
        };
        meshed += 1;
        mesh::validate::check_mesh(&mesh).expect("the mesh closes");
        let area = topo::mass_properties(&cut.body, tol, topo::test_support::resolution(1e-6))
            .unwrap()
            .met()
            .unwrap()
            .surface_area;
        mesh::validate::check_volume(&mesh, owed(at)[1], area, delta)
            .expect("the mesh holds the body's volume");
    }
    assert!(meshed > 0, "no pose's slit wall meshes");
}

/// The wall and a thin block in one body, the block's edge and the wall's face.
/// The edge comes down the wall as [`placed`]
/// says, and runs on `past` metres beyond the end that `at` gives it; `seam`
/// turns the wall's seam, in radians from the edge's end.
fn beside_a_wall(
    at: Stand,
    (past, seam): (f64, f64),
    tol: Tol,
) -> (topo::Body<f64>, (topo::EdgeKey, topo::FaceKey)) {
    let corners = [
        (0.0, 0.0),
        (1.0, 0.0),
        (radius(at.lean, 1.0), 1.0),
        (0.0, 1.0),
    ]
    .map(|(x, y)| (Point2::new(x, y), 0.0));
    let wall = revolved_about_y(corners.to_vec(), Revolution::Full, tol);
    let (u, v, d, end) = placed(at);
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        Vec3::unit_y(),
        (-end.z).atan2(end.x) + seam,
    );
    let section =
        [(0.0, 0.0), (0.01, 0.0), (0.01, 0.01), (0.0, 0.01)].map(|(x, y)| (Point2::new(x, y), 0.0));
    let block = prism_at(section.to_vec(), -0.2, 0.2 + past, tol);
    let stand = Affine3 {
        linear: Mat3::from_cols(u, v, d),
        translation: end - Point3::origin(),
    };
    let moved = |body, by: Affine3<f64>| {
        topo::transform_rigid(&body, &geom_core::test_support::rigid(&by, tol)).unwrap()
    };
    let mut both = moved(wall, turn);
    topo::graft_disjoint_all(&mut both, &moved(block, stand)).unwrap();
    let point = |v| {
        both.get_vertex(v)
            .and_then(|v| both.get_point(v.point))
            .unwrap()
    };
    let ends = [end - d * 0.2, end + d * past];
    let (edge, _) = both
        .edges()
        .find(|&(e, _)| {
            let (a, b) = both.edge_vertices(e).unwrap();
            let near = |p: Point3<f64>, q: Point3<f64>| (p - q).norm() < 1e-12;
            let (a, b) = (*point(a), *point(b));
            near(a, ends[0]) && near(b, ends[1]) || near(a, ends[1]) && near(b, ends[0])
        })
        .expect("the block's edge");
    let (wall, _) = both
        .faces()
        .find(|&(_, f)| {
            matches!(
                both.get_surface(f.surface).ok(),
                Some(geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. })
            )
        })
        .expect("the wall");
    (both, (edge, wall))
}

/// **A curved face holds an edge between two cuts of it that the edge is on the
/// surface from the one to the other**, a cut being the face's boundary or the
/// edge's own end, on a cylinder and on a cone:
///
/// - from the wall's seam to the edge's end, half a zero band beneath the wall:
///   held;
/// - from the seam to the bottom rim, whether the edge comes from outside or from
///   the wall's material: held;
/// - with no seam there, an edge that comes to the wall over the face touches it,
///   at its end or as it leaves over the rim: not held, though it is on the wall
///   for as long;
/// - nor one that goes on beneath the wall;
/// - an edge that crosses the wall twice, in and out again at its end: held from
///   a seam beside the second crossing to the end, and not where the seam stands
///   between the two, a little past halfway;
/// - an edge that comes from the wall's material on the seam's other side goes in
///   there: a finished body, which the parting has divided, refuses its record;
/// - it ends in the band's gap beneath the wall: refused in band.
///
/// Near the least ε a cone's crossing may not be read at all, and the record is
/// then refused typed.
///
/// Red, the first two, where only a whole edge on the surface is held; the third
/// where being on the surface for a length is enough; and the finished body where
/// the held stretch speaks for the rest.
#[test]
fn a_wall_holds_an_edge_over_a_stretch_unless_the_edge_goes_in() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    for lean in [0.0, 0.2] {
        let at = |past, over: f64| Stand {
            lean,
            past,
            sine: 1e-2,
            yaw: 0.3,
            over,
            turn: 3,
        };
        let high = |over| at(-0.3 * 1e-2 / (0.5 * zero), over);
        let unread = |e: &topo::ValidationError| {
            matches!(e, topo::ValidationError::CensusUnsupported { .. })
                && lean > 0.0
                && tol.eps() < 1e-10
        };
        let read = |at, on| {
            let (body, pair) = beside_a_wall(at, on, tol);
            topo::test_support::edge_face_record_confirms(&body, pair, &[], tol).map_err(Box::new)
        };
        // At this sine its other crossing is some `2·sine/sin²(yaw)` back.
        let twice = Stand {
            sine: 5e-3,
            ..high(0.5)
        };
        let middle = 0.45 * 2.0 * 5e-3 / 0.3_f64.sin();
        // The seam: 100 zeros short of the edge's end along it, or far off.
        let (before, away) = (100.0 * zero * 0.3_f64.sin(), 0.9);
        for (what, stand, on, want) in [
            ("from the seam to its end", high(-0.5), (0.0, before), true),
            (
                "from the seam over the rim",
                at(0.0, -0.5),
                (0.05, before),
                true,
            ),
            ("the same from inside", at(0.0, 0.5), (0.05, before), true),
            ("touching at its end", high(-0.5), (0.0, away), false),
            (
                "touching as it leaves over the rim",
                at(0.0, -0.5),
                (0.05, away),
                false,
            ),
            ("going beneath", high(-0.5), (0.05, away), false),
            (
                "going beneath past the seam",
                high(-0.5),
                (0.05, before),
                false,
            ),
            ("out again, the seam by its end", twice, (0.0, before), true),
            (
                "out again, the seam past halfway",
                twice,
                (0.0, middle),
                false,
            ),
        ] {
            let got = read(stand, on);
            assert!(
                got.as_ref().ok() == Some(&want) || got.as_ref().is_err_and(|e| unread(e)),
                "{lean}, {what}: {got:?}"
            );
        }
        let (body, (edge, wall)) = beside_a_wall(at(0.0, 0.5), (0.05, before), tol);
        let record = topo::Contact::new(&body, topo::Cell::Edge(edge), topo::Cell::Face(wall));
        let record = topo::Cited::new(record.unwrap(), topo::Cites::decided(0));
        let built = topo::Built::of(body).recording([record].into_iter().collect());
        let refused = topo::finish(built, tol).expect_err("one solid goes into the other");
        let stale = |f: &topo::ValidationError| {
            matches!(f, topo::ValidationError::StaleContactDeclaration { .. })
        };
        assert!(
            refused.as_slice().iter().any(|f| stale(f) || unread(f)),
            "{lean}: from inside, finished: {refused:?}"
        );
        let band = read(high(-5.0), (0.0, before));
        assert!(
            matches!(&band, Err(e) if unread(e) || matches!(**e, topo::ValidationError::CensusEscalated { .. })),
            "{lean}: in band beneath: {band:?}"
        );
    }
}

/// A drum of radius 1 m and a metre tall about the `y` axis.
fn drum(tol: Tol) -> AtRestBody<f64> {
    let outline = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    finished(
        "the drum",
        revolved_about_y(outline, Revolution::Full, tol),
        tol,
    )
}

/// A 0.2 × 0.2 × 0.3 m block with a corner at `(1 + out, 0, 0)`, beside a
/// drum's bottom rim. Its long edge goes `down` the `y` axis (or up it, where
/// that is −1), off it by `slope`, and an edge of its end face leaves the
/// corner `off` radians from the rim's tangent, one `way` along it or the
/// other (−1).
fn cornered(out: f64, [off, slope]: [f64; 2], [down, way]: [f64; 2], tol: Tol) -> AtRestBody<f64> {
    let turn = way * core::f64::consts::FRAC_PI_2 + off;
    let d = Vec3::new(-slope, -down, 0.0).normalize();
    let x = Vec3::new(-down, slope, 0.0).normalize();
    let u = x * turn.cos() + d.cross(x) * turn.sin();
    let stand = Affine3 {
        linear: Mat3::from_cols(u, d.cross(u), d),
        translation: Vec3::new(1.0 + out, 0.0, 0.0),
    };
    let section = [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let stand = geom_core::test_support::rigid(&stand, tol);
    let block = topo::transform_rigid(&prism_at(section, 0.0, 0.3, tol), &stand);
    finished("the block", block.unwrap(), tol)
}

/// **A block whose corner is on a drum's bottom rim builds, however near the
/// rim's tangent its end face's edge leaves**: the block below the drum, its
/// corner on the rim or `0.05·ε` in from it, and the end face's edge 6 to 30
/// `√ε` off the rim's tangent. It leaves the bottom's plane slowly, so near the
/// corner it is on the plane while it runs beside the rim, and from inside it
/// crosses the rim again. The two solids touch at the corner: `A ∪ B` is their
/// sum, and `A ∖ B` the drum.
///
/// Red where what is not read of the rim past the corner refuses, though the
/// end's meeting is the corner's own (every pose); where a rim left open is not
/// read again as far as the corner's root (the fourth); and where the second
/// crossing is taken for another meeting than the corner's (the third, and the
/// last two, whose second crossing is the edge's root on the wall too).
#[test]
fn a_block_cornered_on_a_rim_builds_beside_the_rims_tangent() {
    let root = Tol::witness().eps().sqrt();
    builds_cornered(&[
        (10.0, 0.1, 1.0, 0.0, 0.0),
        (30.0, 0.01, 1.0, 0.0, 0.0),
        (6.0, 0.1, 1.0, 0.05, 0.0),
        (10.0, -0.23, -1.0, 0.05, 0.0),
        (5.634, 0.341, 1.0, 12.4 * 5.634 * root, 1.0),
        (5.634, 0.341, 1.0, 14.0 * 5.634 * root, 0.0),
    ]);
}

/// The third pose of [`a_block_cornered_on_a_rim_builds_beside_the_rims_tangent`]:
/// red where the rim past the corner refuses, and where the second crossing is
/// another meeting than the corner's.
#[test]
fn a_block_cornered_just_inside_a_rim_builds() {
    builds_cornered(&[(6.0, 0.1, 1.0, 0.05, 0.0)]);
}

/// The drum and a block cornered on its bottom rim, for each pose: the edge's
/// angle off the rim's tangent in `√ε`, its slope, which way it goes, how many
/// zero bands inside the rim the corner is, and where the drum's seam is.
fn builds_cornered(poses: &[(f64, f64, f64, f64, f64)]) {
    let tol = Tol::witness();
    let (root, zero) = (tol.eps().sqrt(), Band::linear(tol).unwrap().zero());
    let mut lost = Vec::new();
    for &(off, slope, way, inside, seam) in poses {
        let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), seam);
        let spin = geom_core::test_support::rigid(&spin, tol);
        let drum = finished(
            "the drum",
            topo::transform_rigid(&drum(tol), &spin).unwrap(),
            tol,
        );
        let block = cornered(-inside * zero, [off * root, slope], [1.0, way], tol);
        let pi = core::f64::consts::PI;
        for (op, got, want) in [
            ("A+B", topo::union(&drum, &block, tol), pi + 0.012),
            ("B+A", topo::union(&block, &drum, tol), pi + 0.012),
            ("A-B", topo::subtract(&drum, &block, tol), pi),
        ] {
            let at = format!("{off}√ε, {slope}, {way}, {inside}ε in, {op}");
            match got {
                Ok(BooleanResult::Body(got)) => {
                    let got = topo::test_support::pinned_volume("the result", &got.body, tol);
                    let off_by = (got.volume - want).abs();
                    assert!(off_by < 1e-9, "{at}: off by {off_by}");
                }
                other => lost.push(format!("{at}: {other:?}")),
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// **A block that a drum's bottom cuts beside its rim is united with the drum in
/// every order, a third block between them**: `B`'s corner stands on the rim,
/// its end face's edge 0.059 rad off the rim's tangent and its long edge going
/// up the wall 0.2 off it, and `C` lies across both. Each union of the three is
/// one body, at 1e-9. The pose is of fixed lengths, some of which stand in
/// another tolerance's band, and there an order may refuse in band.
///
/// Red where the boundary is not read on an end's stretch past its meeting: the
/// two orders that unite `B` and `C` first refuse.
#[test]
fn a_block_beside_a_rim_and_one_across_it_unite_in_every_order() {
    unite_the_three(&[
        [0, 1, 2],
        [0, 2, 1],
        [1, 2, 0],
        [2, 1, 0],
        [1, 0, 2],
        [2, 0, 1],
    ]);
}

/// The first of the two orders that
/// [`a_block_beside_a_rim_and_one_across_it_unite_in_every_order`] is red in.
#[test]
fn a_block_beside_a_rim_unites_with_one_across_it_first() {
    unite_the_three(&[[1, 2, 0]]);
}

/// The drum, `B` and `C` united in each of `orders`, each to one volume.
fn unite_the_three(orders: &[[usize; 3]]) {
    let tol = Tol::witness();
    let settled = test_utils::eps_row(Band::linear(tol).unwrap().zero()) == "1e-9";
    let c = prism_at(
        [(0.5, 0.0), (1.5, 0.0), (1.5, 0.3), (0.5, 0.3)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec(),
        -0.2,
        0.45,
        tol,
    );
    let turn =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -0.120_009_971_608_858_73);
    let c = topo::transform_rigid(&c, &geom_core::test_support::rigid(&turn, tol)).unwrap();
    let off = [-0.058_930_120_653_554_47, -0.204_327_634_431_441_8];
    // The drum's seam a hair off the corner, not at it.
    let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 1.15e-5);
    let spin = geom_core::test_support::rigid(&spin, tol);
    let bodies = [
        finished(
            "the drum",
            topo::transform_rigid(&drum(tol), &spin).unwrap(),
            tol,
        ),
        cornered(0.0, off, [-1.0, 1.0], tol),
        finished("the third", c, tol),
    ];
    let mut volumes = Vec::new();
    for &[i, j, k] in orders {
        let unite = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| match topo::union(a, b, tol) {
            Ok(BooleanResult::Body(got)) => Some(got.body),
            Err(BooleanError::Escalated(_) | BooleanError::CurvedPierceEscalated { .. })
                if !settled =>
            {
                None
            }
            other => panic!("{i}, {j}, {k}: {other:?}"),
        };
        let all = unite(&bodies[i], &bodies[j]).and_then(|two| unite(&two, &bodies[k]));
        let volume = |all| topo::test_support::pinned_volume("the three", all, tol).volume;
        volumes.extend(all.as_ref().map(volume));
    }
    assert!(volumes.len() == orders.len() || !settled, "{volumes:?}");
    let apart = volumes
        .iter()
        .flat_map(|v| volumes.first().map(|first| (v - first).abs()))
        .fold(0.0, f64::max);
    assert!(apart < 1e-9, "{volumes:?}");
}

/// **A block cut from a drum with its edge a chord of the wall leaves a ring of
/// no area there**, and the drum less the block is measured, passes tier 3′ and
/// meshes: the chord `√(3ε)` long and `300ε`, 0.7 rad off the ruling, with both
/// ends on the wall. One less than a nanometre long meshes or refuses its winding
/// (`work/tesslane/a-ring-out-and-back-a-few-angstroms-long-refuses-its-winding.md`).
///
/// Red where a curved face takes no such ring, and where its measure takes every
/// line on a cylinder for a ruling; and red at the least ε, for the short one,
/// where the ring's width is read, which is rounding over its length.
#[test]
fn a_ring_in_a_wall_is_measured_and_meshes() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    for long in [(3.0 * zero).sqrt(), 300.0 * zero] {
        let (cut, want, area) = drum_less_a_block_on_a_chord(long);
        let (delta, tol) = (5e-3, Tol::witness());
        let mesh = match mesh::tessellate(&cut, delta, tol) {
            Err(mesh::TessellateError::UnresolvedWinding { .. }) if long < 1e-9 => continue,
            mesh => mesh.expect("the ring's wall meshes"),
        };
        mesh::validate::check_mesh(&mesh).expect("the mesh closes");
        mesh::validate::check_volume(&mesh, want, area, delta)
            .expect("the mesh holds the body's volume");
    }
}

/// The short ring of [`a_ring_in_a_wall_is_measured_and_meshes`], unmeshed.
#[test]
fn a_short_ring_in_a_wall_is_measured() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    drum_less_a_block_on_a_chord(300.0 * zero);
}

/// The drum less a block with an edge on a chord of the wall `long`, measured
/// and held to tier 3′; its volume, and its area.
fn drum_less_a_block_on_a_chord(long: f64) -> (AtRestBody<f64>, f64, f64) {
    let tol = Tol::witness();
    let (sin, cos) = 0.7_f64.sin_cos();
    let on = |a: f64, h: f64| Point3::new(a.cos(), h, a.sin());
    let (p, q) = (on(0.0, 0.4), on(long * sin, 0.4 + long * cos));
    let d = (q - p).normalize();
    let y = d.cross(Vec3::unit_x()).normalize();
    let x = y.cross(d);
    let turn = 0.75 * core::f64::consts::PI;
    let u = x * turn.cos() + y * turn.sin();
    let stand = Affine3 {
        linear: Mat3::from_cols(u, d.cross(u), d),
        translation: p - Point3::origin(),
    };
    let section = [(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let block = topo::transform_rigid(
        &prism_at(section, 0.0, (q - p).norm(), tol),
        &geom_core::test_support::rigid(&stand, tol),
    );
    let block = finished("the block", block.unwrap(), tol);
    let BooleanResult::Body(cut) = topo::subtract(&drum(tol), &block, tol).unwrap() else {
        panic!("the drum is larger than the block");
    };
    topo::validate_pseudomanifold(&cut.body, cut.contacts(), tol).expect("tier 3′");
    let want = core::f64::consts::PI - 0.04 * (q - p).norm();
    let got = topo::mass_properties(&cut.body, tol, topo::test_support::resolution(1e-6))
        .unwrap()
        .met()
        .unwrap();
    assert!(
        (got.volume - want).abs() < 1e-6 * want,
        "{} not {want}",
        got.volume
    );
    (cut.body, want, got.surface_area)
}
