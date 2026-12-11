## Rows

My review branch is cut from `09db691351`, where these do not compile, so
they are here as code and not as test files. Each restates a probe I ran
on `4f8e88c5a0`, with an assertion in place of the probe's print; not
compiled verbatim.

```rust
// D-R1 (D1). In census::self_touch_curved; green on 2417cd6b9a, red on
// 4f8e88c5a0 at gap 1e-2 and 1e-4. Restates the probe I ran.
#[test]
fn a_box_edge_off_a_whole_ball_rests_wherever_its_lone_vertex_stands() {
    let tol = Tol::witness();
    for gap in [1.0f64, 1e-2, 1e-4] {
        let d = 1e-6; // 3e-7 m off the ball at the edge's tip
        let n = Vec3::new(0.6, 0.0, 0.8);
        let t = Vec3::unit_y();
        let w = n.cross(t);
        let (mut body, face) = whole_ball(Point3::origin() + n * gap.cos() + w * gap.sin());
        let p = Point3::origin() + n;
        let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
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
        let ties = Ties { vf: vec![(corner, face)], ..Ties::default() };
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).unwrap();
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let got = self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band());
        assert!(matches!(got, TouchVerdict::Rest(_)), "gap {gap:e}: {got:?}");
    }
}

// D-R2 (D1). Green on 2417cd6b9a, red on 4f8e88c5a0: the tilt sweep's
// wall seat, one step past the base's threshold.
#[test]
fn a_box_face_off_a_short_posts_wall_rests_as_the_base_read_it() {
    let (d, len) = (1e-8, 3.0);
    let edges = [[d * len, len, 0.0], [0.0, 0.0, len], [len, 0.05, -0.1]];
    let (body, corner, ties) = seat_r(0.8, 0.05, Point3::new(0.3, 0.2, 0.0), Seat::Wall, edges);
    let (_, verdict) = read(&body, corner, &ties);
    assert!(matches!(verdict, TouchVerdict::Rest(_)), "{verdict:?}");
}

// D-R3 (D2). In link's rows; red on 4f8e88c5a0 (the bound from above
// reads inf, then negative).
#[test]
fn an_extrapolated_meets_extent_is_a_length_bounded_from_both_sides() {
    let between = |lo: f64, hi: f64| LeverBounds::Between { below: fixture_lever(lo), above: fixture_lever(hi) };
    let u0 = UnitVec3::squared(Vec3::new((1.0f64 - 0.09).sqrt(), 0.0, 0.3));
    let u1 = UnitVec3::squared(Vec3::new(0.0, (1.0f64 - 0.04).sqrt(), -0.2));
    let (a, b) = (Dir::at(u0, LeverBounds::Exact(fixture_lever(1.0))), Dir::at(u1, between(1.0, 2.0)));
    for (ox, oy) in [(1.0, 0.5), (1.0, 0.75), (1.0, 0.9), (-0.5, -1.0)] {
        let arm = Picture::meet_to_clear(a, b, ox, oy).arm();
        let (lo, hi) = (arm.below().length(), arm.above().length());
        assert!(lo > 0.0 && hi.is_finite() && lo <= hi, "t = {}: [{lo}, {hi}]", ox / (ox - oy));
    }
}
```

---

