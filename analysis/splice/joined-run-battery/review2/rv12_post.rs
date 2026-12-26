//! Upright and steep edges whose foot stands a few zeros beside a side of the face they stand on; joined in every order, then one more operation.
use crate::Body;
use crate::test_support_fixtures as fx;
use geom_core::{Point3, Tol};
type Plan = Vec<(f64, f64)>;
#[derive(Clone)]
enum S { Up(&'static str, Plan, (f64, f64), f64), Ridge(f64, (f64, f64)) }
fn rect(x: (f64, f64), y: (f64, f64)) -> Plan { vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)] }
fn body(s: &S, tol: Tol) -> Result<crate::AtRestBody<f64>, String> {
    let mut b = Body::<f64>::new();
    match s {
        S::Up(_, plan, z, lean) => { fx::prism_ops(&mut b, plan, *z, |x, y, z| Point3::new(x, y + lean * (z - 1.0), z), fx::FaceGeometry::Certified, tol); }
        S::Ridge(y, x) => { fx::prism_ops(&mut b, &[(0.0, 0.0), (0.12, 0.2), (-0.12, 0.2)], *x, |v, w, x| Point3::new(x, y + v, 1.0 + w), fx::FaceGeometry::Certified, tol); }
    }
    fx::describe_as_intersections(&mut b, tol);
    crate::finish(crate::Built::of(b), tol).map_err(|e| format!("fixture {e:?}"))
}
fn orders(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    orders(n - 1).into_iter().flat_map(|o| (0..n).map(move |k| { let mut o = o.clone(); o.insert(k, n - 1); o })).collect()
}
fn told(g: &crate::AtRestBody<f64>, tol: Tol) -> String {
    let v = crate::mass_properties(g, tol, crate::test_support::resolution(1e-6)).ok().and_then(|m| m.met().ok().map(|m| m.volume)).unwrap_or(f64::NAN);
    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
    for c in g.records().rows() { let c = format!("{c:?}"); *kinds.entry(["Vertex(", "Edge(", "Face("].iter().map(|w| format!("{}{}", &w[..1], c.matches(w).count())).collect()).or_default() += 1; }
    let found = match crate::validate_pseudomanifold(g, g.records(), tol) { Ok(()) => 0, Err(e) => e.len() };
    format!("built {v:.7} {kinds:?} census {found}")
}
#[test]
fn rv12_post() {
    let tol = Tol::witness();
    let zero = std::env::var("CAD_TOLERANCE_EPS").ok().and_then(|s| s.parse::<f64>().ok()).unwrap_or(1e-9);
    let mut jobs = vec![];
    for k in [-12.0, -9.0, -7.0, -5.0, -3.0, -2.0, 0.0, 2.0, 3.0, 5.0, 7.0, 9.0, 12.0] {
        let o = k * zero;
        let slab = S::Up("slab", rect((0.0, 3.0), (0.0, 2.0)), (0.0, 1.0), 0.0);
        let ridge = S::Ridge(1.4, (-0.2, 3.2));
        let wall = S::Up("prism", vec![(2.35, -0.2), (2.2, 0.0), (2.05, -0.2), (2.2, -0.4)], (0.3, 1.3), 0.0);
        let far = S::Up("bar", rect((0.9, 1.2), (-0.5, 2.5)), (0.6, 1.5), 0.0);
        for (name, scene) in [
            ("corner stands", vec![slab.clone(), S::Up("post", vec![(0.5, o), (0.7, 0.2 + o), (0.5, 0.4 + o), (0.3, 0.2 + o)], (1.0, 2.0), 0.0), ridge.clone(), far.clone()]),
            ("corner hangs out", vec![slab.clone(), S::Up("post", vec![(0.5, o), (0.3, -0.2 + o), (0.5, -0.4 + o), (0.7, -0.2 + o)], (0.4, 2.0), 0.0), ridge.clone(), far.clone()]),
            ("box stands", vec![slab.clone(), S::Up("post", rect((0.3, 0.7), (o, 0.4)), (1.0, 2.0), 0.0), ridge.clone(), far.clone()]),
            ("box beside", vec![slab.clone(), S::Up("post", rect((0.3, 0.7), (-0.4, o)), (0.4, 2.0), 0.0), wall.clone(), far.clone()]),
            ("steep corner", vec![slab.clone(), S::Up("post", vec![(0.5, o), (0.7, 0.2 + o), (0.5, 0.4 + o), (0.3, 0.2 + o)], (1.0, 1.8), 0.4), ridge.clone(), wall.clone()]),
            ("steep out", vec![slab.clone(), S::Up("post", vec![(0.5, o), (0.7, 0.2 + o), (0.5, 0.4 + o), (0.3, 0.2 + o)], (1.0, 1.8), -0.8), ridge.clone(), wall.clone()]),
            ("ridge ends", vec![slab.clone(), S::Ridge(0.6, (0.2, 3.0 + o)), wall.clone(), far.clone()]),
            ("ridge on corner", vec![slab.clone(), S::Ridge(0.6, (0.2, 2.0)), S::Up("post", rect((2.0 + o, 2.4), (0.4, 0.8)), (1.0, 1.6), 0.0), far.clone()]),
        ] { if std::env::var("RV_NAME").is_ok_and(|n| n != name) { continue; } for ord in orders(4) { jobs.push((name, k, scene.clone(), ord)); } }
    }
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|sc| for _ in 0..4 { sc.spawn(|| while let Some((name, k, scene, ord)) = jobs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
        let run = || -> Result<String, String> {
            let mut said = String::new();
            let mut at = body(&scene[ord[0]], tol)?;
            for (n, &i) in ord.iter().enumerate().skip(1) {
                at = match crate::union(&at, &body(&scene[i], tol)?, tol) { Ok(crate::BooleanResult::Body(g)) => g.body, o => return Ok(format!("{said}\nPOST {name} {k} {ord:?} s{n}: refused {}", format!("{:?}", o.err()).chars().take(200).collect::<String>())) };
                said += &format!("\nPOST {name} {k} {ord:?} s{n}: {}", told(&at, tol));
            }
            for (what, x, y, z) in [("over the foot", (0.2, 0.55), (-0.6, 0.3), (0.8, 1.4)), ("half the top", (-0.5, 2.5), (0.5, 1.6), (0.9, 1.7)), ("beside", (2.6, 2.9), (-0.3, 1.0), (0.5, 1.6))] {
                let tool = body(&S::Up("t", rect(x, y), z, 0.0), tol)?;
                for (op, got) in [("+", crate::union(&at, &tool, tol)), ("-", crate::subtract(&at, &tool, tol))] {
                    said += &format!("\nPOST {name} {k} {ord:?} {what}{op}: {}", match got { Ok(crate::BooleanResult::Body(g)) => told(&g.body, tol), Ok(_) => "empty".to_owned(), Err(e) => format!("refused {}", format!("{e:?}").chars().take(200).collect::<String>()) });
                }
            }
            Ok(said)
        };
        println!("{}", match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) { Ok(Ok(s)) => s, Ok(Err(e)) => format!("\nPOST {name} {k} {ord:?} f: refused {e}"), Err(_) => format!("\nPOST {name} {k} {ord:?} p: PANIC") });
    }); });
}
