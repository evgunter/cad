
/// REVIEW PROBE (never merged): a whole ball (one sphere face, a lone
/// vertex at its pole, no edge) with a parallelepiped's corner resting on
/// it at an interior point of the sphere face, in the ball's own solid.
#[test]
fn rv_a_corner_resting_inside_a_whole_sphere_face() {
    use crate::euler::FaceSurface;
    let tol = Tol::witness();
    for (what, edges) in [
        ("off", [[0.3, 0.1, -0.05], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]]),
        ("into", [[-0.3, 0.1, 0.15], [-0.3, -0.1, 0.1], [-0.2, 0.05, 0.3]]),
        ("straddling", [[-0.2, 0.2, 0.1], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]]),
    ] {
        let got = std::panic::catch_unwind(|| {
            let mut body = Body::<f64>::new();
            let seed = body.mvfs(Point3::new(0.0, 0.0, -1.0), true).unwrap();
            let carrier = body.add_surface(geom::Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, tol),
            });
            body.set_face_surface(seed.face, FaceSurface::Shared { key: carrier, sense: true }).unwrap();
            let n = Vec3::new(0.6, 0.0, 0.8);
            let t = Vec3::unit_y();
            let w = n.cross(t);
            let p = Point3::origin() + n;
            let [mut a, mut b, e] = edges.map(|[x, y, z]| n * x + t * y + w * z);
            if a.cross(b).dot(e) < 0.0 {
                std::mem::swap(&mut a, &mut b);
            }
            let part = mapped_cube::<f64>(move |u, v, q| p + a * u + b * v + e * q, tol);
            let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
            let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
            let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
            for sh in body.solids.remove(gone).unwrap().shells {
                body.shells[sh].solid = keep;
                body.solids[keep].shells.push(sh);
            }
            body.solid_provenance.remove(gone);
            let corner = body
                .vertices
                .keys()
                .find(|&v| !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-9)
                .unwrap();
            let ties = Ties { vf: vec![(corner, seed.face)], ..Ties::default() };
            let geo = snapshot(&body);
            let keys = touch_keys(&geo, &ties, &[corner]).expect("keys");
            let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
            format!("{:?}", self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band()))
        })
        .unwrap_or_else(|_| "PANIC".to_string());
        crate::link::rv_log("BALL", format!("{what}\t{got}"));
        eprintln!("RVBALL {what}: {got}");
    }
}
