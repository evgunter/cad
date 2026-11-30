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
fn main() {
    let _ = (run as fn(usize, f64, &[usize]), brick::<f64> as fn(_, _, _, _) -> _);
    let a: Vec<String> = std::env::args().collect();
    let len: f64 = a[1].parse().unwrap();
    let slope: f64 = a[2].parse().unwrap();
    let order: Vec<usize> = a[3].split(',').map(|x| x.parse().unwrap()).collect();
    tilt(len, slope, &order);
}
