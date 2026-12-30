//! A bar with one edge broken by a chamfer or a round, `t` 0.2: whether it
//! shells closed, and opens at the face beside the break.
use geom_core::{Point2, Tol, WorkAllowance};
use sweep::test_support::{finished, prism};
use topo::{Opening, OpeningMode};
fn main() {
    let tol = Tol::witness();
    let t = 0.2;
    for round in [false, true] {
        for leg in [0.03, 0.08, 0.11, 0.12, 0.15, 0.19, 0.21, 0.4] {
            let q = if round {
                (std::f64::consts::PI / 8.).tan()
            } else {
                0.
            };
            let o = vec![
                (0., 0., 0.),
                (6., 0., 0.),
                (6., 3. - leg, q),
                (6. - leg, 3., 0.),
                (0., 3., 0.),
            ];
            let b = finished(
                "b",
                prism(
                    o.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(),
                    4.,
                    tol,
                ),
                tol,
            );
            let f = b
                .faces()
                .map(|x| x.0)
                .find(|&f| match b.face_surface(f) {
                    Ok(geom::Surface::Plane { frame }) => {
                        let n = b.get_face(f).unwrap().sense.signed(frame.axis());
                        n.y > 0.999
                    }
                    _ => false,
                })
                .unwrap();
            let op = |m| match topo::shell_open(
                &b,
                t,
                &Opening::of_list(vec![f], m).unwrap(),
                tol,
                WorkAllowance::ONE,
            ) {
                Ok(_) => "opens".to_string(),
                Err(e) => format!("{e:?}").chars().take(18).collect(),
            };
            println!(
                "{} {leg} closed {} flat {} square {}",
                if round { "round" } else { "chamfer" },
                match topo::shell(&b, t, tol, WorkAllowance::ONE) {
                    Ok(_) => "shells".to_string(),
                    Err(e) => e.to_string().chars().take(110).collect(),
                },
                op(OpeningMode::Flat),
                op(OpeningMode::Square)
            );
        }
    }
}
