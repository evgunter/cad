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
    body.one_record_of_run(&wall, band(), tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}

// ---------------------------------------------------------------------
// Reviewer R2's probes of PR 8550 (the class reading's arms no row of
// `a_glued_class_is_read_whole` reaches).
// ---------------------------------------------------------------------

mod rv8550_r2 {
    use super::*;
    use crate::one_record::{ClassReading, ClassUnheld};
    use geom::Surface;
    use geom_core::{Point3, Vec3};

    fn eps() -> f64 {
        tol().eps()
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

    /// A prism whose front wall is two strips at `y = 0`, each on its
    /// own record.
    fn flat_wall() -> (Body<f64>, [FaceKey; 2]) {
        let prism = prism_z::<f64>(
            &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)],
            0.0,
            1.0,
            tol(),
        );
        (prism.body, [prism.side_faces[0], prism.side_faces[1]])
    }

    fn key(body: &Body<f64>, f: FaceKey) -> crate::SurfaceKey {
        body.get_face(f).unwrap().surface
    }

    fn off(refusal: &ClassUnheld) -> f64 {
        let margin = match refusal.reading {
            ClassReading::InBand(diag) => diag.margin,
            ClassReading::Definite(margin) => margin,
            ClassReading::Unread(kind) => panic!("unread {kind:?}"),
        };
        margin.diagnostic_f64_for_error_text().value().unwrap().abs() / eps()
    }

    /// **Planes: the description reading, alone.** Both strips' cells
    /// stand at `y = 0`; the first record is restated at `y = −0.8ε`
    /// and the second at `y = +0.8ε`. Every cell is within 0.8ε of
    /// either record, so the cell reading holds both ways; the two
    /// descriptions stand 1.6ε apart, so only the description reading
    /// (`class_description_on_record`) refuses. Red where that reading
    /// is dropped.
    #[test]
    fn planes_whose_cells_hold_but_whose_descriptions_stand_apart_refuse() {
        let (mut body, wall) = flat_wall();
        let up = body
            .get_surface(key(&body, wall[0]))
            .map(|s| match *s {
                Surface::Plane { frame, .. } => frame.axis().y,
                _ => unreachable!(),
            })
            .unwrap();
        *body.surface_mut(key(&body, wall[0])).unwrap() = plane_y(-0.8 * eps(), up);
        *body.surface_mut(key(&body, wall[1])).unwrap() = plane_y(0.8 * eps(), up);
        let refusal = body
            .run_token(&wall, band())
            .expect_err("two descriptions 1.6ε apart are no one record");
        println!("planes apart: {refusal}");
        assert!(matches!(refusal.reading, ClassReading::InBand(_)));
        assert!((off(&refusal) - 1.6).abs() < 1e-6, "{refusal}");
    }

    /// **Planes facing apart: the turned chart.** As above, with the
    /// second record's chart turned (its normal reversed and its face's
    /// sense with it). The description reading turns the own chart, so
    /// it reads the same 1.6ε. Red where the reading ignores the
    /// facing: `o − k` then reads zero at every cell.
    #[test]
    fn planes_facing_apart_read_the_turned_chart() {
        let (mut body, wall) = flat_wall();
        let up = body
            .get_surface(key(&body, wall[0]))
            .map(|s| match *s {
                Surface::Plane { frame, .. } => frame.axis().y,
                _ => unreachable!(),
            })
            .unwrap();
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

    /// A prism whose front wall is two narrow strips with every vertex
    /// on the unit cylinder about `z`, the chords' sagitta 0.01ε.
    fn arc_wall() -> (Body<f64>, [FaceKey; 2]) {
        let step = (0.08 * eps()).sqrt();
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

    fn curved(second: Surface<f64>) -> Result<Option<crate::SurfaceKey>, ClassUnheld> {
        let (mut body, wall) = arc_wall();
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

    /// **The curved arm, both sides.** Two strips whose cells all lie on
    /// the unit cylinder. The second record restated as that cylinder
    /// holds; restated with its radius 1.6ε larger, every cell still
    /// reads Zero against the first record and only the region reading
    /// (`class_description_over_region`) refuses, in band; 20ε larger,
    /// definite; a plane, unread.
    #[test]
    fn the_curved_arm_refuses_on_the_region_reading_alone() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        let o = Point3::origin();
        assert!(curved(cylinder(o, z, 1.0)).unwrap().is_some(), "one cylinder holds");
        assert!(
            curved(cylinder(o, z, 1.0 + 0.5 * eps())).unwrap().is_some(),
            "0.5ε holds"
        );
        let in_band = curved(cylinder(o, z, 1.0 + 1.6 * eps())).unwrap_err();
        println!("curved in band: {in_band}");
        assert!(matches!(in_band.reading, ClassReading::InBand(_)), "{in_band}");
        assert!(matches!(in_band.cell, crate::EntityId::Face(_)), "{in_band}");
        let definite = curved(cylinder(o, z, 1.0 + 20.0 * eps())).unwrap_err();
        println!("curved definite: {definite}");
        assert!(matches!(definite.reading, ClassReading::Definite(_)), "{definite}");
        let unread = curved(plane_y(-1.0, -1.0)).unwrap_err();
        println!("two kinds: {unread}");
        assert!(matches!(unread.reading, ClassReading::Unread(_)), "{unread}");
        let text = unread.to_string() + &in_band.to_string() + &definite.to_string();
        assert!(
            !text.contains("kernel defect")
                && !text.contains(geom_core::KERNEL_DEFECT_ENDING)
                && !text.contains("no valid body"),
            "{text}"
        );
    }

    /// **A tilted axis is levered at the face's ball.** The second
    /// record is the unit cylinder tilted by `t` about the x-axis
    /// through the wall's mid height. The strips reach 0.5 either side
    /// of the pivot, so the true displacement over the face is about
    /// `0.5·t`; the row prints where the reading turns.
    #[test]
    fn a_tilted_axis_reads_at_the_faces_reach() {
        let mut turned = None;
        for k in 1..60 {
            let t = 0.1 * k as f64 * eps();
            let axis = Vec3::new(0.0, t.sin(), t.cos());
            let centre = Point3::new(0.0, -0.5 * t.sin(), 0.5 - 0.5 * t.cos());
            let got = curved(cylinder(centre, axis, 1.0));
            if got.is_err() && turned.is_none() {
                turned = Some((t / eps(), got.unwrap_err().to_string()));
            }
        }
        let (t, text) = turned.expect("a tilt of 6ε refuses");
        println!("tilt first refuses at {t}ε (true displacement over the face ≈ {}ε): {text}", 0.5 * t);
        assert!(t <= 2.1, "the tilt reads no later than the face's own reach: {t}");
    }

    /// **A planar face bounded by an arc is read at the arc's
    /// certification samples, which do not bound it.** A unit half
    /// disc in `z = 0`; the kept plane passes through its centre,
    /// tilted by `t` toward the rim direction `th`. The face's farthest
    /// point from the kept plane is the rim point at `th`, `t` off. The
    /// row prints the largest `t` (in ε) the class reading holds, over
    /// the rim directions: past 1 where the direction falls between
    /// samples.
    #[test]
    fn a_planar_face_with_an_arc_edge_is_read_at_its_samples() {
        use crate::one_record::{Wearer, mint};
        let (mut body, cap, _) = crate::test_support_fixtures::half_disc_cap(0.0, tol());
        let own = key(&body, cap);
        let sense = body.get_face(cap).unwrap().sense;
        let mut worst = (0.0_f64, 0.0_f64);
        for j in 0..96 {
            let th = core::f64::consts::PI * (j as f64 + 0.5) / 96.0;
            let mut holds = 0.0_f64;
            for k in 180..260 {
                let t = 0.005 * k as f64 * eps();
                let n = Vec3::new(-t * th.cos(), -t * th.sin(), 1.0);
                let n = n * (1.0 / n.norm());
                let x = Vec3::new(1.0, 0.0, -n.x / n.z);
                let x = x * (1.0 / x.norm());
                let kept = body.add_surface(Surface::Plane {
                    frame: geom::Frame::new(Point3::origin(), n, x),
                });
                let class = [
                    Wearer {
                        record: kept,
                        face: cap,
                        facing: sense,
                        worn_outside: false,
                        may_keep: true,
                        moves: Default::default(),
                    },
                    Wearer {
                        record: own,
                        face: cap,
                        facing: sense,
                        worn_outside: false,
                        may_keep: false,
                        moves: [cap].into(),
                    },
                ];
                if mint(&body, &class, band()).is_ok() {
                    holds = holds.max(t / eps());
                }
            }
            if holds > worst.0 {
                worst = (holds, th);
            }
        }
        println!(
            "half disc: the class holds a rim point up to {:.3}ε off the kept plane (rim direction {:.4} rad)",
            worst.0, worst.1
        );
    }
}
