//! Prisms with every corner rounded, holes and slots in them, any pose and scale.
use crate::common::*;
use core::f64::consts::PI;
use test_utils::fuzz::{Rng, scaled, start};

fn outline(rng: &mut Rng, c: (f64, f64), size: f64) -> Loop {
    match rng.below(6) {
        0 => { let r = size * rng.range(0.2, 0.9); let a = rng.range(0.0, 6.28); let (x, y) = (r * a.cos(), r * a.sin());
               vec![(c.0 - x, c.1 - y, 1.0), (c.0 + x, c.1 + y, 1.0)] }
        // A circle split unevenly: an arc past a half turn and one short of it.
        1 => { let r = size * rng.range(0.2, 0.9); let (a, s) = (rng.range(0.0, 6.28), rng.range(0.4, 2.8));
               let at = |a: f64| (c.0 + r * a.cos(), c.1 + r * a.sin());
               let (p, q) = (at(a), at(a + s));
               vec![(p.0, p.1, (s / 4.0).tan()), (q.0, q.1, ((2.0 * PI - s) / 4.0).tan())] }
        // A tapered slot: two arcs of unlike radii, past and short of a half turn.
        2 => { let (r1, r2) = (size * rng.range(0.1, 0.4), size * rng.range(0.1, 0.4)); let d = size * 1.1;
               let (a, tilt) = (rng.range(0.0, 6.28), ((r1 - r2) / d).asin());
               let (ux, uy) = (a.cos(), a.sin());
               let (p, q) = ((c.0 - ux * d / 2.0, c.1 - uy * d / 2.0), (c.0 + ux * d / 2.0, c.1 + uy * d / 2.0));
               // Right tangent then left.
               let on = |o: (f64, f64), r: f64, b: f64| (o.0 + r * b.cos(), o.1 + r * b.sin());
               let (br, bl) = (a - PI / 2.0 + tilt, a + PI / 2.0 - tilt);
               let v = [on(p, r1, br), on(q, r2, br), on(q, r2, bl), on(p, r1, bl)];
               let s2 = PI - 2.0 * tilt; let s1 = 2.0 * PI - s2;
               vec![(v[0].0, v[0].1, 0.0), (v[1].0, v[1].1, (s2 / 4.0).tan()), (v[2].0, v[2].1, 0.0), (v[3].0, v[3].1, (s1 / 4.0).tan())] }
        _ => {
            let n = 3 + rng.below(5);
            let turn = rng.range(0.0, 6.28);
            let pts: Vec<(f64, f64)> = (0..n).map(|i| {
                let a = turn + 2.0 * PI * (i as f64 + rng.range(-0.25, 0.25)) / n as f64;
                let r = size * rng.range(0.45, 1.0);
                (c.0 + r * a.cos(), c.1 + r * a.sin())
            }).collect();
            // Radii that share out each side.
            let full = rng.below(3) == 0;
            let len = |i: usize| { let (a, b) = (pts[i % n], pts[(i + 1) % n]); (b.0 - a.0).hypot(b.1 - a.1) };
            let radii: Vec<f64> = (0..n).map(|i| {
                let (a, b, c) = (pts[(i + n - 1) % n], pts[i], pts[(i + 1) % n]);
                let (u, v) = ((b.0 - a.0, b.1 - a.1), (c.0 - b.0, c.1 - b.1));
                let th = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
                let room = len(i + n - 1).min(len(i)) / 2.0;
                let t = if full { room * 0.98 } else { room * rng.range(0.1, 0.95) };
                t / (th / 2.0).tan().abs().max(1e-3)
            }).collect();
            round_corners(&pts, &radii)
        }
    }
}

