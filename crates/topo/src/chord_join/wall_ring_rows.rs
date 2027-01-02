//! **Ring re-homing on a cylinder wall reads a path's parity across the
//! run** ([`super::path_ring_side`]): a ring vertex beside a run vertex,
//! along a ruling of the run or on a run arc's plane reads its side, one
//! on the run says nothing, a wall closed along its seam reads a vertex on the seam as
//! any other, and an island bounded by spline edges cut from a cylinder
//! × sphere section re-homes its bystanders as membership in the ball
//! says.

test_utils::gated_to![
    "crates/topo/src/chord_join.rs",
    "crates/topo/src/ring_path.rs",
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/geom-brep/src/pair_section.rs",
];

use super::sibling_escalation_rows::{band, rim_arc, ring_at, tol};
use super::*;
use crate::euler::{MefSite, MevSite};
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, set_sheet_sense};
use test_utils::fuzz::{self, Rng};

fn at(u: f64, v: f64) -> Point3<f64> {
    Point3::new(u.cos(), u.sin(), v)
}

/// What each plain path says that [`path_ring_side`] asks of `ring`
/// against `newf`'s outer, in the order asked.
pub(super) fn plain_readings(
    body: &Body<f64>,
    newf: FaceKey,
    ring: LoopKey,
) -> Vec<Result<Option<Sign>, PathRefusal>> {
    let points = loop_points(body, ring).unwrap();
    let islands = IslandReading::of_each_edge(body, newf, band()).unwrap();
    let mut said = Vec::new();
    for island in islands.iter().flatten() {
        for &p in &points {
            match island
                .wall
                .carrier
                .paths((island.wall.point(p), island.q), band())
            {
                Ok(paths) => said.extend(paths.into_iter().map(|path| island.read(path, band()))),
                Err(refusal) => said.push(Err(refusal)),
            }
        }
    }
    said
}

/// [`path_ring_side`] of `ring` against `newf`'s outer.
///
/// # Panics
///
/// Where the answer would turn on which edge, point of the ring or path is asked
/// first: each one that decides, asked alone, has to give it.
pub(super) fn wall_side(
    body: &Body<f64>,
    (oldf, newf): (FaceKey, FaceKey),
    ring: LoopKey,
) -> Result<RingSide, JoinError> {
    let side = path_ring_side(body, (oldf, newf), ring, band());
    for island in IslandReading::of_each_edge(body, newf, band())?
        .iter()
        .flatten()
    {
        for p in loop_points(body, ring)?
            .into_iter()
            .chain(ring_middles(body, ring)?)
        {
            let guides = IslandReading::of_each_edge(body, newf, band())?;
            let guides = guides.iter().flatten().map(|guide| guide.q);
            let p = island.wall.point(p);
            let detours =
                guides.flat_map(|q| island.wall.carrier.detours((p, island.q), q, band()));
            let paths = core::iter::once(island.wall.carrier.paths((p, island.q), band()));
            for path in paths.chain(detours).flatten().flatten() {
                let Ok(Some(sign)) = island.read(path, band()) else {
                    continue;
                };
                let alone = if sign == Sign::Negative {
                    RingSide::In
                } else {
                    RingSide::Out
                };
                assert!(
                    matches!(&side, Ok(side) if *side == alone),
                    "{side:?}, and {alone:?} from {p:?} by a path to {:?}",
                    island.q
                );
            }
        }
    }
    side
}

/// The unit wall `[u0, u1] × [0, 1]` holding the island
/// `[0.5, 1] × [0.3, 0.7]` walled off by its closing ruling at 0.5,
/// its high rim split at azimuth 0.75: the run's vertex `(0.75, 0.7)`
/// stands on no ruling. Returns the body, the wall and the island's
/// face.
fn split_rim_island((u0, u1): (f64, f64)) -> (Body<f64>, FaceKey, FaceKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (u0, u1),
        (0.0, 1.0),
        tol(),
    );
    let cyl = body.get_face(face).unwrap().surface;
    let corners = [
        at(0.5, 0.3),
        at(1.0, 0.3),
        at(1.0, 0.7),
        at(0.75, 0.7),
        at(0.5, 0.7),
    ];
    let island = ring_at(&mut body, face, corners[0], &[]);
    let low = rim_arc(&mut body, cyl, 0.3, (0.5, 1.0));
    let e0 = body
        .mev(MevSite::Lone { r#loop: island }, corners[1], low, tol())
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e1 = body.mev_line(fan(e0.he_minus), corners[2], tol()).unwrap();
    let high = rim_arc(&mut body, cyl, 0.7, (1.0, 0.75));
    let e2 = body.mev(fan(e1.he_minus), corners[3], high, tol()).unwrap();
    let high = rim_arc(&mut body, cyl, 0.7, (0.75, 0.5));
    let e3 = body.mev(fan(e2.he_minus), corners[4], high, tol()).unwrap();
    let after = body.get_half_edge(e3.he_plus).unwrap().next;
    let made = body
        .mef_chord(
            MefSite::Chords {
                he1: e0.he_plus,
                he2: after,
            },
            tol(),
        )
        .unwrap();
    (body, face, made.face)
}

/// **A ring vertex at a run vertex's azimuth off every ruling reads its
/// side.** Below the high rim's vertex at azimuth 0.75, inside the
/// island, it is In; below the island and above it, Out.
#[test]
fn a_vertex_at_a_run_vertexs_azimuth_reads_its_side() {
    let (mut body, face, run) = split_rim_island((0.2, 1.4));
    for (v, want) in [
        (0.5, RingSide::In),
        (0.2, RingSide::Out),
        (0.9, RingSide::Out),
    ] {
        let ring = ring_at(&mut body, face, at(0.75, v), &[]);
        assert_eq!(
            wall_side(&body, (face, run), ring).unwrap(),
            want,
            "the ring vertex at (0.75, {v})"
        );
    }
}

/// **A ring with every vertex on the run is read by the middle of its own
/// edge**, inside the island or outside it, as where a tool's corners stand
/// inside the run's edges. So is one whose vertices are left in band. One
/// that runs along the run says nothing by either.
///
/// Red where the middles are not asked, or where one on the run is read.
#[test]
fn a_ring_with_every_vertex_on_the_run_is_read_by_its_edges_middle() {
    let (mut body, face, run) = split_rim_island((0.2, 1.4));
    let cyl = body.get_face(face).unwrap().surface;
    let near = 1.5 * band().zero();
    // Round the back of the cylinder: what is read is the run and not the
    // wall that holds the ring.
    let round = 0.5 + core::f64::consts::TAU;
    for (from, to, want) in [
        ((0.6, 0.3), (0.6, 0.7), RingSide::In),
        ((0.6, 0.3 - near), (0.6, 0.7 + near), RingSide::In),
        ((1.0, 0.5), (0.5, 0.5), RingSide::In),
        ((1.0, 0.5), (round, 0.5), RingSide::Out),
        ((1.0, 0.4), (1.0, 0.6), RingSide::Unsaid),
        ((0.6, 0.3), (0.9, 0.3), RingSide::Unsaid),
    ] {
        let ring = ring_at(&mut body, face, at(from.0, from.1), &[]);
        let edge = if from.0 == to.0 {
            EdgeCurveSpec::line_between(at(from.0, from.1), at(to.0, to.1))
        } else {
            rim_arc(&mut body, cyl, from.1, (from.0, to.0))
        };
        body.mev(MevSite::Lone { r#loop: ring }, at(to.0, to.1), edge, tol())
            .unwrap();
        assert_eq!(
            wall_side(&body, (face, run), ring).unwrap(),
            want,
            "the ring from {from:?} to {to:?}"
        );
    }
}

/// **A ring vertex on the run says nothing; one on a run ruling's line
/// beyond the run reads outside.** On the island's ruling at 1, on its
/// closing ruling at 0.5, at the run's corner `(1, 0.3)` and at the run
/// vertex `(0.75, 0.7)` the vertex is on the run (`Undecided`); below
/// or above either ruling it is outside.
#[test]
fn a_ring_vertex_on_the_run_says_nothing() {
    let (mut body, face, run) = split_rim_island((0.2, 1.4));
    for (u, v, want) in [
        (1.0, 0.5, RingSide::Unsaid),
        (0.5, 0.5, RingSide::Unsaid),
        (1.0, 0.3, RingSide::Unsaid),
        (0.75, 0.7, RingSide::Unsaid),
        (1.0, 0.2, RingSide::Out),
        (1.0, 0.8, RingSide::Out),
        (0.5, 0.2, RingSide::Out),
        (0.5, 0.8, RingSide::Out),
    ] {
        let ring = ring_at(&mut body, face, at(u, v), &[]);
        assert_eq!(
            wall_side(&body, (face, run), ring).unwrap(),
            want,
            "the ring vertex at ({u}, {v})"
        );
    }
}

/// The unit wall `[0.1, 1.4] × [0, 1]` holding the island
/// `[0.5, 1] × [0.3, 0.7]` with a vertex at azimuth 0.75 on each rim and
/// at height 0.5 on each ruling, as two coaxial revolves leave their
/// seam and section vertices: every outer edge's midpoint, like the
/// island's middle `(0.75, 0.5)`, lies on azimuth 0.75 or height 0.5.
/// Returns the body, the wall and the island's face.
fn aligned_island() -> (Body<f64>, FaceKey, FaceKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.1, 1.4),
        (0.0, 1.0),
        tol(),
    );
    let cyl = body.get_face(face).unwrap().surface;
    let island = ring_at(&mut body, face, at(0.5, 0.5), &[]);
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e = body
        .mev_line(MevSite::Lone { r#loop: island }, at(0.5, 0.3), tol())
        .unwrap();
    let first = e.he_plus;
    let mut last = e;
    for (corner, rim) in [
        (at(0.75, 0.3), Some((0.3, (0.5, 0.75)))),
        (at(1.0, 0.3), Some((0.3, (0.75, 1.0)))),
        (at(1.0, 0.5), None),
        (at(1.0, 0.7), None),
        (at(0.75, 0.7), Some((0.7, (1.0, 0.75)))),
        (at(0.5, 0.7), Some((0.7, (0.75, 0.5)))),
    ] {
        last = match rim {
            Some((v, span)) => {
                let arc = rim_arc(&mut body, cyl, v, span);
                body.mev(fan(last.he_minus), corner, arc, tol()).unwrap()
            }
            None => body.mev_line(fan(last.he_minus), corner, tol()).unwrap(),
        };
    }
    let after = body.get_half_edge(last.he_plus).unwrap().next;
    let made = body
        .mef_chord(
            MefSite::Chords {
                he1: first,
                he2: after,
            },
            tol(),
        )
        .unwrap();
    (body, face, made.face)
}

/// **A ring vertex every ruled path from which runs through a run
/// vertex reads its side by a detour.** From the island's middle
/// `(0.75, 0.5)`, the ruling meets the rims' vertices and the parallel
/// the rulings' vertices, toward every outer-loop point: only a path
/// turning at an azimuth or a height no run vertex has decides.
#[test]
fn a_ring_vertex_aligned_with_run_vertices_reads_its_side() {
    let (mut body, face, run) = aligned_island();
    for (u, v, want) in [
        (0.75, 0.5, RingSide::In),
        (0.75, 0.2, RingSide::Out),
        (1.2, 0.5, RingSide::Out),
    ] {
        let ring = ring_at(&mut body, face, at(u, v), &[]);
        assert_eq!(
            wall_side(&body, (face, run), ring).unwrap(),
            want,
            "the ring vertex at ({u}, {v})"
        );
    }
}

/// The slope of [`tilted_island`]'s rims: their planes are tilted
/// `atan(TILT)` about `y`, so each cuts the unit cylinder in an ellipse
/// whose semi-axes differ by more than the island is wide.
const TILT: f64 = 2.5;

/// The height at azimuth `u` of the ellipse the plane through
/// `(0, 0, h)` tilted by [`TILT`] cuts the unit cylinder in.
fn tilted(h: f64, u: f64) -> f64 {
    h + TILT * u.cos()
}

/// The arc of height `h + tilt·cos u` from azimuth `u0` to `u1` (either way
/// round), its parameter the azimuth, described as the cylinder cut by
/// its plane.
fn tilted_arc(
    body: &mut Body<f64>,
    cyl: SurfaceKey,
    (h, tilt): (f64, f64),
    (u0, u1): (f64, f64),
) -> EdgeCurveSpec<f64> {
    let (ellipse, normal) = crate::ring_path::tilted_section(h, tilt);
    let plane = body.add_surface(geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, h), normal, Vec3::unit_y()),
    });
    let (carrier, t0, t1) = if u1 > u0 {
        (ellipse, u0, u1)
    } else {
        (ellipse.reversed(), -u0, -u1)
    };
    EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(cyl, plane),
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    }
}

