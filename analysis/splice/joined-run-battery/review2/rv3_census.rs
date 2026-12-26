//! Can the run-wise confirmation be made to confirm a false record? (review of PR 10816)
use super::*;
use crate::boolean::{Cell, ContactRecords};
use crate::test_support_fixtures as fx;
use geom_core::{Tol, Vec3};
fn one(body: &Body<f64>, x: Cell, y: Cell) -> ContactRecords {
    [crate::Cited::new(crate::Contact::new(body, x, y).unwrap(), crate::Cites::decided(0))].into_iter().collect()
}
/// A triangular bar whose ridge runs from (x0, .5) at `h0` bands over z = 1 to `h1` bands over it, `len` long in x.
/// `sec` its two other corners, (across, up).
fn bar(x0: f64, h0: f64, h1: f64, len: f64, sec: [(f64, f64); 2]) -> Body<f64> {
    let z = Band::linear(Tol::witness()).unwrap().zero();
    let start = Vec3::new(x0, 0.5, 1.0 + h0 * z);
    let end = Vec3::new(x0 + len, 0.5, 1.0 + h1 * z);
    let e = (end - start).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
    let up = e.cross(level);
    let mut b = Body::new();
    fx::prism_ops(&mut b, &[(0.0, 0.0), sec[0], sec[1]], (0.0, (end - start).norm()),
        |u, v, w| Point3::origin() + (start + level * u + up * v + e * w), fx::FaceGeometry::Certified, Tol::witness());
    fx::describe_as_intersections(&mut b, Tol::witness());
    b
}
fn short<E: core::fmt::Debug>(e: &E) -> String { format!("{e:?}").chars().take(170).collect() }
fn ask(name: &str, plate: &Body<f64>, bar: &Body<f64>, ridge: (Vec3<f64>, Vec3<f64>)) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = plate.clone();
    crate::graft_disjoint_all_keyed(&mut body, bar).unwrap();
    let top = body.faces().map(|(k, _)| k).find(|&f| crate::face_normal::face_plane(&body, f).is_some_and(|p| p.normal.z > 0.99999999 && (p.origin.z - 1.0).abs() < 1e-14)).expect("top");
    let near = |v: VertexKey, q: Vec3<f64>| (body.vertex_points().find(|(k, _)| *k == v).unwrap().1 - (Point3::origin() + q)).norm() < 1e-12;
    let edge = body.edges().map(|(k, _)| k).find(|&k| { let [a, b] = snap_ends(&body, k); (near(a, ridge.0) && near(b, ridge.1)) || (near(b, ridge.0) && near(a, ridge.1)) }).expect("ridge");
    let rec = one(&body, Cell::Edge(edge), Cell::Face(top));
    let region = <f64 as crate::props::AtRestPolicy>::region_lane();
    let meets = RecordConfirm::of(&body, band, region).edge_face_meets((edge, top), &TouchingFaces::default());
    let gate = confirm_only(&body, &rec, band, region);
    let none = ContactRecords::default();
    let with = census_and_certify(&body, &rec, band, tol, None);
    let without = census_and_certify(&body, &none, band, tol, None);
    let fin = crate::finish(crate::Built::of(body.clone()).recording(rec), tol);
    println!("CEN {name}: meets={} gate_refused={:?} no_lane={} finish={}", meets.map_or_else(|e| short(&e), |m| m.to_string()),
        gate.refused.iter().map(short).collect::<Vec<_>>(), gate.no_lane.len(), fin.map_or_else(|e| short(&e), |_| "FINISHED".into()));
    println!("CEN    census with record: {:?}", with.iter().map(short).collect::<Vec<_>>());
    println!("CEN    census without:     {:?}", without.iter().map(short).collect::<Vec<_>>());
}
fn snap_ends(body: &Body<f64>, k: EdgeKey) -> [VertexKey; 2] {
    let e = body.get_edge(k).unwrap();
    [body.get_half_edge(e.he_plus).unwrap().start, body.get_half_edge(e.he_minus).unwrap().start]
}
#[test]
fn rv3_census() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let plate = |prof: &[(f64, f64)]| fx::prism_z::<f64>(prof, 0.0, 1.0, tol).body;
    let brick = plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let over = [(0.1, 0.15), (-0.1, 0.15)];
    let run = |name: &str, plate: &Body<f64>, x0: f64, h0: f64, h1: f64, len: f64, sec: [(f64, f64); 2]| {
        let sec = if sec[0].0 > sec[1].0 { sec } else { [sec[1], sec[0]] };
        ask(name, plate, &bar(x0, h0, h1, len, sec), (Vec3::new(x0, 0.5, 1.0 + h0 * z), Vec3::new(x0 + len, 0.5, 1.0 + h1 * z)));
    };
    // The whole ridge over the one face: it starts on it and leaves at `sine`, down into the solid or up off it.
    for sine in [1e-3, 1e-2, 0.05, 0.1, 0.15, 0.17, 0.19, 0.25, 0.5] {
        for (what, h0, sign) in [("DIVES into the solid", 0.5, -1.0), ("lifts off", -0.5, 1.0)] {
            run(&format!("{what} at {sine}"), &brick, 0.3, h0, h0 + sign * 0.4 * sine / z, 0.4, over);
        }
    }
    // Passing through the plane inside the face, both ends decided off.
    run("PIERCES at 1e-2, both ends off", &brick, 0.3, 0.2 * 1e-2 / z, -0.2 * 1e-2 / z, 0.4, over);
    run("PIERCES at 0.1, both ends off", &brick, 0.3, 0.2 * 0.1 / z, -0.2 * 0.1 / z, 0.4, over);
    // A long run (0.4 m for 13 bands): two of it in the face about a notch, and only over a notch.
    let u = |a: f64, b: f64, deep: f64| plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (b, 1.0), (b, deep), (a, deep), (a, 1.0), (0.0, 1.0)]);
    run("two runs about a notch, then up", &u(0.31, 0.33, 0.2), 0.3, -0.9, 12.0, 0.4, over);
    run("two runs about a notch, then DOWN", &u(0.31, 0.33, 0.2), 0.3, 0.9, -12.0, 0.4, over);
    run("its run wholly over the notch, the rest over the face: STALE", &u(0.2, 0.5, 0.2), 0.3, -0.9, 12.0, 0.4, over);
    run("its run in the notch's side line: STALE", &plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5)]), 0.3, -0.9, 12.0, 0.4, over);
    run("the notch's bottom touches the ridge's line", &u(0.31, 0.33, 0.5), 0.3, -0.9, 12.0, 0.4, over);
    // The bar's body stands in the material, its ridge on the face from below: overlap, on the run.
    let under = [(0.1, -0.15), (-0.1, -0.15)];
    run("the bar hangs under the face: CROSSING", &brick, 0.3, -0.9, 12.0, 0.4, under);
    run("the bar half under", &brick, 0.3, -0.9, 12.0, 0.4, [(0.1, 0.15), (0.1, -0.15)]);
    run("half under, two runs", &u(0.31, 0.33, 0.2), 0.3, -0.9, 12.0, 0.4, [(0.1, 0.15), (0.1, -0.15)]);
    // A strip of face so thin that no point is inside past the band.
    for w in [12.0, 19.0, 30.0] {
        run(&format!("a wall {w} bands thick under the run"), &plate(&[(0.35, 0.0), (0.35 + w * z, 0.0), (0.35 + w * z, 1.0), (0.35, 1.0)]), 0.3, -0.9, 12.0, 0.4, over);
    }
}
/// A bar whose section turns along it: the ridge's walls are bilinear, up off the face at the start and down through it farther on.
fn turning(x0: f64, h0: f64, h1: f64, len: f64) -> Body<f64> {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let (start, end) = (Vec3::new(x0, 0.5, 1.0 + h0 * z), Vec3::new(x0 + len, 0.5, 1.0 + h1 * z));
    let e = (end - start).normalize();
    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize();
    let up = e.cross(level);
    let at = |t: f64| (0.5 * t.cos(), 0.5 * t.sin());
    // Seen along the ridge, `level` is to the left: the section runs right to left.
    let near = [(0.0, 0.0), (0.02, 0.03), (-0.02, 0.03)];
    let far = [(0.0, 0.0), at(160f64.to_radians()), at(250f64.to_radians())];
    let place = |k: usize, w: f64| { let (u, v) = if w == 0.0 { near[k] } else { far[k] }; Point3::origin() + (start + (end - start) * w + level * u + up * v) };
    let which = |u: f64| (u + 0.5) as usize;
    let mut b = Body::new();
    // The profile's first coordinate names the corner; the map places it.
    let ops = fx::prism_ops(&mut b, &[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)], (0.0, 1.0), |u, _, w| place(which(u), w), fx::FaceGeometry::Declined, tol);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let new = |surface| crate::construction::FaceSurface::New { surface, sense: geom_brep::FaceSense::ALONG };
    b.set_face_surface(ops.bottom.face, new(fx::plane(&[place(0, 0.0), place(2, 0.0), place(1, 0.0)], tol))).unwrap();
    b.set_face_surface(ops.seed.face, new(fx::plane(&[place(0, 1.0), place(1, 1.0), place(2, 1.0)], tol))).unwrap();
    for i in 0..3 {
        let j = (i + 1) % 3;
        // u from corner i to j, v along the bar: the normal is outward for a section seen counterclockwise.
        let net = vec![place(i, 0.0), place(i, 1.0), place(j, 0.0), place(j, 1.0)];
        let s = geom::Surface::Nurbs(std::sync::Arc::new(geom::NurbsSurface::new(kv.clone(), kv.clone(), net, vec![1.0; 4]).unwrap()));
        b.set_face_surface(ops.sides[i].face, new(s)).unwrap();
    }
    println!("CEN pcurves: {:?}", crate::pcurves::complete_pcurves(&mut b, tol).err().map(|e| short(&e)));
    b
}
#[test]
fn rv3_turning() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let plate = |prof: &[(f64, f64)]| fx::prism_z::<f64>(prof, 0.0, 1.0, tol).body;
    let bar = turning(0.3, -0.9, 12.0, 0.4);
    println!("CEN the turning bar alone finishes: {}", crate::finish(crate::Built::of(bar.clone()), tol).map_or_else(|e| format!("{e:?}").chars().take(500).collect::<String>(), |_| "yes".into()));
    let ridge = (Vec3::new(0.3, 0.5, 1.0 - 0.9 * z), Vec3::new(0.7, 0.5, 1.0 + 12.0 * z));
    let (a, b) = (0.312, 0.336);
    for (name, p) in [
        ("turning: the first run alone", plate(&[(0.0, 0.0), (a, 0.0), (a, 1.0), (0.0, 1.0)])),
        ("turning: the second run alone", plate(&[(b, 0.0), (1.0, 0.0), (1.0, 1.0), (b, 1.0)])),
        ("turning: both runs, a notch between", plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (b, 1.0), (b, 0.2), (a, 0.2), (a, 1.0), (0.0, 1.0)])),
    ] { ask(name, &p, &bar, ridge); }
}
/// The dives and rests the cells' middles may misplace.
#[test]
fn rv4_census() {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let plate = |prof: &[(f64, f64)], z0: f64| fx::prism_z::<f64>(prof, z0, 1.0, tol).body;
    let brick = plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 0.0);
    let over = [(0.1, 0.15), (-0.1, 0.15)];
    let thin = [(0.0004, 0.0006), (-0.0004, 0.0006)];
    let run = |name: &str, plate: &Body<f64>, x0: f64, h0: f64, h1: f64, len: f64, sec: [(f64, f64); 2]| {
        ask(name, plate, &bar(x0, h0, h1, len, sec), (Vec3::new(x0, 0.5, 1.0 + h0 * z), Vec3::new(x0 + len, 0.5, 1.0 + h1 * z)));
    };
    // FALSE: in through the top `gap` short of the side x = 1, out through the side.
    for sine in [1e-3, 1e-2, 0.1] { for gap in [0.02, 0.1, 0.19] {
        run(&format!("FALSE dives {gap} short of the side at {sine}, middle past it"), &brick, 1.0 - gap, 0.5, 0.5 - 0.4 * sine / z, 0.4, over);
        run(&format!("FALSE both ends off, pierces {gap} short of the side at {sine}"), &brick, 0.95 - gap, 0.05 * sine / z, -0.4 * sine / z, 0.45, over);
    } }
    // FALSE: from outside beneath, up through the top and out over it.
    run("FALSE comes up through the top from outside the side", &brick, 0.7, 0.001 / z, -0.004 / z, 0.5, over);
    // TRUE: rests on the near arm of a thin plate, goes down in the notch and under the far arm.
    let u = |a: f64, b: f64, z0: f64| plate(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (b, 1.0), (b, 0.2), (a, 0.2), (a, 1.0), (0.0, 1.0)], z0);
    for sine in [0.02, 0.05, 0.1] {
        let slope = |x: f64| -x * sine / z;
        let w = 0.004 / sine;
        let near = 0.3 + 12.0 * z / sine.min(0.05) * 0.1;
        run(&format!("TRUE under a thin plate's far arm at {sine}"), &u(near, near + w, 0.998), 0.3, 0.9, 0.9 + slope(0.6), 0.6, thin);
    }
    // TRUE: rests and lifts off, over the face; rests and leaves over the side, down outside.
    run("TRUE lifts off over the face", &brick, 0.3, -0.9, 0.4 * 0.01 / z, 0.4, over);
    for sine in [1e-3, 1e-2, 0.05] { for left in [12.0, 30.0, 60.0] {
        let depth = left * sine - 0.9;
        run(&format!("TRUE leaves over the side {left} bands on at {sine}, {depth:.2} beneath"), &brick, 1.0 - left * z, 0.9, 0.9 - 0.4 * sine / z, 0.4, over);
    } }
}
