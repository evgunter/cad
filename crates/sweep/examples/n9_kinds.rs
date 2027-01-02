//! Review probe (n9): what every other kind answers to random plane-faced
//! tools, one line a boolean, to be compared between two builds.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Mat3, Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled_y, brick, finished, revolved_about_y, shear};
use topo::AtRestBody;
fn tol() -> Tol {
    Tol::witness()
}
struct Draws(u64);
impl Draws {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / 2.0_f64.powi(53)
    }
    fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn way(&mut self) -> Vec3<f64> {
        let z = self.between(-1.0, 1.0);
        let (s, c) = self.between(0.0, 6.283185307179586).sin_cos();
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * c, z, r * s)
    }
}
fn body(kind: &str) -> AtRestBody<f64> {
    let p = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let turn = |v| finished("kind", revolved_about_y(v, Revolution::Full, tol()), tol());
    match kind {
        "ball" => finished("ball", ball_poled_y::<f64>(1.0, Vec3::new(0.0, 0.0, 0.0), tol()), tol()),
        "rod" => turn(vec![p(0.0, -1.0, 0.0), p(0.8, -1.0, 0.0), p(0.8, 1.0, 0.0), p(0.0, 1.0, 0.0)]),
        "cone" => turn(vec![p(0.0, -1.0, 0.0), p(1.0, -1.0, 0.0), p(0.4, 1.0, 0.0), p(0.0, 1.0, 0.0)]),
        "torus" => turn(vec![p(0.6, 0.0, 1.0), p(1.4, 0.0, 1.0)]),
        "oval" => {
            let disc = profile::Profile::new(
                profile::SketchPlane::xy(),
                vec![profile::test_support::bulge_loop(vec![p(0.8, 0.0, 1.0), p(-0.8, 0.0, 1.0)])],
            )
            .validate(tol())
            .unwrap();
            let t = shear::twins::<f64>(&disc, [1.0, 0.3, 2.0], tol());
            let [leaned, _] = t;
            let r = geom_core::test_support::rigid(&Affine3::translation(Vec3::new(-0.5, -0.15, -1.0)), tol());
            finished("oval", topo::transform_rigid(&leaned, &r).unwrap(), tol())
        }
        _ => panic!("{kind}"),
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (from, count): (u64, u64) = (a[2].parse().unwrap(), a[3].parse().unwrap());
    let e = body(&a[1]);
    for seed in from..from + count {
        let mut d = Draws(seed * 7919 + 3);
        let x = d.way();
        let y = x.cross(d.way()).normalize();
        let z = x.cross(y);
        let (mid, half) = if seed % 2 == 0 {
            (d.way() * d.between(0.0, 1.0), [0, 1, 2].map(|_| d.between(0.08, 1.2)))
        } else {
            (x * (4.0 + d.between(-0.8, 0.8)), [4.0, 4.0, 4.0])
        };
        let b = brick::<f64>((-half[0], half[0]), (-half[1], half[1]), (-half[2], half[2]), tol());
        let r = geom_core::test_support::rigid(&Affine3::from_parts(Mat3::from_cols(x, y, z), mid), tol());
        let b = finished("tool", topo::transform_rigid(&b, &r).unwrap(), tol());
        for (n, got) in [
            ("cup", topo::union(&e, &b, tol())),
            ("cap", topo::intersect(&e, &b, tol())),
            ("e-b", topo::subtract(&e, &b, tol())),
            ("b-e", topo::subtract(&b, &e, tol())),
        ] {
            let said = match got {
                Err(e) => format!("refused {e:?}"),
                Ok(m) => match m.body() {
                    None => "empty".into(),
                    Some(m) => {
                        let res = topo::test_support::pinned_resolution(tol());
                        let v = topo::mass_properties(&m.body, tol(), res).map(|r| {
                            (r.enclosure.volume.to_bits(), r.enclosure.volume_pad.to_bits())
                        });
                        let pts: u64 = m.body.vertices().count() as u64;
                        format!("{} faces {} edges {pts} vertices {v:?}", m.body.faces().count(), m.body.edges().count())
                    }
                },
            };
            println!("{} {seed} {n}: {said}", a[1]);
        }
    }
}