/// The unit wall `[0.2, 1.4] × [0, 4]` holding the island between the
/// rulings at azimuths 0.5 and 1 and the tilted rims
/// [`tilted`]`(0.3, ·)` and [`tilted`]`(0.7, ·)`, walled off by its
/// closing ruling at 0.5. Returns the body, the wall and the island's
/// face.
fn tilted_island() -> (Body<f64>, FaceKey, FaceKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.2, 1.4),
        (0.0, 4.0),
        tol(),
    );
    let cyl = body.get_face(face).unwrap().surface;
    let corners = [
        at(0.5, tilted(0.3, 0.5)),
        at(1.0, tilted(0.3, 1.0)),
        at(1.0, tilted(0.7, 1.0)),
        at(0.5, tilted(0.7, 0.5)),
    ];
    let island = ring_at(&mut body, face, corners[0], &[]);
    let low = tilted_arc(&mut body, cyl, (0.3, TILT), (0.5, 1.0));
    let e0 = body
        .mev(MevSite::Lone { r#loop: island }, corners[1], low, tol())
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let e1 = body.mev_line(fan(e0.he_minus), corners[2], tol()).unwrap();
    let high = tilted_arc(&mut body, cyl, (0.7, TILT), (1.0, 0.5));
    let e2 = body.mev(fan(e1.he_minus), corners[3], high, tol()).unwrap();
    let after = body.get_half_edge(e2.he_plus).unwrap().next;
    let made = body
        .mef_chord(
            MefSite::Chords {
                he1: e0.he_plus,
                he2: after,
            },
            tol(),
        )
        .unwrap();
    (body, face, made.face)
}

/// **A ring vertex on a run arc's plane, off the arc, reads its side.**
/// On each tilted rim's plane either side of the island, the vertex is
/// outside, every path from it starting on that plane out of the rim's
/// span; between the rims, inside the island, it is In.
#[test]
fn a_vertex_on_a_run_arcs_plane_off_the_arc_reads_its_side() {
    let (mut body, face, run) = tilted_island();
    for (u, h) in [(1.2, 0.7), (0.3, 0.7), (1.2, 0.3), (0.3, 0.3)] {
        let ring = ring_at(&mut body, face, at(u, tilted(h, u)), &[]);
        assert_eq!(
            wall_side(&body, (face, run), ring).unwrap(),
            RingSide::Out,
            "the ring vertex at azimuth {u} on the plane through height {h}"
        );
    }
    let ring = ring_at(&mut body, face, at(0.75, tilted(0.5, 0.75)), &[]);
    assert_eq!(
        wall_side(&body, (face, run), ring).unwrap(),
        RingSide::In,
        "the ring vertex inside the island"
    );
}

/// **A bystander level with a lens's two corners is placed by a path to a
/// point off the middle of its arcs** ([`OFF_THE_MIDDLE`]): the lens between
/// two tilted arcs, one the other's mirror in the height 0.5, as the opening
/// across a cross-drilled pipe stands to the hole. *Breaks if* only the
/// middles are asked: they are the arcs' highest and lowest points, so every
/// path to one from there runs along a tangent or through a corner.
#[test]
fn a_ring_vertex_level_with_a_lens_corners_reads_its_side() {
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.2), (0.0, 1.0), tol());
    let cyl = body.get_face(face).unwrap().surface;
    let bulge = TILT * 0.5_f64.cos();
    let island = ring_at(&mut body, face, at(-0.5, 0.5), &[]);
    let low = tilted_arc(&mut body, cyl, (0.5 + bulge, -TILT), (-0.5, 0.5));
    let lone = MevSite::Lone { r#loop: island };
    let there = body.mev(lone, at(0.5, 0.5), low, tol()).unwrap();
    let high = tilted_arc(&mut body, cyl, (0.5 - bulge, TILT), (-0.5, 0.5));
    let site = MefSite::Chords {
        he1: there.he_plus,
        he2: there.he_minus,
    };
    let made = body.mef(site, high, FaceSurface::Inherit, tol()).unwrap();
    for (u, want) in [(1.0, RingSide::Out), (0.0, RingSide::In)] {
        let ring = ring_at(&mut body, face, at(u, 0.5), &[]);
        let side = wall_side(&body, (face, made.face), ring).unwrap();
        assert_eq!(side, want, "the ring vertex at azimuth {u}");
    }
}

