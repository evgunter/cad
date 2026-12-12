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
use mesh::TessellateError;
use sweep::test_support::{ball_poled_z, brick, finished};
use topo::Body;
use topo::construction::Construct;

use crate::common;

/// Three widths of the run's zero band: a length the props decisions
/// read inside their band at every ε (the band's escalate edge is ten).
fn in_band() -> f64 {
    3.0 * geom_core::Band::linear(Tol::witness())
        .expect("the run's band")
        .zero()
}

/// FNV-1a over `bytes`, continuing `h`.
fn fnv(h: &mut u64, bytes: &[u8]) {
    for &b in bytes {
        *h ^= u64::from(b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

/// The mesh's bytes (positions, then each patch's face and triangles), or
/// the refusal's `Debug`.
pub(super) fn mesh_digest(body: &Body<f64>, delta: f64) -> u64 {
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
fn mesh_shape(body: &Body<f64>, delta: f64) -> String {
    match mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        delta,
        Tol::witness(),
    ) {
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
/// `curve_face_departure`), the pose's own band question, and the row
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
                    && matches!(e, topo::BooleanError::Escalated { .. })
                    && read.contains("SectorSide")
                    && read.contains("curve_face_departure"),
                "the ball less a slab at {x0} turned {theta:e} at ε {}: pinned to refuse only at \
                 x0 0.3 turned 0.3 at ε 1e-6, escalated on curve_face_departure; got {e:?}",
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

/// The washer with its first ringless curved face put on `surface`, its
/// edges and images as they were: the face the run then routes.
fn poisoned_washer(surface: impl Fn(&Surface<f64>) -> Surface<f64>) -> (Body<f64>, topo::FaceKey) {
    poisoned(common::washer().into_body(), surface)
}

/// [`poisoned_washer`] on `body`, a washer as [`common::washer`] builds it
/// or one with edges split.
fn poisoned(
    mut body: Body<f64>,
    surface: impl Fn(&Surface<f64>) -> Surface<f64>,
) -> (Body<f64>, topo::FaceKey) {
    let (fk, sense, was) = body
        .faces()
        .find(|(fk, f)| {
            f.rings.is_empty() && matches!(body.face_surface(*fk), Ok(Surface::Cylinder { .. }))
        })
        .map(|(fk, f)| (fk, f.sense, body.face_surface(fk).unwrap().clone()))
        .expect("a ringless wall");
    // Lifts RechartStrandsDescriptions: the poisoned surface is the mesher's input, edges as they were.
    body.set_face_surface_unvouched_for_tests(
        fk,
        topo::construction::FaceSurface::New {
            surface: surface(&was),
            sense,
        },
    )
    .expect("the surface swap is accepted");
    (body, fk)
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
/// there (102 vertices and 200 triangles at θ `2·10⁻⁹`).
#[test]
fn a_section_tilted_within_the_band_meshes_to_its_pinned_bytes() {
    const PINNED: [(f64, f64, u64); 8] = [
        (0.3, 2e-9, 0xffb5_90c2_cec7_fa1e),
        (0.3, 3e-9, 0x9fb2_4d95_9912_6ce1),
        (0.3, 5e-9, 0x720c_0a24_41db_c9ec),
        (0.3, 8e-9, 0xda1e_2003_96af_2788),
        (0.6, 2e-9, 0xc343_e71b_c639_267c),
        (0.6, 3e-9, 0x2394_9130_d927_b25f),
        (0.6, 5e-9, 0xb758_56a8_ff6e_db43),
        (0.6, 8e-9, 0x72b4_90c9_38b6_4232),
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
/// their charts' singular points (`chart_singularity_at_vertex`, the
/// ball's poles and the cone's apex, read by the walk's choice and the
/// lattice's polygon), and the domain read records nothing; so the
/// rounded prism, the washer and the donut record an empty stream, and
/// a memo hit records none on any body. The four rows whose faces were
/// the chart lane's before every face moved there (the balls less a
/// tilted slab and the pipe cut on a tilt) are as they were.
#[test]
fn a_body_that_meshes_records_its_pinned_k_stream_and_bytes() {
    const MAIN: [(&str, u64, u64, u64); 9] = [
        (
            "rounded prism",
            0xcbf2_9ce4_8422_2325,
            0xcbf2_9ce4_8422_2325,
            0x5622_b1f2_7998_884f,
        ),
        (
            "washer",
            0xcbf2_9ce4_8422_2325,
            0xcbf2_9ce4_8422_2325,
            0x9b3a_beca_ae05_c58c,
        ),
        (
            "ball",
            0xa7a1_bce4_7f1c_da6f,
            0xcbf2_9ce4_8422_2325,
            0xafd4_185b_c8c4_85ec,
        ),
        (
            "cone",
            0x606d_0baf_f125_26f7,
            0xcbf2_9ce4_8422_2325,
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
            0x1587_ba3b_91f0_f3a5,
            0xcbf2_9ce4_8422_2325,
            0x8ee4_d278_72cf_6709,
        ),
        (
            "pipe cut on a tilt",
            0xcbf2_9ce4_8422_2325,
            0xcbf2_9ce4_8422_2325,
            0x8f77_3aac_ed26_1997,
        ),
        (
            "ball less a slab at 0.3 turned 2e-9",
            0x1587_ba3b_91f0_f3a5,
            0xcbf2_9ce4_8422_2325,
            0xffb5_90c2_cec7_fa1e,
        ),
        (
            "ball less a slab at 0.6 turned 8e-9",
            0x1587_ba3b_91f0_f3a5,
            0xcbf2_9ce4_8422_2325,
            0x72b4_90c9_38b6_4232,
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
            let _ = mesh::tessellate(
                &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
                5e-2,
                Tol::witness(),
            );
        });
        let mut memo = mesh::PatchMemo::new();
        let _ = mesh::tessellate_with(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            5e-2,
            Tol::witness(),
            &mut memo,
        );
        let hit = k_digest(|| {
            let _ = mesh::tessellate_with(
                &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
                5e-2,
                Tol::witness(),
                &mut memo,
            );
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

/// The cylinder wider by [`in_band`]: the poison of
/// [`a_door_in_band_refuses_with_its_cause`].
fn wider_in_band(s: &Surface<f64>) -> Surface<f64> {
    match *s {
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => {
            let (origin, axis, u_ref) = (
                carrier_frame.origin(),
                carrier_frame.axis(),
                carrier_frame.u_ref(),
            );
            Surface::Cylinder {
                frame: geom::Frame::new(origin, axis, u_ref),
                radius: geom::Radius::fixture(radius.get() + in_band(), geom_core::Tol::witness()),
            }
        }
        _ => unreachable!("the poisoned face is a cylinder wall"),
    }
}

/// **A face whose surface was swapped from under its rows refuses at the
/// lift's door, whatever the swap.** A washer wall put on a cylinder
/// wider than its rims and rulings by three zero-band widths
/// ([`in_band`]), the same wall with its seam ruling split first, and the
/// same wall put on a cone whose axis is across the washer's: the swap
/// drops the wall's images, so the face stores no row and refuses
/// `DomainUnread { Gap }`. No props door is asked. None of the images can
/// be minted back on the wider cylinder: the mint certifies each image's
/// incidence at the run's band and escalates there
/// (`pcurve_cylinder_chart_incident`).
#[test]
fn a_swapped_surface_refuses_at_the_lifts_door() {
    let gap = |name: &str, (body, face): (Body<f64>, topo::FaceKey)| {
        let got = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            5e-2,
            Tol::witness(),
        )
        .map(|_| ());
        assert!(
            matches!(&got, Err(TessellateError::DomainUnread { face: f, cause })
                if *f == face && matches!(**cause, topo::pcurves::RingPlacementError::Gap(_))),
            "{name}: {got:?}"
        );
    };
    let wider = poisoned_washer(wider_in_band);
    assert!(
        no_non_iso_form(&wider.0, wider.1),
        "no stored image on the wall has a non-iso form"
    );
    gap("the wall in band", wider);
    let mut washer = common::washer().into_body();
    let (wall, _) = washer
        .faces()
        .find(|(fk, f)| {
            f.rings.is_empty() && matches!(washer.face_surface(*fk), Ok(Surface::Cylinder { .. }))
        })
        .expect("a ringless wall");
    let seam: Vec<topo::EdgeKey> = washer
        .edges()
        .filter(|(_, e)| {
            matches!(
                washer
                    .get_curve_geom(e.curve)
                    .and_then(|g| g.certified())
                    .map(|c| c.carrier()),
                Some(geom::Curve3::Line(..))
            )
        })
        .map(|(ek, _)| ek)
        .filter(|&ek| outer_edges(&washer, wall).contains(&ek))
        .collect();
    assert_eq!(seam.len(), 1, "the wall's one seam ruling");
    let (t0, t1) = washer
        .get_curve_geom(washer.get_edge(seam[0]).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .params();
    washer
        .split_edge(seam[0], 0.5 * (t0 + t1), Tol::witness())
        .expect("the seam splits");
    let split = poisoned(washer, wider_in_band);
    assert_eq!(split.1, wall, "the same wall is poisoned");
    gap("the split wall in band", split);
    gap(
        "the wall on a cone",
        poisoned_washer(|_| Surface::Cone {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 4.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            half_angle: geom::HalfAngle::fixture(0.5),
        }),
    );
}

/// The edges `fk`'s outer loop walks.
fn outer_edges(body: &Body<f64>, fk: topo::FaceKey) -> Vec<topo::EdgeKey> {
    let topo::LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(fk).unwrap().outer)
        .unwrap()
        .boundary
    else {
        return Vec::new();
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|h| body.get_half_edge(h).unwrap().edge)
        .collect()
}

/// The pipe cut on a tilt with its wall put on a cylinder [`in_band`] wider
/// than its rims, rulings and ellipse arcs: the swap drops the wall's
/// images, so the route reads it at its doors.
fn poisoned_ellipse_wall() -> (Body<f64>, topo::FaceKey) {
    let mut body = pipe_cut_on_a_tilt();
    let (fk, sense, was) = body
        .faces()
        .find(|(fk, f)| {
            f.rings.is_empty() && matches!(body.face_surface(*fk), Ok(Surface::Cylinder { .. }))
        })
        .map(|(fk, f)| (fk, f.sense, body.face_surface(fk).unwrap().clone()))
        .expect("the wall");
    let Surface::Cylinder {
        frame: carrier_frame,
        radius,
    } = was
    else {
        unreachable!("the wall is a cylinder")
    };
    let (origin, axis, u_ref) = (
        carrier_frame.origin(),
        carrier_frame.axis(),
        carrier_frame.u_ref(),
    );
    // Lifts RechartStrandsDescriptions: the poisoned surface is the mesher's input, edges as they were.
    body.set_face_surface_unvouched_for_tests(
        fk,
        topo::construction::FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(origin, axis, u_ref),
                radius: geom::Radius::fixture(radius.get() + in_band(), geom_core::Tol::witness()),
            },
            sense,
        },
    )
    .unwrap();
    (body, fk)
}

/// **An ellipse-cut wall in band, with no stored image, refuses as the
/// lane does.** The ellipse-cut wall, its stored data [`in_band`] off its
/// surface: the swap drops its images, and the chart lane finds no
/// stored image to read and refuses that at the lift's door.
#[test]
fn an_ellipse_wall_in_band_with_no_image_refuses_as_the_lane_does() {
    let (body, face) = poisoned_ellipse_wall();
    let got = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        5e-2,
        Tol::witness(),
    )
    .map(|_| ());
    assert!(
        matches!(
            &got,
            Err(TessellateError::DomainUnread { face: f, cause })
                if *f == face && matches!(**cause, topo::pcurves::RingPlacementError::Gap(_))
        ),
        "{got:?}"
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
        0xdde3_8962_79c8_92a2,
        "the pinned bytes"
    );
}

/// **A body whose ruled face has a split side records the walk's
/// decisions.** Beside [`a_body_that_meshes_records_its_pinned_k_stream_and_bytes`],
/// on two bodies the lane walks: a frustum wall turned a full turn (two cone
/// faces), every line edge split at its middle, at δ 5e-2; the bored ball
/// of `split_rulings` with its seam split at its middle, at δ 0.1, where
/// the join splits the bore's sides. A ruled face's run decides one kind
/// of predicate on its chart: **`chart_singularity_at_vertex`**, the
/// lane's read of each polygon vertex on the chart's singular points
/// (`trimmed::singular_vertices`), which the walk's choice of emitter
/// reads too and does not decide again. A cone has one, its apex, so the
/// frustum's run decides 24; a cylinder has none, so the bore decides
/// none. The split where the patches join records nothing: it
/// reads shared ids, the face's chart and its certificate, and no band.
///
/// A memo hit records none of it: a hit runs no lane. Each body's count, and its whole run's stream, are
/// pinned.
#[test]
fn a_split_side_body_records_the_walks_decisions() {
    use crate::split_rulings::{bored_ball, rulings, split_and_placed, turned};
    let frustum = turned(
        &[(1.0, 0.0), (3.0, 0.0), (2.0, 1.0), (1.5, 1.0)],
        sweep::Revolution::Full,
    );
    let bore = bored_ball(1.0);
    let rows = [
        (
            "a frustum wall",
            &frustum,
            5e-2,
            24,
            0xfcf5_7c8b_d30c_31ed_u64,
        ),
        ("the bored ball", &bore, 0.1, 0, 0xcbf2_9ce4_8422_2325),
    ];
    for (name, body, delta, apex, stream) in rows {
        let split = split_and_placed(body, &rulings(body), &[0.5]);
        let bracket = Bracket::open();
        let _ = mesh::tessellate(
            &topo::test_support::finished("the body", split.clone(), geom_core::Tol::witness()),
            delta,
            Tol::witness(),
        );
        let recorded = bracket.finish();
        let apexes = recorded
            .verdicts
            .iter()
            .filter(|v| v.predicate == "chart_singularity_at_vertex")
            .count();
        assert_eq!(apexes, apex, "{name}: apex reads: {apexes}");
        let got = k_digest(|| {
            let _ = mesh::tessellate(
                &topo::test_support::finished("the body", split.clone(), geom_core::Tol::witness()),
                delta,
                Tol::witness(),
            );
        });
        assert_eq!(got, stream, "{name}: the run's K stream: {got:#x}");
    }
}
