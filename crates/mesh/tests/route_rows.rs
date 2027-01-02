//! **The route a face takes, from the outside** (`tessellate::route_of`):
//! a plane is the planar lane's and every other face the chart lane's,
//! which reads the face's domain from its stored lift and asks no props
//! door. A face whose stored data no longer matches its surface refuses
//! at the lift's door; a body that meshes records its decisions, and
//! meshes to its bytes, as pinned here at ε 1e-9.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::k_stats::Bracket;
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, brick, finished};
use topo::Body;

use crate::common;

/// FNV-1a over `bytes`, continuing `h`.
fn fnv(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// The mesh's bytes (positions, then each patch's face and triangles), or
/// the refusal's `Debug`.
pub(super) fn mesh_digest(
    body: &(impl topo::test_support::Finishing<Scalar = f64> + Clone),
    delta: f64,
) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325;
    match mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        delta,
        Tol::witness(),
    ) {
        Ok(m) => {
            for p in &m.positions {
                for x in [p.x, p.y, p.z] {
                    fnv(&mut h, &x.to_bits().to_le_bytes());
                }
            }
            for q in &m.patches {
                fnv(&mut h, format!("{:?}", q.face).as_bytes());
                for t in &q.triangles {
                    for i in t {
                        fnv(&mut h, &i.to_le_bytes());
                    }
                }
            }
        }
        Err(e) => fnv(&mut h, format!("{e:?}").as_bytes()),
    }
    h
}

/// What `body` meshes to, for a row's message: the refusal, or the
/// vertex, triangle and face (patch) counts and the enclosed volume.
fn mesh_shape(body: &topo::AtRestBody<f64>, delta: f64) -> String {
    match mesh::tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|q| q.triangles.len()).sum();
            let mut volume = 0.0;
            for q in &m.patches {
                for t in &q.triangles {
                    let [a, b, c] = t.map(|i| m.positions[i as usize] - Point3::origin());
                    volume += a.dot(b.cross(c)) / 6.0;
                }
            }
            format!(
                "Ok: {} vertices, {tris} triangles, {} faces, volume {volume:.9}",
                m.positions.len(),
                m.patches.len()
            )
        }
        Err(e) => format!("Err: {e:?}"),
    }
}

/// The K-funnel's recording of `run`, verdicts and escalations in order.
fn k_digest(run: impl FnOnce()) -> u64 {
    let bracket = Bracket::open();
    run();
    let recorded = bracket.finish();
    let mut h = 0xcbf2_9ce4_8422_2325;
    for v in &recorded.verdicts {
        fnv(&mut h, format!("{}@{:?};", v.predicate, v.sign).as_bytes());
    }
    for e in &recorded.escalations {
        fnv(&mut h, format!("{}!", e.predicate()).as_bytes());
    }
    h
}

/// The `z`-poled unit ball less `brick((x0, 3), (−3, 3), (−3, 3))` turned
/// about `y` through the origin by `theta`: the section is a circle
/// whose plane is tilted `theta` off the axis, which the mint stores as a
/// projected image.
fn ball_less_a_tilted_slab(x0: f64, theta: f64) -> Body<f64> {
    try_ball_less_a_tilted_slab(x0, theta).expect("the cut builds")
}

/// [`ball_less_a_tilted_slab`] with the boolean's refusal handed back.
fn try_ball_less_a_tilted_slab(x0: f64, theta: f64) -> Result<Body<f64>, topo::BooleanError> {
    let tol = Tol::witness();
    let ball = finished(
        "the ball",
        ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol),
        tol,
    );
    let slab = topo::transform_rigid(
        &brick::<f64>((x0, 3.0), (-3.0, 3.0), (-3.0, 3.0), tol),
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), theta),
            tol,
        ),
    )
    .unwrap();
    let slab = finished("the slab", slab, tol);
    let cut = topo::subtract(&ball, &slab, tol)?;
    Ok(Body::clone(&cut.body().expect("a body").body))
}