/// **A run along the seam twice reads through it.** A full-turn sheet's
/// whole boundary is the run (both rims, the seam once each way): a vertex on
/// the seam, or a hair inside the band either side of it, is on the run
/// between the rims and outside below or above them; one a little
/// either side of the seam, or opposite it, is inside, the paths
/// crossing the seam's two arcs alike.
#[test]
fn a_run_along_the_seam_twice_reads_through_it() {
    let tau = core::f64::consts::TAU;
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let oldf = cyl_wall_sheet(&mut body, frame, (0.0, tau), (-3.0, 2.0), tol());
    let newf = cyl_wall_sheet(&mut body, frame, (0.0, tau), (0.0, 1.0), tol());
    // Its loop on the side that it bounds (S10).
    set_sheet_sense(&mut body, newf, geom_brep::FaceSense::ALONG, tol());
    let hair = 0.5 * band().zero();
    for du in [-hair, 0.0, hair] {
        for (v, want) in [
            (0.5, RingSide::Unsaid),
            (-0.5, RingSide::Out),
            (1.5, RingSide::Out),
        ] {
            let ring = ring_at(&mut body, oldf, at(du, v), &[]);
            assert_eq!(
                wall_side(&body, (oldf, newf), ring).unwrap(),
                want,
                "the ring vertex at ({du:e}, {v})"
            );
        }
    }
    for u in [1e-3, tau - 1e-3, 0.5 * tau, 3.0] {
        let ring = ring_at(&mut body, oldf, at(u, 0.5), &[]);
        assert_eq!(
            wall_side(&body, (oldf, newf), ring).unwrap(),
            RingSide::In,
            "the ring vertex at ({u}, 0.5)"
        );
    }
}

/// **Random wall patches re-home as membership says** (a counterexample
/// search). A patch `[u0, u0 + w] × [v0, v1]` of the unit cylinder,
/// `w` a whole turn in a quarter of the draws and a hair to 0.5 short of
/// one in another quarter, is the run; each bystander is drawn anywhere, or
/// 1e-7 to 1e-1 off one of the patch's edges, and the oracle is its
/// azimuth modulo a turn and its height. A decided side wrong past
/// 1e-9, an undecided reading past 1e-3 of every edge, or an untyped
/// refusal fails.
#[test]
fn random_wall_patches_re_home_as_membership_says() {
    let tau = core::f64::consts::TAU;
    let mut rng = fuzz::start("chord_join::wall_ring_rows::wall_patches");
    let frame = CylFrame::canonical(1.0);
    let mut fails = Vec::new();
    for _ in 0..fuzz::scaled(60) {
        let u0 = rng.range(-4.0, 4.0);
        let w = match rng.below(4) {
            0 => tau,
            1 => tau - rng.log_uniform(1e-4, 0.5),
            _ => rng.range(0.05, tau),
        };
        let (v0, v1) = (rng.range(0.0, 0.4), rng.range(0.6, 1.5));
        let s0 = rng.range(-4.0, 4.0);
        let mut body = Body::<f64>::new();
        let oldf = cyl_wall_sheet(&mut body, frame, (s0, s0 + tau), (-3.0, 2.0), tol());
        let newf = cyl_wall_sheet(&mut body, frame, (u0, u0 + w), (v0, v1), tol());
        set_sheet_sense(&mut body, newf, geom_brep::FaceSense::ALONG, tol());
        for _ in 0..8 {
            let edge = |e: f64, rng: &mut Rng| {
                let off = rng.log_uniform(1e-7, 1e-1);
                if rng.below(2) == 0 { e + off } else { e - off }
            };
            let (u, v) = match rng.below(3) {
                0 => (rng.range(-4.0, 4.0), rng.range(-1.0, 2.0)),
                1 => {
                    let e = if rng.below(2) == 0 { u0 } else { u0 + w };
                    (edge(e, &mut rng), rng.range(v0 - 0.2, v1 + 0.2))
                }
                _ => {
                    let e = if rng.below(2) == 0 { v0 } else { v1 };
                    (rng.range(-4.0, 4.0), edge(e, &mut rng))
                }
            };
            let du = (u - u0).rem_euclid(tau);
            let margin = du
                .min(tau - du)
                .min((w - du).abs())
                .min((v - v0).abs())
                .min((v - v1).abs());
            let inside = (w >= tau || du < w) && v > v0 && v < v1;
            let ring = ring_at(&mut body, oldf, at(u, v), &[]);
            match wall_side(&body, (oldf, newf), ring) {
                Ok(s @ (RingSide::In | RingSide::Out))
                    if (s == RingSide::In) != inside && margin > 1e-9 =>
                {
                    fails.push(format!(
                        "({u}, {v}) in patch ({u0}, {w}, {v0}..{v1}): {s:?}"
                    ));
                }
                Ok(RingSide::Unsaid) if margin > 1e-3 => {
                    fails.push(format!(
                        "({u}, {v}) in patch ({u0}, {w}, {v0}..{v1}) undecided"
                    ));
                }
                Err(JoinError::Escalated { .. }) | Ok(_) => {}
                Err(e) => fails.push(format!("({u}, {v}): {e:?}")),
            }
        }
    }
    assert!(fails.is_empty(), "{fails:#?}; {}", fuzz::replay());
}

/// The certified spec of the spline `piece` of a cylinder × sphere
/// section, run forward or (`back`) from its end to its start, described
/// as the two surfaces' intersection.
fn section_spec(
    pair: geom_brep::SurfacePair,
    piece: geom::NurbsCurve3<f64>,
    back: bool,
) -> EdgeCurveSpec<f64> {
    let (t0, t1) = piece.domain();
    let (piece, t0, t1) = if back {
        (piece.reversed(), -t1, -t0)
    } else {
        (piece, t0, t1)
    };
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(piece));
    EdgeCurveSpec {
        description: geom_brep::EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(carrier.mid_point(t0, t1)),
        },
        carrier: geom_brep::StatedCurve::new(carrier),
        param_start: t0,
        param_end: t1,
    }
}

/// A point of the wall `|azimuth| < 1.2`, `|z| < 0.9` of the radius-0.5
/// cylinder about `z`, and whether it lies inside the ball (`centre`,
/// `big`): a clustered distance off the section loop `c`, or anywhere on
/// the wall; `None` where membership is within its rounding.
fn bystander(
    rng: &mut Rng,
    c: &geom_brep::CarriedComponent<f64>,
    (centre, big): (Point3<f64>, f64),
) -> Option<(Point3<f64>, bool)> {
    let r = 0.5;
    let (theta, z) = if rng.below(4) == 0 {
        (rng.range(-1.1, 1.1), rng.range(-0.85, 0.85))
    } else {
        let p = c.carrier().eval(rng.range(c.span().0, c.span().1));
        let off = rng.log_uniform(1e-5, 5e-2);
        let turn = rng.range(-core::f64::consts::PI, core::f64::consts::PI);
        (
            p.y.atan2(p.x) + turn.cos() * off / r,
            p.z + turn.sin() * off,
        )
    };
    let q = Point3::new(r * theta.cos(), r * theta.sin(), z);
    let margin = (q - centre).norm() - big;
    (margin.abs() > 1e-8).then_some((q, margin < 0.0))
}

/// The section loop a ball (`centre`, radius `big`) cuts the
/// radius-0.5 cylinder about `z` in, carried, and the cylinder's
/// frame.
fn carried_loop(centre: Point3<f64>, big: f64) -> (geom_brep::CarriedComponent<f64>, CylFrame) {
    let frame = CylFrame::canonical(0.5);
    let geom_brep::SectionRead::Built(section) = geom_brep::pair_section(
        &frame.surface(geom_core::Tol::witness()),
        &ball(centre, big),
        None,
        None::<geom_core::NoLane>,
        band(),
    )
    .unwrap() else {
        panic!("the value builds cylinder × sphere");
    };
    let carried = section
        .carry(Some(geom_brep::SsiLane::marched()), band())
        .unwrap();
    let [c] = carried.components() else {
        panic!("one loop for a ball crossing the wall short of its far side");
    };
    (c.clone(), frame)
}

