//! A ridge rests on a brick's top and leaves over its side; then a second brick, flush with the first, takes the side away.
use crate::Body;
use crate::test_support_fixtures as fx;
use geom_core::{Point3, Tol, Vec3};
#[test]
fn rv10_side_gone() {
    let tol = Tol::witness();
    let zero = geom_core::Band::linear(tol).unwrap().zero();
    let fin = |b| crate::finish(crate::Built::of(b), tol).unwrap();
    for (from, root) in [(50.0, -50.0), (30.0, -30.0), (100.0, -20.0), (50.0, -400.0)] { for high in [-1.0, 1.0] {
        let along = Vec3::new(root - from, 0.0, -0.5 * high).normalize();
        let level = Vec3::new(0.0, 0.0, 1.0).cross(along).normalize();
        let up = along.cross(level);
        let start = Vec3::new(from * zero, 0.5, 1.0 + 0.5 * high * zero);
        let mut b = Body::<f64>::new();
        fx::prism_ops(&mut b, &[(0.0, 0.0), (0.1, 0.15), (-0.1, 0.15)], (0.0, 0.3), |u, v, w| Point3::origin() + (start + level * u + up * v + along * w), fx::FaceGeometry::Certified, tol);
        fx::describe_as_intersections(&mut b, tol);
        let bar = fin(b);
        let near = fin(fx::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol));
        // The second brick: as high as the first; then lower, so that the side stays.
        for (what, z) in [("flush", 1.0), ("lower", 0.7)] {
            let far = fin(fx::brick::<f64>((-1.0, 0.0), (0.0, 1.0), (0.0, z), tol));
            for (order, of) in [("bar near far", [&bar, &near, &far]), ("near bar far", [&near, &bar, &far]), ("near far bar", [&near, &far, &bar]), ("bar far near", [&bar, &far, &near]), ("far bar near", [&far, &bar, &near])] {
                let mut at = of[0].clone(); let mut said = String::new();
                for (i, m) in of.iter().enumerate().skip(1) { match crate::union(&at, m, tol) { Ok(crate::BooleanResult::Body(g)) => { at = g.body; let v = crate::mass_properties(&at, tol, crate::test_support::resolution(1e-6)).unwrap().met().unwrap().volume;
                    let owed: f64 = of[..=i].iter().map(|b| crate::mass_properties(*b, tol, crate::test_support::resolution(1e-6)).unwrap().met().unwrap().volume).sum();
                    let found = crate::validate_pseudomanifold(&at, at.records(), tol).err().map_or(String::from("0"), |e| format!("{} {:?}", e.len(), e));
                    said += &format!("step {i} ok, {} records, volume {}, census {found}; ", at.records().rows().len(), if (v - owed).abs() < 1e-5 { "right" } else { "WRONG" }); } o => { said += &format!("step {i} REFUSED {}", format!("{:?}", o.err()).chars().take(230).collect::<String>()); break; } } }
                println!("GON from {from} root {root} high {high} {what} | {order}: {said}");
            }
        }
    } }
}
