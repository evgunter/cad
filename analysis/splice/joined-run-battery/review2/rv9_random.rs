//! Random ordinary scenes: a block, ramps flush with a side or set back, upright boxes, bars, and prisms that touch a wall by an edge; joined in every order.
use crate::Body;
use crate::test_support_fixtures as fx;
use geom_core::{Point3, Tol};
/// A plan, its reach in z, and its lean: y moves by `lean` per metre over z = 1.
#[derive(Clone, Debug)]
struct Solid { name: &'static str, plan: Vec<(f64, f64)>, z: (f64, f64), lean: f64 }
struct R(u64);
impl R { fn f(&mut self) -> f64 {
    self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (x >> 11) as f64 / (1u64 << 53) as f64 }
    fn of<T: Copy>(&mut self, v: &[T]) -> T { v[((self.f() * v.len() as f64) as usize).min(v.len() - 1)] } }
fn rect(x: (f64, f64), y: (f64, f64)) -> Vec<(f64, f64)> { vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)] }
fn at_x(plan: &[(f64, f64)], x: f64) -> Vec<(f64, f64)> {
    let mut ys = vec![];
    for i in 0..plan.len() { let (a, b) = (plan[i], plan[(i + 1) % plan.len()]); if (a.0 > x) != (b.0 > x) { ys.push(a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)); } }
    ys.sort_by(f64::total_cmp);
    ys.chunks(2).map(|c| (c[0], c[1])).collect()
}
fn volume(of: &[Solid]) -> f64 {
    let (dx, dz) = (0.0125, 0.0025);
    let mut total = 0.0;
    for i in 0..320 { let x = -0.5 + dx * (f64::from(i) + 0.5);
        let cuts: Vec<_> = of.iter().map(|s| at_x(&s.plan, x)).collect();
        for k in 0..1200 { let z = dz * (f64::from(k) + 0.5);
            let mut on: Vec<(f64, f64)> = of.iter().zip(&cuts).filter(|(s, _)| z > s.z.0 && z < s.z.1).flat_map(|(s, c)| c.iter().map(move |c| (c.0 + s.lean * (z - 1.0), c.1 + s.lean * (z - 1.0)))).collect();
            on.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut top = f64::NEG_INFINITY;
            for (lo, hi) in on { total += (hi - lo.max(top)).max(0.0) * dx * dz; top = top.max(hi); } } }
    total
}
fn scene(r: &mut R) -> Vec<Solid> {
    // 1 to 15 degrees, and upright.
    let degrees = r.of(&[1.0_f64, 2.0, 3.0, 5.0, 5.7, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 15.0]);
    let lean = r.of(&[1.0, -1.0]) / degrees.to_radians().tan();
    let mut out = vec![Solid { name: "block", plan: rect((0.0, 3.0), (0.0, 2.0)), z: (0.0, 1.0), lean: 0.0 }];
    let x = |r: &mut R| { let a = r.of(&[-0.3, 0.0, 0.4, 0.8, 1.2]); (a, a + r.of(&[0.4, 0.8, 1.2, 1.8])) };
    // A ramp's foot: on a side of the block, or set back from it.
    let foot: f64 = r.of(&[0.0, 1.0, 2.0, 1.0, 1.7]);
    let deep: f64 = r.of(&[-0.6, 0.6, 1.0]);
    let y = (foot.min(foot + deep), foot.max(foot + deep));
    let xs = x(r);
    let ramp = Solid { name: "ramp", plan: rect(xs, y), z: (r.of(&[0.5, 1.0]), r.of(&[1.2, 1.6, 2.0])), lean };
    // A prism whose edge lies in the ramp's face that stands on the foot, from outside it.
    let away = -deep.signum();
    let tip = r.of(&[xs.0 + 0.15, 0.5 * (xs.0 + xs.1), xs.1, xs.1 + 0.4]);
    let dia = Solid { name: "prism", plan: if away < 0.0 { vec![(tip + 0.15, foot - 0.2), (tip, foot), (tip - 0.15, foot - 0.2), (tip, foot - 0.4)] } else { vec![(tip - 0.15, foot + 0.2), (tip, foot), (tip + 0.15, foot + 0.2), (tip, foot + 0.4)] }, z: (r.of(&[0.45, 1.0]), r.of(&[1.05, 1.15, 1.3])), lean };
    let bx = |r: &mut R| { let a = r.of(&[0.1, 0.3, 0.6, 1.0, 1.4]); (a, a + r.of(&[0.2, 0.5])) };
    let bar = Solid { name: "bar", plan: rect(bx(r), (foot - 1.3, foot + 1.4)), z: (0.5, r.of(&[1.5, 2.2])), lean: r.of(&[0.0, lean, lean]) };
    let more = { let xs2 = (r.of(&[xs.0, xs.1, xs.1 - 0.1]), 0.0); Solid { name: "ramp2", plan: rect((xs2.0, xs2.0 + 0.7), y), z: ramp.z, lean } };
    let post = { let ys = r.of(&[(foot, foot + 0.3), (foot - 0.3, foot), (1.7, 2.0), (0.6, 0.9)]); Solid { name: "post", plan: rect(bx(r), ys), z: (1.0, r.of(&[1.4, 1.9])), lean: 0.0 } };
    if std::env::var("RV_SLOT").is_ok() { out.push(Solid { name: "ridge", plan: vec![(-0.2, foot), (2.8, foot)], z: (1.0, 1.0), lean: r.of(&[0.35, 0.8, 1.4, 1.65]) }); }
    out.push(ramp);
    match (r.f() * 5.0) as usize { 0 => out.extend([dia, bar]), 1 => out.extend([dia, more]), 2 => out.extend([post, dia]), 3 => out.extend([dia, bar, more]), _ => out.extend([post, bar]) }
    out
}
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    orders(n - 1).into_iter().flat_map(|o| (0..n).map(move |k| { let mut o = o.clone(); o.insert(k, n - 1); o })).collect()
}
#[test]
fn rv9_random() {
    let tol = Tol::witness();
    let n = std::env::var("RV_N").map_or(40, |s| s.parse::<usize>().unwrap());
    let mut r = R(std::env::var("RV_SEED").map_or(1, |s| s.parse::<u64>().unwrap()) * 7907);
    let scenes: Vec<_> = (0..n).map(|_| scene(&mut r)).collect();
    let owed: Vec<f64> = scenes.iter().map(|s| if std::env::var("RV_SLOT").is_ok() { 0.0 } else { volume(s) }).collect();
    let mut jobs = vec![];
    for (k, s) in scenes.iter().enumerate() { for (j, o) in orders(s.len()).into_iter().enumerate() { if s.len() < 5 || s.len() == 5 && j % 5 == k % 5 || s.len() > 5 && j % 30 == k % 30 { jobs.push((k, o)); } } }
    if let Ok(only) = std::env::var("RV_ONLY") { jobs.retain(|(k, _)| only.split(',').any(|o| o.parse::<usize>() == Ok(*k))); }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| while let Some((k, order)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let of = &scenes[*k];
        let drum = std::env::var("RV_DRUM").ok();
        let (dx, dy) = if drum.is_some() { (-1.5, -1.0) } else { (0.0, 0.0) };
        let member = |i: usize| -> Result<crate::AtRestBody<f64>, String> { let s = &of[i]; let mut b = Body::<f64>::new();
            if let Ok(slot) = std::env::var("RV_SLOT") {
                let up = |plan: &[(f64, f64)], z| { let mut b = Body::<f64>::new(); fx::prism_ops(&mut b, plan, z, |x, y, z| Point3::new(x, y, z), fx::FaceGeometry::Certified, tol); fx::describe_as_intersections(&mut b, tol); crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}")) };
                // A slot inside the top, a notch in from its side, or both, off the coordinates the others use.
                if i == 0 { let mut at = up(&s.plan, s.z)?; let cuts: &[((f64, f64), (f64, f64), f64)] = match slot.as_str() { "slot" => &[((0.55, 0.85), (0.25, 1.85), -0.5)], "notch" => &[((1.65, 1.95), (0.55, 2.5), -0.5)], _ => &[((0.55, 0.85), (0.25, 1.85), 0.6), ((1.65, 1.95), (-0.5, 1.45), -0.5)] };
                    for (x, y, z) in cuts { at = match crate::subtract(&at, &up(&rect(*x, *y), (*z, 1.5))?, tol) { Ok(crate::BooleanResult::Body(g)) => g.body, o => return Err(format!("fixture {:?}", o.err())) }; } return Ok(at); }
                // A bar lying by its lower edge on the top, along x, across slot and notch; its lean is where it lies in y.
                if s.name == "ridge" { fx::prism_ops(&mut b, &[(0.0, 0.0), (0.12, 0.2), (-0.12, 0.2)], (-0.2, 2.8), |v, w, x| Point3::new(x, s.lean + v, 1.0 + w), fx::FaceGeometry::Certified, tol); fx::describe_as_intersections(&mut b, tol); return crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}")); }
            }
            if let (Some(kind), 0) = (&drum, i) { let mut b = if kind == "seamed" { fx::seamed_drum::<f64>(1.1, 1.0, tol) } else { fx::seamless_drum::<f64>(1.1, 1.0, tol) }; crate::finish::complete_in_place(&mut b, tol).map_err(|e| format!("fixture {e:?}"))?; return crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}")); }
            fx::prism_ops(&mut b, &s.plan, s.z, |x, y, z| Point3::new(x + dx, y + dy + s.lean * (z - 1.0), z), fx::FaceGeometry::Certified, tol);
            fx::describe_as_intersections(&mut b, tol); crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}")) };
        let run = || -> Result<(f64, String), String> {
            let mut at = member(order[0])?;
            for (step, &i) in order.iter().enumerate().skip(1) { at = match crate::union(&at, &member(i)?, tol) { Ok(crate::BooleanResult::Body(g)) => g.body, o => return Err(format!("step {step}: {:?}", o.err())) }; }
            // `RV_THEN`: one more operation on the result, with a block that takes in or meets the extra record's edge.
            if let Ok(then) = std::env::var("RV_THEN") {
                let mut said = String::new();
                for (what, x, y, z) in [("over it", (1.25, 1.45), (-6.4, -5.6), (0.3, 0.9)), ("half of it", (1.35, 1.6), (-6.4, -5.6), (0.3, 0.9)), ("its foot", (1.3, 1.4), (-5.9, -5.0), (0.4, 0.6)), ("beneath", (1.0, 1.7), (-6.5, -5.4), (0.2, 0.5)), ("across", (1.0, 1.7), (-6.1, -5.9), (0.2, 1.4)), ("far off", (2.0, 2.2), (-6.5, 6.0), (0.4, 1.7)), ("on the block", (2.6, 2.9), (0.5, 1.5), (0.5, 1.5))] {
                    let tool = crate::finish(crate::Built::of(fx::brick::<f64>(x, y, z, tol)), tol).unwrap();
                    for (op, got) in [("+", crate::union(&at, &tool, tol)), ("-", crate::subtract(&at, &tool, tol)), ("r", crate::subtract(&tool, &at, tol)), ("x", crate::intersect(&at, &tool, tol))] {
                        let told = match got { Ok(g) => g.body().map_or("empty".to_owned(), |g| { let v = crate::mass_properties(&g.body, tol, crate::test_support::resolution(1e-6)).ok().and_then(|m| m.met().ok().map(|m| m.volume)).unwrap_or(f64::NAN); format!("{v:.7} rec {}", g.body.records().rows().len()) }), Err(e) => format!("refused {}", format!("{e:?}").chars().take(110).collect::<String>()) };
                        said += &format!("\nTHEN {k} {order:?} {what} {op}: {told}");
                    }
                }
                let _ = then; println!("{said}");
            }
            let v = crate::mass_properties(&at, tol, crate::test_support::resolution(1e-6)).ok().and_then(|m| m.met().ok().map(|m| m.volume)).ok_or_else(|| "no volume".to_owned())?;
            if std::env::var("RV_LIST").is_ok() { for c in at.records().rows() { let show = |c: crate::Cell| match c {
                crate::Cell::Edge(e) => { let (a, b) = crate::query::edge_ends(&at, e); let p = |v| at.vertex_points().find(|(k, _)| *k == v).unwrap().1; let (a, b) = (p(a), p(b)); format!("edge ({:.4},{:.4},{:.4})-({:.4},{:.4},{:.4})", a.x, a.y, a.z, b.x, b.y, b.z) }
                crate::Cell::Face(f) => { let q = crate::face_normal::face_plane(&at, f).unwrap(); let mut ps: Vec<_> = at.proven_face(f).edges().iter().flat_map(|g| g.ends).map(|v| at.vertex_points().find(|(k, _)| *k == v).unwrap().1).map(|p| format!("({:.3},{:.3},{:.3})", p.x, p.y, p.z)).collect(); ps.sort(); ps.dedup(); format!("face n ({:.3},{:.3},{:.3}) of {}", q.normal.x, q.normal.y, q.normal.z, ps.join(" ")) }
                other => format!("{other:?}") };
                let [a, b] = c.record.cells(); println!("REC {order:?} {} | {}", show(a), show(b)); } }
            // The records it holds, by kind, and what the whole census finds beside them.
            let mut kinds = std::collections::BTreeMap::<String, usize>::new();
            for c in at.records().rows() { let c = format!("{:?}", c); let k: String = ["Vertex(", "Edge(", "Face("].iter().map(|w| format!("{}{}", &w[..1], c.matches(w).count())).collect(); *kinds.entry(k).or_default() += 1; }
            let found = match crate::validate_pseudomanifold(&at, at.records(), tol) { Ok(()) => vec![], Err(e) => e };
            let mut finds = std::collections::BTreeMap::<String, usize>::new();
            for f in &found { let f = format!("{f:?}"); let name: String = f.chars().take_while(|c| c.is_alphanumeric()).collect(); let kind = f.split("contact: ").nth(1).map_or(String::new(), |c| c.chars().take_while(|c| c.is_alphanumeric()).collect()); *finds.entry(format!("{name} {kind}").trim().to_owned()).or_default() += 1; }
            Ok((v, format!("records {kinds:?} census {finds:?}")))
        };
        let said = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) { Err(_) => "PANIC".to_owned(), Ok(Ok((v, more))) => format!("{} {more}", if drum.is_some() || std::env::var("RV_SLOT").is_ok() { format!("right volume {v:.6}") } else if (v - owed[*k]).abs() < 4e-3 { "right".to_owned() } else { format!("WRONG {v} owed {}", owed[*k]) }), Ok(Err(e)) => format!("refused {}", e.chars().take(330).collect::<String>()) };
        println!("BAT {k} {} {:.4} {order:?}: {said}", of.iter().map(|s| s.name).collect::<Vec<_>>().join("+"), of.last().unwrap().lean);
    }); });
    if std::env::var("RV_ONLY").is_ok() { for (k, s) in scenes.iter().enumerate() { if jobs.iter().any(|j| j.0 == k) { println!("SCENE {k} {s:?}"); } } }
}