/// The wall of [`carried_loop`]'s cylinder over `|azimuth| < 1.2`,
/// `|z| < 0.9`, holding a lone-vertex ring at each of `points` and the
/// loop `c` (the ball's, `sphere`) as a ring cut at `cuts` into spline
/// edges, each the certified intersection of the cylinder and the
/// sphere, its last piece the closing chord; after the chord's `mef`,
/// [`ChordJoiner::rehome_rings`]. Whether each point's ring moved to the
/// island.
fn spline_island_rehome(
    (c, frame): (&geom_brep::CarriedComponent<f64>, CylFrame),
    sphere: &geom::Surface<f64>,
    cuts: &[f64],
    points: &[Point3<f64>],
) -> Result<Vec<bool>, JoinError> {
    let net = c
        .carrier()
        .clamped_net(c.span())
        .expect("a fitted component's carrier is a spline")
        .expect("over its own span");
    // Walked with the ball on its left, as the join walls an island off.
    let mid = 0.5 * (c.span().0 + c.span().1);
    let (m, travel) = (c.carrier().eval(mid), c.carrier().deriv(mid));
    let left = Vec3::new(m.x, m.y, 0.0).cross(travel);
    let runs_back = left.dot(geom_brep::implicit_gradient(sphere, m)) > 0.0;
    let mut rest = (*net).clone();
    let mut cuts = cuts.to_vec();
    if runs_back {
        rest = rest.reversed();
        cuts = cuts.into_iter().rev().map(|u| -u).collect();
    }
    let mut pieces = Vec::new();
    for u in cuts {
        let (head, tail) = rest.split_at(u).unwrap();
        pieces.push(head);
        rest = tail;
    }
    pieces.push(rest);
    let n = pieces.len();
    let corners: Vec<Point3<f64>> = pieces.iter().map(|p| p.eval(p.domain().0)).collect();
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.2), (-0.9, 0.9), tol());
    let cyl = body.get_face(face).unwrap().surface;
    let rings: Vec<LoopKey> = points
        .iter()
        .map(|&q| ring_at(&mut body, face, q, &[]))
        .collect();
    let island = ring_at(&mut body, face, corners[0], &[]);
    let sph = body.add_surface(sphere.clone());
    let pair = geom_brep::SurfacePair::new(cyl, sph);
    let mut tip: Option<crate::construction::MevCreated> = None;
    let mut first = None;
    for (k, piece) in pieces.iter().take(n - 1).enumerate() {
        let site = match &tip {
            None => MevSite::Lone { r#loop: island },
            Some(h) => MevSite::Fan {
                he1: h.he_minus,
                he2: h.he_minus,
            },
        };
        let made = body
            .mev(
                site,
                corners[k + 1],
                section_spec(pair, piece.clone(), false),
                tol(),
            )
            .unwrap();
        first.get_or_insert(made.he_plus);
        tip = Some(made);
    }
    let last = tip.unwrap().he_plus;
    let after = body.get_half_edge(last).unwrap().next;
    // The chord runs from the run's first vertex to its last.
    let made = body
        .mef(
            MefSite::Chords {
                he1: first.unwrap(),
                he2: after,
            },
            section_spec(pair, pieces[n - 1].clone(), true),
            FaceSurface::Shared {
                key: cyl,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
    let remainder = body.get_half_edge(after).unwrap().parent_loop;
    ChordJoiner::new(band()).rehome_rings(
        &mut body,
        (face, remainder),
        made.face,
        &super::StillToJoin::none(),
        tol(),
    )?;
    Ok(rings
        .into_iter()
        .map(|ring| body.get_loop(ring).unwrap().face == made.face)
        .collect())
}

/// The sphere of the ball about `centre` of radius `big`.
fn ball(centre: Point3<f64>, big: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(big, geom_core::Tol::witness()),
    }
}

/// **A spline-bounded wall island decides its bystanders** (a fixed
/// witness): the loop of the ball of radius 0.3 centred on the wall at
/// azimuth 0, cut at the middle of its span into two spline edges, sends
/// the bystanders at the ball's centre and at `(0.2, 0.1)` (azimuth,
/// height) to the island and keeps those at `(−0.9, 0.5)` and
/// `(0.3, 0.5)`, at every ε row.
#[test]
fn a_spline_bounded_wall_island_decides_its_bystanders() {
    let (centre, big) = (Point3::new(0.5, 0.0, 0.0), 0.3);
    let (c, frame) = carried_loop(centre, big);
    let on = |u: f64, z: f64| Point3::new(0.5 * u.cos(), 0.5 * u.sin(), z);
    let points = [on(0.0, 0.0), on(0.2, 0.1), on(-0.9, 0.5), on(0.3, 0.5)];
    let mid = 0.5 * (c.span().0 + c.span().1);
    let moved = spline_island_rehome((&c, frame), &ball(centre, big), &[mid], &points).unwrap();
    assert_eq!(moved, [true, true, false, false], "each bystander's face");
}

/// The unit wall `[−1.2, 1.2] × [0, 1]` holding a ring at each of `points`,
/// and a piece of no width: a strut up the ruling at azimuth 0 from height 0.2
/// to 0.8, and a chord straight back down it. Returns the body, the wall, the
/// piece's face and the rings.
fn sliver_beside<T: Decide + crate::props::AtRestPolicy, const N: usize>(
    points: [Point3<T>; N],
) -> (Body<T>, FaceKey, FaceKey, [LoopKey; N]) {
    let mut body = Body::<T>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.2), (0.0, 1.0), tol());
    let rings = points.map(|p| ring_at(&mut body, face, p, &[]));
    let [foot, top] = [0.2, 0.8].map(|v| at(0.0, v).map(T::from_f64));
    let strut = ring_at(&mut body, face, foot, &[top]);
    let LoopBoundary::Cycle { first } = body.get_loop(strut).unwrap().boundary else {
        panic!("a strut is a cycle");
    };
    let back = body.get_half_edge(first).unwrap().next;
    let site = MefSite::Chords {
        he1: first,
        he2: back,
    };
    let sliver = body.mef_chord(site, tol()).unwrap().face;
    (body, face, sliver, rings)
}

/// **A piece whose edges run back along one another holds no ring**
/// ([`LoopLegs`]). A ring clear of it stays, and one on it is not decided.
/// Where the piece that was left is as thin, either may be the sliver, and
/// the ring is tied between them. *Breaks if* only the paths to its edges are asked: each
/// edge lies on the other.
#[test]
fn a_piece_that_runs_back_along_itself_holds_no_ring() {
    let (body, face, sliver, [clear, on]) = sliver_beside([at(0.8, 0.5), at(0.0, 0.5)]);
    let side = |oldf, ring| wall_side(&body, (oldf, sliver), ring).unwrap();
    assert_eq!(side(face, clear), RingSide::Out);
    assert_eq!(side(face, on), RingSide::Unsaid);
    assert_eq!(side(sliver, clear), RingSide::Tied);
    assert_eq!(side(sliver, on), RingSide::Unsaid);
}

/// **A tied ring stays tied where a division shows no area, and refuses when
/// the joins are done** ([`ChordJoiner::settle_ties`]): both pieces are slivers.
#[test]
fn a_ring_no_division_unties_refuses() {
    let (body, face, sliver, [ring]) = sliver_beside([at(0.8, 0.5)]);
    let mut joiner = ChordJoiner::new(band());
    joiner.tie(ring, vec![face, sliver]);
    joiner.settle_ties(&body, (sliver, sliver)).unwrap();
    assert_eq!(body.get_loop(ring).unwrap().face, face, "it is not moved");
    assert!(matches!(
        joiner.finish(&body),
        Err(JoinError::RingHomingAmbiguous { ring: named }) if named == ring
    ));
}

/// **A face bounded by one edge up and back is all round it, and no piece of
/// no width** ([`LoopLegs::sliver_width`]), as a whole ball's is by its seam:
/// here a wall's strut, its ring made a face's outline. The same strut closed
/// by a copy of itself walls off a piece between two edges, which is one.
/// *Breaks if* two halves of one edge are read as two edges on one curve.
#[test]
fn an_edge_up_and_back_alone_bounds_no_sliver() {
    let mut body = Body::<f64>::new();
    let frame = CylFrame::canonical(1.0);
    let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.2), (0.0, 1.0), tol());
    let strut = ring_at(&mut body, face, at(0.0, 0.2), &[at(0.0, 0.8)]);
    let all_round = body.mfkrh_piece_minting(strut, tol()).unwrap().face;
    let width = |body: &Body<f64>, f| LoopLegs::of(body, f).unwrap().sliver_width(band());
    assert_eq!(width(&body, all_round), Ok(None), "one edge, both sides");
    let (body, _, sliver, []) = sliver_beside::<f64, 0>([]);
    assert!(matches!(width(&body, sliver), Ok(Some(_))), "two edges");
}

/// **A path read in the escalation band leaves the side to the width**: the
/// ring stands past the end of a piece of no width, an in-band hair off its
/// line. *Breaks if* a ladder stops at its first undecided reading.
#[test]
fn a_path_in_band_hands_the_side_to_the_width() {
    let hair = (band().zero() * band().escalate()).sqrt();
    let (body, face, sliver, [ring]) = sliver_beside([at(hair, 0.95)]);
    let paths = side_by_paths(&body, sliver, &loop_points(&body, ring).unwrap(), band());
    assert!(matches!(paths, Ok(Err(PathRefusal::Band(_)))), "in band");
    assert_eq!(
        wall_side(&body, (face, sliver), ring).unwrap(),
        RingSide::Out
    );
}

