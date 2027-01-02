use geom_brep::curve_face::line_quadric::line_cone_roots;
use geom_core::{Band, Point3, UnitVec3, Vec3};
fn cpu() -> f64 { std::fs::read_to_string("/proc/self/schedstat").unwrap().split(' ').next().unwrap().parse::<f64>().unwrap() }
fn main() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    for (name, from, to) in [("crosses once", [0.2, 0.1, 1.0], [2.0, 0.3, 1.2]), ("an edge across", [0.8, 0.1, 1.0], [1.4, 0.2, 1.1]), ("crosses twice", [-3.0, 0.3, 1.0], [3.0, 0.2, 1.1]), ("misses", [3.0, 3.0, 1.0], [3.5, -3.0, 1.2]), ("parallel", [0.5, 0.0, -1.0], [1.5, 0.0, 0.0])] {
        let (a, b) = (Vec3::from_array(from), Vec3::from_array(to)); let line = geom::Line { origin: Point3::origin() + a, dir: UnitVec3::along(b - a) }; let run = (0., (b - a).norm());
        let cone = (geom::Line { origin: Point3::origin(), dir: UnitVec3::exact_z() }, geom::ConeSlope::fixture(1.0));
        let mut best = f64::MAX; let mut kind = String::new();
        for _ in 0..15 { let t = cpu(); for _ in 0..200000 { let r = line_cone_roots(std::hint::black_box(line), cone, run, band); std::hint::black_box(&r); } best = best.min((cpu() - t) / 200000.); }
        if let Ok(r) = line_cone_roots(line, cone, run, band) { kind = format!("{r:?}").chars().take(24).collect(); }
        println!("{name}: {best:.0} ns  {kind}");
    }
}
