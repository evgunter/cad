//! **PROBE: is the merge's interior flatten reachable from the STEP
//! import?** (`work/topo/a-merge-flattens-interior-vertices-it-never-re-reads.md`;
//! the standalone-door scenes are `topo`'s `tests/merge_flatten_probe.rs`.)
//!
//! The import ends with `Body::merge_coplanar_faces` (`assemble.rs`,
//! `merge`). This writes the same terraced bump that file builds by Euler
//! operators, as a faceted `MANIFOLD_SOLID_BREP` a mesh-based exporter
//! would state, and imports it: the cap and the outer ring on z = 0, the
//! bands rising to a crest `δ·t²` above them, each band's plane within
//! the zero band of its neighbours'.
//!
//! Run: `cargo nextest run -p step-import --run-ignored only -E
//! 'test(merge_flatten_import_probe)' --no-capture` (prefix
//! `CAD_TOLERANCE_EPS=1e-6` / `1e-12` for the other rows). It reports;
//! it asserts nothing.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    clippy::print_stderr,
    clippy::too_many_lines
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use geom_core::Tol;
use step_export::fmt_real;

/// The bump's levels (radius, height), outermost first: `flat` levels at
/// z = 0, then bands whose inward slope steps by `δ` per band up to `tδ`,
/// back down through 0 at the crest to `−tδ` and up again to 0 at the cap.
fn bump(t: usize, delta: f64, flat: usize, r_cap: f64) -> Vec<(f64, f64)> {
    let up: Vec<f64> = (1..=t).chain((1..t).rev()).map(|k| k as f64).collect();
    let slopes: Vec<f64> = up
        .iter()
        .copied()
        .chain(core::iter::once(0.0))
        .chain(up.iter().map(|k| -k))
        .collect();
    let n = flat + slopes.len();
    let mut z = 0.0;
    let mut out = Vec::new();
    for j in 0..n {
        let r = r_cap + (n - 1 - j) as f64;
        if j >= flat {
            z += delta * slopes[j - flat];
        }
        out.push((r, z));
    }
    if let Some(last) = out.last_mut() {
        last.1 = 0.0;
    }
    out
}

/// The polyhedron: vertices, and faces as outward counterclockwise
/// vertex-index cycles. An `m`-gon prism from z = −1, its top the levels.
fn terrace(m: usize, levels: &[(f64, f64)]) -> (Vec<[f64; 3]>, Vec<Vec<usize>>) {
    let ring = |r: f64, z: f64| -> Vec<[f64; 3]> {
        (0..m)
            .map(|i| {
                let a = core::f64::consts::TAU * i as f64 / m as f64;
                [r * a.cos(), r * a.sin(), z]
            })
            .collect()
    };
    let mut verts = ring(levels[0].0, -1.0);
    let mut faces = vec![(0..m).rev().collect::<Vec<_>>()];
    let mut below: Vec<usize> = (0..m).collect();
    for (k, &(r, z)) in levels.iter().enumerate() {
        let r = if k == 0 { levels[0].0 } else { r };
        let base = verts.len();
        verts.extend(ring(r, z));
        let above: Vec<usize> = (base..base + m).collect();
        for i in 0..m {
            let j = (i + 1) % m;
            faces.push(vec![below[i], below[j], above[j], above[i]]);
        }
        below = above;
    }
    faces.push(below);
    (verts, faces)
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}

