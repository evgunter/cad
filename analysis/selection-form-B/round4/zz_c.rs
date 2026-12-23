//! B's harness: fold poses through the section and its march, today's gap and A's.
use geom::Surface;
use geom_core::{Point3, Vec3};
use geom_brep::pair_section::gap::probe::{Pose, gap};
use geom_core::Band;
fn p3(x: [f64; 3]) -> Point3<f64> { Point3::new(x[0], x[1], x[2]) }
fn v3(x: [f64; 3]) -> Vec3<f64> { Vec3::new(x[0], x[1], x[2]) }
fn short(s: String) -> String { s.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(150).collect() }
#[test]
fn file() {
    let path = std::env::var("POSES").unwrap();
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let f: Vec<f64> = line.split_whitespace().map(|x| x.parse().unwrap()).collect();
        let v = |i: usize| [f[i], f[i + 1], f[i + 2]];
        let (eps, kind, big, size, ra, rb) = (f[0], f[1] as u8, f[11], f[18], f[19], f[20]);
        let pose = Pose { c: v(2), a: v(5), u: v(8), big, kind, o: v(12), d: v(15), size, radii: [ra, rb] };
        let ok = ra > 0.0 && ra < big && match kind { 0 => rb > 0.0, 1 => rb > 0.0 && rb < size, _ => true };
        if !ok { println!("S skip"); continue; }
        let tol = geom_core::Tol::witness();
        let a = Surface::Torus { frame: geom::Frame::new(p3(v(2)), v3(v(5)), v3(v(8))), ring: geom::RingTorus::fixture(big, ra, tol) };
        let d = v3(v(15)).normalize();
        let fr = geom::Frame::new(p3(v(12)), d, d.orthonormal_basis().0);
        let b = match kind {
            0 => Surface::Cylinder { frame: fr, radius: geom::Radius::fixture(rb, tol) },
            1 => Surface::Torus { frame: fr, ring: geom::RingTorus::fixture(size, rb, tol) },
            _ => Surface::Cone { frame: fr, half_angle: geom::HalfAngle::fixture(size) },
        };
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let region = geom_brep::ExtentBall::fixture(p3(v(2)), 1.5 * (big + ra));
        let mut out = vec![];
        for mode in [0u8, 3] {
            let g = gap(&pose, eps, mode); // leaves the mode set
            let s = match geom_brep::pair_section(&a, &b, Some(region), Some(geom_brep::SsiLane::marched()), band) {
                Ok(geom_brep::SectionRead::Built(sec)) => {
                    let comps = match sec.components() {
                        geom_brep::Components::Counted(c) => format!("counted {} {:?}", c.len(), c.iter().map(|c| (c.shape, c.carrier.unminted())).collect::<Vec<_>>()),
                        geom_brep::Components::Marched => "marched".into(),
                        geom_brep::Components::Reaching(_) => "reaching".into(),
                    };
                    let carried = match sec.carry(Some(geom_brep::SsiLane::marched()), band) {
                        Ok(c) => format!("carry ok {}", short(format!("{c:?}")).len()),
                        Err(e) => format!("carry ERR {}", short(format!("{e:?}"))),
                    };
                    format!("{comps} ; {carried}")
                }
                Ok(geom_brep::SectionRead::Elsewhere(dr)) => format!("elsewhere {}", short(format!("{dr:?}"))),
                Err(e) => format!("ERR {}", short(format!("{e:?}"))),
            };
            out.push(format!("gap {} -> {}", g.0, s));
        }
        println!("S {}", out.join(" || "));
    }
}
