//! Every face of random prisms, and of some turned bodies, opened alone, one line each: how
//! the walls beside it lean, and which hollows the kernel builds. The `rand` lines
//! are the 1,902 openings of the log (2026-12-26), 1,884 of which open.
use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::{finished, prism, revolved_about_y};
use topo::{AtRestBody, FaceKey};
type S = Vec<(f64, f64, f64)>;
fn go(name: &str, b: &AtRestBody<f64>, ts: &[f64], tol: Tol) {
    let fs: Vec<FaceKey> = b.faces().map(|(f, _)| f).collect();
    for (i, f) in fs.iter().enumerate() {
        for &t in ts {
            let k = format!("{:?}", b.face_surface(*f).unwrap().kind());
            // The lean of each wall beside the opened face, read at three places of the edge.
            let mut leans = std::collections::BTreeSet::new();
            let mut turns = false;
            let mut kinds = std::collections::BTreeSet::new();
            for (e, _) in b.edges() {
                let s = topo::readback::edge_sides(b, e).unwrap().faces();
                if (s.0 == *f) == (s.1 == *f) {
                    continue;
                }
                let w = if s.0 == *f { s.1 } else { s.0 };
                let c = b.stored_curve(e).unwrap();
                let (t0, t1) = c.params();
                let mut here = std::collections::BTreeSet::new();
                for x in [0.1, 0.5, 0.9] {
                    let q = c.carrier().eval(t0 + (t1 - t0) * x);
                    let n = |g: FaceKey| {
                        geom_brep::implicit_outward_normal(
                            b.face_surface(g).unwrap(),
                            b.get_face(g).unwrap().sense,
                            q,
                        )
                        .vec()
                    };
                    let d = n(*f).dot(n(w));
                    here.insert(if d > 1e-6 {
                        "in"
                    } else if d < -1e-6 {
                        "out"
                    } else {
                        "upright"
                    });
                }
                if here.len() > 1 {
                    turns = true
                }
                if here.contains("in") {
                    kinds.insert(format!("{:?}", c.carrier().kind()));
                }
                leans.extend(here);
            }
            let ok = |m| {
                topo::shell_open(
                    b,
                    t,
                    &topo::Opening::of_list(vec![*f], m).unwrap(),
                    tol,
                    geom_core::WorkAllowance::ONE,
                )
                .is_ok()
            };
            println!(
                "{}\t{k}\t{leans:?} {kinds:?}\tturns {turns}\ttoday {}\tflat {}\tclosed {}",
                name.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '-'),
                ok(topo::OpeningMode::Square),
                ok(topo::OpeningMode::Flat),
                topo::shell(b, t, tol, geom_core::WorkAllowance::ONE).is_ok()
            );
        }
    }
}
struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}
fn pr(o: &S, h: f64, tol: Tol) -> Option<AtRestBody<f64>> {
    let o: Vec<_> = o
        .iter()
        .map(|&(x, y, b)| (Point2::new(x * 1e-3, y * 1e-3), b))
        .collect();
    std::panic::catch_unwind(|| finished("p", prism(o, h * 1e-3, tol), tol)).ok()
}
fn main() {
    if std::env::var("SHOW").is_err() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    let tol = Tol::witness();
    let _ = Vec3::<f64>::unit_x();
    let ts = [0.001, 0.002];
    for b in [0.2, 0.02, -0.2, -0.02, 0.41421356237309503, 0.7, 1.0] {
        if let Some(p) = pr(
            &vec![(0., 0., 0.), (30., 0., b), (30., 20., 0.), (0., 20., 0.)],
            20.,
            tol,
        ) {
            go(&format!("block{b:.3}"), &p, &ts, tol)
        } else {
            println!("block{b}\tNOBODY")
        }
    }
    let q = (std::f64::consts::PI / 8.).tan();
    let r = 4.;
    if let Some(p) = pr(
        &vec![
            (r, 0., 0.),
            (60. - r, 0., q),
            (60., r, 0.),
            (60., 40. - r, q),
            (60. - r, 40., 0.),
            (r, 40., q),
            (0., 40. - r, 0.),
            (0., r, q),
        ],
        30.,
        tol,
    ) {
        go("rounded", &p, &ts, tol)
    }
    for a in [10f64, 20., 30., 45., 60., 80., 90., 100., 120., 150.] {
        let al = a.to_radians();
        let (x, y) = (20. * al.cos(), 20. * al.sin());
        let b = ((std::f64::consts::PI - al) / 4.).tan();
        if let Some(p) = pr(&vec![(x, y, b), (-20., 0., b), (x, -y, 0.)], 30., tol) {
            go(&format!("dbar{a}"), &p, &[0.001, 0.002, 0.004], tol)
        }
    }
    use sweep::Revolution;
    for (n, o) in [
        (
            "conewide",
            vec![(0., 0., 0.), (20., 0., 0.), (32., 30., 0.), (0., 30., 0.)],
        ),
        (
            "conenarrow",
            vec![(0., 0., 0.), (32., 0., 0.), (20., 30., 0.), (0., 30., 0.)],
        ),
        (
            "zone",
            vec![(0., 0., 0.), (20., 0., 0.12), (24., 30., 0.), (0., 30., 0.)],
        ),
        (
            "zoneup",
            vec![(0., 0., 0.), (24., 0., 0.12), (20., 30., 0.), (0., 30., 0.)],
        ),
    ] {
        for ang in [1.2, std::f64::consts::PI, 4.] {
            let ol: Vec<_> = o
                .iter()
                .map(|&(x, y, b): &(f64, f64, f64)| (Point2::new(x * 1e-3, y * 1e-3), b))
                .collect();
            match std::panic::catch_unwind(|| {
                finished(
                    "w",
                    revolved_about_y(ol, Revolution::Partial(ang), tol),
                    tol,
                )
            }) {
                Ok(p) => go(&format!("{n}{ang:.1}"), &p, &ts, tol),
                Err(_) => println!("{n}{ang}\tNOBODY"),
            }
        }
    }
    let mut g = R(0x9E3779B97F4A7C15);
    for k in 0..150 {
        let n = 3 + (g.f() * 4.) as usize;
        let mut o: S = vec![];
        for i in 0..n {
            let a = (i as f64 + g.r(-0.25, 0.25)) * std::f64::consts::TAU / n as f64;
            let r = g.r(12., 22.);
            let b = if g.f() < 0.5 { g.r(-0.3, 0.6) } else { 0. };
            o.push((r * a.cos(), r * a.sin(), b));
        }
        let h = g.r(8., 30.);
        if let Some(p) = pr(&o, h, tol) {
            go(&format!("rand{k}"), &p, &ts, tol)
        }
    }
}
