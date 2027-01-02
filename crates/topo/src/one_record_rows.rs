//! **A token retires each record onto its kept record.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::prism_z;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> geom_core::Band {
    geom_core::Band::linear(tol()).unwrap()
}

/// **A run's token retires each other record onto the kept one.** A
/// prism's front wall is three coplanar faces,
/// each on its own plane record; the run of the three keeps the first's
/// record (none is worn outside the run) and retires the other two, each
/// with the face it moves. Acted on, the three wear one record. Red
/// where the token retires only one of the other records.
#[test]
fn a_run_retires_each_record_onto_the_kept_one() {
    let mut prism = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (0.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let wall = [
        prism.side_faces[0],
        prism.side_faces[1],
        prism.side_faces[2],
    ];
    let body = &mut prism.body;
    let record = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let records = wall.map(|f| record(body, f));
    assert!(
        records[0] != records[1] && records[1] != records[2] && records[0] != records[2],
        "the fixture's wall is three records: {records:?}"
    );
    let token = body
        .run_token(&wall, band())
        .expect("every face of the wall lies on every record")
        .expect("the run wears three records");
    assert_eq!(token.kept(), records[0], "the first face's record is kept");
    let retired: Vec<_> = token
        .retired()
        .map(|(record, moved)| (record, moved.iter().copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        retired,
        vec![(records[1], vec![wall[1]]), (records[2], vec![wall[2]])],
        "each other record retires with its own face"
    );
    // On an analytic record the merge's act is this one: an edge resting on
    // the pair the act collapses is certified anew as it moves them, and
    // none is withheld.
    let mut merged = body.clone();
    let shared = [wall[0], wall[1]];
    let edge = merged
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let sides = crate::wedge_reach::edge_faces(&merged, e);
            shared.iter().all(|f| sides.contains(f))
        })
        .expect("the first two strips share an edge");
    let on_the_pair = merged
        .proven_edge(edge)
        .certified()
        .unwrap()
        .restated_at(crate::rest_locus([records[0], records[1]]));
    merged.set_edge_curve(edge, on_the_pair, tol()).unwrap();
    let withheld = merged
        .one_record_before_surgery(crate::policy_lane::KernelSite::OneRecord, &token, tol())
        .unwrap();
    assert!(
        withheld.is_empty(),
        "a plane's edges are certified in the act"
    );
    assert_eq!(crate::validate_closed(&merged), Ok(()));
    body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol())
        .unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}

