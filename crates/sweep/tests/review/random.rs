//! Random scenes: `draft(p ⊔ q…)` against `draft(p)`, with the overlap read by Booleans.
use super::probe::*;
use geom_core::Interval;
use test_utils::fuzz::Rng;
use topo::Body;

type Ring = Vec<(f64, f64)>;

/// A star-shaped outline, often concave.
fn ring(rng: &mut Rng, r: f64) -> Ring {
    let n = 3 + rng.below(6);
    let phase = rng.unit();
    (0..n)
        .map(|i| {
            let a = (i as f64 + phase + rng.range(-0.25, 0.25)) / n as f64 * core::f64::consts::TAU;
            let r = r * rng.range(0.45, 1.0);
            (r * a.cos(), r * a.sin())
        })
        .collect()
}
fn unit(rng: &mut Rng) -> [f64; 3] {
    [rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)]
}

fn run(seed: u64, stop: std::time::Instant, tally: &std::sync::Mutex<std::collections::BTreeMap<String, usize>>) {
    let mut rng = Rng::from_seed(seed);
    let add = |k: &str| *tally.lock().unwrap().entry(k.to_owned()).or_default() += 1;
    let mut draw = 0;
    while std::time::Instant::now() < stop {
        draw += 1;
        let what = format!("seed {seed} draw {draw}");
        let own_ring = ring(&mut rng, 2.5);
        let mut own = prism::<f64>(&own_ring, (0.0, 2.0));
        let feature = rng.below(4);
        let (fx, fy) = (rng.range(-0.3, 0.3), rng.range(-0.3, 0.3));
        let w = rng.range(0.2, 0.5);
        let feat_ring: Ring = ring(&mut rng, w).into_iter().map(|(x, y)| (x + fx, y + fy)).collect();
        if feature > 0 {
            let z = [(0.0, 0.0), (0.7, 3.0), (-1.0, 3.0), (0.6, 1.4)][feature];
            let Ok(out) = topo::subtract(&sweep::test_support::at_rest(&own, tol()), &sweep::test_support::at_rest(&prism::<f64>(&feat_ring, z), tol()), tol()) else { continue };
            let Some(b) = out.body() else { continue };
            let b: &Body<f64> = &b.body;
            own = b.clone();
        }
        // The pull tilted, the neutral plane tilted, each now and then.
        let tilt = |rng: &mut Rng, by: f64| [rng.range(-by, by), rng.range(-by, by), 1.0];
        let pull = if rng.below(2) == 0 { [0.0, 0.0, 1.0] } else { tilt(&mut rng, 0.3) };
        let normal = if rng.below(2) == 0 { [0.0, 0.0, 1.0] } else { tilt(&mut rng, 0.15) };
        let z0 = rng.range(0.2, 1.8);
        let angle = rng.range(-0.45, 0.45);
        let d = || along::<f64>(pull, normal, [0.0, 0.0, z0], angle);
        let n_q = 1 + rng.below(3);
        let mut qs = Vec::new();
        for _ in 0..n_q {
            let r = rng.log_uniform(0.03, 1.5);
            let h = rng.log_uniform(0.03, 2.0);
            let b = prism::<f64>(&ring(&mut rng, r), (-h / 2.0, h / 2.0));
            let a = rng.unit() * core::f64::consts::TAU;
            let far = rng.range(0.0, 3.0);
            let by = rng.range(0.0, 3.0);
            let to = [far * a.cos(), far * a.sin(), rng.range(-0.3, 2.3)];
            qs.push(turned(&b, unit(&mut rng), by, to));
        }
        let alone = beside::<f64>(&[own.clone()]).body;
        // The side walls: vertical planes; those of the outline, of the feature or both.
        let sides: Vec<_> = {
            let b: &Body<f64> = &alone;
            b.faces().map(|(f, _)| f).filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 1e-9)).collect()
        };
        let picked: Vec<usize> = (0..sides.len()).filter(|_| rng.below(3) == 0).collect();
        if picked.is_empty() { continue; }
        let mine = draft(&alone, &picked.iter().map(|&k| sides[k]).collect::<Vec<_>>(), d());
        let mut parts = vec![own.clone()];
        parts.extend(qs.iter().cloned());
        let Ok(op) = try_beside(&parts) else { add("assembly refused"); continue };
        let walls = {
            let b: &Body<f64> = &op.body;
            let first = b.solids().next().unwrap().0;
            let s: Vec<_> = b.faces_of_solid(first).unwrap().into_iter()
                .filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 1e-9)).collect();
            assert_eq!(s.len(), sides.len());
            // By plane, since the arena's order may differ.
            picked.iter().map(|&k| {
                let p = topo::face_normal::face_plane(&*alone, sides[k]).unwrap();
                let (n, o) = (p.normal, p.origin);
                *s.iter().find(|&&f| {
                    let q = topo::face_normal::face_plane(b, f).unwrap();
                    (q.normal - n).norm() < 1e-9 && (q.origin - o).dot(n).abs() < 1e-9
                }).unwrap()
            }).collect::<Vec<_>>()
        };
        let both = draft(&op.body, &walls, d());
        let (mine, both) = match (mine, both) {
            (Ok(a), Ok(b)) => (a, b),
            (Err(a), Err(b)) => {
                let name = |e: String| e.split([' ', '{', '(']).next().unwrap().to_owned();
                let (a, b) = (name(format!("{a:?}")), name(format!("{b:?}")));
                if a != b { println!("!! {what}: alone {a}, together {b}"); add("!! other refusal"); }
                add("both refuse");
                continue;
            }
            (Ok(_), Err(e)) => { println!("!! {what}: alone drafts, together {e:?}"); add("!! refuses beside"); continue; }
            (Err(e), Ok(_)) => { println!("!! {what}: alone {e:?}, together drafts"); add("!! drafts beside"); continue; }
        };
        add("served");
        let a: &Body<f64> = &mine.body;
        let mut later = vec![a.clone()];
        later.extend(qs.iter().cloned());
        if let Ok(apart) = try_beside(&later) {
            if (volume(&both.body) - volume(&apart.body)).abs() > 1e-9 * (1.0 + volume(&both.body)) {
                println!("!! {what}: volume"); add("!! volume");
            }
            if records::<f64>(&both.body).len() != records::<f64>(&apart.body).len() {
                println!("!! {what}: records {} against {}", records::<f64>(&both.body).len(), records::<f64>(&apart.body).len());
                add("!! records");
            }
        } else { add("assembly of the drafted refused"); }
        if !both.made.unread.is_empty() { add("unread"); }
        let said = pairs(&both);
        for (i, k) in said.iter().enumerate() {
            if said[..i].iter().any(|p| p.1 == k.1) { println!("!! {what}: twice {said:?}"); add("!! twice"); }
        }
        for (k, q) in qs.iter().enumerate() {
            let q = beside::<f64>(&[q.clone()]).body;
            let Some(v) = added_volume(&alone, &mine.body, &q) else { add("oracle refuses"); continue };
            let mine = said.iter().find(|p| p.0 == 0 && p.1 == k + 1).map(|p| p.2);
            let ok = match mine {
                Some(true) => v > 0.0,
                Some(false) => v < 1e-15,
                None => v < 1e-15,
            };
            add(&format!("{} {mine:?}", if v > 0.0 { "overlap" } else { "clear" }));
            if !ok { println!("!! {what}: piece {k} volume {v:e}, said {mine:?}"); add("!! wrong"); }
        }
        // At Interval, a few.
        if draw % 8 == 0 && feature == 0 && n_q == 1 {
            add("(interval pairs are read in named scenes)");
        }
        let _: Option<Interval> = None;
    }
}

