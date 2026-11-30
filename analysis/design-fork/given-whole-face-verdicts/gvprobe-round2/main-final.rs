use geom_core::Tol;
use topo::test_support::{brick, finished, mapped_cube};
use topo::{MemberInputs, NaryEnd, NaryMember, NaryOp, Surface};

/// A staircase of `n` unit bricks along x, each top `step` (in eps) below
/// the last; `order` lists the members.
fn run(n: usize, step: f64, order: &[usize]) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let bodies: Vec<_> = (0..n)
        .map(|k| {
            let top = -step * eps * (k as f64);
            finished(
                "brick",
                brick::<f64>((k as f64, k as f64 + 1.0), (0.0, 1.0), (-1.0, top), tol),
                tol,
            )
        })
        .collect();
    let inputs: Vec<MemberInputs> = (0..n)
        .map(|rank| MemberInputs { rank: rank as u32, ..MemberInputs::default() })
        .collect();
    let members: Vec<NaryMember<'_, f64>> = order
        .iter()
        .zip(&inputs)
        .map(|(&k, inputs)| NaryMember { body: &bodies[k], inputs })
        .collect();
    let built = topo::nary_boolean(NaryOp::Union, &members, topo::SweepStrategy::Realized, tol);
    print!("n={n} step={step}eps order={order:?} judgements={} steps={} => ", built.judgements.len(), built.steps.len());
    match &built.end {
        NaryEnd::Built => {
            let out = built.result().expect("built");
            let body = &out.body;
            let tops: Vec<f64> = body
                .faces()
                .filter_map(|(fk, _)| match body.face_surface(fk) {
                    Ok(Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && frame.origin().z > -0.5 => {
                        Some(frame.origin().z / eps)
                    }
                    _ => None,
                })
                .collect();
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for (vk, _) in body.vertices() {
                let p = topo::readback::vertex_point(body, vk).expect("vertex");
                if p.z > -0.5 {
                    lo = lo.min(p.z / eps);
                    hi = hi.max(p.z / eps);
                }
            }
            let t3 = topo::validate_geometric(body, tol).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(300).collect::<String>());
            println!("BUILT faces={} top plane records at z/eps={tops:?}; top vertices z/eps in [{lo}, {hi}]; tier3={t3:?}", body.faces().count());
        }
        other => {
            let s = format!("{other:?}");
            println!("{}", s.chars().take(700).collect::<String>());
        }
    }
}


/// A box x in [x0,x1], y in [0,1], bottom z=-1, top z = slope*eps*x.
fn slab(x0: f64, x1: f64, slope: f64, tol: Tol) -> topo::AtRestBody<f64> {
    let eps = tol.eps();
    finished(
        "slab",
        mapped_cube::<f64>(
            move |x, y, z| {
                let xx = x0 + x * (x1 - x0);
                let top = slope * eps * xx;
                geom_core::Point3::new(xx, y, -1.0 + z * (top + 1.0))
            },
            tol,
        ),
        tol,
    )
}

fn tilt(len_b: f64, slope: f64, order: &[usize]) {
    let tol = Tol::witness();
    let eps = tol.eps();
    // 0 = C (tilted), 1 = A, 2 = B (long)
    let bodies = [slab(-1.0, 0.5, slope, tol), slab(0.0, 1.0, 0.0, tol), slab(1.0, 1.0 + len_b, 0.0, tol)];
    let inputs: Vec<MemberInputs> = (0..3).map(|rank| MemberInputs { rank: rank as u32, ..MemberInputs::default() }).collect();
    let members: Vec<NaryMember<'_, f64>> = order.iter().zip(&inputs).map(|(&k, inputs)| NaryMember { body: &bodies[k], inputs }).collect();
    let built = topo::nary_boolean(NaryOp::Union, &members, topo::SweepStrategy::Realized, tol);
    print!("TILT lenB={len_b} slope={slope}eps/unit order(C=0,A=1,B=2)={order:?} judgements={:?} steps={} => ", built.judgements.iter().map(|j| (j.a, j.b)).collect::<Vec<_>>(), built.steps.len());
    match &built.end {
        NaryEnd::Built => {
            let body = &built.result().expect("built").body;
            let mut worst = 0.0f64;
            let mut tops = Vec::new();
            for (fk, _) in body.faces() {
                if let Ok(Surface::Plane { frame, .. }) = body.face_surface(fk) {
                    let n = frame.axis();
                    let o = frame.origin();
                    if n.z.abs() > 0.5 && o.z > -0.5 {
                        tops.push((o.z / eps, n.x / eps));
                        // every top vertex against this record
                        for (vk, _) in body.vertices() {
                            let p = topo::readback::vertex_point(body, vk).expect("vertex");
                            if p.z > -0.5 {
                                let d = (p.x - o.x) * n.x + (p.y - o.y) * n.y + (p.z - o.z) * n.z;
                                worst = worst.max(d.abs() / eps);
                            }
                        }
                    }
                }
            }
            let t3 = topo::validate_geometric(body, tol).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(300).collect::<String>());
            println!("BUILT faces={} top records (z0/eps, nx/eps)={tops:?}; worst top-vertex stand-off from a top record={worst:.2}eps; tier3={t3:?}", body.faces().count());
        }
        other => println!("{}", format!("{other:?}").chars().take(600).collect::<String>()),
    }
}