/// **A glue's class and the merge's run after it are read as one
/// class.** A prism's front wall of three strips whose offset climbs
/// 0.5ε over the first, stays level over the second and falls 0.5ε over
/// the third, each strip on its own record. A glue (the merge rows'
/// stand-in for a Boolean's) proposes the first two as one; the merge's
/// run is all three. Read whole, the level strip's record holds every
/// cell within 0.5ε and the wall becomes one face on it. Read in two
/// acts, the glue keeps the first strip's record, the first that holds
/// its two faces, and the merge then finds no record holding the wall
/// as the glue left it: the first's misses the third's far end by 1.5ε,
/// the third's misses the first's near end by 1.5ε. Red where the glue
/// acts before the merge reads.
#[test]
fn a_glue_and_the_merge_after_it_read_one_class() {
    let eps = tol().eps();
    let prism = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (1.0, 0.5 * eps),
            (2.0, 0.5 * eps),
            (3.0, 0.0),
            (3.0, 1.0),
            (0.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let mut body = prism.body;
    let wall = &prism.side_faces[..3];
    let level = body.get_face(wall[1]).unwrap().surface;
    let out = body
        .merge_coplanar_faces_glued(&[(wall[0], wall[1])], tol())
        .expect("the level strip's record holds the wall");
    let group = out
        .groups
        .iter()
        .find(|g| g.kept == wall[0] || g.absorbed.contains(&wall[0]))
        .expect("the wall is a group");
    assert_eq!(1 + group.absorbed.len(), 3, "the wall is one face");
    assert_eq!(
        body.get_face(group.kept).unwrap().surface,
        level,
        "the merged wall wears the level strip's record"
    );
}

// ---------------------------------------------------------------------
// The refusal side: each reading and each rule of the mint, pinned by a
// row that goes red where it is removed (the PR names the mutant each
// row kills).
// ---------------------------------------------------------------------

mod refusal_side {
    use super::*;
    use crate::one_record::{
        ClassReading, ClassUnheld, ClassUnread, OneRecord, Wearer, mint, read_as_kept,
    };
    use geom::Surface;
    use geom_core::{Point3, Vec3};
    use std::collections::BTreeSet;

    fn eps() -> f64 {
        tol().eps()
    }

    fn key(body: &Body<f64>, f: FaceKey) -> crate::SurfaceKey {
        body.get_face(f).unwrap().surface
    }

    /// How far off the worst cell read, in ε.
    fn off(refusal: &ClassUnheld) -> f64 {
        let margin = match refusal.reading {
            ClassReading::InBand(diag) | ClassReading::Bounded(diag) => diag.margin,
            ClassReading::Definite(margin) => margin,
            ClassReading::Unread(why) => panic!("unread {why:?}"),
        };
        let most = match margin.diagnostic_f64_for_error_text() {
            geom_core::ErrorTextReading::Value(at) => at.abs(),
            // A bound's two ends: how far off the cell can be.
            geom_core::ErrorTextReading::Enclosure { lo, hi } => lo.abs().max(hi.abs()),
            geom_core::ErrorTextReading::Invalid => panic!("a poisoned margin"),
        };
        most / eps()
    }

    /// One face `face` read against `kept` through the mint: the class
    /// of `kept`, listed first and moving nothing, and `face`'s own
    /// record, moving `face`. Where `kept` holds the face, the mint keeps
    /// it (the first listed that holds); where it does not, the mint
    /// keeps the face's own record, which nothing else is read against,
    /// and the refusal is `kept`'s reading ([`read_as_kept`], the mint's
    /// own reading of its first candidate).
    fn offered(
        body: &Body<f64>,
        face: FaceKey,
        kept: crate::SurfaceKey,
    ) -> Result<Option<OneRecord>, ClassUnheld> {
        offered_at(body, face, kept, band())
    }

    /// [`offered`], read at `band`.
    fn offered_at(
        body: &Body<f64>,
        face: FaceKey,
        kept: crate::SurfaceKey,
        band: geom_core::Band,
    ) -> Result<Option<OneRecord>, ClassUnheld> {
        let f = body.get_face(face).unwrap();
        let class = [
            Wearer {
                record: kept,
                face,
                facing: f.sense.same_sense(),
                moves: BTreeSet::new(),
            },
            Wearer {
                record: f.surface,
                face,
                facing: f.sense.same_sense(),
                moves: [face].into(),
            },
        ];
        match mint(body, &class, band)? {
            Some(token) if token.kept() == kept => Ok(Some(token)),
            None => Ok(None),
            Some(_) => Err(read_as_kept(body, &class, 0, band)
                .expect("the mint passed over the first listed, which did not hold")),
        }
    }

    fn plane_y(y: f64, up: f64) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, y, 0.0),
                Vec3::new(0.0, up, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn up(body: &Body<f64>, f: FaceKey) -> f64 {
        match *body.get_surface(key(body, f)).unwrap() {
            Surface::Plane { frame, .. } => frame.axis().y.signum(),
            _ => unreachable!("a prism's side wall is a plane"),
        }
    }

    /// A prism whose front wall is `n` strips at `y = 0`, each on its
    /// own record.
    fn flat_wall(n: usize) -> (Body<f64>, Vec<FaceKey>) {
        let mut profile: Vec<(f64, f64)> = (0..=n).map(|i| (i as f64, 0.0)).collect();
        profile.push((n as f64, 1.0));
        profile.push((0.0, 1.0));
        let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
        (prism.body, prism.side_faces[..n].to_vec())
    }

    /// A prism whose front wall rises `rise` over its one unit of
    /// width: its vertices at `x = 1` stand `rise` off `y = 0`. Returns
    /// the body, the wall, and a second record of the wall's own plane.
    fn risen_wall(rise: f64) -> (Body<f64>, FaceKey, crate::SurfaceKey) {
        let prism = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, rise), (1.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol(),
        );
        let mut body = prism.body;
        let wall = prism.side_faces[0];
        let copy = body.get_surface(key(&body, wall)).unwrap().clone();
        let risen = body.add_surface(copy);
        (body, wall, risen)
    }

    /// **The cell reading, alone.** A wall whose vertices at `x = 1`
    /// stand 1.5ε off `y = 0`, its own record restated as `y = 0` and
    /// offered a second `y = 0` record. The two descriptions are one
    /// plane, so the description reading is Zero everywhere; the far
    /// vertices stand 1.5ε off the kept record, so the cell reading
    /// refuses, in band, naming a vertex. Red where the plane arm's cell
    /// reading is dropped.
    #[test]
    fn only_the_cell_reading_off_refuses_naming_a_vertex() {
        let (mut body, wall, _) = risen_wall(1.5 * eps());
        let up = up(&body, wall);
        *body.surface_mut(key(&body, wall)).unwrap() = plane_y(0.0, up);
        let kept = body.add_surface(plane_y(0.0, up));
        let refusal =
            offered(&body, wall, kept).expect_err("a vertex 1.5ε off the one plane both describe");
        println!("cell alone: {refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::InBand(_)),
            "{refusal}"
        );
        assert!(
            matches!(
                refusal.cell,
                crate::EntityId::Vertex(_) | crate::EntityId::Edge(_)
            ),
            "{refusal}"
        );
        assert!((off(&refusal) - 1.5).abs() < 1e-6, "{refusal}");
    }

    /// **A cell at the band's edge is read as the write gate reads it.**
    /// A wall of strips standing 0, 0, −0.1, −0.3, −0.6, −1.0 and
    /// −(0.5 + d) ε off `y = 0`: the second strip's record holds the last
    /// strip's outer end at `d` ε. Over 9 values of `d` across
    /// [0.98, 1.02], the last strip offered that record alone either holds
    /// and the act certifies, or refuses in band, naming an edge only
    /// where the certificate's reader reads it in its gap. Both endings
    /// occur at every ε, since the scan straddles 1.0ε by far more than
    /// any rounding. Red where the class reads an edge by its point
    /// margins alone: the act then refuses with the kernel-defect wording.
    #[test]
    fn a_cell_at_the_band_edge_is_read_with_the_gates_instrument() {
        let (mut held, mut refused) = (0, 0);
        for k in 0..=8 {
            let d = 0.98 + 0.005 * f64::from(k);
            let mut profile: Vec<(f64, f64)> = [0.0, 0.0, -0.1, -0.3, -0.6, -1.0, -0.5 - d]
                .iter()
                .enumerate()
                .map(|(i, &y)| (i as f64, y * eps()))
                .collect();
            profile.extend([(6.0, 1.0), (0.0, 1.0)]);
            let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
            let (mut body, strips) = (prism.body, prism.side_faces);
            let kept = key(&body, strips[1]);
            match offered(&body, strips[5], kept) {
                Err(refusal) => {
                    refused += 1;
                    assert!(
                        matches!(refusal.reading, ClassReading::InBand(_)),
                        "d {d}: {refusal}"
                    );
                    // A vertex's point margin can read just past ε itself;
                    // an edge named is one the certificate's reader reads
                    // in its gap.
                    if let crate::EntityId::Edge(edge) = refusal.cell {
                        let curve = body.proven_edge(edge).certified().unwrap();
                        let read = geom_brep::edge_operand(
                            curve.carrier(),
                            curve.params(),
                            body.get_surface(kept).unwrap(),
                            band(),
                        );
                        assert!(
                            matches!(read, Err(geom_brep::BandRefusal::Gap(_))),
                            "d {d}: the edge named is one the certificate reads in its gap: \
                             {read:?}"
                        );
                    }
                }
                Ok(token) => {
                    held += 1;
                    let token = token.expect("two records");
                    body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol())
                        .unwrap_or_else(|e| {
                            panic!("d {d}: a class the reading holds certifies: {e}")
                        });
                }
            }
        }
        assert!(held > 0 && refused > 0, "held {held}, refused {refused}");
    }

    /// **The description reading, alone.** The same risen wall, its own
    /// record restated as `y = 0` and offered the risen plane its
    /// vertices lie on: every cell is on the kept record, so the cell
    /// reading is Zero everywhere, and the own description stands 1.5ε
    /// off it at `x = 1`, opposite to the tilt, so the description
    /// reading refuses in band. Red where the plane arm's description
    /// reading is dropped.
    #[test]
    fn only_the_description_reading_off_refuses() {
        let (mut body, wall, risen) = risen_wall(1.5 * eps());
        let up = up(&body, wall);
        *body.surface_mut(key(&body, wall)).unwrap() = plane_y(0.0, up);
        let refusal = offered(&body, wall, risen)
            .expect_err("the own plane stands 1.5ε off the record its cells lie on");
        println!("description alone: {refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::InBand(_)),
            "{refusal}"
        );
        assert!((off(&refusal) - 1.5).abs() < 1e-6, "{refusal}");
        // Its own plane left as it was, the wall holds the risen record:
        // the refusal is the restated description's, not the fixture's.
        let (body, wall, risen) = risen_wall(1.5 * eps());
        assert_eq!(offered(&body, wall, risen).map(|t| t.is_some()), Ok(true));
    }

    /// **Planes: the description reading against two records.** Both
    /// strips' cells stand at `y = 0`; the first record is restated at
    /// `y = −0.8ε` and the second at `y = +0.8ε`. Every cell is within
    /// 0.8ε of either record, so the cell reading holds both ways; the
    /// two descriptions stand 1.6ε apart, so the description reading
    /// refuses, in band. Red where it is dropped.
    #[test]
    fn planes_whose_cells_hold_but_whose_descriptions_stand_apart_refuse() {
        let (mut body, wall) = flat_wall(2);
        let up = up(&body, wall[0]);
        *body.surface_mut(key(&body, wall[0])).unwrap() = plane_y(-0.8 * eps(), up);
        *body.surface_mut(key(&body, wall[1])).unwrap() = plane_y(0.8 * eps(), up);
        let refusal = body
            .run_token(&wall, band())
            .expect_err("two descriptions 1.6ε apart are no one record");
        println!("planes apart: {refusal}");
        assert!(matches!(refusal.reading, ClassReading::InBand(_)));
        assert!((off(&refusal) - 1.6).abs() < 1e-6, "{refusal}");
    }

    /// **Planes facing apart read the turned chart.** As above, with
    /// the second record's chart turned (its normal reversed and its
    /// face's sense with it). The description reading turns the own
    /// chart, so it reads the same 1.6ε. Red where the reading ignores
    /// the facing: `o − k` then reads zero at every cell.
    #[test]
    fn planes_facing_apart_read_the_turned_chart() {
        let (mut body, wall) = flat_wall(2);
        let up = up(&body, wall[0]);
        *body.surface_mut(key(&body, wall[0])).unwrap() = plane_y(-0.8 * eps(), up);
        *body.surface_mut(key(&body, wall[1])).unwrap() = plane_y(0.8 * eps(), -up);
        let f = body.get_face_mut(wall[1]).unwrap();
        f.sense = !f.sense;
        let refusal = body
            .run_token(&wall, band())
            .expect_err("two descriptions 1.6ε apart are no one record");
        println!("planes facing apart: {refusal}");
        assert!(matches!(refusal.reading, ClassReading::InBand(_)));
        assert!((off(&refusal) - 1.6).abs() < 1e-6, "{refusal}");
    }

    /// **The first listed record that holds is kept** (DESIGN
    /// `[operations.operators]`). A wall of three strips on three
    /// records, every cell on every one: listed in wall order the first
    /// strip's record is kept, listed in reverse the third's. Red where
    /// the mint keeps any but the first listed that holds.
    #[test]
    fn the_first_listed_record_that_holds_is_kept() {
        let (body, wall) = flat_wall(3);
        let wearer = |f: FaceKey| {
            let record = body.get_face(f).unwrap();
            Wearer {
                record: record.surface,
                face: f,
                facing: record.sense.same_sense(),
                moves: [f].into(),
            }
        };
        for listed in [[0, 1, 2], [2, 1, 0], [1, 2, 0]] {
            let class: Vec<Wearer> = listed.iter().map(|&i| wearer(wall[i])).collect();
            let token = mint(&body, &class, band())
                .expect("every record holds")
                .expect("three records");
            assert_eq!(
                token.kept(),
                key(&body, wall[listed[0]]),
                "listed {listed:?}: the first listed"
            );
        }
    }

    /// **A record that does not hold is passed over.** A half-dome wall:
    /// the first strip's record misses the far end by 1.2ε and the
    /// second's holds every cell, so the second is kept. Red where the
    /// mint keeps the first listed whether or not it holds.
    #[test]
    fn a_record_that_does_not_hold_is_passed_over() {
        use crate::one_record::moved_closure;
        let y = [0.0, 0.0, -0.12, -0.36, -0.72, -1.2];
        let mut profile: Vec<(f64, f64)> = y
            .iter()
            .enumerate()
            .map(|(i, &y)| (i as f64, y * eps()))
            .collect();
        profile.push((5.0, 1.0));
        profile.push((0.0, 1.0));
        let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
        let body = &prism.body;
        let wearer = |f: FaceKey| {
            let record = body.get_face(f).unwrap();
            Wearer {
                record: record.surface,
                face: f,
                facing: record.sense.same_sense(),
                moves: moved_closure(body, &[f]),
            }
        };
        let class: Vec<Wearer> = prism.side_faces[..5].iter().map(|&f| wearer(f)).collect();
        let token = mint(body, &class, band())
            .expect("the second record holds")
            .expect("five records");
        assert_eq!(
            token.kept(),
            key(body, prism.side_faces[1]),
            "the first record that holds"
        );
    }

    /// **A disc's rim is read on its whole circle.** A disc of radius 1
    /// planted in a brick's top, its circle closed at the one vertex at
    /// angle 0, read against a record tilted by `rise` at the rim about
    /// an in-plane axis at angle `alpha` from the vertex. The rim's true
    /// rise off the record is `rise` at every `alpha`, so 1.05ε refuses
    /// in band at every `alpha`, between the circle's certification
    /// samples too; 0.9ε holds. Red where a planar face's curved edge is
    /// read at its samples (at `alpha = 22.5°` they see 0.970ε).
    #[test]
    fn a_disc_tilted_between_its_circles_samples_refuses() {
        use crate::test_support_fixtures::{plane, plant_disc_face};
        let read = |alpha: f64, rise: f64| {
            let p = prism_z::<f64>(
                &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
                0.0,
                1.0,
                tol(),
            );
            let mut body = p.body;
            let outer = body.get_face(p.top_face).unwrap().outer;
            let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
            else {
                panic!("the top's outer loop is a cycle");
            };
            let disc =
                plant_disc_face(&mut body, first, Point3::new(2.0, 2.0, 1.0), 1.0, tol()).face;
            // The record's normal ∝ z + θ·(a × z), a = (cos α, sin α, 0):
            // a point of the rim at angle φ stands −θ·sin(φ − α) off it.
            let (nx, ny) = (rise * alpha.sin(), -rise * alpha.cos());
            let at = |x: f64, y: f64| Point3::new(2.0 + x, 2.0 + y, 1.0 - (nx * x + ny * y));
            let kept = body.add_surface(plane(
                &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                tol(),
            ));
            offered(&body, disc, kept).map(|t| t.is_some())
        };
        for k in 0..16 {
            let alpha = core::f64::consts::PI * f64::from(k) / 16.0;
            let refusal = read(alpha, 1.05 * eps()).expect_err("the rim stands 1.05ε off");
            assert!(
                matches!(refusal.reading, ClassReading::InBand(_))
                    && matches!(
                        refusal.cell,
                        crate::EntityId::Edge(_) | crate::EntityId::Vertex(_)
                    ),
                "alpha {alpha}: {refusal}"
            );
            assert_eq!(
                read(alpha, 0.9 * eps()),
                Ok(true),
                "alpha {alpha}: 0.9ε holds"
            );
        }
    }

    /// The half disc's kept plane: through its centre, tilted by `t`
    /// toward the rim direction `th`.
    fn tilted(t: f64, th: f64) -> Surface<f64> {
        let n = Vec3::new(-t * th.cos(), -t * th.sin(), 1.0);
        let n = n * (1.0 / n.norm());
        let x = Vec3::new(1.0, 0.0, -n.x / n.z);
        let x = x * (1.0 / x.norm());
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), n, x),
        }
    }

    /// The largest tilt toward `th`, of `[0.9ε, 1.3ε]`, at which the half
    /// disc `cap` offered [`tilted`] holds, bisected `steps` times, and
    /// the least that does not.
    fn largest_holding_tilt(body: &mut Body<f64>, cap: FaceKey, th: f64, steps: u32) -> (f64, f64) {
        let (mut lo, mut hi) = (0.9 * eps(), 1.3 * eps());
        let mut holds_at = |t: f64| {
            let kept = body.add_surface(tilted(t, th));
            offered(body, cap, kept).is_ok()
        };
        assert!(holds_at(lo), "rim direction {th}: a tilt of 0.9ε holds");
        for _ in 0..steps {
            let mid = 0.5 * (lo + hi);
            if holds_at(mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        (lo, hi)
    }

    /// **A planar face bounded by an arc is read on its whole arc.** A
    /// unit half disc in `z = 0`; the kept plane passes through its
    /// centre, tilted by `t` toward the rim direction `th`. The face's
    /// farthest point from the kept plane is the rim point at `th`, `t`
    /// off. Over 96 rim directions, the largest tilt that holds, bisected,
    /// never puts a rim point more than ε off, and at every eighth
    /// direction the class held there certifies at the act's gate. Red where the arc is read at its
    /// samples (it then holds one 1.015ε off), or where the class holds a
    /// tilt the gate refuses.
    #[test]
    fn a_planar_face_with_an_arc_edge_is_read_on_its_whole_arc() {
        let (mut body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
        let mut worst = (0.0_f64, 0.0_f64);
        for j in 0..96 {
            let th = core::f64::consts::PI * (f64::from(j) + 0.5) / 96.0;
            let (lo, _) = largest_holding_tilt(&mut body, cap, th, 8);
            let holds = lo / eps();
            if holds > worst.0 {
                worst = (holds, th);
            }
            // The act at every eighth direction: each certifies the arc
            // anew.
            if j % 8 != 0 {
                continue;
            }
            let (mut acted, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
            let kept = acted.add_surface(tilted(lo, th));
            let token = offered(&acted, cap, kept)
                .expect("the bisection's holding tilt")
                .expect("two records");
            acted
                .one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol())
                .unwrap_or_else(|e| {
                    panic!("rim direction {th}: a held tilt {holds}ε certifies: {e}")
                });
        }
        println!(
            "half disc: the class holds a rim point up to {:.3}ε off the kept plane \
             (rim direction {:.4} rad)",
            worst.0, worst.1
        );
        assert!(worst.0 <= 1.0 + 1e-9, "a rim point {}ε off holds", worst.0);
        assert!(
            worst.0 >= 0.95,
            "the class holds a rim point near ε: {}",
            worst.0
        );
    }

    /// **An edge the certificate's reader cannot decide is not read.** The
    /// half disc, its kept plane tilted toward each of 24 rim directions
    /// just past the largest tilt that holds: the rim stands ε off to
    /// within rounding, where the within-band reader's enclosure reaches a
    /// verdict on the arc or none, as the digits of ε and the direction
    /// fall. The class refuses as the reader does at that record: typed, a
    /// limit naming the arc (`ClassUnread::EdgeUnread`), where the reader
    /// reaches no verdict, which some direction meets, and in band where
    /// it reads the arc there. Red where the class takes the reader's
    /// limit as a hold (the gate then refuses the act with the
    /// kernel-defect wording) or as a reading in band.
    #[test]
    fn an_edge_the_certificates_reader_cannot_decide_refuses_as_a_limit() {
        let mut limits = 0;
        for j in 0..24 {
            let th = core::f64::consts::PI * (f64::from(j) + 0.5) / 24.0;
            let (mut body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
            let (_, hi) = largest_holding_tilt(&mut body, cap, th, 60);
            let kept = body.add_surface(tilted(hi, th));
            let refusal = offered(&body, cap, kept).expect_err("the least tilt that does not hold");
            let crate::EntityId::Edge(arc) = refusal.cell else {
                panic!("rim direction {th}: an edge is named: {refusal}");
            };
            let curve = body.proven_edge(arc).certified().unwrap();
            let read = geom_brep::edge_operand(
                curve.carrier(),
                curve.params(),
                body.get_surface(kept).unwrap(),
                band(),
            );
            if matches!(read, Err(geom_brep::BandRefusal::Limit(_))) {
                limits += 1;
                assert!(
                    matches!(
                        refusal.reading,
                        ClassReading::Unread(ClassUnread::EdgeUnread)
                    ),
                    "rim direction {th}: the reader reaches no verdict on the arc: {refusal}"
                );
                assert_eq!(
                    refusal.refusal(),
                    geom_core::ladder::Refusal::Limit,
                    "rim direction {th}: {refusal}"
                );
            } else {
                assert!(
                    matches!(refusal.reading, ClassReading::InBand(_)),
                    "rim direction {th}: the reader reads the arc, {read:?}: {refusal}"
                );
            }
        }
        println!("half disc: the reader reaches no verdict at {limits} of 24 rim directions");
        assert!(limits > 0, "some rim direction meets the reader's limit");
    }

    /// A prism whose front wall is two narrow strips with every vertex
    /// on the unit cylinder about `z`, the chords' sagitta `sagitta`.
    fn arc_wall(sagitta: f64) -> (Body<f64>, [FaceKey; 2]) {
        let step = (8.0 * sagitta).sqrt();
        let at = |i: f64| ((i * step).sin(), -(i * step).cos());
        let (a, b, c) = (at(-1.0), at(0.0), at(1.0));
        let prism = prism_z::<f64>(&[a, b, c, (c.0, 0.0), (a.0, 0.0)], 0.0, 1.0, tol());
        (prism.body, [prism.side_faces[0], prism.side_faces[1]])
    }

    fn cylinder(centre: Point3<f64>, axis: Vec3<f64>, radius: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(centre, axis, Vec3::new(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture(radius, tol()),
        }
    }

    /// The arc wall at `sagitta`, the first strip on the unit cylinder
    /// and the second on `second`, read as a merge's run.
    fn curved_at(
        sagitta: f64,
        second: Surface<f64>,
    ) -> Result<Option<crate::SurfaceKey>, ClassUnheld> {
        let (mut body, wall) = arc_wall(sagitta);
        let z = Vec3::new(0.0, 0.0, 1.0);
        *body.surface_mut(key(&body, wall[0])).unwrap() = cylinder(Point3::origin(), z, 1.0);
        *body.surface_mut(key(&body, wall[1])).unwrap() = second;
        let first = key(&body, wall[0]);
        body.run_token(&wall, band()).map(|t| {
            t.map(|t| {
                assert_eq!(t.kept(), first);
                t.kept()
            })
        })
    }

    fn curved(second: Surface<f64>) -> Result<Option<crate::SurfaceKey>, ClassUnheld> {
        curved_at(0.01 * eps(), second)
    }

    /// **The curved arm refuses on the region reading alone.** Two
    /// strips whose cells all lie on the unit cylinder. The second record
    /// restated as that cylinder holds; with its radius 1.6ε larger,
    /// every cell still reads Zero against the first record and only the
    /// region reading refuses, naming the face, and 20ε larger the same,
    /// since a bound shows no cell off; a plane reads nothing, saying the two are two kinds and
    /// offering no tolerance. Red where the region reading is dropped,
    /// reads zero, or where an unread class acts.
    #[test]
    fn the_curved_arm_refuses_on_the_region_reading_alone() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let o = Point3::origin();
        assert!(
            curved(cylinder(o, z, 1.0)).unwrap().is_some(),
            "one cylinder holds"
        );
        assert!(
            curved(cylinder(o, z, 1.0 + 0.5 * eps())).unwrap().is_some(),
            "0.5ε holds"
        );
        let in_band = curved(cylinder(o, z, 1.0 + 1.6 * eps())).unwrap_err();
        println!("curved in band: {in_band}");
        assert!(
            matches!(in_band.reading, ClassReading::Bounded(_)),
            "{in_band}"
        );
        assert!(
            matches!(in_band.cell, crate::EntityId::Face(_)),
            "{in_band}"
        );
        let past = curved(cylinder(o, z, 1.0 + 20.0 * eps())).unwrap_err();
        println!("curved past the band: {past}");
        assert!(
            matches!(past.reading, ClassReading::Bounded(_))
                && matches!(past.cell, crate::EntityId::Face(_)),
            "the bound alone refuses, and shows no cell off: {past}"
        );
        let unread = curved(plane_y(-1.0, -1.0)).unwrap_err();
        println!("two kinds: {unread}");
        assert!(
            matches!(
                unread.reading,
                ClassReading::Unread(ClassUnread::TwoKinds { .. })
            ),
            "{unread}"
        );
        let said = unread.to_string();
        assert!(
            !said.contains("tighten ε") && !said.contains("has no bound"),
            "an unread class offers no tolerance: {said}"
        );
        let text = said + &in_band.to_string() + &past.to_string();
        assert!(
            !text.contains("kernel defect")
                && !text.contains(geom_core::KERNEL_DEFECT_ENDING)
                && !text.contains("no valid body"),
            "{text}"
        );
    }

    /// **The curved arm reads its cells.** The arc wall with chords of
    /// sagitta 2ε, both strips on the one unit cylinder (two records):
    /// the region reading is Zero, and the second strip's chord stands
    /// 2ε inside the kept cylinder at its middle sample, so the cell
    /// reading refuses in band, naming an edge. Red where the curved
    /// arm's cell reading is dropped.
    #[test]
    fn the_curved_arm_reads_its_cells_where_the_descriptions_agree() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let refusal = curved_at(2.0 * eps(), cylinder(Point3::origin(), z, 1.0))
            .expect_err("a chord 2ε inside the cylinder");
        println!("curved cells: {refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::InBand(_)),
            "{refusal}"
        );
        assert!(
            matches!(refusal.cell, crate::EntityId::Edge(_)),
            "{refusal}"
        );
    }

    /// The two strips of a wall, each on a unit cylinder's record of its own,
    /// and the faces beside the first and the second. The edge between each
    /// strip of `charted` and the face beside it has its image on the strip's
    /// cylinder, and that face is on a net.
    fn strips_beside_nets(charted: [bool; 2]) -> (Body<f64>, [FaceKey; 2]) {
        let step = (0.08 * eps()).sqrt();
        let at = |i: f64| ((i * step).sin(), -(i * step).cos());
        let (a, b, c) = (at(-1.0), at(0.0), at(1.0));
        let prism = prism_z::<f64>(&[a, b, c, (c.0, 0.0), (a.0, 0.0)], 0.0, 1.0, tol());
        let (mut body, sides) = (prism.body, prism.side_faces);
        for wall in [sides[0], sides[1]] {
            let on = cylinder(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 1.0);
            *body.surface_mut(key(&body, wall)).unwrap() = on;
        }
        for (wall, beside) in [(sides[0], sides[4]), (sides[1], sides[2])]
            .into_iter()
            .zip(charted)
            .filter_map(|(at, charted)| charted.then_some(at))
        {
            let edge = (body
                .run_edges(&body.proven_face(wall).half_edges())
                .into_iter())
            .find(|&e| crate::wedge_reach::edge_faces(&body, e).contains(&beside))
            .unwrap();
            let on = geom_brep::EdgeDescriptionSpec::chart(key(&body, wall));
            let spec = (body.proven_edge(edge).certified().unwrap()).restated_as(on);
            body.set_edge_curve(edge, spec, tol()).unwrap();
            *body.surface_mut(key(&body, beside)).unwrap() = net_y(0.0, 1.0);
        }
        (body, [sides[0], sides[1]])
    }

    /// **A record that would leave an edge on a pair that nothing certifies is
    /// passed over**, a cylinder beside a spline: the next listed is kept
    /// where it leaves none, and where each leaves one the class refuses,
    /// naming the edge. With none the first is kept.
    ///
    /// Red where the act is left to find it, as a kernel defect.
    #[test]
    fn a_record_that_leaves_an_edge_unstated_is_passed_over() {
        for (charted, want) in [
            ([false, false], Some(0)),
            ([false, true], Some(1)),
            ([true, false], Some(0)),
            ([true, true], None),
        ] {
            let (body, walls) = strips_beside_nets(charted);
            match (body.run_token(&walls, band()), want) {
                (Ok(Some(token)), Some(i)) => {
                    assert_eq!(token.kept(), key(&body, walls[i]), "{charted:?}");
                }
                (Err(refusal), None) => {
                    assert_eq!(
                        refusal.reading,
                        ClassReading::Unread(ClassUnread::EdgeUnstated),
                        "{refusal}"
                    );
                    assert!(matches!(refusal.cell, crate::EntityId::Edge(_)));
                }
                (read, _) => panic!("{charted:?}: {read:?}"),
            }
        }
    }

    /// A wall on a net, whose upright edge at `x = 1` has its image on that
    /// net: offered another net, the edge has nothing to be described by there
    /// beside a cylinder, and a plane beside it certifies it. Described as an
    /// intersection it is carried, and is no such edge.
    #[test]
    fn an_edge_of_a_net_beside_a_cylinder_is_unstated_on_another_net() {
        let round = || cylinder(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), 1.0);
        for (image, curved, unstated) in [
            (true, true, true),
            (true, false, false),
            (false, true, false),
        ] {
            let (mut body, wall, kept) = wall_on_nets(0.0, 0.0);
            let own = key(&body, wall);
            let (edge, curve) = (body.run_edges(&body.proven_face(wall).half_edges()))
                .into_iter()
                .map(|e| (e, body.proven_edge(e).certified().unwrap().clone()))
                .find(|(_, c)| {
                    let (t0, t1) = c.params();
                    [t0, t1]
                        .iter()
                        .all(|&t| (c.carrier().eval(t).x - 1.0).abs() < 1e-12)
                })
                .unwrap();
            if image {
                // The net runs from -1 to 2 each way, and down y as it stands.
                let (t0, t1) = curve.params();
                let v = |t: f64| (curve.carrier().eval(t).z + 1.0) / 3.0;
                let column = geom_brep::Pcurve::iso_column(2.0 / 3.0, (v(t0), v(t1)), (t0, t1));
                let on = geom_brep::EdgeDescriptionSpec::chart_image(own, column);
                let mut torn = body.begin_surgery_on_a_torn_body();
                torn.set_edge_curve(edge, curve.restated_as(on), tol())
                    .unwrap();
            }
            let [a, b] = crate::wedge_reach::edge_faces(&body, edge);
            let beside = if a == wall { b } else { a };
            if curved {
                *body.surface_mut(key(&body, beside)).unwrap() = round();
            }
            let read = offered(&body, wall, kept).map_err(|refusal| refusal.reading);
            let why = ClassReading::Unread(ClassUnread::EdgeUnstated);
            match read {
                Ok(_) => assert!(!unstated, "{image}, {curved}"),
                Err(reading) => assert!(unstated && reading == why, "{reading:?}"),
            }
        }
    }

    /// **A tilted axis is levered at the face's reach.** The second
    /// record is the unit cylinder tilted by `t` about the x-axis
    /// through the wall's mid height. The strips reach 0.5 either side
    /// of the pivot, so the true displacement over the face is about
    /// `0.5·t`; the reading turns no later than `t = 2.1ε`. Red where
    /// the cylinder bound drops its tilt term.
    #[test]
    fn a_tilted_axis_reads_at_the_faces_reach() {
        let mut turned = None;
        for k in 1..60 {
            let t = 0.1 * f64::from(k) * eps();
            let axis = Vec3::new(0.0, t.sin(), t.cos());
            let centre = Point3::new(0.0, -0.5 * t.sin(), 0.5 - 0.5 * t.cos());
            let got = curved(cylinder(centre, axis, 1.0));
            if let Err(refusal) = got {
                turned = Some((t / eps(), refusal.to_string()));
                break;
            }
        }
        let (t, text) = turned.expect("a tilt of 6ε refuses");
        println!(
            "tilt first refuses at {t}ε (true displacement over the face ≈ {}ε): {text}",
            0.5 * t
        );
        assert!(
            t <= 2.1,
            "the tilt reads no later than the face's own reach: {t}"
        );
    }

    /// **A cylinder sheet is read over its region against a shifted
    /// record.** A cylinder wall sheet about azimuth π/2 is offered a
    /// second cylinder record, the same cylinder shifted `d` along +x.
    /// The sheet's cells stand `d·cos u ≤ 0.17·d` off it, so at
    /// `d = 3ε` every cell reads Zero and only the description's bound
    /// over the region (`d`) does not: the class refuses on the bound,
    /// naming the face. At `d = 0.5ε` it holds; at `d = 30ε`
    /// some cells are measured in band, and one of them is named before the
    /// face, whose larger number is only a bound. Red where the curved
    /// arm's bound reads zero or nothing, or outranks a measured cell.
    #[test]
    fn a_cylinder_sheet_is_read_over_its_region_against_a_shifted_record() {
        use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet};
        let read = |d: f64| {
            let mut body = Body::<f64>::new();
            let face = cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(1.0),
                (1.4, 1.7),
                (0.0, 1.0),
                tol(),
            );
            let shifted = CylFrame {
                origin: Point3::new(d, 0.0, 0.0),
                ..CylFrame::canonical(1.0)
            };
            let kept = body.add_surface(shifted.surface(tol()));
            (offered(&body, face, kept).map(|t| t.is_some()), face)
        };
        let (held, _) = read(0.5 * eps());
        assert_eq!(held, Ok(true), "half an ε apart: the shifted record holds");
        let (in_band, face) = read(3.0 * eps());
        let refusal = in_band.expect_err("3ε apart over the region");
        println!("cylinder sheet 3ε: {refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::Bounded(_))
                && refusal.cell == crate::entity::EntityId::Face(face),
            "the description's bound, naming the face: {refusal}"
        );
        let (past, _) = read(30.0 * eps());
        let refusal = past.expect_err("30ε apart");
        println!("cylinder sheet 30ε: {refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::InBand(_))
                && !matches!(refusal.cell, crate::entity::EntityId::Face(_))
                && off(&refusal) < 6.0,
            "a cell measured about 5ε off, before the face's bound of 30ε: {refusal}"
        );
    }

    /// The plane `y = y` over `[−1, 2]²` of `x` and `z` as a net, its
    /// normal `up`.
    fn net_y(y: f64, up: f64) -> Surface<f64> {
        let knots = |at: f64| {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, at, 1.0, 1.0], 1).unwrap()
        };
        let control = [-1.0, 0.5, 2.0]
            .into_iter()
            .flat_map(|x| [-1.0, 0.5, 2.0].map(|z| Point3::new(x, y, z)))
            .collect();
        let net = geom::NurbsSurface::new(knots(0.5), knots(0.5), control, vec![1.0; 9]).unwrap();
        // The first direction runs along x and the second along z, so the
        // chart faces down y.
        let net = if up < 0.0 { net } else { net.reversed_u() };
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// A brick, its front wall on the net at `y = own`, with its
    /// edges certified against that surface as a plane, and a second
    /// record on the net at `y = kept`.
    fn wall_on_nets(own: f64, kept: f64) -> (Body<f64>, FaceKey, crate::SurfaceKey) {
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let prism = prism_z::<f64>(&square, 0.0, 1.0, tol());
        let (mut body, wall) = (prism.body, prism.side_faces[0]);
        let up = up(&body, wall);
        *body.surface_mut(key(&body, wall)).unwrap() = plane_y(own, up);
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
        *body.surface_mut(key(&body, wall)).unwrap() = net_y(own, up);
        let kept = body.add_surface(net_y(kept, up));
        (body, wall, kept)
    }

    /// **Two splines: the face by the nets' gap.** A wall whose edges lie
    /// on its own net, offered a record `d` off it: held within ε, and
    /// past it, in the band or beyond, not shown to be on it, the face named:
    /// the gap is the most that the two part, so it never shows them apart.
    /// Red where the nets' gap is dropped, read at the wrong band, or
    /// answered on its far side.
    #[test]
    fn a_wall_on_a_net_is_read_by_the_nets_gap() {
        for (d, want) in [
            (0.0, "held"),
            (0.99, "held"),
            (1.01, "not shown"),
            (10.1, "not shown"),
        ] {
            let (body, wall, kept) = wall_on_nets(0.0, d * eps());
            let read = match offered(&body, wall, kept) {
                Ok(token) => {
                    assert!(token.is_some());
                    "held"
                }
                Err(refusal) => {
                    assert!((off(&refusal) - d).abs() < 1e-6, "{refusal}");
                    assert_eq!(refusal.cell, crate::EntityId::Face(wall), "{refusal}");
                    match refusal.reading {
                        ClassReading::Bounded(_) => "not shown",
                        ClassReading::InBand(_) => "in band",
                        ClassReading::Definite(_) => "off",
                        ClassReading::Unread(why) => panic!("{why:?}"),
                    }
                }
            };
            assert_eq!(read, want, "{d} band widths");
        }
    }

    /// **Two splines: a cell by the gap and what it was from its own.** The
    /// wall's edges stand 0.6ε off its net on one side, as their
    /// certificates hold, and the offered record 0.6ε off it on the other.
    /// The nets alone hold it, and the edges stand 1.2ε from the record.
    /// Offered on the edges' side of the net, they lie on it, and the bound
    /// still reads 1.2ε: it holds no direction. Red where the certificate's
    /// reading is left out of the bound.
    #[test]
    fn an_edge_off_its_own_net_is_charged_beside_the_gap() {
        for kept in [1.2, 0.0] {
            let (body, wall, kept) = wall_on_nets(0.6 * eps(), kept * eps());
            let refusal = offered(&body, wall, kept).expect_err("the edges may stand 1.2ε off");
            assert!(
                matches!(refusal.reading, ClassReading::Bounded(_)),
                "{refusal}"
            );
            assert!((off(&refusal) - 1.2).abs() < 1e-6, "{refusal}");
            assert!(
                matches!(refusal.cell, crate::EntityId::Edge(_)),
                "an edge is named: {refusal}"
            );
        }
        let (body, wall, kept) = wall_on_nets(0.3 * eps(), 0.6 * eps());
        assert_eq!(offered(&body, wall, kept).map(|t| t.is_some()), Ok(true));
    }

    /// **Two splines: a vertex by how far it stands from its edge's end
    /// too.** The nets stand 0.6ε apart, the wall's edges lie on its own, and
    /// one vertex is moved 0.6ε off the ends that meet it. Red where the
    /// vertex is read as its edge is.
    #[test]
    fn a_vertex_off_its_edges_end_is_charged_beside_the_gap() {
        let (mut body, wall, kept) = wall_on_nets(0.0, 0.6 * eps());
        let v = body.face(wall).unwrap().boundary().next().unwrap().vertex();
        let point = body.get_vertex(v).unwrap().point;
        body.points.get_mut(point).unwrap().y += 0.6 * eps();
        let refusal = offered(&body, wall, kept).expect_err("the vertex may stand 1.2ε off");
        assert_eq!(refusal.cell, crate::EntityId::Vertex(v), "{refusal}");
        assert!((off(&refusal) - 1.2).abs() < 1e-6, "{refusal}");
    }

    /// **A cell's bound past the band is undecided, never off**: the nets
    /// stand 0.6ε apart and one vertex is moved 30ε off the ends that meet
    /// it, so the triangle's sum says how far from the record it can be and
    /// not how far it is. Red where the bound's far side is an answer.
    #[test]
    fn a_vertex_whose_bound_is_past_the_band_is_not_said_to_be_off() {
        let (mut body, wall, kept) = wall_on_nets(0.0, 0.6 * eps());
        let v = body.face(wall).unwrap().boundary().next().unwrap().vertex();
        let point = body.get_vertex(v).unwrap().point;
        body.points.get_mut(point).unwrap().y += 30.0 * eps();
        let refusal = offered(&body, wall, kept).expect_err("nothing shows the vertex on it");
        assert_eq!(refusal.cell, crate::EntityId::Vertex(v), "{refusal}");
        assert!(
            matches!(refusal.reading, ClassReading::Bounded(_)),
            "{refusal}"
        );
        assert!((off(&refusal) - 30.6).abs() < 1e-6, "{refusal}");
        let said = refusal.to_string();
        assert!(
            said.contains("is not shown to stand on it")
                && said.contains("cannot be read against every cell")
                && said.contains("the reading's reach, not the input's geometry"),
            "{said}"
        );
        assert!(
            !said.contains("no record they wear holds") && !said.contains("is to blame"),
            "a bound blames no geometry: {said}"
        );
    }

    /// **A curved edge of a planar face is read by its cover, a bound**: a
    /// disc's own plane is tilted against the kept one, past K·ε at the
    /// rim, while its cells lie on the kept one. The rim's cover shows it
    /// not on the record and never off it. The disc's one vertex is
    /// measured, and stands where the tilt puts it at most half as far, in
    /// band: it is the cell named, though the rim's bound is larger. Red
    /// where a cover's bound is an answer, or outranks a measured cell.
    #[test]
    fn a_curved_edges_cover_shows_nothing_off_and_yields_to_a_measured_cell() {
        use crate::test_support_fixtures::{plane, plant_disc_face};
        // The rim's farthest point stands `rise` off, and the vertex
        // `rise·|cos(turn)|`.
        let read = |rise: f64, turn: f64| {
            let p = prism_z::<f64>(
                &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
                0.0,
                1.0,
                tol(),
            );
            let mut body = p.body;
            let outer = body.get_face(p.top_face).unwrap().outer;
            let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary
            else {
                panic!("the top's outer loop is a cycle");
            };
            let disc =
                plant_disc_face(&mut body, first, Point3::new(2.0, 2.0, 1.0), 1.0, tol()).face;
            let v = body.face(disc).unwrap().boundary().next().unwrap().vertex();
            let foot = crate::readback::vertex_point(&body, v).unwrap();
            let start = (foot.y - 2.0).atan2(foot.x - 2.0);
            let (nx, ny) = (rise * (start + turn).cos(), rise * (start + turn).sin());
            let at = |x: f64, y: f64| Point3::new(2.0 + x, 2.0 + y, 1.0 + nx * x + ny * y);
            let kept = body.get_surface(key(&body, disc)).unwrap().clone();
            let kept = body.add_surface(kept);
            *body.surface_mut(key(&body, disc)).unwrap() = plane(
                &[at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)],
                tol(),
            );
            (
                offered(&body, disc, kept).expect_err("the own plane tilts past ε"),
                v,
            )
        };
        let quarter = core::f64::consts::FRAC_PI_2;
        let (refusal, _) = read(20.0 * eps(), quarter);
        assert!(
            matches!(refusal.reading, ClassReading::Bounded(_))
                && matches!(refusal.cell, crate::EntityId::Edge(_)),
            "the vertex lies on it, and the rim's cover shows none of it off: {refusal}"
        );
        assert!(off(&refusal) >= 20.0 - 1e-6, "{refusal}");
        let (refusal, v) = read(8.0 * eps(), core::f64::consts::FRAC_PI_3);
        assert!(
            matches!(refusal.reading, ClassReading::InBand(_))
                && refusal.cell == crate::EntityId::Vertex(v),
            "the measured vertex, 4ε off, before the rim's bound of 8ε: {refusal}"
        );
        let (refusal, v) = read(30.0 * eps(), 0.0);
        assert!(
            matches!(refusal.reading, ClassReading::Definite(_))
                && refusal.cell == crate::EntityId::Vertex(v),
            "the measured vertex, 30ε off, is off: {refusal}"
        );
    }

    /// Every edge of `wall` with the key `of` gives for each its
    /// description names, its certificate as it was.
    fn rename(
        body: &mut Body<f64>,
        wall: FaceKey,
        of: impl Fn(crate::SurfaceKey) -> crate::SurfaceKey,
    ) {
        for he in body.proven_face(wall).half_edges() {
            let edge = body.get_half_edge(he).unwrap().edge;
            let curve = body.proven_edge(edge).certified().unwrap();
            let named = curve.with_remapped_surfaces_total(&of);
            let curve = body.add_curve(named);
            body.get_edge_mut(edge).unwrap().curve = curve;
        }
    }

    /// A band a tenth of the rows' own, for a certificate that holds more
    /// than its zero width.
    fn fine() -> geom_core::Band {
        geom_core::Band::new(0.1 * eps(), eps()).unwrap()
    }

    /// Whether `kept` holds `wall` at `band`, or else how many ε off the
    /// worst cell reads and the cell.
    fn holds(
        body: &Body<f64>,
        wall: FaceKey,
        kept: crate::SurfaceKey,
        band: geom_core::Band,
    ) -> Result<(), (f64, crate::EntityId)> {
        match offered_at(body, wall, kept, band) {
            Ok(token) => {
                assert!(token.is_some(), "two records");
                Ok(())
            }
            Err(refusal) => Err((off(&refusal), refusal.cell)),
        }
    }

    /// **Two splines: an edge is as far from the kept record as the
    /// certificate that names it says.** The two nets stand 0.9ε apart with
    /// the wall's edges midway, 0.45ε from each, as their certificates hold.
    /// Named to the kept record, or to both, they hold; named to the wall's
    /// own, they are charged the nets' gap and may stand 1.35ε off; named to
    /// no spline, with no row, nothing says where they are. Red where the kept
    /// record's name is not read, or the gap is charged beside it.
    #[test]
    fn an_edge_that_names_the_kept_record_is_read_by_its_certificate() {
        let built = || wall_on_nets(-0.45 * eps(), 0.45 * eps());
        let (body, wall, kept) = built();
        let own = key(&body, wall);
        let (edge_off, cell) = holds(&body, wall, kept, band()).expect_err("the gap is charged");
        assert!((edge_off - 1.35).abs() < 1e-6, "{edge_off}");
        assert!(matches!(cell, crate::EntityId::Edge(_)), "{cell:?}");

        let (mut body, ..) = built();
        rename(&mut body, wall, |k| if k == own { kept } else { k });
        assert_eq!(
            holds(&body, wall, kept, band()),
            Ok(()),
            "named to the kept record"
        );

        let (mut body, ..) = built();
        rename(&mut body, wall, |k| if k == own { k } else { kept });
        assert_eq!(holds(&body, wall, kept, band()), Ok(()), "named to both");

        let (mut body, ..) = built();
        let third = body.add_surface(plane_y(0.0, 1.0));
        rename(&mut body, wall, |k| if k == own { third } else { k });
        let refusal = offered(&body, wall, kept).expect_err("nothing places the edges");
        assert_eq!(
            refusal.reading,
            ClassReading::Unread(ClassUnread::EdgeUnread),
            "{refusal}"
        );
    }

    /// **An edge that names a third record is read through it.** The wall's
    /// edges are on a third net, named by it and by neither the wall's own
    /// record nor the kept one, and have no row on the wall. They stand from
    /// the kept record as far as the third does and what their certificates
    /// hold of it, whichever way the third's chart faces. Red where such an
    /// edge reads nothing, or where either part is left out.
    #[test]
    fn an_edge_that_names_a_third_record_is_read_through_it() {
        for facing in [1.0, -1.0] {
            for (gap, want) in [(0.4, true), (0.7, false)] {
                // What the edges' certificates hold of the record they name.
                let (mut body, wall, kept) = wall_on_nets(-0.45 * eps(), 0.0);
                let own = key(&body, wall);
                let up = facing * net_up(&body, wall);
                let third = body.add_surface(net_y(-gap * eps(), up));
                rename(&mut body, wall, |k| if k == own { third } else { k });
                match (holds(&body, wall, kept, band()), want) {
                    (Ok(()), true) => {}
                    (Err((off, cell)), false) => {
                        assert!((off - gap - 0.45).abs() < 1e-6, "{off}");
                        assert!(matches!(cell, crate::EntityId::Edge(_)), "{cell:?}");
                    }
                    (got, _) => panic!("the third record {gap}ε off, facing {facing}: {got:?}"),
                }
            }
        }
    }

    /// **The kept record's certificate is decided at the band, by both of
    /// its numbers.** The wall's own net is the kept record's, so no gap
    /// stands between them, and the edges name the kept one. Certified on
    /// its plane they hold their distance as a residual, and certified on
    /// the net itself as a limb. Read at a tenth of ε, half of it off holds,
    /// and five times it off refuses, an edge named. Red where either number is dropped.
    #[test]
    fn the_kept_records_certificate_is_decided_by_both_its_numbers() {
        for on_the_net in [false, true] {
            for (d, want) in [(0.05, true), (0.5, false)] {
                let (mut body, wall, spare) = wall_on_nets(d * eps(), d * eps());
                let own = key(&body, wall);
                // The write gate admits no record that no face wears.
                let net = body.surfaces.remove(spare).unwrap();
                for he in body.proven_face(wall).half_edges() {
                    let edge = body.get_half_edge(he).unwrap().edge;
                    if on_the_net {
                        let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
                        let (a, b) = crate::query::edge_ends(&body, edge);
                        let [a, b] =
                            [a, b].map(|v| crate::readback::vertex_point(&body, v).unwrap());
                        let mut spec = geom_brep::EdgeCurveSpec::line_between(a, b);
                        spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
                            pair: geom_brep::SurfacePair::new(own, if s1 == own { s2 } else { s1 }),
                            selector: geom_brep::CurveSelector::Witness(a.lerp(b, 0.5)),
                        };
                        body.set_edge_curve(edge, spec, tol()).unwrap();
                    }
                    let held = body.proven_edge(edge).certified().unwrap().certificate();
                    let (carries, other) = if on_the_net {
                        (held.limb_sup, held.max_residual)
                    } else {
                        (held.max_residual, held.limb_sup)
                    };
                    assert!((carries / eps() - d).abs() < 1e-3, "{held:?}");
                    assert!(other < 0.01 * eps(), "{held:?}");
                }
                let kept = body.add_slot(net);
                rename(&mut body, wall, |k| if k == own { kept } else { k });
                let read = holds(&body, wall, kept, fine());
                if want {
                    assert_eq!(read, Ok(()), "{d} off, on the net: {on_the_net}");
                } else {
                    let (edge_off, cell) = read.expect_err("the edges stand 0.5ε off");
                    assert!((edge_off - d).abs() < 1e-3, "{edge_off}");
                    assert!(matches!(cell, crate::EntityId::Edge(_)), "{cell:?}");
                }
            }
        }
    }

    /// **A vertex by how far it stands from the end of an edge that names
    /// the kept record.** The edges lie on it, and one vertex is moved off
    /// the ends that meet it. Read at a tenth of ε, half of it off holds, and
    /// at five times it off the vertex is named. Red where the vertex is
    /// read as its edge is.
    #[test]
    fn a_vertex_off_the_end_of_an_edge_on_the_kept_record_is_charged() {
        for (d, want) in [(0.05, true), (0.5, false)] {
            let (mut body, wall, kept) = wall_on_nets(0.0, 0.0);
            let own = key(&body, wall);
            rename(&mut body, wall, |k| if k == own { kept } else { k });
            let v = body.face(wall).unwrap().boundary().next().unwrap().vertex();
            let point = body.get_vertex(v).unwrap().point;
            body.points.get_mut(point).unwrap().y += d * eps();
            let read = holds(&body, wall, kept, fine());
            if want {
                assert_eq!(read, Ok(()));
            } else {
                let (vertex_off, cell) = read.expect_err("the vertex stands 0.5ε off");
                assert!((vertex_off - d).abs() < 1e-6, "{vertex_off}");
                assert_eq!(cell, crate::EntityId::Vertex(v));
            }
        }
    }

    /// **A key names nothing in another body** ([`mint_across`]). Two bodies
    /// built alike hold their records under equal keys. The first keeps its
    /// spare net, under the key by which the second's edges name a net of their
    /// own, 3ε off it, so those edges are read through that. Red where the
    /// kept key is read in the moved face's body.
    ///
    /// [`mint_across`]: crate::one_record::mint_across
    #[test]
    fn a_key_equal_to_the_kept_ones_in_another_body_names_nothing() {
        let (first, wall, kept) = wall_on_nets(0.0, 0.0);
        let (mut second, _, same) = wall_on_nets(0.0, 3.0 * eps());
        assert_eq!(kept, same, "the two bodies' keys are equal");
        let own = key(&second, wall);
        rename(&mut second, wall, |k| if k == own { same } else { k });
        let wearer = |record| Wearer {
            record,
            face: wall,
            facing: true,
            moves: [wall].into(),
        };
        let class = [(0, wearer(kept)), (1, wearer(own))];
        let unheld = crate::one_record::mint_across(&[&first, &second], &class, band())
            .expect_err("the record that the second body's edges name is 3ε off");
        assert_eq!([unheld.kept, unheld.member], [0, 1]);
        let refusal = &unheld.refusal;
        assert!((off(refusal) - 3.0).abs() < 1e-6, "{refusal}");
        assert!(
            matches!(refusal.cell, crate::EntityId::Edge(_)),
            "{refusal}"
        );
    }

    /// **Two splines whose nets do not compare are not read**: one surface
    /// on two nets, a knot of one inserted. The class refuses as a limit.
    /// Red where such a pair reads as held.
    #[test]
    fn a_net_on_other_knots_reads_nothing() {
        let (mut body, wall, _) = wall_on_nets(0.0, 0.0);
        let Surface::Nurbs(net) = body.get_surface(key(&body, wall)).unwrap() else {
            panic!("the wall is on a net")
        };
        let finer = net.insert_knot_u(0.25, 1).unwrap();
        let kept = body.add_surface(Surface::Nurbs(std::sync::Arc::new(finer)));
        let refusal = offered(&body, wall, kept).expect_err("nothing bounds the two nets");
        assert!(
            matches!(
                refusal.reading,
                ClassReading::Unread(ClassUnread::NoBound(geom::SurfaceKind::Nurbs))
            ),
            "{refusal}"
        );
    }

    /// `body`'s wall `face` as one record of a class: its own record, with
    /// the faces it moves, its chart facing as `facing`.
    fn worn(body: &Body<f64>, face: FaceKey, facing: bool) -> Wearer {
        Wearer {
            record: key(body, face),
            face,
            facing,
            moves: [face].into(),
        }
    }

    /// **A class across bodies reads each cell too**
    /// ([`crate::one_record::mint_across`]). Two members' walls stand on
    /// nets 0.95ε apart, each member's edges 0.55ε and 0.4ε off its own
    /// net, on the side of the other's. The nets alone hold the class on
    /// either record. Refused whichever member is listed first, at the gap
    /// and what the moved member's edges were, naming an edge of that member.
    /// With every edge on its net the class holds. Red where only the nets
    /// are read across bodies.
    #[test]
    fn a_class_across_bodies_charges_an_edge_off_its_own_net() {
        use crate::one_record::mint_across;
        let read = |own: [f64; 2], order: [usize; 2]| {
            let members = own.map(|own| wall_on_nets(own * eps(), 0.0));
            let class = order.map(|i| (i, worn(&members[i].0, members[i].1, true)));
            mint_across(&[&members[0].0, &members[1].0], &class, band())
                .map(|across| across.expect("two records").kept_member())
        };
        for (order, far) in [([0, 1], 1.35), ([1, 0], 1.5)] {
            let unheld = read([0.55, -0.4], order).expect_err("an edge may stand past ε");
            assert_eq!([unheld.kept, unheld.member], order);
            let refusal = &unheld.refusal;
            assert!((off(refusal) - far).abs() < 1e-6, "{refusal}");
            assert!(
                matches!(refusal.cell, crate::EntityId::Edge(_)),
                "{refusal}"
            );
            assert_eq!(read([0.0, 0.0], order).map_err(|e| e.refusal), Ok(order[0]));
        }
    }

    /// **The nets are read as the records' charts face**: a wall's net
    /// offered its own turned over, 0.5ε off. Told that the two charts agree,
    /// the class refuses, the nets being metres apart so; told that they
    /// face apart, it holds. Red where the nearer of the two is read whatever
    /// the class says.
    #[test]
    fn nets_facing_apart_are_read_so() {
        let (mut body, wall, _) = wall_on_nets(0.0, 0.0);
        let up = net_up(&body, wall);
        let turned = body.add_surface(net_y(0.5 * eps(), -up));
        let read = |facing: bool| {
            let kept = Wearer {
                record: turned,
                face: wall,
                facing,
                moves: BTreeSet::new(),
            };
            read_as_kept(&body, &[kept, worn(&body, wall, true)], 0, band())
        };
        assert_eq!(read(false), None);
        let refusal = read(true).expect("no map that keeps the normal carries one to the other");
        assert_eq!(refusal.cell, crate::EntityId::Face(wall), "{refusal}");
        assert!(off(&refusal) * eps() > 0.5, "{refusal}");
    }

    /// Which way the wall's net faces along `y`, as [`up`] reads a plane.
    fn net_up(body: &Body<f64>, f: FaceKey) -> f64 {
        let Surface::Nurbs(net) = body.get_surface(key(body, f)).unwrap() else {
            panic!("the wall is on a net")
        };
        let from = net.eval(0.5, 0.5);
        (net.eval(0.6, 0.5) - from)
            .cross(net.eval(0.5, 0.6) - from)
            .y
            .signum()
    }

    /// [`wall_on_nets`], the wall moved to a new record of its own net, so
    /// that its edges' descriptions name another, a plane.
    fn wall_on_an_unnamed_record(own: f64, kept: f64) -> (Body<f64>, FaceKey, crate::SurfaceKey) {
        let (mut body, wall, kept) = wall_on_nets(own, kept);
        let (named, up) = (key(&body, wall), net_up(&body, wall));
        let net = body.get_surface(named).unwrap().clone();
        *body.surface_mut(named).unwrap() = plane_y(own, up);
        let record = body.add_surface(net);
        body.get_face_mut(wall).unwrap().surface = record;
        (body, wall, kept)
    }

    /// The row of `he` on its face's net, a line of the chart, certified.
    fn row_on_the_net(body: &Body<f64>, he: crate::HalfEdgeKey) -> geom_brep::PcurveCache<f64> {
        let half = body.get_half_edge(he).unwrap();
        let wall = body.face_of_half_edge(he).unwrap();
        let up = net_up(body, wall);
        let curve = body.proven_edge(half.edge).certified().unwrap();
        let (t0, t1) = curve.params();
        // The net runs from −1 to 2 along x and z.
        let foot = |t: f64| {
            let p = curve.carrier().eval(t);
            let u = (p.x + 1.0) / 3.0;
            [if up < 0.0 { u } else { 1.0 - u }, (p.z + 1.0) / 3.0]
        };
        let (a, b) = (foot(t0), foot(t1));
        let rate = [0, 1].map(|i| (b[i] - a[i]) / (t1 - t0));
        let start = [0, 1].map(|i| a[i] - rate[i] * t0);
        geom_brep::PcurveCache::certify(
            geom_brep::Pcurve::iso_line_for_tests(start, rate).expect("a line along the chart"),
            t0,
            t1,
            curve.carrier(),
            body.get_surface(key(body, wall)).unwrap(),
            band(),
        )
        .expect("the edge lies on its net")
    }

    /// **An edge that names no spline is read off its row on the
    /// face**, and with no row reads nothing. The wall's edges stand 0.6ε off
    /// its net and the kept record 0.6ε off that. Red where such an edge is
    /// skipped, or its row's reading is left out of the bound.
    #[test]
    fn an_edge_of_another_record_is_read_off_its_row() {
        let (mut body, wall, kept) = wall_on_an_unnamed_record(0.6 * eps(), 1.2 * eps());
        let refusal = offered(&body, wall, kept).expect_err("nothing says where the edges are");
        assert!(
            matches!(refusal.cell, crate::EntityId::Edge(_))
                && refusal.reading == ClassReading::Unread(ClassUnread::EdgeUnread),
            "{refusal}"
        );
        for he in body.proven_face(wall).half_edges() {
            let row = row_on_the_net(&body, he);
            body.attach_pcurve(he, row);
        }
        let refusal = offered(&body, wall, kept).expect_err("the edges may stand 1.2ε off");
        assert!((off(&refusal) - 1.2).abs() < 1e-6, "{refusal}");
        assert!(
            matches!(refusal.cell, crate::EntityId::Edge(_)),
            "{refusal}"
        );
        let nearer = net_y(0.9 * eps(), net_up(&body, wall));
        let kept = body.add_surface(nearer);
        assert_eq!(offered(&body, wall, kept).map(|t| t.is_some()), Ok(true));
    }

    /// **A vertex that no certified edge of the face reaches reads
    /// nothing**: a lone vertex in the wall. Red where it is passed over.
    #[test]
    fn a_vertex_no_edge_reaches_reads_nothing() {
        let (mut body, wall, spare) = wall_on_nets(0.0, 0.0);
        body.surfaces.remove(spare);
        let net = body.get_surface(key(&body, wall)).unwrap().clone();
        let up = net_up(&body, wall);
        *body.surface_mut(key(&body, wall)).unwrap() = plane_y(0.0, up);
        let he = body.proven_face(wall).half_edges()[0];
        let strut = body
            .mev_line(
                crate::euler::MevSite::Fan { he1: he, he2: he },
                Point3::new(0.5, 0.0, 0.5),
                tol(),
            )
            .expect("a strut into the wall");
        body.kemr(strut.he_plus, strut.he_minus)
            .expect("the strut killed into a ring");
        *body.surface_mut(key(&body, wall)).unwrap() = net.clone();
        let kept = body.add_surface(net);
        let refusal = offered(&body, wall, kept).expect_err("nothing says where the vertex is");
        assert_eq!(refusal.cell, crate::EntityId::Vertex(strut.vertex));
        assert_eq!(
            refusal.reading,
            ClassReading::Unread(ClassUnread::EdgeUnread),
            "{refusal}"
        );
    }

    /// **An edge certified on the net itself is read by its limb**: its
    /// certificate's residual holds nothing of the net, and the limb holds
    /// the 0.6ε that the edge stands off it. Red where the limb is dropped.
    #[test]
    fn an_edge_certified_on_the_net_is_charged_its_limb() {
        let (mut body, wall, spare) = wall_on_nets(0.6 * eps(), 0.0);
        body.surfaces.remove(spare);
        let net = key(&body, wall);
        for he in body.proven_face(wall).half_edges() {
            let edge = body.get_half_edge(he).unwrap().edge;
            let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
            let (a, b) = crate::query::edge_ends(&body, edge);
            let [a, b] = [a, b].map(|v| crate::readback::vertex_point(&body, v).unwrap());
            let mut spec = geom_brep::EdgeCurveSpec::line_between(a, b);
            spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(net, if s1 == net { s2 } else { s1 }),
                selector: geom_brep::CurveSelector::Witness(a.lerp(b, 0.5)),
            };
            body.set_edge_curve(edge, spec, tol()).unwrap();
            let held = body.proven_edge(edge).certified().unwrap().certificate();
            assert!(held.max_residual < 0.1 * eps(), "{held:?}");
        }
        for (kept, want) in [(1.2, false), (0.9, true)] {
            let record = net_y(kept * eps(), net_up(&body, wall));
            let kept = body.add_surface(record);
            match offered(&body, wall, kept) {
                Ok(token) => assert!(want && token.is_some()),
                Err(refusal) => {
                    assert!(!want, "{refusal}");
                    assert!((off(&refusal) - 1.2).abs() < 1e-3, "{refusal}");
                    assert!(
                        matches!(refusal.cell, crate::EntityId::Edge(_)),
                        "{refusal}"
                    );
                }
            }
        }
    }
}

