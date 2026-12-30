//! A step whose riser leans, opened at its tread: the hollow sections of flat, of
//! the square end of PR 10930, and of the closed hollow with either strip added.
use geom_core::{Point2, Tol, WorkAllowance};
use sweep::test_support::{finished, prism};
use topo::{Opening, OpeningMode};
fn main() {
    let tol = Tol::witness();
    let t = 0.2;
    let l = 4.;
    for deg in [10f64, 30., 60., 80., 100., 130.] {
        let psi = deg.to_radians();
        // A step: the tread x in 4..8 at y=1.5 is opened, and a face rises from it at psi to y=3.
        let run = 1.5 / psi.tan();
        let run = if deg <= 10. { 3. } else { run };
        let up = run * psi.tan();
        let mut o = vec![
            (0., 0.),
            (8., 0.),
            (8., 1.5),
            (4., 1.5),
            (4. - run, 1.5 + up),
        ];
        if 4. - run > 0.01 {
            o.push((0., 1.5 + up));
        }
        let b = finished(
            "b",
            prism(
                o.iter().map(|&(x, y)| (Point2::new(x, y), 0.)).collect(),
                l,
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
                    n.y > 0.999 && (frame.origin().y - 1.5).abs() < 1e-9
                }
                _ => false,
            })
            .unwrap();
        let v = |x: &topo::AtRestBody<f64>| {
            topo::mass_properties(x, tol, topo::test_support::pinned_resolution(tol))
                .unwrap()
                .enclosure
                .volume
        };
        let w = v(&b);
        for m in OpeningMode::ALL {
            if !m.is_built() {
                continue;
            }
            match topo::shell_open(
                &b,
                t,
                &Opening::of_list(vec![f], m).unwrap(),
                tol,
                WorkAllowance::ONE,
            ) {
                Ok(s) => println!(
                    "{deg} {m:?} wall section {:.6}",
                    (v(&s.body) - w + w * 0.) / (l - 2. * t) * 1.0 + (w) / (l - 2. * t)
                ),
                Err(e) => println!("{deg} {m:?} {e}"),
            }
        }
        let c = topo::shell(&b, t, tol, WorkAllowance::ONE);
        let ch = c.as_ref().map(|s| (w - v(&s.body)) / (l - 2. * t));
        let hollow = |m| {
            topo::shell_open(
                &b,
                t,
                &Opening::of_list(vec![f], m).unwrap(),
                tol,
                WorkAllowance::ONE,
            )
            .map(|s| (w - v(&s.body)) / (l - 2. * t))
        };
        let side = 4. - t * (psi / 2.).tan();
        let flat = 4. - t / psi.sin();
        println!(
            "  hollow sections: closed {:?} flat {:?} square-today {:?}",
            ch.ok(),
            hollow(OpeningMode::Flat).ok(),
            hollow(OpeningMode::Square).ok()
        );
        if let Ok(ch) = c.as_ref().map(|s| (w - v(&s.body)) / (l - 2. * t)) {
            println!(
                "  closed + side strip {:.6}; closed + flat strip {:.6}",
                ch + (7.8 - side) * t,
                ch + (7.8 - side) * t + (side - flat) * t / 2.
            );
        }
    }
}