fn report(what: &str, members: &[&topo::AtRestBody<f64>], order: &[usize], tol: Tol) {
    let eps = tol.eps();
    let inputs: Vec<MemberInputs> = (0..members.len()).map(|rank| MemberInputs { rank: rank as u32, ..MemberInputs::default() }).collect();
    let ms: Vec<NaryMember<'_, f64>> = order.iter().zip(&inputs).map(|(&k, inputs)| NaryMember { body: members[k], inputs }).collect();
    let built = topo::nary_boolean(NaryOp::Union, &ms, topo::SweepStrategy::Realized, tol);
    print!("{what} order={order:?} steps={} => ", built.steps.len());
    match &built.end {
        NaryEnd::Built => {
            let body = &built.result().expect("built").body;
            let zs: Vec<f64> = body.faces().filter_map(|(fk, _)| match body.face_surface(fk) {
                Ok(Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && frame.origin().z.abs() < 0.5 => Some(frame.origin().z / eps),
                _ => None,
            }).collect();
            let t3 = topo::validate_geometric(body, tol).is_ok();
            println!("BUILT faces={} horizontal records near z=0 at z/eps={zs:?} tier3_ok={t3}", body.faces().count());
        }
        other => println!("{}", format!("{other:?}").chars().take(330).collect::<String>()),
    }
}

/// A plate with a block resting `up` eps above its top and one `dn` eps into it.
fn plate(up: f64, dn: f64) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let p = finished("P", brick::<f64>((0.0, 4.0), (0.0, 1.0), (-1.0, 0.0), tol), tol);
    let x = finished("X", brick::<f64>((0.5, 1.5), (0.0, 1.0), (up * eps, 1.0), tol), tol);
    let y = finished("Y", brick::<f64>((2.5, 3.5), (0.0, 1.0), (-dn * eps, 1.0), tol), tol);
    for order in [[0usize, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let r = std::panic::catch_unwind(|| report(&format!("PLATE(P=0,X=+{up},Y=-{dn})"), &[&p, &x, &y], &order, tol));
        if r.is_err() { println!("PANIC"); }
    }
}

/// Three boxes: F top z=0 on [0,1]; G top z=0.9eps on [1,2]; H bottom z=1.8eps on [1.2,2] resting on G.
fn chain() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let m0 = finished("m0", brick::<f64>((0.0, 1.0), (0.0, 1.0), (-1.0, 0.0), tol), tol);
    let m1 = finished("m1", brick::<f64>((1.0, 2.0), (0.0, 1.0), (-1.0, 0.9 * eps), tol), tol);
    let m2 = finished("m2", brick::<f64>((1.2, 2.0), (0.0, 1.0), (1.8 * eps, 1.0), tol), tol);
    for order in [[0usize, 1, 2], [1, 2, 0], [1, 0, 2], [2, 1, 0], [0, 2, 1], [2, 0, 1]] {
        let r = std::panic::catch_unwind(|| report("CHAIN(m0,m1,m2)", &[&m0, &m1, &m2], &order, tol));
        if r.is_err() { println!("PANIC"); }
    }
}