// ---------------------------------------------------------------------
// The run's class: what it reads, and which record it keeps.
// ---------------------------------------------------------------------

mod run_class {
    use super::*;
    use crate::one_record::{ClassReading, Wearer, moved_closure, read_as_kept};

    fn eps() -> f64 {
        tol().eps()
    }

    /// **A run's candidate is ruled out by a face the moving face carries
    /// along** (`[topo.one-record.token]`: a record's moved set is each
    /// decided face and every face joined to one of these on its record,
    /// to closure). A prism's front wall is three faces: `w0` level over
    /// `−3..1`; `w1` level over `1..1.25`; `w2` rising `2ε` over
    /// `1.25..5.25` (a kink of `0.5ε` per unit, Zero at each edge). `w1` is
    /// put on `w2`'s record, so the two are one record joined across an
    /// edge. The run of `w0` and `w1` lists `w0`'s record first: moving
    /// `w1` onto it carries `w2`, whose far corner stands `2ε` off it, in
    /// band; the other record stands `2.125ε` off `w0`'s far end, in band
    /// too. No record holds and the run refuses, in band. Red where the
    /// run's moved set is its own faces only: `w1` alone lies on `w0`'s
    /// record, which would then hold.
    #[test]
    fn a_face_carried_along_rules_a_run_candidate_out() {
        let d = 2.0 * eps();
        let mut prism = prism_z::<f64>(
            &[
                (-3.0, 0.0),
                (1.0, 0.0),
                (1.25, 0.0),
                (5.25, d),
                (5.25, 1.0),
                (-3.0, 1.0),
            ],
            0.0,
            1.0,
            tol(),
        );
        let [w0, w1, w2] = [
            prism.side_faces[0],
            prism.side_faces[1],
            prism.side_faces[2],
        ];
        let (key, sense) = prism
            .body
            .get_face(w2)
            .map(|w| (w.surface, w.sense))
            .unwrap();
        prism
            .body
            .set_face_surface_unvouched_for_tests(
                w1,
                crate::euler::FaceSurface::Shared { key, sense },
            )
            .unwrap();
        match prism.body.run_token(&[w0, w1], band()) {
            Err(refusal) => assert!(
                matches!(refusal.reading, ClassReading::InBand(_)),
                "both records are read in band: {refusal}"
            ),
            Ok(token) => panic!(
                "no record holds w0 with w1 and the w2 it carries: {:?}",
                token.map(|t| t.kept())
            ),
        }
    }

