// DELTA REVIEW PROBE (head 539618e0a8): the pole rule off the exact pole,
// and the scans again through `present` with the counters in `poses_of`.

/// A pie about the axis `axis`: the cap `axis·p >= 0.6` between two great
/// circles at angles `a` and `b` about `wall_axis` (the cap's own axis, or
/// one a hair off it). Apex: vertex 2.
fn pie_about(axis: V, wall_axis: V, a: f64, b: f64) -> (Boundary, Vec<V>) {
    let (ax, wa) = (unit(axis), unit(wall_axis));
    let e1 = unit(cross([0.0, 0.0, 1.0], wa));
    let e2 = cross(wa, e1);
    let tilt = |t: f64| add(scale(e1, -t.sin()), scale(e2, t.cos()));
    polygon(&[(ax, 0.6), (scale(tilt(a), -1.0), 0.0), (tilt(b), 0.0)])
}

#[test]
fn the_pole_rule_off_the_exact_pole() {
    let s = sphere();
    let rot = |d: f64| -> V { [1.0, d, 0.0] };
    let cases: Vec<(String, V, V)> = vec![
        ("axis x, exact".into(), [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ("axis (0.6, 0.8, 0)".into(), [0.6, 0.8, 0.0], [0.6, 0.8, 0.0]),
        ("axis (1, 1, 0)".into(), [1.0, 1.0, 0.0], [1.0, 1.0, 0.0]),
        ("axis (3, 1, 0.5)".into(), [3.0, 1.0, 0.5], [3.0, 1.0, 0.5]),
        ("axis (0.3, 0.2, 0.1)".into(), [0.3, 0.2, 0.1], [0.3, 0.2, 0.1]),
        ("cap about x, walls about x turned 1e-15".into(), [1.0, 0.0, 0.0], rot(1e-15)),
        ("cap about x, walls about x turned 1e-13".into(), [1.0, 0.0, 0.0], rot(1e-13)),
        ("cap about x, walls about x turned 1e-11".into(), [1.0, 0.0, 0.0], rot(1e-11)),
        ("cap about x, walls about x turned 1e-9".into(), [1.0, 0.0, 0.0], rot(1e-9)),
        ("cap about x, walls about x turned 1e-6".into(), [1.0, 0.0, 0.0], rot(1e-6)),
    ];
    for (name, axis, wall_axis) in cases {
        let (b, verts) = pie_about(axis, wall_axis, 1.1, 0.3);
        let apex = vertex(2);
        let c = chart_of(verts[1]);
        let face_poses = FacePoses::default();
        let all = face_poses.get(&s, &b, band());
        let at_v = [1usize, 2usize];
        let table: Vec<String> = all
            .iter()
            .map(|p| {
                format!(
                    "edges {:?} places {} lines {} corner {}",
                    p.edges,
                    places(&p.surface, &p.boundary, apex),
                    lines(&p.boundary, &at_v),
                    corner_read(&p.surface, &p.boundary, false, &at_v, &[], &[apex], apex, band())
                )
            })
            .collect();
        let got: Vec<String> = WIDTHS
            .iter()
            .map(|&w| {
                let cell = ((c.0 - w, c.0 + w), ((c.1 - w).max(-1.55), (c.1 + w).min(1.55)));
                let (local, _) = reach(&s, &b, cell);
                let (ne, nv) = near_in(&local, &[], &[apex]);
                match present_at(&s, &b, cell, (&ne, &nv)).0 {
                    Got::Stuck(_) => "S".to_string(),
                    Got::Local => "L".to_string(),
                    Got::Read => "R".to_string(),
                    Got::Vacuous => "v".to_string(),
                    Got::Collapsed => "c".to_string(),
                }
            })
            .collect();
        println!("POLE {name}: poses [{}]; ladder 1.2..1e-6: {}", table.join(" | "), got.join(""));
    }
}

/// The scans again, through `present` alone: the differing-cell counters
/// are taken in `poses_of` (UC_PROBE_DIR).
#[test]
fn the_scan_again() {
    let s = sphere();
    let mut cells = 0usize;
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (name, planes) in fixtures() {
        let (b, verts) = polygon(&planes);
        let k = planes.len();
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
                    let (local, _) = reach(&s, &b, cell);
                    for (se, sv) in &shared {
                        let (ne, nv) = near_in(&local, se, sv);
                        if ne.is_empty() && nv.is_empty() {
                            continue;
                        }
                        cells += 1;
                        let got = match present_at(&s, &b, cell, (&ne, &nv)).0 {
                            Got::Stuck(_) => "Stuck",
                            Got::Local => "Local",
                            Got::Read => "Read",
                            Got::Vacuous => "Vacuous",
                            Got::Collapsed => "Collapsed",
                        };
                        *tally.entry(format!("{name}: {got}")).or_default() += 1;
                    }
                }
            }
        }
    }
    println!("SCAN AGAIN: {cells} asks");
    for (k, n) in tally {
        println!("  {k}: {n}");
    }
}