/// The Part 21 text of the polyhedron, its declared uncertainty `eps`.
fn step_text(verts: &[[f64; 3]], faces: &[Vec<usize>], eps: f64) -> String {
    let mut out = String::new();
    let mut id = 0usize;
    let mut ent = |out: &mut String, body: String| -> usize {
        id += 1;
        writeln!(out, "#{id} = {body};").unwrap();
        id
    };
    let r = |v: f64| fmt_real(v, "probe").unwrap();
    let pt = |p: [f64; 3]| {
        format!(
            "CARTESIAN_POINT('', ({}, {}, {}))",
            r(p[0]),
            r(p[1]),
            r(p[2])
        )
    };
    let dir = |d: [f64; 3]| format!("DIRECTION('', ({}, {}, {}))", r(d[0]), r(d[1]), r(d[2]));
    let mut vid = Vec::new();
    for &p in verts {
        let c = ent(&mut out, pt(p));
        vid.push(ent(&mut out, format!("VERTEX_POINT('', #{c})")));
    }
    let mut edges: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut face_ids = Vec::new();
    for f in faces {
        // Newell normal, origin at the first corner, u along the first edge.
        let mut n = [0.0; 3];
        for (i, &a) in f.iter().enumerate() {
            let (p, q) = (verts[a], verts[f[(i + 1) % f.len()]]);
            n[0] += (p[1] - q[1]) * (p[2] + q[2]);
            n[1] += (p[2] - q[2]) * (p[0] + q[0]);
            n[2] += (p[0] - q[0]) * (p[1] + q[1]);
        }
        let n = unit(n);
        let u0 = sub(verts[f[1]], verts[f[0]]);
        let d = u0[0] * n[0] + u0[1] * n[1] + u0[2] * n[2];
        let u = unit([u0[0] - d * n[0], u0[1] - d * n[1], u0[2] - d * n[2]]);
        let o = ent(&mut out, pt(verts[f[0]]));
        let a = ent(&mut out, dir(n));
        let b = ent(&mut out, dir(u));
        let ax = ent(
            &mut out,
            format!("AXIS2_PLACEMENT_3D('', #{o}, #{a}, #{b})"),
        );
        let pl = ent(&mut out, format!("PLANE('', #{ax})"));
        let mut oes = Vec::new();
        for (i, &a) in f.iter().enumerate() {
            let b = f[(i + 1) % f.len()];
            let key = (a.min(b), a.max(b));
            let e = if let Some(&e) = edges.get(&key) {
                e
            } else {
                let (s, t) = key;
                let lp = ent(&mut out, pt(verts[s]));
                let ld = ent(&mut out, dir(unit(sub(verts[t], verts[s]))));
                let v = ent(&mut out, format!("VECTOR('', #{ld}, 1.0)"));
                let l = ent(&mut out, format!("LINE('', #{lp}, #{v})"));
                let e = ent(
                    &mut out,
                    format!("EDGE_CURVE('', #{}, #{}, #{l}, .T.)", vid[s], vid[t]),
                );
                edges.insert(key, e);
                e
            };
            let sense = if a < b { ".T." } else { ".F." };
            oes.push(ent(
                &mut out,
                format!("ORIENTED_EDGE('', *, *, #{e}, {sense})"),
            ));
        }
        let list = oes
            .iter()
            .map(|e| format!("#{e}"))
            .collect::<Vec<_>>()
            .join(", ");
        let lp = ent(&mut out, format!("EDGE_LOOP('', ({list}))"));
        let fb = ent(&mut out, format!("FACE_OUTER_BOUND('', #{lp}, .T.)"));
        face_ids.push(ent(
            &mut out,
            format!("ADVANCED_FACE('', (#{fb}), #{pl}, .T.)"),
        ));
    }
    let list = face_ids
        .iter()
        .map(|e| format!("#{e}"))
        .collect::<Vec<_>>()
        .join(", ");
    let sh = ent(&mut out, format!("CLOSED_SHELL('', ({list}))"));
    let brep = ent(&mut out, format!("MANIFOLD_SOLID_BREP('part', #{sh})"));
    let o = ent(&mut out, pt([0.0; 3]));
    let z = ent(&mut out, dir([0.0, 0.0, 1.0]));
    let x = ent(&mut out, dir([1.0, 0.0, 0.0]));
    let ax = ent(
        &mut out,
        format!("AXIS2_PLACEMENT_3D('', #{o}, #{z}, #{x})"),
    );
    let lu = ent(
        &mut out,
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )".into(),
    );
    let au = ent(
        &mut out,
        "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )".into(),
    );
    let su = ent(
        &mut out,
        "( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )".into(),
    );
    let un = ent(
        &mut out,
        format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({}), #{lu}, 'distance_accuracy_value', '')",
            r(eps)
        ),
    );
    let ctx = ent(
        &mut out,
        format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{un})) \
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{lu}, #{au}, #{su})) REPRESENTATION_CONTEXT('Context #1', '3D') )"
        ),
    );
    let rep = ent(
        &mut out,
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{brep}), #{ctx})"),
    );
    let ac = ent(
        &mut out,
        "APPLICATION_CONTEXT('core data for automotive mechanical design processes')".into(),
    );
    ent(
        &mut out,
        format!(
            "APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', 2000, #{ac})"
        ),
    );
    let pc = ent(
        &mut out,
        format!("PRODUCT_CONTEXT('', #{ac}, 'mechanical')"),
    );
    let pr = ent(&mut out, format!("PRODUCT('part', 'part', '', (#{pc}))"));
    let pf = ent(
        &mut out,
        format!("PRODUCT_DEFINITION_FORMATION('', '', #{pr})"),
    );
    let pdc = ent(
        &mut out,
        format!("PRODUCT_DEFINITION_CONTEXT('part definition', #{ac}, 'design')"),
    );
    let pd = ent(
        &mut out,
        format!("PRODUCT_DEFINITION('design', '', #{pf}, #{pdc})"),
    );
    let ps = ent(&mut out, format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd})"));
    ent(
        &mut out,
        format!("SHAPE_DEFINITION_REPRESENTATION(#{ps}, #{rep})"),
    );
    ent(
        &mut out,
        format!("PRODUCT_RELATED_PRODUCT_CATEGORY('part', $, (#{pr}))"),
    );
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\n\
         FILE_NAME('part.step', '1970-01-01T00:00:00', (''), (''), 'probe', '', '');\n\
         FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n\
         {out}ENDSEC;\nEND-ISO-10303-21;\n"
    )
}