    /// **A run of three walls keeps the first record its class reading
    /// holds** (`[topo.one-record.kept]`). Three adjacent walls of one
    /// prism, each leaning `a` ε per unit more than the last, merged. The
    /// oracle lists the run's records as the merge does (its faces in the
    /// body's order, each record's faces with their closure) and reads
    /// each as kept with the mint's own reading ([`read_as_kept`]); the
    /// merge keeps the first that holds. Measured on the class reading:
    /// at `a = 0.3` that is the first wall's record (the steepest), at
    /// `a = 0.7` the middle wall's. Red where the merge keeps a record
    /// out of list order, or one its reading does not hold.
    #[test]
    fn a_run_of_three_walls_keeps_the_first_record_its_class_reading_holds() {
        for (a, first_held) in [(0.3, 0), (0.7, 1)] {
            let y2 = a * eps();
            let y3 = y2 + 2.0 * a * eps();
            let profile = [
                (0.0, -1.0),
                (3.0, -1.0),
                (3.0, y3),
                (2.0, y2),
                (1.0, 0.0),
                (0.0, 0.0),
            ];
            let mut pr = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol());
            let walls: Vec<FaceKey> = pr
                .body
                .faces()
                .filter_map(
                    |(f, _)| match pr.body.face(f).expect("a live face").surface() {
                        Ok(geom::Surface::Plane { frame, .. })
                            if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5 =>
                        {
                            Some(f)
                        }
                        _ => None,
                    },
                )
                .collect();
            assert_eq!(walls.len(), 3, "a = {a}: three walls");
            let class: Vec<Wearer> = walls
                .iter()
                .map(|&f| {
                    let record = pr.body.get_face(f).unwrap();
                    Wearer {
                        record: record.surface,
                        face: f,
                        facing: record.sense.same_sense(),
                        moves: moved_closure(&pr.body, &[f]),
                    }
                })
                .collect();
            let held = (0..class.len())
                .find(|&i| read_as_kept(&pr.body, &class, i, band()).is_none())
                .unwrap_or_else(|| panic!("a = {a}: a record holds the run"));
            assert_eq!(
                held, first_held,
                "a = {a}: the oracle's first record that holds"
            );
            pr.body
                .merge_coplanar_faces(tol())
                .unwrap_or_else(|e| panic!("a = {a}: the run merges: {e:?}"));
            let after: Vec<crate::SurfaceKey> = pr
                .body
                .faces()
                .filter_map(
                    |(f, face)| match pr.body.face(f).expect("a live face").surface() {
                        Ok(geom::Surface::Plane { frame, .. })
                            if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5 =>
                        {
                            Some(face.surface)
                        }
                        _ => None,
                    },
                )
                .collect();
            assert_eq!(
                after,
                vec![class[held].record],
                "a = {a}: one wall, on the first record that holds"
            );
        }
    }
}
