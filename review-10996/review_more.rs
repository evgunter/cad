//! Reviewer's harness. `cost`: build, tier 3, volume and three Booleans, medians
//! of three in one process. `ulp`: the wall at the limit of degree where one of
//! two equal angles moves by a rounding. `dual`: a loft of a moving bulge, cut,
//! its volume's derivative against central differences. `sym`: a build at `Sym`.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use core::f64::consts::{PI, TAU};
use geom_core::{Arc2, Decide, Point2, Point3, Tol, dual::Dual64};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop, Segment, SketchPlane};
use std::time::Instant;
use sweep::test_support::{brick, finished, stacked_at};
use sweep::{LoftMatch, Lofted, loft_body};

fn square<T: Decide>(b: T) -> Vec<ProfileLoop<T>> {
    let p = |x: f64, y: f64| Point2::new(T::from_f64(x), T::from_f64(y));
    vec![bulge_loop(vec![(p(-1.0, -1.0), T::zero()), (p(1.0, -1.0), b), (p(1.0, 1.0), T::zero()), (p(-1.0, 1.0), T::zero())])]
}
fn deg(d: f64) -> f64 { (d.to_radians() / 4.0).tan() }
fn squares(ds: &[f64]) -> Vec<Vec<ProfileLoop<f64>>> { ds.iter().map(|&d| square(deg(d))).collect() }
fn circles(rs: &[f64], arcs: usize) -> Vec<Vec<ProfileLoop<f64>>> {
    rs.iter().map(|&r| vec![<ProfileLoop<f64> as RawLoop<f64>>::new((0..arcs).map(|k| {
        let t = TAU * k as f64 / arcs as f64;
        (Point2::new(r * t.cos(), r * t.sin()), Segment::Arc(Arc2 { centre: Point2::new(0.0, 0.0), radius: r, sweep: TAU / arcs as f64 }))
    }).collect::<Vec<_>>())]).collect()
}
/// A dee drawn through three computed points of a circle, its bulge computed
/// from their coordinates, at scale `s`.
fn drawn(s: f64, half: f64) -> Vec<ProfileLoop<f64>> {
    let (a, m, b) = ((0.3 + s * half.cos(), 0.1 - s * half.sin()), (0.3 + s, 0.1), (0.3 + s * half.cos(), 0.1 + s * half.sin()));
    let chord = (b.0 - a.0).hypot(b.1 - a.1);
    let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let bulge = 2.0 * (m.0 - mid.0).hypot(m.1 - mid.1) / chord;
    vec![bulge_loop(vec![(Point2::new(a.0, a.1), bulge), (Point2::new(b.0, b.1), 0.0)])]
}
fn stack(n: usize) -> Vec<f64> { (0..n).map(|k| k as f64).collect() }
fn loft(s: &[Vec<ProfileLoop<f64>>], v: usize, tol: Tol) -> Result<Lofted<f64>, sweep::LoftError> { loft_body::<f64>(s, &stacked_at(&stack(s.len())), &LoftMatch::InOrder, v, tol) }
fn degrees<T: topo::AtRestPolicy + geom_core::spline::SpanLocate>(l: &Lofted<T>) -> Vec<Vec<usize>> {
    l.side_faces[0].iter().map(|s| s.iter().flatten().flatten().map(|f| match l.body.face_surface(*f) { Ok(geom::Surface::Nurbs(n)) => n.knot_values_u().degree(), _ => 0 }).collect()).collect()
}
fn med(mut x: Vec<f64>) -> f64 { x.sort_by(f64::total_cmp); x[x.len() / 2] }

