//! Run: `cargo run -p sweep --example two_torus_regions_probe` (about five minutes at the dev profile).
use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, test_support::bulge_loop};
use sweep::test_support::{finished, revolved_about_y, rigid_places};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{Body, FaceKey};

fn main() {
    let tol = Tol::witness();
    let end = |y| (Point2::new(1.5, y), 1.0);
    let donut = revolved_about_y(vec![end(-0.5), end(0.5)], Revolution::Full, tol);
    let half_turn = core::f64::consts::FRAC_PI_2;
    let mut sound = None;
    'built: for (reach, turn, y) in [(1.8, half_turn, 1.0), (1.8, -half_turn, -1.0), (1.75, half_turn, 1.0)] {
        let turned = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            turn,
        );
        let at = Affine3::translation(Vec3::new(0.0, y, 0.0)) * turned;
        let hex = [(-reach, 0.0), (-1.0, -2.5), (1.0, -2.5), (reach, 0.0), (1.0, 2.5), (-1.0, 2.5)]
            .map(|(x, z)| (Point2::new(x, z), 0.0));
        let section = Profile::new(rigid_places(&[at], tol)[0], vec![bulge_loop(hex.to_vec())])
            .validate(tol)
            .unwrap();
        let prism = extrude(&section, Extrusion::straight(2.0, ExtrudeSide::Along), tol)
            .unwrap()
            .body
            .into_body();
        let (a, b) = (finished("a", donut.clone(), tol), finished("b", prism, tol));
        for (order, x, y) in [("donut first", &a, &b), ("prism first", &b, &a)] {
            match topo::union(x, y, tol) {
                Ok(u) => {
                    println!("built: reach {reach}, turn {turn}, {order}");
                    sound = Some(u.body().unwrap().body.clone().into_body());
                    break 'built;
                }
                Err(e) => println!("refused: reach {reach}, turn {turn}, {order}: {}", format!("{e:?}").chars().take(230).collect::<String>()),
            }
        }
    }
    let sound: Body<f64> = sound.expect("one pose unites");
    let tori: Vec<FaceKey> = sound
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| matches!(sound.face_surface(f), Ok(Surface::Torus { .. })))
        .collect();
    println!("eps {:e}, {} faces, torus faces {tori:?}", tol.eps(), sound.faces().count());
    let flip = |body: &Body<f64>, f| body.flipped_face_sense_for_tests(f, tol).unwrap();
    let first = flip(&sound, tori[0]);
    let bodies = [
        ("sound", sound.clone()),
        ("both turned", flip(&first, tori[1])),
        ("first turned", first),
        ("second turned", flip(&sound, tori[1])),
    ];
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    for (what, body) in &bodies {
        let v = topo::mass_properties(
            &finished(what, body.clone(), tol),
            tol,
            topo::test_support::pinned_resolution(tol),
        );
        println!("{what}: volume {:?}", v.map(|m| m.enclosure.volume));
        let of = match topo::geometric(body, tol) {
            Ok(of) => of,
            Err(e) => {
                println!("{what}: tier 3 refuses: {e:?}");
                continue;
            }
        };
        let all: Vec<_> = body.faces().map(|(k, _)| k).collect();
        for (asked, faces) in [("all faces", all), ("the two torus faces", tori.clone())] {
            let at = std::time::Instant::now();
            let r = topo::clearance::embedded(&of, faces, band, budgets);
            println!("{what}, {asked}: {:?}\n   {:?} {:?}", r.verdict, r.receipt, at.elapsed());
        }
    }
}
