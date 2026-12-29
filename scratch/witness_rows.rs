
/// The review's hand witness for main: a rim `v = 186(1 − cos u)` on `u < 0`, a
/// second arc beside it off the wall's side, the cell `[0, 1e-2]²`, the arc's
/// start slipped a hair. Asked at `present` with the rim shared and at `tied_rim`.
#[test]
fn r12081_witness() {
    let eps = band().zero();
    let surface = Cyl { c: Vec3::new(0.0, 0.0, 0.0), a: Vec3::new(0.0, 0.0, 1.0), e: V0, b: Vec3::new(0.0, 1.0, 0.0), r: 1.0 }.surface();
    let unposed = FacePoses::default();
    let unposed = Poses::none(&unposed);
    let mut lines = Vec::new();
    for (c, b2) in [(-186.0, 0.3), (-186.0, 1.0), (-186.0, 0.01), (-3.0, 0.3)] {
        for slip in [(0.0, 0.0), (-1e-16, 0.0), (0.0, -1e-16), (-1e-16, -1e-16), (0.0, -0.5 * eps), (-0.5 * eps, 0.0), (-0.9 * eps, -0.3 * eps)] {
            for s in [1e-2, 1e-4, 1e-6] {
                let w = Wall2 { n: 10, c, b: 0.0, to: -1.0, up: 1.0, other: Other::Arc, extra: None, second: (0.0, b2) };
                let mut bound = w.bound();
                let mut arc = harmonic_rim(11, [11, VX], harmonic([slip.0, slip.1], 1.0, (0.0, b2, 0.0)), (-1.0, 0.0));
                arc.uses[0].plus = false;
                bound.edges[1] = arc;
                bound.vertices.insert(vertex(10), on_cyl(-1.0, w.g(-1.0)));
                bound.vertices.insert(vertex(11), on_cyl(-1.0 + slip.0, slip.1 - b2 * 1f64.sin()));
                let ray = i3(Vec3::new(0.0, -1.0, 0.0));
                let bound = bound.with_tie_between(vertex(VX), [edge(10), edge(20)], ray, i3(V0));
                let (u, v) = ((0.0, s), (0.0, s));
                let ball = chart_ball(&surface, u, v);
                for fixed in [true, false] {
                    let local = if fixed { Local { edges: vec![0, 1], vertices: vec![vertex(VX)] } } else { Local::of(&bound, ball, band()) };
                    let p = Piece { toward: None, face: face(1), surface: &surface, whole: false, boundary: &bound, u, v, local: &local, ball };
                    let tie = bound.facts.as_ref().unwrap().ties[&vertex(VX)][0];
                    for (at, got) in [
                        ("present", present(&p, &[0], &[vertex(VX)], band(), &unposed).map_err(|e| format!("{e:?}").chars().take(60).collect::<String>())),
                        ("tied_rim", tied_rim(&p, vertex(VX), &tie, band()).map(|t| t.0).ok_or_else(|| "none".to_string())),
                    ] {
                        let read = match &got { Ok(r) => r, Err(e) => { lines.push(format!("c {c} b2 {b2} slip {slip:?} s {s} local fixed {fixed} {at}: unread {e}")); continue; } };
                        let pieces: Vec<&Presented<'_>> = match read { Presentation::Of(q) => vec![&**q], Presentation::Pair(a, b) => vec![&**a, &**b], _ => vec![] };
                        let mut dropped = 0;
                        let mut deep: f64 = 0.0;
                        for i in 0..=20 { for j in 0..=20 {
                            let (pu, pv) = (s * f64::from(i) / 20.0, s * f64::from(j) / 20.0);
                            if pu.hypot(pv) < 2.0 * eps { continue; }
                            let held = pieces.iter().any(|q| pu >= q.x.0 && pu <= q.x.1 && pv >= q.y.0 && pv <= q.y.1 && match &q.zero {
                                Zero::Curve(sd, cv) if sd.axis() == Axis::V => { let [_, cvv] = cv.form.chart().at(iv0(pu)); let past = pv - mid(cvv); (if sd.low() { past } else { -past }) >= -2.0 * eps }
                                Zero::Curve(..) => false,
                                _ => true,
                            });
                            if !held { dropped += 1; deep = deep.max(pu.hypot(pv) / eps); }
                        } }
                        lines.push(format!("c {c} b2 {b2} slip {slip:?} s {s} local fixed {fixed} {at}: dropped {dropped} of 441, farthest {deep:.2e} eps; region {:?}", pieces.iter().map(|q| (q.x, q.y, match &q.zero { Zero::Curve(sd, _) => format!("curve {:?} low {}", sd.axis(), sd.low()), z => format!("{z:?}").chars().take(40).collect() })).collect::<Vec<_>>()));
                    }
                }
            }
        }
    }
    for l in &lines { println!("WIT {l}"); }
}