/// One prism whose three adjacent walls each tilt `a` eps per unit more than the last.
fn merge_run(a: f64, len3: f64) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let y2 = a * eps;
    let y3 = y2 + 2.0 * a * eps * len3;
    let profile = [(0.0, -1.0), (2.0 + len3, -1.0), (2.0 + len3, y3), (2.0, y2), (1.0, 0.0), (0.0, 0.0)];
    let mut pr = topo::test_support::prism::<f64>(&profile, 1.0, tol);
    let before = pr.body.faces().count();
    let out = pr.body.merge_coplanar_faces(tol);
    match out {
        Ok(o) => {
            let mut worst = 0.0f64;
            let body = &pr.body;
            for (fk, _) in body.faces() {
                if let Ok(Surface::Plane { frame, .. }) = body.face_surface(fk) {
                    let (n, o) = (frame.axis(), frame.origin());
                    if n.y.abs() > 0.5 && o.y > -0.5 {
                        for (vk, _) in body.vertices() {
                            let p = topo::readback::vertex_point(body, vk).expect("vertex");
                            if p.y > -0.5 { worst = worst.max(((p.x - o.x) * n.x + (p.y - o.y) * n.y + (p.z - o.z) * n.z).abs() / eps); }
                        }
                    }
                }
            }
            println!("MERGE a={a} len3={len3}: Ok groups={} faces {before}->{} worst wall-vertex stand-off from a wall record={worst:.2}eps tier3_ok={}", o.groups.len(), body.faces().count(), topo::validate_geometric(body, tol).is_ok());
        }
        Err(e) => println!("MERGE a={a} len3={len3}: Err {}", format!("{e:?}").chars().take(420).collect::<String>()),
    }
}

/// Two slabs with tops meeting at x=0: X on [-1,0] tilted `slope` eps per unit, Y on [0,len] level.
fn pair(len: f64, slope: f64) {
    let tol = Tol::witness();
    let x = slab(-1.0, 0.0, slope, tol);
    let y = slab(0.0, len, 0.0, tol);
    for order in [[0usize, 1], [1, 0]] {
        let r = std::panic::catch_unwind(|| report(&format!("PAIR(X short tilted {slope}, Y level len {len})"), &[&x, &y], &order, tol));
        if r.is_err() { println!("PANIC"); }
    }
}

fn show<T: std::fmt::Debug>(what: &str, r: &Result<topo::BooleanResult<f64>, T>) -> Option<topo::AtRestBody<f64>> {
    match r {
        Ok(topo::BooleanResult::Body(bb)) => {
            let b = &bb.body;
            let cyl = b.faces().filter(|(fk, _)| matches!(b.face_surface(*fk), Ok(Surface::Cylinder { .. }))).count();
            println!("  {what}: BUILT faces={} cylinder faces={cyl} solids={}", b.faces().count(), b.solids().count());
            Some(bb.body.clone())
        }
        Ok(_) => { println!("  {what}: EMPTY"); None }
        Err(e) => { let t = format!("{e:?}"); println!("  {what}: REFUSED ({} chars) {}", t.len(), t.chars().take(1500).collect::<String>()); None }
    }
}

/// One solid whose cylinder surface is on two records: a drum with a notch (record 1), and in the
/// notch a small piece of a second drum (radius +dr eps, moved dx eps along x), joined by a bar.
fn split(dr: f64, dx: f64, dy: f64) -> Option<topo::AtRestBody<f64>> {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!("SPLIT dr={dr}eps dx={dx}eps dy={dy}eps");
    let drum1 = finished("drum1", topo::test_support::seamless_drum::<f64>(1.0, 1.0, tol), tol);
    let notch = finished("notch", brick::<f64>((0.5, 2.0), (-0.5, -0.1), (-1.0, 2.0), tol), tol);
    let Some(body1) = show("drum1 - notch", &topo::subtract(&drum1, &notch, tol)) else { return None };
    let drum2 = finished("drum2", topo::test_support::seamless_drum::<f64>(1.0 + dr * eps, 1.0, tol), tol);
    let motion = geom_core::RigidMotion::translation(geom_core::Vec3::new(dx * eps, dy * eps, 0.0)).expect("a translation");
    let drum2 = drum2.moved_by(&topo::Isometry::Proper(motion), tol).expect("moved");
    let m = finished("m", brick::<f64>((0.6, 2.0), (-0.42, -0.18), (0.2, 0.8), tol), tol);
    let Some(piece2) = show("drum2 & m", &topo::intersect(&drum2, &m, tol)) else { return None };
    let k = finished("k", brick::<f64>((0.3, 0.7), (-0.35, -0.25), (0.4, 0.6), tol), tol);
    let Some(acc) = show("(drum1 - notch) + bar", &topo::union(&body1, &k, tol)) else { return None };
    show("... + piece of drum2", &topo::union(&acc, &piece2, tol))
}

fn cyl_records(body: &topo::Body<f64>, eps: f64) -> Vec<(f64, f64, f64)> {
    let mut out = Vec::new();
    for (fk, _) in body.faces() {
        if let Ok(Surface::Cylinder { frame, radius, .. }) = body.face_surface(fk) {
            let o = frame.origin();
            out.push((o.x / eps, o.y / eps, (radius - 1.0) / eps));
        }
    }
    out
}