/// **A ring a cut leaves on neither side refuses**
/// ([`ChordJoiner::home_after_cut`]): the wall cut beside its own side, along
/// that ruling, with a strut standing on it. One clear of the cut stays.
/// *Breaks if* a ring no reading places is left where it was.
#[test]
fn a_ring_on_the_line_of_a_cut_refuses() {
    for (u, on) in [(0.5, false), (1.2, true)] {
        let mut body = Body::<f64>::new();
        let frame = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, frame, (-1.2, 1.2), (0.0, 1.0), tol());
        let ring = ring_at(&mut body, face, at(u, 0.3), &[at(u, 0.7)]);
        let outer = body.get_face(face).unwrap().outer;
        let from = |p| {
            let corner = vertex_at(&body, p);
            let starts = |&he: &HalfEdgeKey| body.get_half_edge(he).unwrap().start == corner;
            let halves = body.loop_halves(outer).unwrap();
            halves.into_iter().find(starts).unwrap()
        };
        let site = MefSite::Chords {
            he1: from(at(1.2, 0.0)),
            he2: from(at(1.2, 1.0)),
        };
        let cut = body.mef_chord(site, tol()).unwrap();
        let minted = (cut.face, cut.edge);
        let homed = ChordJoiner::home_after_cut(&mut body, face, minted, band(), tol());
        if on {
            assert!(
                matches!(homed, Err(JoinError::RingHomingAmbiguous { ring: named }) if named == ring),
                "{homed:?}"
            );
        } else {
            assert_eq!(homed.unwrap(), cut.face);
            assert_eq!(body.get_loop(ring).unwrap().face, face);
        }
    }
}

/// **An island bounded by spline edges re-homes its bystanders as
/// membership in the ball says** (a counterexample search: every sampled
/// bystander, the side the ball gives or a typed refusal). The wall of
/// the radius-0.5 cylinder about `z` over `|azimuth| < 1.2`, `|z| < 0.9`,
/// holds a ring: the loop a ball crossing it cuts, in one to three
/// cuts' pieces, each the certified intersection of the cylinder and the
/// sphere, its last piece the closing chord. After the chord's `mef`,
/// each bystander ring — a lone vertex a clustered distance off the loop,
/// or anywhere on the wall — moves to the island where it lies in the
/// ball and stays where it does not.
#[test]
fn a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says() {
    let mut rng = fuzz::start("chord_join::wall_ring_rows::spline_island");
    let poses = [
        (Point3::new(0.5, 0.0, 0.0), 0.3),
        (Point3::new(0.35, 0.0, 0.1), 0.3),
        (Point3::new(0.7, 0.1, -0.2), 0.3),
    ];
    let (mut asked, mut refused, mut failures) = (0usize, 0usize, Vec::new());
    for (centre, big) in poses {
        let (c, frame) = carried_loop(centre, big);
        for _ in 0..fuzz::scaled(1) {
            let (lo, hi) = c.span();
            let mut cuts: Vec<f64> = (0..=rng.below(3))
                .map(|_| rng.range(lo + 0.05 * (hi - lo), hi - 0.05 * (hi - lo)))
                .collect();
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|a, b| (*a - *b).abs() < 0.05 * (hi - lo));
            let drawn: Vec<(Point3<f64>, bool)> = (0..4)
                .filter_map(|_| bystander(&mut rng, &c, (centre, big)))
                .collect();
            let points: Vec<Point3<f64>> = drawn.iter().map(|&(q, _)| q).collect();
            asked += drawn.len();
            match spline_island_rehome((&c, frame), &ball(centre, big), &cuts, &points) {
                Err(JoinError::Escalated { .. }) => refused += drawn.len(),
                Err(e) => failures.push(format!("centre {centre:?}, cuts {cuts:?}: {e:?}")),
                Ok(moved) => {
                    for ((q, inside), moved) in drawn.into_iter().zip(moved) {
                        if moved != inside {
                            failures.push(format!(
                                "centre {centre:?}, cuts {cuts:?}: {q:?} in the ball {inside}, \
                                 moved {moved}"
                            ));
                        }
                    }
                }
            }
        }
    }
    println!("[fuzz] spline island: {asked} bystanders, {refused} escalated");
    assert!(
        failures.is_empty(),
        "asked {asked}, escalated {refused}: {:?}; {}",
        &failures[..failures.len().min(10)],
        fuzz::replay()
    );
}

/// **A cylinder island closed by a ruling winds without a chart**
/// ([`path_island_winding`]): the run round the island
/// `[0.5, 1] × [0.3, 0.7]` less its ruling at 0.5, closed by that
/// ruling as a carried chord closes it (a `Line` carrier, no spline
/// arc), winds counterclockwise about the outward normal on a wall whose
/// sense is outward and clockwise on the reversed wall, the ruling read
/// up the wall or down it; the run that leaves the island the other way
/// round winds the other way.
#[test]
fn a_cylinder_island_closed_by_a_ruling_winds_by_a_path() {
    for sense in [true, false] {
        for reverse in [false, true] {
            let mut body = Body::<f64>::new();
            let face = cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(1.0),
                (0.2, 1.4),
                (0.0, 1.0),
                tol(),
            );
            if !sense {
                let s = body.get_face(face).unwrap().sense;
                body.set_face_sense(face, !s).unwrap();
            }
            let outward = body.get_face(face).unwrap().sense;
            let cyl = body.get_face(face).unwrap().surface;
            // CCW in (u, v), whose ∂u × ∂v is the radial: the island
            // lies on the run's left about the radial.
            let mut corners = vec![at(0.5, 0.3), at(1.0, 0.3), at(1.0, 0.7), at(0.5, 0.7)];
            if reverse {
                corners = vec![at(0.5, 0.7), at(1.0, 0.7), at(1.0, 0.3), at(0.5, 0.3)];
            }
            let island = ring_at(&mut body, face, corners[0], &[]);
            let (v0, v1) = if reverse { (0.7, 0.3) } else { (0.3, 0.7) };
            let first = rim_arc(&mut body, cyl, v0, (0.5, 1.0));
            let e0 = body
                .mev(MevSite::Lone { r#loop: island }, corners[1], first, tol())
                .unwrap();
            let fan = |he| MevSite::Fan { he1: he, he2: he };
            let e1 = body.mev_line(fan(e0.he_minus), corners[2], tol()).unwrap();
            let last = rim_arc(&mut body, cyl, v1, (1.0, 0.5));
            let e2 = body.mev(fan(e1.he_minus), corners[3], last, tol()).unwrap();
            let run = (e0.he_plus, e2.he_plus);
            let radial_ccw = !reverse;
            let want = if radial_ccw == outward.same_sense() {
                Sign::Positive
            } else {
                Sign::Negative
            };
            let spec = EdgeCurveSpec::line_between(corners[3], corners[0]);
            let got = path_island_winding(&body, face, run, Some(&spec), band())
                .unwrap()
                .unwrap();
            assert_eq!(got, want, "sense {sense}, reverse {reverse}");
        }
    }
}

/// The vertex of `body` at `p`.
fn vertex_at(body: &Body<f64>, p: Point3<f64>) -> VertexKey {
    let near: Vec<VertexKey> = body
        .vertices()
        .filter(|&(k, _)| (body.resolve_vertex_point(k, Proven) - p).norm() < 1e-12)
        .map(|(k, _)| k)
        .collect();
    assert_eq!(near.len(), 1, "one vertex at {p:?}");
    near[0]
}

/// [`carried_chord_spec`] of the closed-form `component` on the unit
/// wall `[0.1, 6.0] × [0, 1]`, from a vertex at `from` to one at `to`,
/// leaving along `dir`, against `partner`.
fn closed_form_chord(
    component: geom_brep::CarriedComponent<f64>,
    partner: geom::Surface<f64>,
    ends: (Point3<f64>, Point3<f64>),
    dir: Vec3<f64>,
) -> (Result<SectionChord<f64>, JoinError>, geom_brep::SurfacePair) {
    node_chord(component, partner, Vec::new(), ends, dir)
}

/// [`closed_form_chord`] on a section listing `nodes`.
fn node_chord(
    component: geom_brep::CarriedComponent<f64>,
    partner: geom::Surface<f64>,
    nodes: Vec<geom_brep::SectionNode<f64>>,
    (from, to): (Point3<f64>, Point3<f64>),
    dir: Vec3<f64>,
) -> (Result<SectionChord<f64>, JoinError>, geom_brep::SurfacePair) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(
        &mut body,
        CylFrame::canonical(1.0),
        (0.1, 6.0),
        (0.0, 1.0),
        tol(),
    );
    let own = body.get_face(face).unwrap().surface;
    ring_at(&mut body, face, from, &[to]);
    let (u1, u2) = (vertex_at(&body, from), vertex_at(&body, to));
    let mut ctx = CarriedCtx {
        component,
        partner: crate::SurfaceSlot::plain(partner).unwrap(),
        partner_key: None,
        // The unit wall's radius, the scale its sections turn on.
        lever: geom_core::Lever::curvature_radius(1.0),
        nodes,
        joints: geom_brep::EndJoints::none(),
    };
    let leave = Departure {
        dir,
        datum: Datum::Germ,
    };
    let got = carried_chord_spec(&mut body, band(), face, &mut ctx, (u1, u2), leave);
    let partner = ctx.partner_key.unwrap_or(own);
    (got, geom_brep::SurfacePair::new(own, partner))
}

