use geom::{Frame, NurbsSurface, Radius, Surface};
use geom_core::{Band, Point3, Tol, Vec3, spline::KnotVector};
fn nums(s: &str) -> Vec<f64> { s.split(' ').map(|x| x.parse().unwrap()).collect() }
/// One case (its line) of the file: what the guard reads of the pair, classification then whole.
/// `hard FILE K`, K from 0; CAD_TOLERANCE_EPS is the line's second tab field.
fn main() {
    let file = std::env::args().nth(1).unwrap();
    let k: usize = std::env::args().nth(2).unwrap().parse().unwrap();
    let all = std::fs::read_to_string(file).unwrap();
    let f: Vec<&str> = all.lines().nth(k).unwrap().split('\t').collect();
    let band = Band::linear(Tol::witness()).unwrap();
    let (ku, kv) = (KnotVector::clamped(nums(f[2]), 5).unwrap(), KnotVector::clamped(nums(f[3]), 3).unwrap());
    let p = nums(f[4]).chunks(3).map(|c| Point3::new(c[0], c[1], c[2])).collect();
    let wall = Surface::Nurbs(std::sync::Arc::new(NurbsSurface::new(ku, kv, p, nums(f[5])).unwrap()));
    let frame = Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let radius = Radius::of(1.0, geom_core::SizeRole::Given, geom::RadiusMint::RevolveVertex.site(), band).unwrap();
    // the partner: the cylinder (its face z in [-1, 0]) or the sphere (its face the cap z >= 0.9)
    let partner = match f[6] { "cyl" => Surface::Cylinder { frame, radius }, "sphere" => Surface::Sphere { frame, radius }, o => panic!("partner {o}") };
    let lane = Some(geom_brep::SsiLane::marched());
    let t = std::time::Instant::now();
    let say = |what: &str, s: &geom_brep::PairSection<f64>| {
        let l: String = format!("{:?}", s.components()).chars().take(330).collect();
        println!("  {what}: {l}  nodes {}", s.nodes().len());
    };
    println!("{} [band {:e}]", f[0], band.zero());
    match geom_brep::pair_section(&partner, &wall, None, lane, band) {
        Err(e) => println!("  REFUSED {e:?}"),
        Ok(geom_brep::SectionRead::Elsewhere(d)) => println!("  ELSEWHERE {d:?}"),
        Ok(geom_brep::SectionRead::Built(s)) => {
            say("LISTED", &s);
            if matches!(s.components(), geom_brep::Components::Reaching(_)) {
                match s.read_whole(lane, band) { Ok(w) => say("WHOLE", &w), Err(e) => println!("  WHOLE REFUSED {e:?}") }
            }
        }
    }
    println!("  {:?}", t.elapsed());
}