/// Build the two-record solid with its second axis at (x0, y0) eps, then restate that record's axis
/// to (x1, y1) eps (surface and rim circles; points kept) and run the finish on it.
fn restate(x0: f64, y0: f64, x1: f64, y1: f64) {
    let tol = Tol::witness();
    let eps = tol.eps();
    let Some(built) = split(0.0, x0, y0) else { return };
    let mut body = built.into_body();
    println!("  before: cylinder records (x/eps, y/eps, dr/eps) = {:?}; finish = {:?}", cyl_records(&body, eps), topo::test_support::validate_completed(&body, tol).map_err(|e| e.len()));
    let (a0, b0, a1, b1) = (x0 * eps, y0 * eps, x1 * eps, y1 * eps);
    topo::test_support::restate_geometry(&mut body, |kind, v| match kind {
        topo::test_support::Stored::Point => v,
        _ if v == a0 => a1,
        _ if v == b0 => b1,
        _ => v,
    });
    let found = topo::test_support::validate_completed(&body, tol);
    println!("  after restating to ({x1}, {y1}) eps: cylinder records = {:?}", cyl_records(&body, eps));
    match found {
        Ok(()) => println!("  finish: OK"),
        Err(errors) => {
            println!("  finish: {} finding(s)", errors.len());
            for e in errors.iter().take(4) {
                println!("    {}", format!("{e:?}").chars().take(700).collect::<String>());
            }
        }
    }
}

/// A block with two feet on one record (a brick with a slot cut up from below), tilted `slope` eps
/// per unit about y through the origin, its near foot on a plate, its far foot overhanging.
fn feet(slope: f64, far: f64) {
    let tol = Tol::witness();
    let eps = tol.eps();
    println!("FEET slope={slope}eps/unit far foot at x={far}");
    let block = finished("block", brick::<f64>((0.0, far + 1.0), (0.0, 1.0), (0.0, 1.0), tol), tol);
    let slot = finished("slot", brick::<f64>((1.0, far), (-1.0, 2.0), (-1.0, 0.5), tol), tol);
    let Some(block) = show("block - slot", &topo::subtract(&block, &slot, tol)) else { return };
    let lows: Vec<_> = block.faces().filter(|(fk, _)| matches!(block.face_surface(*fk), Ok(Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && frame.origin().z.abs() < 0.25)).map(|(fk, _)| block.get_face(fk).map(|f| f.surface)).collect();
    println!("  the feet's records: {lows:?}");
    let motion = geom_core::RigidMotion::rotation(geom_core::UnitVec3::exact_y(), -slope * eps).expect("a rotation");
    let block = block.moved_by(&topo::Isometry::Proper(motion), tol).expect("moved");
    let plate = finished("plate", brick::<f64>((-2.0, 1.5), (0.0, 1.0), (-1.0, 0.0), tol), tol);
    for (what, a, b) in [("plate + block", &plate, &block), ("block + plate", &block, &plate)] {
        if let Some(out) = show(what, &topo::union(a, b, tol)) {
            let zs: Vec<(f64, f64)> = out.faces().filter_map(|(fk, _)| match out.face_surface(fk) {
                Ok(Surface::Plane { frame, .. }) if frame.axis().z.abs() > 0.5 && frame.origin().z.abs() < 0.25 => Some((frame.origin().z / eps, frame.axis().x / eps)),
                _ => None,
            }).collect();
            println!("    horizontal faces near z=0 (z0/eps, nx/eps): {zs:?}");
        }
    }
}
fn main() {
    let _ = (run as fn(usize, f64, &[usize]), tilt as fn(f64, f64, &[usize]));
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "plate" => plate(a[2].parse().unwrap(), a[3].parse().unwrap()),
        "chain" => chain(),
        "feet" => feet(a[2].parse().unwrap(), a[3].parse().unwrap()),
        "split" => { split(a[2].parse().unwrap(), a[3].parse().unwrap(), a.get(4).map_or(0.0, |v| v.parse().unwrap())); }
        "restate" => restate(a[2].parse().unwrap(), a[3].parse().unwrap(), a[4].parse().unwrap(), a[5].parse().unwrap()),
        "pair" => pair(a[2].parse().unwrap(), a[3].parse().unwrap()),
        "merge" => merge_run(a[2].parse().unwrap(), a[3].parse().unwrap()),
        _ => {
            let order: Vec<usize> = a[4].split(',').map(|x| x.parse().unwrap()).collect();
            tilt(a[2].parse().unwrap(), a[3].parse().unwrap(), &order)
        }
    }
}