fn cost(only: &str, tol: Tol) {
    let bodies: Vec<(&str, Vec<Vec<ProfileLoop<f64>>>)> = vec![
        ("circ2", circles(&[1.0, 1.3, 0.9], 2)), ("full", circles(&[1.0, 1.3, 0.9], 1)), ("circ4", circles(&[1.0, 1.3, 0.9], 4)),
        ("same30", squares(&[30.0; 3])), ("same170", squares(&[170.0; 3])), ("row60-90", squares(&[60.0, 90.0, 75.0])), ("row60-170", squares(&[60.0, 170.0, 110.0])),
        ("drawn", vec![drawn(1.0, 1.3), drawn(1.3, 1.3), drawn(0.9, 1.3)]), ("two170", squares(&[170.0; 2])),
    ];
    for (name, s) in bodies {
        if !only.is_empty() && only != name { continue }
        let mut rows: Vec<Vec<f64>> = vec![vec![]; 9];
        let mut note = String::new();
        for _ in 0..3 {
            let t = Instant::now();
            let l = match loft(&s, s.len() - 1, tol) { Ok(l) => l, Err(e) => { note = format!("refused {:.90}", format!("{e:?}")); break } };
            rows[0].push(t.elapsed().as_secs_f64() * 1e3);
            note = format!("{:?}", degrees(&l));
            let body = l.body;
            let mut step = |k: usize, f: &mut dyn FnMut() -> String| { let t = Instant::now(); let x = f(); rows[k].push(t.elapsed().as_secs_f64() * 1e3); if x.starts_with('!') { note += &x } };
            let vol = |b: &topo::AtRestBody<f64>| match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) { Ok(m) => format!(" {:.6}±{:.0e}", m.enclosure.volume, m.enclosure.volume_pad), Err(e) => format!("! {e:.60?}") };
            step(1, &mut || topo::validate_geometric(&body, tol).err().map_or(String::new(), |e| format!("!T3 {e:.80?}")));
            step(2, &mut || vol(&body));
            let top = (s.len() - 1) as f64;
            let b = |x, y, z| finished("box", brick::<f64>(x, y, z, tol), tol);
            let tools = [b((0.5, 3.0), (-0.21, 0.17), (top - 0.4, top + 0.5)), b((0.5, 3.0), (-0.21, 0.17), (0.31, 0.77)), b((-3.0, 3.0), (-3.0, 0.13), (0.45, 9.0))];
            for (i, tool) in tools.iter().enumerate() {
                let mut out = None;
                step(3 + 2 * i, &mut || match topo::subtract(&body, tool, tol) { Ok(r) => { out = r.body().map(|b| b.body.clone()); String::new() } Err(e) => format!("!op{i} {:.90}", format!("{e:?}")) });
                if let Some(o) = out { step(4 + 2 * i, &mut || vol(&o)) }
            }
        }
        let m: Vec<String> = rows.into_iter().map(|r| if r.is_empty() { "-".into() } else { format!("{:.0}", med(r)) }).collect();
        println!("COST {name} build {} tier3 {} mass {} rim {} mass {} pocket {} mass {} half {} mass {} | {note}", m[0], m[1], m[2], m[3], m[4], m[5], m[6], m[7], m[8]);
    }
}

fn ulp(tol: Tol) {
    let vol = |l: &Lofted<f64>| topo::mass_properties(&l.body, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).unwrap_or((f64::NAN, 0.0));
    let bump = |b: f64, k: usize| (0..k).fold(b, |b, _| b.next_up());
    for ds in [vec![30.0, 50.0, 40.0, 30.0], vec![20.0, 90.0, 60.0, 20.0], vec![90.0, 30.0, 60.0, 90.0], vec![60.0, 170.0, 60.0], vec![60.0, 170.0, 170.0, 60.0], vec![60.0, 170.0, 110.0, 60.0]] {
        let of = |k: usize| { let mut s = squares(&ds); let last = s.len() - 1; s[last] = square(bump(deg(ds[last]), k)); loft(&s, last, tol) };
        let first = of(0);
        for k in [0, 1, 2, 4] {
            match (of(k), &first) {
                (Err(e), _) => println!("ULP {ds:?} +{k}: refused {:.200}", format!("{e:?}")),
                (Ok(l), Ok(f)) => {
                    let get = |l: &Lofted<f64>| match l.body.face_surface(l.side_faces[0][1][0][0].unwrap()) { Ok(geom::Surface::Nurbs(n)) => n.clone(), _ => panic!() };
                    let (a, b) = (get(&l), get(f));
                    let mut far = 0.0f64;
                    if l.side_faces[0][1].len() == f.side_faces[0][1].len() { for i in 0..=40 { for j in 0..=40 { let (u, v) = (i as f64 / 40.0, j as f64 / 40.0); far = far.max(a.eval(u, v).distance(b.eval(u, v))) } } }
                    println!("ULP {ds:?} +{k}: degrees {:?} moved {far:.3e} volume {:?}", degrees(&l)[1], vol(&l));
                }
                (Ok(l), _) => println!("ULP {ds:?} +{k}: builds {:?} volume {:?}", degrees(&l)[1], vol(&l)),
            }
        }
    }
    // How often scaled copies of one drawn arc have one weight.
    for n in [2usize, 3, 4] { let mut c = std::collections::BTreeMap::new(); for i in 0..40 { let h = 0.3 + 0.03 * i as f64; let s: Vec<_> = (0..n).map(|k| drawn([1.0, 1.31, 0.87, 1.17][k], h)).collect();
        let d = loft(&s, n - 1, tol).map_or_else(|e| format!("{:.60}", format!("{e:?}")), |l| format!("{:?}", degrees(&l)[0])); *c.entry(d).or_insert(0) += 1; } println!("DRAWN {n} sections, 40 angles: {c:?}"); }
}

