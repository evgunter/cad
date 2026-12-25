//! Review probe: a prism over an outline that is one spline edge with a
//! neck, shelled thicker than half the neck: the cap's one edge crosses
//! itself, and no pair of edges does.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::an_off_iso_line_on_a_spline_wall_imports_its_general_row::{W, f};
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

const LEFT: [(f64, f64); 6] = [
    (-2.5, 0.0), (-1.6, 0.5), (-0.25, 1.1), (-0.25, 2.1), (-1.7, 2.5), (-1.9, 4.3),
];

pub(crate) fn omega(h: f64) -> String {
    let mut cps: Vec<(f64, f64)> = LEFT.to_vec();
    cps.push((0.0, 5.2));
    cps.extend(LEFT.iter().rev().map(|&(x, y)| (-x, y)));
    let mut w = W(Vec::new());
    let (a, b) = (LEFT[0], (-LEFT[0].0, LEFT[0].1));
    let p = |q: (f64, f64), z: f64| (q.0, q.1, z);
    let [a0, b0, a1, b1] = [p(a, 0.0), p(b, 0.0), p(a, h), p(b, h)];
    let [va0, vb0, va1, vb1] = [a0, b0, a1, b1].map(|q| w.vert(q));
    let knots = (0..=10).map(|i| f(f64::from(i) / 10.0)).collect::<Vec<_>>().join(", ");
    let mults = "4, 1, 1, 1, 1, 1, 1, 1, 1, 1, 4";
    let row = |w: &mut W, z: f64| -> Vec<String> {
        cps.iter().map(|&q| format!("#{}", w.pt(p(q, z)))).collect()
    };
    let (r0, r1) = (row(&mut w, 0.0), row(&mut w, h));
    let curve = |w: &mut W, r: &[String], s: u64, e: u64| {
        let c = w.emit(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .F., .F., ({mults}), ({knots}), .UNSPECIFIED.);",
            r.join(", ")
        ));
        w.emit(format!("EDGE_CURVE('', #{s}, #{e}, #{c}, .T.);"))
    };
    let c0 = curve(&mut w, &r0, va0, vb0);
    let c1 = curve(&mut w, &r1, va1, vb1);
    let net: Vec<String> = r0.iter().zip(&r1).map(|(x, y)| format!("({x}, {y})")).collect();
    let wall = w.emit(format!(
        "B_SPLINE_SURFACE_WITH_KNOTS('', 3, 1, ({}), .UNSPECIFIED., .F., .F., .F., ({mults}), (2, 2), ({knots}), (0.0, 1.0), .UNSPECIFIED.);",
        net.join(", ")
    ));
    // The base is a V, so that no plane of it meets the wall twice.
    let (m0, m1) = ((0.0, -2.0, 0.0), (0.0, -2.0, h));
    let (vm0, vm1) = (w.vert(m0), w.vert(m1));
    let (l0, l1) = (w.edge(va0, a0, vm0, m0), w.edge(va1, a1, vm1, m1));
    let (q0, q1) = (w.edge(vm0, m0, vb0, b0), w.edge(vm1, m1, vb1, b1));
    let (ea, eb, em) = (
        w.edge(va0, a0, va1, a1),
        w.edge(vb0, b0, vb1, b1),
        w.edge(vm0, m0, vm1, m1),
    );
    let fw = w.face(wall, ".F.", &[(c0, false), (ea, true), (c1, true), (eb, false)]);
    let x = (1.0, 0.0, 0.0);
    let s0 = w.plane(a0, (0.0, 0.0, -1.0), x);
    let f0 = w.face(s0, ".T.", &[(c0, true), (q0, false), (l0, false)]);
    let s1 = w.plane(a1, (0.0, 0.0, 1.0), x);
    let f1 = w.face(s1, ".T.", &[(c1, false), (l1, true), (q1, true)]);
    let z = (0.0, 0.0, 1.0);
    let n = (2.0f64 * 2.0 + 2.5 * 2.5).sqrt();
    let sl = w.plane(a0, (-2.0 / n, -2.5 / n, 0.0), z);
    let fl = w.face(sl, ".T.", &[(l0, true), (em, true), (l1, false), (ea, false)]);
    let sr = w.plane(b0, (2.0 / n, -2.5 / n, 0.0), z);
    let fr = w.face(sr, ".T.", &[(q0, true), (eb, true), (q1, false), (em, false)]);
    w.solid(&[fw, f0, f1, fl, fr])
}

fn allowance() -> geom_core::WorkAllowance {
    std::env::var("R16_WORK").ok().and_then(|s| s.parse().ok()).map_or(geom_core::WorkAllowance::ONE, |n| {
        geom_core::WorkAllowance::times(n)
    })
}
fn weigh(body: &<f64 as topo::AtRestPolicy>::Finished) -> String {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .map_or_else(|e| format!("{e:?}"), |m| format!("{:.6} +- {:.1e}", m.enclosure.volume, m.enclosure.volume_pad))
}

#[test]
fn a_neck_of_one_spline_edge() {
    let text = omega(3.0);
    let body = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("no solid"),
        Err(e) => panic!("import: {e:?}"),
    };
    let body = &body;
    println!("volume in {}", weigh(body));
    for t in [0.2, 0.4, 0.6] {
        let at = std::time::Instant::now();
        let out = topo::shell(body, t, Tol::witness(), allowance());
        match out {
            Ok(s) => println!(
                "t {t}: SERVED volume {:?} pm {:?} {:?}",
                weigh(&s.body),
                topo::validate_pseudomanifold(&s.body, &topo::ContactRecords::default(), Tol::witness()).err().map(|e| e.len()),
                at.elapsed()
            ),
            Err(e) => println!("t {t}: refused {:.300} {:?}", format!("{e:?}"), at.elapsed()),
        }
        for (key, _) in body.faces() {
            let mut one: topo::Body<f64> = (**body).clone();
            let Some(face) = one.get_face(key) else { continue };
            let d = face.sense.signed(-t);
            let r = topo::replace_face_offset(&mut one, key, d, Tol::witness(), allowance());
            println!("   face {key:?} alone by {t}: {:.200}", format!("{:?}", r.map(|_| "ok")));
        }
    }
}
