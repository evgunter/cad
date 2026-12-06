// CHECK of f70a363006: the pie with a wall shared, read under UC_MUTANT.
#[test]
fn the_pie_with_a_wall_shared() {
    let s = sphere();
    let apex = vertex(2);
    for d in [0.0, 1e-12] {
        let (b, verts) = pie_turned_mine(d);
        let c = chart_of(verts[1]);
        let at_v = [1usize, 2usize];
        let face_poses = FacePoses::default();
        let all = face_poses.get(&s, &b, band());
        for (se, sv) in [
            (vec![1usize], vec![]),
            (vec![2], vec![]),
            (vec![1], vec![apex]),
            (vec![2], vec![apex]),
            (vec![1, 2], vec![]),
            (vec![0, 1], vec![]),
            (vec![], vec![apex]),
        ] {
            let nv_all: Vec<VertexKey> = sv.clone();
            let marks: Vec<String> = core::iter::once(("own".to_string(), &s, &b))
                .chain(all.iter().map(|p| (format!("pose{:?}", p.edges), &p.surface, &p.boundary)))
                .map(|(n, sf, cb)| {
                    format!(
                        "{n}: pole {} lines {} corner {}",
                        at_its_pole(cb, &at_v),
                        lines(cb, &at_v),
                        corner_read(sf, cb, false, &at_v, &se, &nv_all, apex, band())
                    )
                })
                .collect();
            let mut got = String::new();
            for &w in &WIDTHS {
                let cell = ((c.0 - w, c.0 + w), ((c.1 - w).max(-1.55), (c.1 + w).min(1.55)));
                let (local, _) = reach(&s, &b, cell);
                let (ne, nv) = near_in(&local, &se, &sv);
                got.push(match present_at(&s, &b, cell, (&ne, &nv)).0 {
                    Got::Stuck(_) => 'S',
                    Got::Local => 'L',
                    Got::Read => 'R',
                    Got::Vacuous => 'v',
                    Got::Collapsed => 'c',
                });
            }
            println!("D3 turned {d:e} shared ({se:?}, {} v): {got}   [{}]", sv.len(), marks.join(" | "));
        }
    }
}
