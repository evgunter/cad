// DELTA 2 REVIEW PROBE (head 43f7e68d38): `at_its_pole` against what a
// pose places.

/// A pie about `x` whose second wall is a SMALL circle through the point
/// `wall_axis` (the cap's pole, or a hair off it): the cap `x >= 0.6`, the
/// great circle at angle `a` about `wall_axis`, and the cap about
/// `m = unit(tilt(b) + t * wall_axis)` through `wall_axis`. Apex: vertex 2.
fn pie_with_a_small_circle(wall_axis: V, a: f64, b: f64, t: f64) -> (Boundary, Vec<V>) {
    let wa = unit(wall_axis);
    let e1 = unit(cross([0.0, 0.0, 1.0], wa));
    let e2 = cross(wa, e1);
    let tilt = |s: f64| add(scale(e1, -s.sin()), scale(e2, s.cos()));
    let m = unit(add(tilt(b), scale(wa, t)));
    polygon(&[([1.0, 0.0, 0.0], 0.6), (scale(tilt(a), -1.0), 0.0), (m, dot(m, wa))])
}

fn pie_turned_mine(delta: f64) -> (Boundary, Vec<V>) {
    let wa = unit([1.0, delta, 0.0]);
    let e1 = unit(cross([0.0, 0.0, 1.0], wa));
    let e2 = cross(wa, e1);
    let tilt = |s: f64| add(scale(e1, -s.sin()), scale(e2, s.cos()));
    polygon(&[([1.0, 0.0, 0.0], 0.6), (scale(tilt(1.1), -1.0), 0.0), (tilt(0.3), 0.0)])
}

fn report(name: &str, b: &Boundary, verts: &[V]) {
    let s = sphere();
    let apex = vertex(2);
    let c = chart_of(verts[1]);
    let at_v = [1usize, 2usize];
    let face_poses = FacePoses::default();
    let all = face_poses.get(&s, b, band());
    let own = format!(
        "own: lines {} corner {}",
        lines(b, &at_v),
        corner_read(&s, b, false, &at_v, &[], &[apex], apex, band())
    );
    let table: Vec<String> = all
        .iter()
        .map(|p| {
            let off_axis = match &p.surface {
                Surface::Sphere { frame, .. } => {
                    frame.azimuth(p.boundary.vertices[&apex]).about_middle().is_some()
                }
                _ => true,
            };
            format!(
                "pose of {:?}: at_its_pole {} lines {} corner {} apex decided off its axis {} iso {:?}",
                p.edges,
                at_its_pole(&p.boundary, &at_v),
                lines(&p.boundary, &at_v),
                corner_read(&p.surface, &p.boundary, false, &at_v, &[], &[apex], apex, band()),
                off_axis,
                at_v.iter().map(|&i| p.boundary.edges[i].uses[0].iso.map(|x| x.held)).collect::<Vec<_>>(),
            )
        })
        .collect();
    let mut got = String::new();
    let mut placed = String::new();
    for &w in &WIDTHS {
        let cell = ((c.0 - w, c.0 + w), ((c.1 - w).max(-1.55), (c.1 + w).min(1.55)));
        let (local, ball) = reach(&s, b, cell);
        let (ne, nv) = near_in(&local, &[], &[apex]);
        got.push(match present_at(&s, b, cell, (&ne, &nv)).0 {
            Got::Stuck(_) => 'S',
            Got::Local => 'L',
            Got::Read => 'R',
            Got::Vacuous => 'v',
            Got::Collapsed => 'c',
        });
        // Is the cell placed in the cap circle's pose (pose 0)?
        let piece = piece_of(&s, b, cell, &local, ball);
        let image = piece.surface.rect_enclosure(piece.u, piece.v);
        let Surface::Sphere { radius, .. } = s else { unreachable!() };
        placed.push(if posed_cell(&all[0].frame, radius.get(), image).is_some() { 'P' } else { '-' });
    }
    println!("D2 {name}\n   {own}\n   {}\n   ladder 1.2..1e-6: {got}   placed in the cap pose: {placed}", table.join("\n   "));
}

#[test]
fn at_its_pole_against_what_a_pose_places() {
    for d in [0.0, 1e-15, 1e-12, 1e-9, 3e-9, 1e-8, 1e-7, 1e-6] {
        let (b, verts) = pie_turned_mine(d);
        report(&format!("pie of two great circles, turned {d:e}"), &b, &verts);
    }
    for d in [0.0, 1e-15, 1e-9, 1e-6] {
        for t in [0.5, 0.1] {
            let (b, verts) = pie_with_a_small_circle([1.0, d, 0.0], 1.1, 0.3, t);
            report(&format!("pie of a great circle and a small circle (t {t}) through the pole, turned {d:e}"), &b, &verts);
        }
    }
}

/// The scans again: the eleven fixtures and the new pies through
/// `present`; counters in `poses_of` (UC_PROBE_DIR).
#[test]
fn the_scan_once_more() {
    let s = sphere();
    let mut cells = 0usize;
    let mut all: Vec<(String, Boundary, Vec<V>)> = fixtures()
        .into_iter()
        .map(|(n, planes)| {
            let (b, v) = polygon(&planes);
            (n.to_string(), b, v)
        })
        .collect();
    for d in [0.0, 1e-12] {
        let (b, v) = pie_with_a_small_circle([1.0, d, 0.0], 1.1, 0.3, 0.5);
        all.push((format!("small-circle pie turned {d:e}"), b, v));
        let (b, v) = pie_turned_mine(d);
        all.push((format!("pie turned {d:e}"), b, v));
    }
    for (_name, b, verts) in &all {
        let k = verts.len();
        for i in 0..k {
            let v = vertex((i + 1) as u64);
            let c = chart_of(verts[i]);
            let (e_in, e_out) = (i, (i + 1) % k);
            let far = (0..k).find(|e| *e != e_in && *e != e_out).unwrap();
            let shared: Vec<(Vec<usize>, Vec<VertexKey>)> = vec![
                (vec![], vec![v]),
                (vec![e_in], vec![]),
                (vec![e_in, e_out], vec![]),
                (vec![e_in], vec![v]),
                (vec![far], vec![v]),
                (vec![], (1..=k as u64).map(vertex).collect()),
            ];
            for depth in 0..11 {
                let w = 1.6 * 0.4f64.powi(depth);
                for &(fu, fv) in &[(0.5, 0.5), (0.1, 0.5), (0.5, 0.9), (0.85, 0.2), (-0.05, 0.5), (0.5, 1.05)] {
                    let cell = (
                        (c.0 - w * fu, c.0 + w * (1.0 - fu)),
                        ((c.1 - w * fv).max(-1.55), (c.1 + w * (1.0 - fv)).min(1.55)),
                    );
                    let (local, _) = reach(&s, b, cell);
                    for (se, sv) in &shared {
                        let (ne, nv) = near_in(&local, se, sv);
                        if ne.is_empty() && nv.is_empty() {
                            continue;
                        }
                        cells += 1;
                        let _ = present_at(&s, b, cell, (&ne, &nv));
                    }
                }
            }
        }
    }
    println!("SCAN ONCE MORE: {cells} asks");
}