/// The square loft of right-side bulges `b`, `c` less a brick: its vertices.
fn cut_points<T: Decide + geom_core::Bounds + topo::AtRestPolicy>(b: T, c: T, tol: Tol) -> Result<Vec<Point3<T>>, String> {
    use topo::FinishedBody as _;
    let places = [SketchPlane::xy(), SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::one()))];
    let l = sweep::test_support::loft_body_construction::<T>(&[square(b), square(c)], &places, &LoftMatch::InOrder, 1, tol).map_err(|e| format!("loft {:.200}", format!("{e:?}")))?;
    let l = sweep::test_support::at_rest(&l.body, tol);
    let tool = sweep::test_support::at_rest(&brick::<T>((0.0, 3.0), (-0.21, 0.17), (0.4, 1.5), tol), tol);
    match topo::boolean::subtract(&l, &tool, tol).map_err(|e| format!("cut {:.200}", format!("{e:?}")))? {
        topo::boolean::BooleanResult::Body(b) => { let b = b.body.into_body(); Ok(b.vertex_points().map(|(_, p)| p).collect()) }
        topo::boolean::BooleanResult::Empty => Err("empty".into()),
    }
}
fn dual(tol: Tol) {
    for (b, c, db, dc) in [(0.4, 0.4, 1.0, 0.0), (0.4, 0.3, 1.0, 0.0), (0.9, 0.8, 1.0, -0.5), (0.9, 0.9, 0.0, 1.0)] {
        let t = Instant::now();
        let d = cut_points(Dual64::new(b, db), Dual64::new(c, dc), tol);
        let ms = t.elapsed().as_millis();
        let h = 1e-5;
        let (z, u, w) = (cut_points(b, c, tol), cut_points(b + h * db, c + h * dc, tol), cut_points(b - h * db, c - h * dc, tol));
        match (d, z, u, w) {
            (Ok(d), Ok(z), Ok(u), Ok(w)) if d.len() == z.len() && z.len() == u.len() && u.len() == w.len() => {
                let (mut v, mut g, mut big) = (0.0f64, 0.0f64, 0.0f64);
                for i in 0..d.len() {
                    let (p, slope) = (d[i], (u[i] - w[i]) / (2.0 * h));
                    v = v.max(Point3::new(p.x.value, p.y.value, p.z.value).distance(z[i]));
                    g = g.max((geom_core::Vec3::new(p.x.deriv, p.y.deriv, p.z.deriv) - slope).norm());
                    big = big.max(slope.norm());
                }
                println!("DUAL {b} {c} by {db} {dc}: {} vertices, value off {v:.1e}, derivative off {g:.1e} of {big:.3}, {ms} ms", d.len());
            }
            (d, z, u, w) => println!("DUAL {b} {c}: dual {:?} f64 {:?} {:?} {:?}", d.map(|x| x.len()), z.map(|x| x.len()), u.map(|x| x.len()), w.map(|x| x.len())),
        }
    }
    let t = Instant::now();
    let box_of = |x: f64, e: f64| geom_core::Interval::from_bounds(x - e, x + e);
    for (b, c, e) in [(0.0, 0.0, 1e-7), (0.4, 0.4, 0.0), (0.4, 0.3, 0.0), (0.9, 0.8, 0.0), (0.4, 0.3, 1e-7)] {
        let r = std::panic::catch_unwind(|| cut_points(box_of(b, e), box_of(c, e), tol));
        println!("INTERVAL {b} {c} ±{e:.0e}: {:?} {} ms", r.map(|r| r.map(|x| x.len())).map_err(|_| "panic"), t.elapsed().as_millis());
    }
}

/// The ball whose parallel is the loft's foot rim, circles of two and four
/// arcs, 1 to 1.2: the union, medians of three.
fn ball(tol: Tol) {
    for arcs in [2usize, 4] { for dz in [-0.75f64, -0.018, 0.1] {
        let a = loft(&circles(&[1.0, 1.2], arcs), 1, tol).unwrap().body;
        let b = finished("ball", sweep::test_support::ball_poled_z(1f64.hypot(dz), geom_core::Vec3::new(0.0, 0.0, dz), tol), tol);
        let mut say = String::new();
        let t: Vec<f64> = (0..3).map(|_| { let t = Instant::now(); say = match topo::union(&a, &b, tol) { Ok(r) => format!("builds f {}", r.body().unwrap().body.faces().count()), Err(e) => format!("ERR {:.90}", format!("{e:?}")) }; t.elapsed().as_secs_f64() * 1e3 }).collect();
        println!("BALLCOST arcs {arcs} centre {dz}: {:.0} ms {say}", med(t));
    } }
}