type Tally = std::sync::Mutex<std::collections::BTreeMap<String, usize>>;

/// Whether a random place is certainly in `after` and `q` and out of `before`, off all skins.
fn sampled(rng: &mut Rng, before: &Body<f64>, after: &Body<f64>, q: &Body<f64>, tries: usize) -> Option<[f64; 3]> {
    use topo::SolidContainment as C;
    let band = geom_core::Band::linear(tol()).unwrap();
    let sel = |b| topo::SolidFaces::of_body(b).unwrap();
    let (before_f, after_f, q_f) = (sel(before), sel(after), sel(q));
    let span = |b: &Body<f64>| {
        let mut lo = [f64::INFINITY; 3];
        let mut hi = [f64::NEG_INFINITY; 3];
        for (_, v) in b.vertices() {
            let p = b.get_point(v.point).unwrap().to_array();
            for k in 0..3 { lo[k] = lo[k].min(p[k]); hi[k] = hi[k].max(p[k]); }
        }
        (lo, hi)
    };
    let (lo, hi) = span(after);
    // A round piece reaches past its vertices, so its box is widened by its size.
    let (ql, qh) = span(q);
    let wide = (0..3).map(|k| qh[k] - ql[k]).fold(0.0, f64::max);
    let lo: [f64; 3] = core::array::from_fn(|k| lo[k].max(ql[k] - wide));
    let hi: [f64; 3] = core::array::from_fn(|k| hi[k].min(qh[k] + wide));
    if (0..3).any(|k| lo[k] >= hi[k]) { return None; }
    for _ in 0..tries {
        let at: [f64; 3] = core::array::from_fn(|k| rng.range(lo[k], hi[k]));
        let x = geom_core::Point3::new(at[0], at[1], at[2]);
        let is = |f: &topo::SolidFaces<'_, f64>| topo::point_in_solid_faces(f, x, band, tol()).ok();
        if is(&q_f) == Some(C::In) && is(&after_f) == Some(C::In) && is(&before_f) == Some(C::Out) { return Some(at); }
    }
    None
}