/// A closed-form component on `carrier` over `span`.
fn closed_form(
    carrier: geom::Curve3<f64>,
    span: (f64, f64),
    shape: geom_brep::ComponentShape,
) -> geom_brep::CarriedComponent<f64> {
    geom_brep::CarriedComponent::uncertified(carrier, span, shape)
}

/// The chord's carrier runs from `from` at its start parameter to `to`
/// at its end, forward in parameter, with no spline arc, described as
/// `described`, the divided face's surface against the partner's copy.
fn runs_between(
    chord: &SectionChord<f64>,
    described: geom_brep::SurfacePair,
    (from, to): (Point3<f64>, Point3<f64>),
    what: &str,
) {
    let spec = &chord.spec;
    assert!(
        spec.param_start < spec.param_end,
        "{what}: forward in parameter"
    );
    assert!(
        (spec.carrier.eval(spec.param_start) - from).norm() < 1e-12,
        "{what}: starts at its start"
    );
    assert!(
        (spec.carrier.eval(spec.param_end) - to).norm() < 1e-12,
        "{what}: ends at its end"
    );
    assert!(
        chord.arc.is_none() && chord.ends.is_none(),
        "{what}: a closed form's own evidence"
    );
    let geom_brep::EdgeDescriptionSpec::Intersection { pair, .. } = &spec.description else {
        panic!("{what}: an intersection, not {:?}", spec.description);
    };
    assert_eq!(
        *pair, described,
        "{what}: the divided face's surface against the partner's copy"
    );
}

/// **A carried chord on a ruling runs the ruling, back where it leaves
/// back**: a parallel pair's ruling at azimuth 0.8, cut by the region
/// to heights `[0.1, 0.9]`, chorded from height 0.3 up to 0.7 is the
/// line itself over `[0.3, 0.7]`, and from 0.7 down to 0.3 the line run
/// back (`−ẑ`) over `[−0.7, −0.3]`. A chord leaving down from 0.3
/// toward 0.7 would run away from its end, and refuses.
#[test]
fn a_carried_ruling_chord_runs_back_where_it_leaves_back() {
    let line = geom::Curve3::line(at(0.8, 0.0), geom_core::UnitVec3::exact_z());
    let open = geom_brep::ComponentShape::Open {
        ends: geom_brep::ComponentEnds::cut(),
    };
    // A parallel wall of radius 0.8 holding the ruling: its axis 0.8
    // along `x` from the ruling.
    let partner = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            at(0.8, 0.0) + Vec3::new(0.8, 0.0, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
    };
    assert!(
        geom_brep::implicit_residual(&partner, at(0.8, 0.5)).abs() < 1e-12,
        "the partner wall holds the ruling"
    );
    let (lo, hi) = (at(0.8, 0.3), at(0.8, 0.7));
    for (what, ends, dir, back) in [
        ("up", (lo, hi), Vec3::unit_z(), false),
        ("down", (hi, lo), -Vec3::unit_z(), true),
    ] {
        let comp = closed_form(line.clone(), (0.1, 0.9), open);
        let (got, described) = closed_form_chord(comp, partner.clone(), ends, dir);
        let chord = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        runs_between(&chord, described, ends, what);
        let geom::Curve3::Line(geom::Line { dir: d, .. }) = *chord.spec.carrier else {
            panic!("{what}: a line");
        };
        assert_eq!(
            d.get().z < 0.0,
            back,
            "{what}: run back where it leaves back"
        );
    }
    let comp = closed_form(line, (0.1, 0.9), open);
    let (got, _) = closed_form_chord(comp, partner, (lo, hi), -Vec3::unit_z());
    assert!(
        matches!(got, Err(JoinError::SectionInvariant { .. })),
        "a chord leaving away from its end refuses: {:?}",
        got.err()
    );
}

/// **A carried chord on a closed circle runs the circle, back where it
/// leaves back, in the turn its seat starts**: the unit circle at
/// height 0.5 (a coaxial ball's), seated at angle 3 (its span
/// `[3, 3 + τ]`). From angle 4 forward to angle 0.5 it is the circle
/// over `[4, 0.5 + τ]`, the end's foot read in the seat's turn, not at
/// 0.5; from 0.5 back to 4 it is the circle run back over
/// `[−0.5 − τ, −4]`; from angle 1 back to 0.6, the circle run back over
/// `[−1 − τ, −0.6 − τ]`; and from angle 2.5, just before the seat,
/// whose foot the carrier reads at 2.5 and the turn at `2.5 + τ`, back to
/// 1, over `[−2.5 − τ, −1 − τ]`.
#[test]
fn a_carried_circle_chord_runs_back_where_it_leaves_back() {
    use core::f64::consts::TAU;
    let circle = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let partner = geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.25_f64.sqrt(), geom_core::Tol::witness()),
    };
    let tangent = |u: f64| Vec3::new(-u.sin(), u.cos(), 0.0);
    for (what, (a, b), dir, want) in [
        (
            "forward round the seat's turn",
            (4.0, 0.5),
            tangent(4.0),
            (4.0, 0.5 + TAU),
        ),
        (
            "back round it",
            (0.5, 4.0),
            -tangent(0.5),
            (-0.5 - TAU, -4.0),
        ),
        (
            "back within it",
            (1.0, 0.6),
            -tangent(1.0),
            (-1.0 - TAU, -0.6 - TAU),
        ),
        (
            "back from just before the seat",
            (2.5, 1.0),
            -tangent(2.5),
            (-2.5 - TAU, -1.0 - TAU),
        ),
    ] {
        let comp = closed_form(
            circle.clone(),
            (3.0, 3.0 + TAU),
            geom_brep::ComponentShape::Loop,
        );
        let ends = (at(a, 0.5), at(b, 0.5));
        let (got, described) = closed_form_chord(comp, partner.clone(), ends, dir);
        let chord = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        runs_between(&chord, described, ends, what);
        let (t0, t1) = (chord.spec.param_start, chord.spec.param_end);
        assert!(
            (t0 - want.0).abs() < 1e-12 && (t1 - want.1).abs() < 1e-12,
            "{what}: over [{t0}, {t1}], not {want:?}"
        );
    }
}

/// **A site off the carrier by more than the band is still at the seat
/// where its foot is the seat.** The unit circle at height 0.5, seated at
/// angle 3, a site above the seat by more than the band, and the component
/// padded by twice that. The chord from angle 4 forward to that site ends at the
/// span's far end `3 + τ`, and the one leaving it forward to angle 4 starts
/// at 3. Red against a seat read by the site's point: the first then ends
/// at 3, runs back, and refuses as a section invariant.
#[test]
fn a_site_off_the_carrier_is_at_the_seat_its_foot_is() {
    use core::f64::consts::TAU;
    let circle = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let partner = geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.25_f64.sqrt(), geom_core::Tol::witness()),
    };
    let off = f64::max(5.0e-6, 2.0 * band().escalate());
    let (seat, far) = (at(3.0, 0.5 + off), at(4.0, 0.5));
    let tangent = |u: f64| Vec3::new(-u.sin(), u.cos(), 0.0);
    for (what, ends, dir, want) in [
        ("to the seat", (far, seat), tangent(4.0), (4.0, 3.0 + TAU)),
        ("from the seat", (seat, far), tangent(3.0), (3.0, 4.0)),
    ] {
        let mut comp = closed_form(
            circle.clone(),
            (3.0, 3.0 + TAU),
            geom_brep::ComponentShape::Loop,
        );
        comp.pad = 2.0 * off;
        let (got, _) = closed_form_chord(comp, partner.clone(), ends, dir);
        let chord = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        let (t0, t1) = (chord.spec.param_start, chord.spec.param_end);
        assert!(
            (t0 - want.0).abs() < 1e-12 && (t1 - want.1).abs() < 1e-12,
            "{what}: over [{t0}, {t1}], not {want:?}"
        );
    }
}