/// A circle of one arc under a circle of two: two struts, the second at the
/// middle of the one arc; its volume, and two cuts.
fn unlike(tol: Tol) {
    use sweep::{Strut, StrutEnd};
    for (a, b) in [(1usize, 2usize), (2, 1)] {
        let s = [circles(&[1.0], a).remove(0), circles(&[0.7], b).remove(0)];
        let end = |arcs: usize, k: usize| if k < arcs { StrutEnd::Vertex(k) } else { StrutEnd::Within { side: 0, fraction: 0.5 } };
        let m = LoftMatch::Struts((0..2).map(|k| Strut { loop_index: 0, ends: vec![end(a, k), end(b, k)] }).collect());
        match loft_body::<f64>(&s, &stacked_at(&[0.0, 1.0]), &m, 1, tol) {
            Err(e) => println!("UNLIKE {a} under {b}: refused {e:.200?}"),
            Ok(l) => {
                let vol = |b: &topo::AtRestBody<f64>| topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).map(|m| (m.enclosure.volume, m.enclosure.volume_pad)).map_err(|e| format!("{e:.60?}"));
                println!("UNLIKE {a} under {b}: faces {} volume {:?} (closed form {:.7})", l.body.faces().count(), vol(&l.body), PI * (1.0 + 0.7 + 0.49) / 3.0);
                for (what, x, y, z) in [("sliced", (-3.0, 3.0), (-3.0, 3.0), (0.41, 9.0)), ("notched", (0.4, 3.0), (-0.3, 0.25), (0.3, 0.6)), ("notched opposite", (-3.0, -0.4), (-0.3, 0.25), (0.3, 0.6))] {
                    let t = finished("box", brick::<f64>(x, y, z, tol), tol);
                    println!("  {what}: {:?}", topo::subtract(&l.body, &t, tol).map_err(|e| format!("{e:.120?}")).and_then(|r| vol(&r.body().unwrap().body)));
                }
            }
        }
    }
}

/// Two round lofts stacked on one rim, each circle drawn as `arcs` arcs from
/// the angle `start`, no motion.
fn stacked(tol: Tol) {
    let circle = |r: f64, x: f64, start: f64, arcs: usize| vec![<ProfileLoop<f64> as RawLoop<f64>>::new((0..arcs).map(|k| {
        let t = start + TAU * k as f64 / arcs as f64;
        (Point2::new(x + r * t.cos(), r * t.sin()), Segment::Arc(Arc2 { centre: Point2::new(x, 0.0), radius: r, sweep: TAU / arcs as f64 }))
    }).collect::<Vec<_>>())];
    let of = |r: [f64; 2], x: [f64; 2], start, arcs, zs: [f64; 2]| loft_body::<f64>(&[circle(r[0], x[0], start, arcs), circle(r[1], x[1], start, arcs)], &stacked_at(&zs), &LoftMatch::InOrder, 1, tol).unwrap().body;
    for (what, top, x) in [("frustum on frustum", 0.7, 0.0), ("equal cylinders", 1.0, 0.0), ("leaning", 0.7, 0.2)] {
        let foot = if top == 1.0 { 1.0 } else { 0.8 };
        for (arcs, s1, s2) in [(1, 0.0, 0.0), (1, 0.0, 1.0), (1, 0.0, PI), (2, 0.0, 0.0), (3, 0.0, 0.0)] {
            let (a, b) = (of([1.0, top], [0.0, x], s1, arcs, [0.0, 1.0]), of([foot, 1.0], [0.0, 0.0], s2, arcs, [-1.0, 0.0]));
            for (order, x, y) in [("a+b", &a, &b), ("b+a", &b, &a)] {
                let t = Instant::now();
                let r = topo::union(x, y, tol);
                let ms = t.elapsed().as_millis();
                println!("STACK {what} arcs {arcs} starts {s1} {s2} {order} {ms}ms {:.170}", match r { Ok(r) => { let o = r.body().unwrap(); format!("builds f {} e {}", o.body.faces().count(), o.body.edges().count()) } Err(e) => format!("ERR {e:?}") });
            }
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let tol = Tol::witness();
    match a[0].as_str() {
        "cost" => cost(a.get(1).map_or("", |s| s.as_str()), tol),
        "ball" => ball(tol),
        "unlike" => unlike(tol),
        "stacked" => stacked(tol),
        "ulp" => ulp(tol),
        _ => dual(tol),
    }
    let _ = PI;
}