fn run<T: Lane>(label: &str, wanted: usize, points: usize) {
    let mut rng = start(label);
    let mut served = 0; let mut tried = 0; let mut refusals = std::collections::BTreeMap::<String, usize>::new();
    let mut undecided_sound = 0;
    while served < wanted && tried < wanted * 6 {
        tried += 1;
        let scale = rng.log_uniform(0.01, 30.0);
        let outer: Loop = outline(&mut rng, (0.0, 0.0), 1.0);
        let mut loops = vec![outer];
        for _ in 0..rng.below(3) {
            let c = (rng.range(-0.5, 0.5), rng.range(-0.5, 0.5));
            let s = rng.range(0.08, 0.25);
            let l = outline(&mut rng, c, s);
            // Room to grow.
            if (0..l.len()).all(|i| sdf(&loops[0], (l[i].0, l[i].1)) > 0.08) && sdf(&loops[0], c) > s + 0.08
                && loops[1..].iter().all(|o| -sdf(o, c) > s + 0.08) { loops.push(l); }
        }
        let h = rng.range(0.2, 2.0);
        for l in &mut loops { for p in l.iter_mut() { p.0 *= scale; p.1 *= scale; } }
        let z = (rng.range(-1.0, 1.0) * scale, 0.0); let z = (z.0, z.0 + h * scale);
        let z0 = match rng.below(4) { 0 => z.0, 1 => z.1, _ => rng.range(z.0, z.1) };
        let steep = [1.0, 5.0, 20.0, 60.0][rng.below(4)];
        let angle = rng.range(-steep, steep) * DEG;
        let pose = if rng.below(3) == 0 { Pose::HOME } else {
            Pose { axis: [rng.range(-1., 1.), rng.range(-1., 1.), rng.range(0.1, 1.)], angle: rng.range(-3., 3.), shift: [rng.range(-20., 20.) * scale, rng.range(-20., 20.) * scale, rng.range(-5., 5.)] }
        };
        let Ok(body) = std::panic::catch_unwind(|| at_rest::<T>(pose.body(prism::<T>(&loops, z)))) else { println!("fixture {tried}"); continue };
        // Which outlines to draft: whole outlines, in any order.
        let which: Vec<bool> = loops.iter().map(|_| rng.below(4) != 0).collect();
        if !which.iter().any(|w| *w) { continue; }
        let draft = pose.draft::<T>(z0, angle);
        // Faces of outline j: by the point of an edge near it, seen from the body turned home.
        let back = |p: Point3<T>| { let [r, t] = pose.map::<T>(); r.inverse().transform_point(t.inverse().transform_point(p)) };
        let mid = |x: T| 0.5 * (x.lo() + x.hi());
        let mut walls = Vec::new();
        for (f, _) in body.faces() {
            let vs: Vec<_> = body.edges().filter(|(e, _)| topo::edge_faces(&body, *e).contains(&f)).map(|(e, r)| { let c = body.get_curve_geom(r.curve).unwrap().certified().unwrap(); let (a, b) = c.params(); back(c.carrier().eval((a + b) * T::from_f64(0.5))) }).collect();
            let flat = vs.iter().all(|p| (mid(p.z) - z.0).abs() < 1e-7 * scale) || vs.iter().all(|p| (mid(p.z) - z.1).abs() < 1e-7 * scale);
            if flat { continue; }
            let j = (0..loops.len()).find(|&j| vs.iter().all(|p| sdf(&loops[j], (mid(p.x), mid(p.y))).abs() < 1e-6 * scale)).unwrap();
            if which[j] { walls.push(f); }
        }
        for i in (1..walls.len()).rev() { let j = rng.below(i + 1); walls.swap(i, j); }
        // The margin of the body: the least of the signed distances less the move.
        let slack = |x: f64, y: f64, zz: f64| {
            let i = (zz - z0) * angle.tan();
            let mut m = (zz - z.0).min(z.1 - zz);
            for (j, l) in loops.iter().enumerate() {
                let d = sdf(l, (x, y)) - if which[j] { i } else { 0.0 };
                m = m.min(if j == 0 { d } else { d });
            }
            m
        };
        // A hole's loop is given anticlockwise here, so its inside is off the material.
        let slack = |x: f64, y: f64, zz: f64| {
            let i = (zz - z0) * angle.tan();
            let mut m = (zz - z.0).min(z.1 - zz);
            for (j, l) in loops.iter().enumerate() {
                let i = if which[j] { i } else { 0.0 };
                m = m.min(if j == 0 { sdf(l, (x, y)) - i } else { -sdf(l, (x, y)) - i });
            }
            m
        };
        // Sound by the formula: radii stay, and walls keep 1e-3 between them.
        let (ilo, ihi) = { let (a, b) = ((z.0 - z0) * angle.tan(), (z.1 - z0) * angle.tan()); (a.min(b), a.max(b)) };
        let mut sound = true; let mut least = f64::INFINITY;
        for (j, l) in loops.iter().enumerate() { if !which[j] { continue; }
            for k in 0..l.len() { if l[k].2 != 0.0 {
                let (_, r, _, s) = arc(l[k], l[(k + 1) % l.len()]);
                let convex = (s > 0.0) == (j == 0);
                least = least.min(if convex { r - ihi } else { r + ilo });
            } }
        }
        if least < 1e-3 * scale { sound = false; }
        // Walls keep apart: each outline's boundary, moved, is on the moved boundary (no part eaten).
        if sound { for i in [ilo, ihi] { for (j, l) in loops.iter().enumerate() { for k in 0..l.len() {
            let (p, q) = (l[k], l[(k + 1) % l.len()]);
            for s in 0..12 {
                let t = (s as f64 + 0.5) / 12.0;
                let (x, y, nx, ny) = if p.2 == 0.0 { let (dx, dy) = (q.0 - p.0, q.1 - p.1); let n = dx.hypot(dy); (p.0 + t * dx, p.1 + t * dy, -dy / n, dx / n) }
                    else { let (c, r, a0, sw) = arc(p, q); let a = a0 + sw * t; let g = -sw.signum(); (c.0 + r * a.cos(), c.1 + r * a.sin(), g * a.cos(), g * a.sin()) };
                let g = if j == 0 { 1.0 } else { -1.0 }; // toward the material
                let own = if which[j] { i } else { 0.0 };
                let at = (x + g * nx * own, y + g * ny * own);
                for (jj, m) in loops.iter().enumerate() {
                    let ii = if which[jj] { i } else { 0.0 };
                    let d = if jj == 0 { sdf(m, at) - ii } else { -sdf(m, at) - ii };
                    if jj == j { if (sdf(l, at).abs() - own.abs()).abs() > 1e-6 * scale { sound = false; } }
                    else if d < 5e-3 * scale { sound = false; }
                }
            }
        } } } }
        let before = snapshot::<T>(&body);
        let clock = std::time::Instant::now();
        let out = draft_faces(&body, &walls, draft, tol());
        let took = clock.elapsed().as_secs_f64();
        assert_eq!(before, snapshot::<T>(&body), "operand touched");
        let what = format!("#{tried} scale {scale:.3} loops {loops:?} which {which:?} z {z:?} z0 {z0} angle {} pose {pose:?}", angle / DEG);
        if points == 0 {
            let plain = at_rest::<f64>(pose.body(prism::<f64>(&loops, z)));
            assert_eq!(keys::<f64>(&plain), keys::<T>(&body));
            let other = draft_faces(&plain, &walls, pose.draft::<f64>(z0, angle), tol());
            if let (Ok(_), Err(e)) = (&out, &other) { println!("INTERVAL-SERVES-WHAT-F64-REFUSES {e} {what}"); }
            if let (Err(e), Ok(_)) = (&out, &other) { println!("interval alone refuses: {e}"); }
        }
        match out {
            Err(e) => {
                let tag = format!("{e:?}"); let tag = tag.split(|c: char| !c.is_alphanumeric()).next().unwrap().to_string();
                *refusals.entry(format!("{tag} sound={sound}")).or_default() += 1;
                if sound { println!("REFUSED-SOUND [{took:.2}s] {e}\n   {what}"); }
                if let DraftError::RunsOut { wall, height } = &e {
                    if least > 1e-6 * scale { println!("RUNSOUT-WRONG least {least} {what}"); }
                }
            }
            Ok(done) => {
                served += 1;
                if !sound { println!("SERVED-UNSOUND? least {least:.3e} {what}"); }
                if took > 5.0 { println!("SLOW {took:.1}s faces {} {what}", body.faces().count()); }
                assert_eq!(keys::<T>(&body), keys::<T>(&done.body));
                let mut want = 0.0;
                for (j, l) in loops.iter().enumerate() {
                    let (a, p, t) = area_perimeter(l); let sg = if j == 0 { 1.0 } else { -1.0 };
                    want += sg * integral(z.0, z.1, 1, |zz| { let i = if which[j] { sg * (zz - z0) * angle.tan() } else { 0.0 }; a - p * i + t * i * i });
                }
                match volume::<T>(&done.body) {
                    Ok((lo, hi)) => { let s = 1e-9 * scale.powi(3).max(1e-3) + 10.0 * tol().eps() * scale * scale; if !(lo - s <= want && want <= hi + s) { println!("WRONG-VOLUME [{lo},{hi}] want {want} {what}"); } if hi - lo > 1e-2 * want { println!("wide volume {}", hi - lo); } }
                    Err(e) => println!("NO-VOLUME {e} {what}"),
                }
                // The points, at f64.
                if points > 0 { let b: &Body<f64> = (&done.body as &dyn std::any::Any).downcast_ref::<Done<f64>>().unwrap();
                    if let Err(e) = edges_lie(b, 20.0 * tol().eps() + 1e-12 * scale) { println!("EDGE-OFF {e} {what}"); }
                    let mut asked = 0; let mut unread = 0;
                    for _ in 0..points {
                        let (x, y, zz) = (rng.range(-2.0, 2.0) * scale, rng.range(-2.0, 2.0) * scale, rng.range(z.0, z.1));
                        let s = slack(x, y, zz); if s.abs() < 3e-3 * scale { continue; }
                        asked += 1;
                        match stands(b, pose.point(Point3::new(x, y, zz))) { None => unread += 1, Some(got) => if got != (s > 0.0) { println!("WRONG-POINT {:?} slack {s} got {got} {what}", (x, y, zz)); break; } }
                    }
                    if unread * 5 > asked { println!("unread {unread} of {asked} {what}"); }
                    // Tangent chains stay tangent.
                    for (e, r) in b.edges() { let [f, g] = topo::edge_faces(b, e);
                        if walls.contains(&f) && walls.contains(&g) { let c = b.get_curve_geom(r.curve).unwrap().certified().unwrap(); let (a, z) = c.params();
                            if c.carrier().as_line().is_none() { println!("JOINT-NOT-LINE {what}"); }
                            for t in [a, 0.5 * (a + z), z] { let p = c.carrier().eval(t);
                                let n = [f, g].map(|f| geom_brep::implicit_gradient(b.face_surface(f).unwrap(), p).normalize());
                                let s = n[0].cross(n[1]).norm(); if s > 1e-7 { println!("JOINT-NOT-TANGENT {s} {what}"); }
                                let lean = n[0].dot(draft_pull(&pose)).abs(); if (lean - angle.sin().abs()).abs() > 1e-9 { println!("LEAN {lean} {what}"); }
                            } } }
                }
            }
        }
    }
    println!("{label}: served {served} of {tried}; {refusals:?}");
}
fn draft_pull(p: &Pose) -> Vec3<f64> { p.draft::<f64>(0.0, 0.0).pull.get() }

#[test] fn fuzz_f64() { run::<f64>("cone_f64", scaled(40), 60); }
#[test] fn fuzz_interval() { run::<Interval>("cone_interval", scaled(10), 0); }