/// **A carried chord on an arc between nodes starts at its node's span
/// end and runs the way that end leaves** (C5): the unit wall cut by the
/// plane through `(0, 0, 0.5)` tilted 0.3 about `x`, whose ellipse's arc
/// over `(π/2, 3π/2)` ends at two nodes. From the node at `3π/2`, which
/// a positional foot reads at `−π/2`, off the span, to the site at `π`,
/// it is the ellipse run back over `[−3π/2, −π]`, the way the span's last
/// end leaves, whatever the germ's direction says; from the node at
/// `π/2` forward to `π`, over `[π/2, π]`; and from the site at `π` on to
/// the node at `3π/2`, over `[π, 3π/2]`.
#[test]
fn a_carried_ellipse_chord_starts_at_its_nodes_span_end() {
    use core::f64::consts::{FRAC_PI_2, PI};
    let tilt = 0.3_f64;
    let center = Point3::new(0.0, 0.0, 0.5);
    let normal = Vec3::new(0.0, tilt.sin(), tilt.cos());
    let ellipse = geom::Curve3::ellipse(
        center,
        normal,
        geom_core::Size::fixture(1.0),
        geom_core::Size::fixture(1.0 / tilt.cos()),
        Vec3::unit_x(),
    )
    .unwrap();
    let partner = geom::Surface::Plane {
        frame: geom::Frame::new(center, normal, Vec3::unit_x()),
    };
    let span = (FRAC_PI_2, FRAC_PI_2 + PI);
    let node_at = |t: f64| geom_brep::SectionNode {
        point: ellipse.eval(t),
        normal: Vec3::new(t.cos(), t.sin(), 0.0),
        lines: [ellipse.deriv(t).normalize(), Vec3::unit_z()],
        above: Some(geom_brep::PairSide::First),
    };
    let nodes = vec![node_at(span.0), node_at(span.1)];
    let end = |node, sense| {
        Some(geom_brep::NodeEnd {
            node,
            line: geom_brep::NodeLine::First,
            sense,
        })
    };
    let open = geom_brep::ComponentShape::Open {
        ends: geom_brep::ComponentEnds {
            nodes: geom_brep::NodeEnds {
                start: end(0, geom_brep::RaySense::Along),
                end: end(1, geom_brep::RaySense::Against),
            },
            ..geom_brep::ComponentEnds::default()
        },
    };
    let tangent = |t: f64| ellipse.deriv(t).normalize();
    let site = ellipse.eval(PI);
    for (what, ends, dir, want) in [
        (
            "back from the node at 3π/2",
            (nodes[1].point, site),
            // The germ's own direction is the end's ray; the chord does
            // not read it at a node.
            tangent(PI),
            (-1.5 * PI, -PI),
        ),
        (
            "forward from the node at π/2",
            (nodes[0].point, site),
            -tangent(PI),
            (FRAC_PI_2, PI),
        ),
        (
            "on from π to the node at 3π/2",
            (site, nodes[1].point),
            tangent(PI),
            (PI, 1.5 * PI),
        ),
    ] {
        let comp = closed_form(ellipse.clone(), span, open);
        let (got, described) = node_chord(comp, partner.clone(), nodes.clone(), ends, dir);
        let chord = got.unwrap_or_else(|e| panic!("{what}: {e:?}"));
        runs_between(&chord, described, ends, what);
        let (t0, t1) = (chord.spec.param_start, chord.spec.param_end);
        assert!(
            (t0 - want.0).abs() < 1e-12 && (t1 - want.1).abs() < 1e-12,
            "{what}: over [{t0}, {t1}], not {want:?}"
        );
    }
}

/// **A carried chord whose spline component cannot be walked refuses on
/// the limit**: a component on a spline whose control points coincide,
/// a quarter turn from the chord's ends, has no speed bound to walk its
/// pieces by, so placing the chord's start on it refuses
/// `SectionUnwalked`, never a section invariant.
#[test]
fn a_carried_chord_on_an_unwalkable_spline_refuses_unwalked() {
    let still = at(3.0, 0.5);
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![still, still],
        vec![1.0; 2],
    )
    .unwrap();
    let mut component = geom_brep::CarriedComponent::uncertified(
        geom::Curve3::Nurbs(std::sync::Arc::new(net)),
        (0.0, 1.0),
        geom_brep::ComponentShape::Loop,
    );
    component.witness = still;
    let partner = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(1.6, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
    };
    let ends = (at(0.8, 0.3), at(0.8, 0.7));
    let (got, _) = closed_form_chord(component, partner, ends, Vec3::unit_z());
    assert!(
        matches!(
            got,
            Err(JoinError::SectionUnwalked(
                geom::PieceWalkRefusal::Unbounded
            ))
        ),
        "a spline component with no speed bound refuses as a limit: {:?}",
        got.err()
    );
}

/// **A fitted component's chord is its curve and a span, and reads its
/// certificate**: the unit wall against a ball on it, whose section is one
/// marched loop, and against an oblique cylinder, whose section a region
/// cuts to one marched arc, open at both ends. A chord
/// between two sites of either is the component's own carrier over the
/// sites' parameters, and where it leaves backward that carrier run back
/// over them negated; the certificate it hands the edge door covers it in
/// both senses, whichever operand names the pair first, and covers no
/// piece past the component's span. Red under a chord cut to its own net,
/// whose carrier no certificate of the component covers.
#[test]
fn a_fitted_components_chord_is_its_curve_and_reads_its_certificate() {
    let wall = CylFrame::canonical(1.0).surface(geom_core::Tol::witness());
    let on = at(0.8, 0.5);
    // An axis half a radian off the wall's, its wall crossing the unit
    // one's at `on` halfway between tangent and square.
    let (radial, along) = (
        Vec3::new(0.8_f64.cos(), 0.8_f64.sin(), 0.0),
        Vec3::new(-(0.8_f64.sin()), 0.8_f64.cos(), 0.0),
    );
    let (sin, cos) = 0.5_f64.sin_cos();
    let axis = Vec3::unit_z() * cos + along * sin;
    let out = (radial + along * cos - Vec3::unit_z() * sin).normalize();
    let oblique = geom::Surface::Cylinder {
        frame: geom::Frame::new(on - out * 0.8, axis, out),
        radius: geom::Radius::fixture(0.8, geom_core::Tol::witness()),
    };
    for (what, partner, region) in [
        ("a loop", ball(on, 0.3), None),
        (
            "an open arc",
            oblique,
            Some(geom_brep::ExtentBall::fixture(on, 0.3)),
        ),
    ] {
        let geom_brep::SectionRead::Built(section) =
            geom_brep::pair_section(&wall, &partner, region, None::<geom_core::NoLane>, band())
                .unwrap()
        else {
            panic!("{what}: the value builds the pair");
        };
        let carried = section
            .carry(Some(geom_brep::SsiLane::marched()), band())
            .unwrap();
        let [c] = carried.components() else {
            panic!("{what}: one component");
        };
        assert_eq!(c.closed(), region.is_none(), "{what}");
        let (lo, hi) = c.span();
        let site = |share: f64| lo + share * (hi - lo);
        let (a, b) = (site(0.3), site(0.6));
        for (from, to) in [(a, b), (b, a)] {
            let back = to < from;
            let sense = if back { -1.0 } else { 1.0 };
            let (got, _) = closed_form_chord(
                c.clone(),
                partner.clone(),
                (c.carrier().eval(from), c.carrier().eval(to)),
                c.carrier().deriv(from) * sense,
            );
            let chord = got.unwrap_or_else(|e| panic!("{what}, back {back}: {e:?}"));
            let spec = &chord.spec;
            let own = if back {
                c.carrier().reversed()
            } else {
                c.carrier().clone()
            };
            assert!(
                spec.carrier.same_content(&own),
                "{what}, back {back}: the component's own carrier"
            );
            assert!(chord.arc.is_some(), "{what}: with its spline arc");
            let Some(geom_brep::Kept::Component(kept)) = &chord.kept else {
                panic!("{what}: the component's certificate, not {:?}", chord.kept);
            };
            let params = (spec.param_start, spec.param_end);
            for pair in [[&wall, &partner], [&partner, &wall]] {
                assert!(
                    kept.covers(&spec.carrier, params, pair, band()),
                    "{what}, back {back}: the chord is covered"
                );
            }
            if region.is_some() {
                let past = (params.0, params.0 + 1.01 * (hi - lo));
                assert!(
                    !kept.covers(&spec.carrier, past, [&wall, &partner], band()),
                    "{what}, back {back}: nothing past the component"
                );
            }
        }
    }
}