fn scene(name: &str, m: usize, levels: &[(f64, f64)], tol: Tol) {
    let eps = tol.eps();
    let (verts, faces) = terrace(m, levels);
    let peak = levels.iter().map(|l| l.1).fold(0.0, f64::max);
    let text = step_text(&verts, &faces, eps);
    if let Ok(dir) = std::env::var("PROBE_DUMP") {
        std::fs::write(format!("{dir}/{}.step", name.replace(' ', "_")), &text).unwrap();
    }
    eprintln!(
        "PROBE-STEP [{name}] eps={eps:e} m={m} faces={} crest={:.2}eps",
        faces.len(),
        peak / eps
    );
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Err(e) => eprintln!("PROBE-STEP [{name}] import REFUSED: {}", e.render()),
        Ok(step_import::StepImport::Solid {
            body,
            normalizations,
            ..
        }) => {
            // Every face of the result, and how far the file's top
            // vertices stand from the planes of the faces now holding them.
            let mut tops = Vec::new();
            for (_, f) in body.faces() {
                if let Ok(geom::Surface::Plane { frame }) = body.get_surface(f.surface) {
                    let n = frame.axis();
                    if n.z > 0.9 {
                        tops.push((frame.origin(), n));
                    }
                }
            }
            let worst = if tops.len() == 1 {
                let (o, n) = tops[0];
                verts
                    .iter()
                    .filter(|p| p[2] > -0.5)
                    .map(|p| ((p[0] - o.x) * n.x + (p[1] - o.y) * n.y + (p[2] - o.z) * n.z).abs())
                    .fold(0.0, f64::max)
            } else {
                f64::NAN
            };
            eprintln!(
                "PROBE-STEP [{name}] import Ok: faces {} (top faces {}), vertices {}, \
                 normalizations {}; max file top-vertex dist from the one top plane {:.3}eps",
                body.faces().count(),
                tops.len(),
                body.vertex_points().count(),
                normalizations.len(),
                worst / eps,
            );
        }
        Ok(other) => eprintln!("PROBE-STEP [{name}] import Ok but not a solid: {other:?}"),
    }
}

#[test]
#[ignore = "probe: reports measurements, run by hand (module docs)"]
fn merge_flatten_import_probe() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let m = 96;
    for &(t, d) in &[(3usize, 0.05f64), (5, 0.05), (7, 0.05), (10, 0.05)] {
        scene(
            &format!("bump t={t} d={d}"),
            m,
            &bump(t, d * eps, 2, 2.0),
            tol,
        );
    }
}