/// Round pieces, turned, about a drafted prism.
fn round(seed: u64, stop: std::time::Instant, tally: &Tally) {
    let mut rng = Rng::from_seed(seed);
    let add = |k: &str| *tally.lock().unwrap().entry(k.to_owned()).or_default() += 1;
    let mut draw = 0;
    while std::time::Instant::now() < stop {
        draw += 1;
        let what = format!("round: seed {seed} draw {draw}");
        let own = prism::<f64>(&ring(&mut rng, 2.5), (0.0, 2.0));
        let r = rng.log_uniform(0.03, 1.5);
        let h = rng.log_uniform(0.05, 3.0);
        let kind = rng.below(4);
        let o = geom_core::Vec3::new(0.0, 0.0, 0.0);
        let c = geom_core::Point2::new(0.0, 0.0);
        let cyl = |r: f64, h: f64| sweep::test_support::cylinder_of_arcs_at(3, r, c, -h / 2.0, h, tol());
        let q = match kind {
            0 => sweep::test_support::ball_poled_z_at(r, o, tol()),
            1 => cyl(r, h),
            2 => less(cyl(r, h), cyl(r * rng.range(0.3, 0.9), h * 2.0)),
            _ => sweep::test_support::hemisphere_on_flat_base_at(r, tol()),
        };
        let a = rng.unit() * core::f64::consts::TAU;
        let far = rng.range(1.0, 3.5);
        let q = turned(&q, unit(&mut rng), rng.range(0.0, 3.0), [far * a.cos(), far * a.sin(), rng.range(-0.3, 2.3)]);
        let alone = beside::<f64>(&[own.clone()]).body;
        let walls = |b: &Body<f64>| {
            let first = b.solids().next().unwrap().0;
            b.faces_of_solid(first).unwrap().into_iter()
                .filter(|&f| topo::face_normal::face_plane(b, f).is_some_and(|p| p.normal.z.abs() < 1e-9)).collect::<Vec<_>>()
        };
        let d = || out::<f64>(0.0, 0.45);
        let Ok(mine) = draft(&alone, &walls(&alone), d()) else { continue };
        let Ok(op) = try_beside(&[own.clone(), q.clone()]) else { add("assembly refused"); continue };
        let both = match draft(&op.body, &walls(&op.body), d()) {
            Ok(b) => b,
            Err(e) => { println!("!! {what}: {e:?}"); add("!! refuses beside"); continue; }
        };
        add("served");
        let said = pairs(&both).first().map(|p| p.2);
        let found = sampled(&mut rng, &alone, &mine.body, &q, 1500);
        add(&format!("kind {kind} said {said:?}, a place in both {}", found.is_some()));
        if found.is_some() && said.is_none() { println!("!! {what}: silent at {found:?}"); add("!! silent"); }
        if found.is_none() && said == Some(true) { 
            let much = sampled(&mut rng, &alone, &mine.body, &q, 60000);
            add(&format!("said sure, few places: {}", much.is_some()));
            if much.is_none() { println!("?? {what}: sure, and no place found of 61500 (kind {kind} r {r} h {h})"); }
        }
    }
}