/// A ball less a tilted slab for the K corpus, or `None` where the cut
/// refuses: it refuses only escalated on its section edge's departure
/// from its partner (`Coincidence(SectorSide, …)` on
/// `topo::SectorPairRead::FaceDeparture`), the pose's own band question, and the row
/// stands that body down saying so. Any other refusal is red.
fn k_slab(x0: f64, theta: f64) -> Option<topo::AtRestBody<f64>> {
    match try_ball_less_a_tilted_slab(x0, theta) {
        Ok(body) => Some(topo::test_support::finished(
            "the cut ball",
            body,
            Tol::witness(),
        )),
        Err(e) => {
            let read = format!("{e:?}");
            // The one measured cell: x0 0.3 turned 0.3 rad, at ε 1e-6. The
            // same refusal at any other pose or ε is red.
            #[allow(clippy::float_cmp)]
            let measured = x0 == 0.3 && theta == 0.3 && Tol::witness().eps() == 1e-6;
            assert!(
                measured
                    && matches!(e, topo::BooleanError::Escalated(..))
                    && read.contains("SectorSide")
                    && read.contains(topo::SectorPairRead::FaceDeparture.key()),
                "the ball less a slab at {x0} turned {theta:e} at ε {}: pinned to refuse only at \
                 x0 0.3 turned 0.3 at ε 1e-6, escalated on topo::SectorPairRead::FaceDeparture; got {e:?}",
                Tol::witness().eps()
            );
            test_utils::vacuity::stood_down(
                &format!(
                    "the ball less a slab at {x0} turned {theta:e}: its cut refuses its \
                     section's departure at this ε"
                ),
                "nothing about that body's K stream or bytes",
            );
            None
        }
    }
}

/// The unit pipe `z ∈ [−2, 2]` less a box past `z = 1` turned 0.3 rad
/// about `x`: the wall's top is two ellipse arcs, whose stored images are
/// harmonic, so the route reads the wall at its doors.
fn pipe_cut_on_a_tilt() -> Body<f64> {
    let tol = Tol::witness();
    let pipe = finished("the pipe", crate::reach_probes::rod(1.0, -2.0, 4.0), tol);
    let cap = topo::transform_rigid(
        &brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (1.0, 5.0), tol),
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), 0.3),
            tol,
        ),
    )
    .unwrap();
    let cap = finished("the cap", cap, tol);
    let cut = topo::subtract(&pipe, &cap, tol).expect("the cut builds");
    Body::clone(&cut.body().expect("a body").body)
}

/// The corpus the K stream is read over: bodies that mesh on the curved
/// lane, on the chart lane by a stored image of a non-iso form, and the reviewer's
/// tilted cells, each at `δ = 5e-2`.
fn k_corpus() -> Vec<(String, Option<topo::AtRestBody<f64>>)> {
    let mut out = vec![
        ("rounded prism".to_string(), Some(common::rounded_prism())),
        ("washer".to_string(), Some(common::washer())),
        ("ball".to_string(), Some(common::ball())),
        ("cone".to_string(), Some(common::cone())),
        ("donut".to_string(), Some(common::donut())),
        ("ball less a slab turned 0.3".to_string(), k_slab(0.3, 0.3)),
        (
            "pipe cut on a tilt".to_string(),
            Some(topo::test_support::finished(
                "the body",
                pipe_cut_on_a_tilt(),
                geom_core::Tol::witness(),
            )),
        ),
    ];
    for (x0, theta) in [(0.3, 2e-9), (0.6, 8e-9)] {
        out.push((
            format!("ball less a slab at {x0} turned {theta:e}"),
            k_slab(x0, theta),
        ));
    }
    out
}

/// Whether no stored image on `fk`'s outer loop has a form no iso line
/// takes (`Pcurve::is_non_iso_form`), the fact the route reads first.
fn no_non_iso_form(body: &Body<f64>, fk: topo::FaceKey) -> bool {
    let topo::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(fk).unwrap().outer)
        .unwrap()
        .boundary
    else {
        return true;
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .all(|h| body.pcurve(h).is_none_or(|c| !c.pcurve().is_non_iso_form()))
}