/// **The point that a carried segment not yet joined is asked for is one of the
/// chord that its own join makes** ([`point_inside`]), whichever site that join
/// starts the chord at, and whichever of the loop's two arcs the germs name.
///
/// Red where the point is the chord's between the sites, or the other arc's.
#[test]
fn a_point_inside_a_carried_segment_is_on_the_chord_its_join_makes() {
    use core::f64::consts::TAU;
    let circle = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    );
    let partner = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    };
    let (a, b) = (3.5, 5.0);
    let along = |t: f64| Vec3::new(-t.sin(), t.cos(), 0.0);
    // The seat is the first site, as it is one of a loop's sites.
    let comp = || {
        closed_form(
            circle.clone(),
            (a, a + TAU),
            geom_brep::ComponentShape::Loop,
        )
    };
    for turn in [b - a, b - a - TAU] {
        let way = turn.signum();
        let ends = (at(a, 0.5), at(b, 0.5));
        let mut body = Body::<f64>::new();
        let wall = CylFrame::canonical(1.0);
        let face = cyl_wall_sheet(&mut body, wall, (0.1, 6.0), (0.0, 1.0), tol());
        ring_at(&mut body, face, ends.0, &[ends.1]);
        let half = |p| {
            let v = vertex_at(&body, p);
            let mut halves = body.half_edges();
            halves.find(|(_, half)| half.start == v).unwrap().0
        };
        let halves = [half(ends.0), half(ends.1)];
        let leave = Leave {
            at: [(halves[0], along(a) * way), (halves[1], along(b) * -way)],
            datum: Datum::Germ,
        };
        let lever = geom_core::Lever::curvature_radius(1.0);
        for (asked, share) in [
            (InsideAsked::OtherMiddles, 0.5),
            (
                InsideAsked::PastTheMiddle,
                f64::from(PAST_THE_MIDDLE) / 100.0,
            ),
        ] {
            let comp = comp();
            let read = OnCarried {
                component: &comp,
                nodes: &[],
                joints: &geom_brep::EndJoints::none(),
                lever,
            };
            let early = point_inside(&body, band(), asked, halves, read, leave).unwrap();
            let exact = at(a + turn * share, 0.5);
            assert!(early.distance(exact) < 1e-12, "{turn}: {early:?} {exact:?}");
            for (ends, dir, share) in [
                (ends, along(a) * way, share),
                ((ends.1, ends.0), along(b) * -way, 1.0 - share),
            ] {
                let (got, _) = closed_form_chord(comp.clone(), partner.clone(), ends, dir);
                let spec = got.unwrap_or_else(|e| panic!("{turn}: {e:?}")).spec;
                let (t0, t1) = (spec.param_start, spec.param_end);
                let made = spec.carrier.eval(t0 + (t1 - t0) * share);
                assert!(early.distance(made) < 1e-12, "{turn}: {early:?} {made:?}");
            }
        }
    }
}

/// **The record holds a ring's side and no path to it, and over a box the side
/// that every member reads**: a ring beside a piece of no width, `u` round from
/// it, where the piece that was left has width and where it has none. A box on
/// one side of the piece's line records what each member does, which is one
/// answer. *Breaks if* a box says that no side is said where a member has one:
/// from the line to clear of it, something is left open.
#[test]
fn a_rings_side_is_all_that_its_record_holds() {
    fn read<T: Decide + geom_brep::ScalarLanes + crate::props::AtRestPolicy>(
        u: T,
        thin: bool,
    ) -> (Option<RingSide>, Vec<String>, usize) {
        let p = Point3::new(u.cos(), u.sin(), T::from_f64(0.5));
        let (body, face, sliver, [ring]) = sliver_beside([p]);
        let oldf = if thin { sliver } else { face };
        let bracket = geom_core::k_stats::Bracket::open();
        let side = path_ring_side(&body, (oldf, sliver), ring, band());
        let log = bracket.finish();
        let said = |v: &geom_core::k_stats::Verdict| format!("{} {:?}", v.predicate, v.sign);
        let said = log.verdicts.iter().map(said).collect();
        (side.ok(), said, log.escalations.len())
    }
    let boxed = |lo: f64, hi: f64, thin| {
        use geom_core::sym::{ParamSymbol, Sym, SymBudget, with_session};
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        with_session(budget, || {
            let u = ParamSymbol::new(test_utils::symbol_id("ring_round"));
            let range = geom_core::Interval::from_bounds(lo, hi);
            read(Sym::param_over(u, range, lo, hi), thin)
        })
        .0
    };
    for (thin, clear) in [(false, RingSide::Out), (true, RingSide::Tied)] {
        for (lo, hi, want) in [(0.0, 0.0, RingSide::Unsaid), (0.79, 0.81, clear)] {
            let box_of = boxed(lo, hi, thin);
            assert_eq!(
                (box_of.0, box_of.2),
                (Some(want), 0),
                "{lo} to {hi}, {thin}"
            );
            for u in [lo, 0.5 * (lo + hi), hi] {
                assert_eq!(read(u, thin), box_of, "{u} of {lo} to {hi}, {thin}");
            }
        }
        let open = boxed(0.0, 0.2, thin);
        assert!(open.2 > 0, "{thin}: {open:?}");
    }
}

/// **Each answer on a ring's side is said apart from the others, and each
/// decision it is said by has words** ([`crate::decision_words`]), for a side
/// that turns between a leaf and its witness.
#[test]
fn each_answer_on_a_rings_side_is_said_apart_and_in_words() {
    let answers = [
        RingSide::In,
        RingSide::Out,
        RingSide::Unsaid,
        RingSide::Tied,
    ];
    let says = answers.map(Answer::says);
    for (at, one) in says.iter().enumerate() {
        assert!(!says[..at].contains(one), "{one:?} is said twice");
    }
    for read in [RingPathRead::RingSide, RingPathRead::RingTied] {
        assert!(crate::decision_words(read.erased()).is_some(), "{read:?}");
    }
}

/// **A periodic spline bounds a region of a round wall wherever its span
/// starts**: a loop on the unit cylinder run once round from the carrier's seam, and
/// past it from elsewhere. Every path that answers, from points inside the loop and
/// out of it, says which they are, and one answers for each point.
/// *Breaks if* a wall's reader takes clamped splines alone, or reads the carrier's own
/// domain for the edge's span.
#[test]
fn a_periodic_loop_on_a_round_wall_is_read_past_its_seam() {
    let (half_turn, half_height) = (0.5, 0.35);
    let ring: Vec<_> = (0..512)
        .map(|i| {
            let (sin, cos) = (core::f64::consts::TAU * f64::from(i) / 512.0).sin_cos();
            at(half_turn * cos, half_height * sin)
        })
        .collect();
    let round = geom::PeriodicNurbs3::interpolate(&ring).unwrap();
    let turn = round.period();
    let carrier = geom::Curve3::Periodic(std::sync::Arc::new(round));
    // An arc is read on a wall that it lies on to within the band, whatever ε the
    // run is at, and an interpolated loop stands this far off.
    let band = Band::new(1e-9, 1e-8).unwrap();
    for i in 0..2048 {
        let p = carrier.eval(turn * f64::from(i) / 2048.0);
        assert!(
            (p.x.hypot(p.y) - 1.0).abs() < 1e-10,
            "the loop is on the wall"
        );
    }
    let surface = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture_at(1.0, tol()),
    };
    for from in [0.0, 0.37 * turn] {
        let (t0, t1) = (from, from + turn);
        let wall = RingWall::of(&surface).unwrap().into_owned();
        let arc = wall.certified_arc(CertifiedArc::unproven(&carrier, (t0, t1)), band);
        let arcs: std::sync::Arc<[_]> = [arc.unwrap()].into();
        let arriving = |share: f64| IslandReading {
            wall: wall.clone(),
            arcs: arcs.clone(),
            arrives_on: 0,
            q: carrier.eval(from + share * turn),
            sense: geom_brep::FaceSense::ALONG,
            travel: carrier.deriv(from + share * turn) * turn,
        };
        for (u, v) in [(0.1, 0.05), (0.3, -0.1), (0.9, 0.2), (-0.3, 0.6)] {
            let inside = (u / half_turn).powi(2) + (v / half_height).powi(2) < 1.0;
            // The first place that a path to answers from, as the join asks them.
            let said = [0.5, 0.23, 0.77]
                .into_iter()
                .map(|share| {
                    let island = arriving(share);
                    let paths = island.wall.carrier.paths((at(u, v), island.q), band);
                    let read = |path| island.read(path, band).ok().flatten();
                    paths.unwrap().into_iter().filter_map(read).collect()
                })
                .find(|said: &Vec<Sign>| !said.is_empty())
                .unwrap_or_default();
            // The loop runs counterclockwise about the wall's outward normal, so
            // its inside is on its left.
            assert!(!said.is_empty(), "from {from}, ({u}, {v}): a path answers");
            assert!(
                said.iter().all(|s| (*s == Sign::Negative) == inside),
                "from {from}, ({u}, {v}): inside {inside}, said {said:?}"
            );
        }
    }
}
