//! Measurement only (M5c): how deep the prototype part reader
//! (`part_distance_probe`) refines a curved trimmed face along its trim.
//! On `tiltedcut/tiltedcut_above`, the cylinder face beside the elliptic
//! edge `70v5`: a segment `1e-4` long along the ellipse's tangent at its
//! middle, moved `k` bands off the cylinder along its normal (outward
//! from the axis), for `k` in 2, 5, 20 and 100. One `M5C` line each.
use pncad::geom_core::{Band, Point3, Tol};
use pncad::topo::clearance::part_distance_probe::{Part, boundary_then_point, part_to_face};

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a linear band");
    let cap: usize = std::env::var("M5_CAP").map_or(5_000_000, |s| s.parse().unwrap());
    let work = std::env::temp_dir().join("near-locus-m5c-store");
    std::fs::create_dir_all(&work).unwrap();
    demo_tour::walk_tour(
        &mut |stop| {
            for sb in &stop.bodies {
                if format!("{}/{}", stop.name, sb.name) != "tiltedcut/tiltedcut_above" {
                    continue;
                }
                let body = &sb.body;
                let edge = body.edges().map(|(k, _)| k).find(|k| format!("{k:?}") == "EdgeKey(70v5)").unwrap();
                let faces = pncad::topo::edge_faces(body, edge);
                for face in faces {
                    let s = body.face_surface(face).unwrap();
                    let kind = format!("{:?}", s.kind());
                    if !kind.contains("Cylinder") {
                        continue;
                    }
                    let curve = body.stored_curve(edge).unwrap();
                    let (t0, t1) = curve.params();
                    let frac: f64 = std::env::var("M5C_AT").map_or(0.3, |s| s.parse().unwrap());
                    let len: f64 = std::env::var("M5C_LEN").map_or(1e-4, |s| s.parse().unwrap());
                    let tm = t0 + frac * (t1 - t0);
                    let p = curve.carrier().eval(tm);
                    let d = curve.carrier().deriv(tm);
                    let d = d * (1.0 / d.norm());
                    let g = pncad::geom_brep::implicit::implicit_gradient(s, p);
                    let n = g * (1.0 / g.norm());
                    let ks: Vec<f64> = std::env::var("M5C_KS").map_or(vec![2.0, 5.0, 20.0, 100.0], |s| s.split(',').map(|k| k.parse().unwrap()).collect());
                    for &k in &ks {
                        for sign in [1.0, -1.0] {
                            // `M5C_MODE=lateral`: across the trim on the
                            // cylinder's tangent plane (`n × d`), not off it.
                            let lateral = std::env::var("M5C_MODE").is_ok_and(|m| m == "lateral");
                            let dir = if lateral { n.cross(d) } else { n };
                            let off = dir * (sign * k * band.escalate());
                            let c = p + off;
                            let a: Point3<f64> = c - d * (0.5 * len);
                            let b: Point3<f64> = c + d * (0.5 * len);
                            if std::env::var("M6_READER").is_ok_and(|r| r == "b") {
                                let r = boundary_then_point(body, Part::Segment([a.x, a.y, a.z], [b.x, b.y, b.z]), face, band, cap).unwrap();
                                println!(
                                    "M6B {kind} {face:?} at {frac} len {len} k {k} side {sign} lateral {lateral}: {} boundary lower {:e} pairs {} placed {} surface {:?} {:.4}s",
                                    r.verdict, r.boundary_lower, r.pairs, r.placed, r.surface, r.seconds
                                );
                                continue;
                            }
                            let r = part_to_face(body, Part::Segment([a.x, a.y, a.z], [b.x, b.y, b.z]), face, band, 60, cap).unwrap();
                            println!(
                                "M5C {kind} {face:?} at {frac} len {len} k {k} side {sign}: {} lower {:e} upper {:e} exhibit {:?} depth {}/{} pairs {} cells {}/{}/{} {:.3}s",
                                r.verdict, r.lower, r.upper, r.exhibit, r.depth_part, r.depth_face, r.pairs, r.inside, r.outside, r.undecided, r.seconds
                            );
                        }
                    }
                }
            }
        },
        &work,
        tol,
    );
    println!("M5C DONE");
}