/// **A section tilted within the band meshes to its pinned bytes.** The
/// ball less a slab turned a few nanoradians: the circle's axis class
/// lands in the band (margin ≈ θ), and the mint stored each sphere
/// face's section as a projected image, which is no iso line; the route
/// sends every curved face to the chart lane, which reads that image
/// through the lift and asks no axis class. Each cell meshes, passes `check_mesh`, and digests to the
/// bytes pinned here. The four `x0 = 0.3` cells' bytes are read with
/// the body's vertices as the boolean rounds them on unit carrier
/// directions (a few ulps from the rounding before them, the mesh's
/// counts the same). PR 7543's conic readers moved the four `x0 = 0.3`
/// cells (from `0xfe73_0cfb_6f43_27ad`, `0x5e6b_f545_8933_1d7c`,
/// `0x3291_1c0a_47a1_aeaa` and `0x018d_08e3_72f2_6f85`, measured against
/// main with nothing else changed): in each, one vertex by 2.2e-16 m, and
/// in three of them three to eight triangles of the slab face's fan
/// turned, the same 185 vertices, 366 triangles and volume. The chord
/// schedule graded along the edge (`chords::Schedule`) moved them again
/// (from `0x1ca5_e8f5_8fa7_0021`, `0x335c_ddf2_7d3d_222f`,
/// `0xd2d2_25d0_bfce_e0a8` and `0xba07_6588_2d96_f092`): the section
/// passes near the ball's pole, and its edges are chorded finely only
/// there (102 vertices and 200 triangles at θ `2·10⁻⁹`). A turn's diagonal
/// spelt with one cosine (`Mat3::rodrigues`) moved all eight: most vertices
/// by at most 1.2e-16 m, and four to nineteen of the slab face's triangles
/// turned, with the counts and the ball face's triangles the same.
#[test]
fn a_section_tilted_within_the_band_meshes_to_its_pinned_bytes() {
    const PINNED: [(f64, f64, u64); 8] = [
        (0.3, 2e-9, 0x328a_0507_3e2f_c892),
        (0.3, 3e-9, 0xe681_5080_2f27_a2fe),
        (0.3, 5e-9, 0x0157_db82_fd73_c6cd),
        (0.3, 8e-9, 0x34a3_90f7_4b45_7e85),
        (0.6, 2e-9, 0x694d_a732_d770_c35e),
        (0.6, 3e-9, 0x7200_7827_ecc2_e8f0),
        (0.6, 5e-9, 0x784d_b69a_41b0_dfec),
        (0.6, 8e-9, 0x1e6d_94c8_f0fb_58ec),
    ];
    for (x0, theta, want) in PINNED {
        let body = ball_less_a_tilted_slab(x0, theta);
        let label = format!("x0 = {x0}, θ = {theta:e}");
        assert!(
            body.faces().any(|(fk, _)| {
                matches!(body.face_surface(fk), Ok(Surface::Sphere { .. }))
                    && !no_non_iso_form(&body, fk)
            }),
            "{label}: a sphere face stores a projected image"
        );
        let mesh = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            5e-2,
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{label}: meshes, got {e:?}"));
        mesh::validate::check_mesh(&mesh).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        assert_eq!(mesh_digest(&body, 5e-2), want, "{label}: the pinned bytes");
    }
}