/// Boxes on a coarse grid about a block, so that faces, edges and corners fall on each other.
fn grid(seed: u64, stop: std::time::Instant, tally: &Tally) {
    let mut rng = Rng::from_seed(seed);
    let add = |k: &str| *tally.lock().unwrap().entry(k.to_owned()).or_default() += 1;
    let mut draw = 0;
    while std::time::Instant::now() < stop {
        draw += 1;
        let n_q = 1 + rng.below(3);
        let span = |rng: &mut Rng, lo: f64, n: usize| {
            let a = lo + 0.5 * rng.below(n) as f64;
            (a, a + 0.5 * (1 + rng.below(4)) as f64)
        };
        let boxes: Vec<_> = (0..n_q).map(|_| (span(&mut rng, -1.5, 12), span(&mut rng, -1.5, 10), span(&mut rng, -1.0, 6))).collect();
        let slope = [0.5, -0.5, 0.25, -0.25][rng.below(4)];
        let z0 = [0.0, 1.0, 2.0][rng.below(3)];
        let ns = [([1.0, 0.0, 0.0], [4.0, 0.0, 0.0]), ([0.0, 1.0, 0.0], [0.0, 3.0, 0.0]), ([-1.0, 0.0, 0.0], [0.0; 3]), ([0.0, -1.0, 0.0], [0.0; 3])];
        let picked: Vec<_> = ns.into_iter().filter(|_| rng.below(2) == 0).collect();
        if picked.is_empty() { continue; }
        let what = format!("grid: seed {seed} draw {draw}: {boxes:?} slope {slope} z0 {z0} walls {:?}", picked.iter().map(|p| p.0).collect::<Vec<_>>());
        one_grid(&mut rng, &what, &boxes, slope, z0, &picked, &add);
    }
}
type Span = (f64, f64);
fn one_grid(rng: &mut Rng, what: &str, boxes: &[(Span, Span, Span)], slope: f64, z0: f64, picked: &[([f64; 3], [f64; 3])], add: &dyn Fn(&str)) {
    fn side<T: Lane>(boxes: &[(Span, Span, Span)], slope: f64, z0: f64, picked: &[([f64; 3], [f64; 3])]) -> Option<(topo::Drafted<T>, topo::Drafted<T>, topo::Censused<T>)> {
        let mut parts = vec![block::<T>()];
        parts.extend(boxes.iter().map(|b| boxed(b.0, b.1, b.2)));
        let op = try_beside(&parts).ok()?;
        // The block's own faces come first in the arena.
        let walls = |b: &Body<T>| picked.iter().map(|&(n, at)| facing(b, n, at)[0]).collect::<Vec<_>>();
        let both = draft(&op.body, &walls(&op.body), out(z0, slope)).unwrap_or_else(|e| panic!("{e:?}"));
        let alone = beside::<T>(&[block::<T>()]).body;
        let mine = draft::<T>(&alone, &walls(&alone), out(z0, slope)).unwrap();
        let m: &Body<T> = &*mine.body;
        parts[0] = m.clone();
        Some((both, mine, try_beside(&parts).ok()?))
    }
    let Some((both, mine, apart)) = side::<f64>(boxes, slope, z0, picked) else { add("assembly refused"); return };
    add("served");
    if (volume(&both.body) - volume(&apart.body)).abs() > 1e-9 { println!("!! {what}: volume"); add("!! volume"); }
    // Records between pieces that the draft did not change are the operand's; the rest are the gate's.
    let (a, b) = (records::<f64>(&both.body), records::<f64>(&apart.body));
    if a != b {
        add("!! records differ");
        println!("!! {what}: only drafted {:?}; only assembled {:?}", a.iter().filter(|x| !b.contains(x)).collect::<Vec<_>>(), b.iter().filter(|x| !a.contains(x)).collect::<Vec<_>>());
    }
    if !both.made.unread.is_empty() { add("?? unread"); println!("?? {what}: unread {}", format!("{:?}", both.made.unread).chars().take(300).collect::<String>()); }
    let said = pairs(&both);
    let alone = beside::<f64>(&[block()]).body;
    for (k, b) in boxes.iter().enumerate() {
        let q = beside::<f64>(&[boxed(b.0, b.1, b.2)]).body;
        let said = said.iter().find(|p| p.1 == k + 1).map(|p| p.2);
        let truth = match added_volume(&alone, &mine.body, &q) {
            Some(v) => { add("oracle: volume"); v > 1e-12 }
            None => { add("oracle: places"); sampled(rng, &alone, &mine.body, &q, 3000).is_some() }
        };
        add(&format!("overlap {truth}, said {said:?}"));
        if said != truth.then_some(true) { println!("!! {what}: piece {k} overlap {truth}, said {said:?}"); add("!! wrong"); }
    }
    if rng.below(4) == 0 {
        let Some((i, ..)) = side::<Interval>(boxes, slope, z0, picked) else { add("assembly refused at Interval"); return };
        add("also at Interval");
        if pairs(&i) != said || records::<Interval>(&i.body) != a || i.made.unread.len() != both.made.unread.len() {
            println!("!! {what}: at Interval {:?} records {:?} unread {}", pairs(&i), records::<Interval>(&i.body), i.made.unread.len());
            add("!! Interval differs");
        }
    }
}

fn four(what: impl Fn(u64, std::time::Instant, &Tally) + Sync) {
    let secs = std::env::var("REVIEW_SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(50);
    let from: u64 = std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let threads: u64 = std::env::var("REVIEW_THREADS").ok().and_then(|s| s.parse().ok()).unwrap_or(4);
    let stop = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    let tally = Tally::default();
    std::thread::scope(|s| {
        for k in 0..threads {
            let (tally, what) = (&tally, &what);
            s.spawn(move || what(from + k, stop, tally));
        }
    });
    for (k, n) in tally.lock().unwrap().iter() { println!("{n:6}  {k}"); }
}

#[test]
fn random() { four(run); }
#[test]
fn rounds() { four(round); }
#[test]
fn grids() { four(grid); }