/// **What a body that meshes records, and the bytes it meshes to.** Each
/// row's K stream on a run and on a memo hit, and its mesh's bytes, at
/// δ 5e-2. The route decides nothing: a plane is the planar lane's and
/// every other face the chart lane's, read off the surface's kind. A run
/// records the chart lane's own reads of its faces' vertices against
/// their charts' singular points (`geom_brep::ChartSingularityRead::AtVertex`, the
/// ball's poles and the cone's apex, read by the walk's choice and the
/// lattice's polygon), and the planar lane's frame of each plane face
/// (`PlanarRead::ChartFrame`: its outer loop's width, then its in-plane axis);
/// the domain read records nothing. The chord pass reads the apex of a
/// face of the walk's shape too, to know whether the face lays a lattice
/// (`trimmed::lattice_row`, which the division of the turn reads its runs
/// from): the cone's, on a run and on a memo hit alike. So the donut,
/// with no plane face and no singular point, records an empty stream,
/// and a memo hit records none on any body but the cone. The pipe cut on a tilt's bytes are those of its
/// section held on its arc: the same locus at a new phase, its K stream
/// unchanged, 22 vertices, 40 triangles, 4 faces, volume 9.135495621.
/// The rounded prism's and the washer's bytes were re-taken after PR 11713
/// (a stored direction is a unit vector), as `d9_mesh_goldens`' were: the
/// same positions, the triangles re-chosen or re-ordered, the streams
/// unchanged. A turn's diagonal spelt with one cosine (`Mat3::rodrigues`)
/// moved the bytes of the three balls less a turned slab: most vertices by at
/// most 1.2e-16 m, 4 to 23 triangles re-chosen, the streams unchanged.
#[test]
fn a_body_that_meshes_records_its_pinned_k_stream_and_bytes() {
    const MAIN: [(&str, u64, u64, u64); 9] = [
        (
            "rounded prism",
            0x63b0_d24f_0aa0_cc65,
            0xcbf2_9ce4_8422_2325,
            0x5622_b1f2_7998_884f,
        ),
        (
            "washer",
            0xb6e4_755f_6214_36e5,
            0xcbf2_9ce4_8422_2325,
            0x9b3a_beca_ae05_c58c,
        ),
        (
            "ball",
            0x3e28_4dfa_e2f1_ef45,
            0xcbf2_9ce4_8422_2325,
            0xafd4_185b_c8c4_85ec,
        ),
        (
            "cone",
            0x2be4_1e5d_c369_bda5,
            0x978b_1638_6929_20d5,
            0x66cc_0536_ee55_6c4c,
        ),
        (
            "donut",
            0xcbf2_9ce4_8422_2325,
            0xcbf2_9ce4_8422_2325,
            0x9bdd_f012_4596_36f7,
        ),
        (
            "ball less a slab turned 0.3",
            0x0a7b_6810_980f_bf27,
            0xcbf2_9ce4_8422_2325,
            0x9bcf_764c_b342_d920,
        ),
        (
            "pipe cut on a tilt",
            0xb6e4_755f_6214_36e5,
            0xcbf2_9ce4_8422_2325,
            // SECTCONE's PR 12113 value: a plane and a cylinder are read over
            // their own region, so the tilted section starts at a new phase of
            // the same locus. The K stream, the counts and the volume are
            // unchanged; the bytes are the same at every ε.
            0xbb49_940e_c95e_f3aa,
        ),
        (
            "ball less a slab at 0.3 turned 2e-9",
            0x0a7b_6810_980f_bf27,
            0xcbf2_9ce4_8422_2325,
            0x328a_0507_3e2f_c892,
        ),
        (
            "ball less a slab at 0.6 turned 8e-9",
            0x0a7b_6810_980f_bf27,
            0xcbf2_9ce4_8422_2325,
            0x1e6d_94c8_f0fb_58ec,
        ),
    ];
    let corpus = k_corpus();
    assert_eq!(corpus.len(), MAIN.len(), "one row per body");
    let mut table = Vec::new();
    for ((name, body), (want_name, ..)) in corpus.iter().zip(MAIN) {
        assert_eq!(name, want_name, "the corpus and the table agree on order");
        let Some(body) = body else {
            continue;
        };
        let run = k_digest(|| {
            let _ = mesh::tessellate(body, 5e-2, Tol::witness());
        });
        let mut memo = mesh::PatchMemo::new();
        let _ = mesh::tessellate_with(body, 5e-2, Tol::witness(), &mut memo);
        let hit = k_digest(|| {
            let _ = mesh::tessellate_with(body, 5e-2, Tol::witness(), &mut memo);
        });
        table.push((
            name.clone(),
            run,
            hit,
            mesh_digest(body, 5e-2),
            mesh_shape(body, 5e-2),
        ));
    }
    let moved: Vec<String> = table
        .iter()
        .filter(|(name, run, hit, bytes, _)| {
            MAIN.iter()
                .find(|(n, ..)| n == name)
                .is_none_or(|&(_, r, h, b)| (*run, *hit, *bytes) != (r, h, b))
        })
        .map(|(name, run, hit, bytes, shape)| {
            format!("{name}: run {run:#x}, hit {hit:#x}, bytes {bytes:#x}; {shape}")
        })
        .collect();
    assert!(
        moved.is_empty(),
        "the pinned streams and bytes, every row that moved: {moved:#?}"
    );
}

/// The washer placed obliquely, with its chart images minted as a
/// finished body carries them: each rim's image is harmonic, and under
/// the placement its constant channel carries terms of rounding size.
fn obliquely_posed_washer() -> Body<f64> {
    let axis = Vec3::new(0.317_8_f64, 0.941_2, -0.110_9);
    let placement = Affine3::from_parts(
        Affine3::rotation_about_axis(Point3::origin(), axis * (1.0 / axis.norm()), 1.0 / 3.0)
            .linear,
        Vec3::new(0.117, -0.339_1, 5.001_7),
    );
    let mut body = topo::transform_rigid(
        &common::washer(),
        &geom_core::test_support::rigid(&placement, Tol::witness()),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, Tol::witness()).unwrap();
    body
}

/// **An obliquely placed washer meshes to its pinned bytes.** Its images
/// minted under the placement: each rim's image is a harmonic whose
/// constant channel carries terms of rounding size (`1e-17`), so it lies
/// on no coordinate line by form (`geom_brep::Pcurve::coordinate_line`
/// reads structural zeros), the walk does not take the walls, and the
/// chart lane lays its cylinder lattice on them. Pinned at ε 1e-9.
/// The order in which a wall lists its triangles is in the bytes, and a
/// moved last place in the frame can reorder them with every vertex and
/// every triangle the same. A turn's diagonal spelt with one cosine
/// (`Mat3::rodrigues`) did so last: 26 of the 50 vertices by at most
/// 8.9e-16 m, 5 m from the origin.
#[test]
fn an_obliquely_placed_washer_meshes_to_its_pinned_bytes() {
    let body = obliquely_posed_washer();
    assert!(
        mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            5e-2,
            Tol::witness()
        )
        .is_ok(),
        "the placed washer meshes"
    );
    assert_eq!(
        mesh_digest(&body, 5e-2),
        0xf320_1aa0_3569_41ef,
        "the pinned bytes"
    );
}
