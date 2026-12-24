//! **A faceted cone imports at the file's own uncertainty**: the review of
//! main's merge into the definite-sign branch. Each facet's neighbour
//! folds by a few degrees, and no corner of one stands past the band from
//! the other's plane, though the body is thousands of ε wide.

#![allow(clippy::unwrap_used, clippy::panic)]
use geom_core::Tol;
use std::fmt::Write as _;
use step_import::{ImportOptions, StepImport, import_step};
type P = [f64; 3];
fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    [a[0] / l, a[1] / l, a[2] / l]
}
fn t(p: P) -> String {
    format!("({:?}, {:?}, {:?})", p[0], p[1], p[2])
}
/// The planar-faced solid of `faces`, each a loop of vertices outside in order.
fn step(points: &[P], faces: &[Vec<usize>], eps: f64) -> String {
    let mut s = String::from(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('part.step', '1970-01-01T00:00:00', (''), (''), 'x', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));\nENDSEC;\nDATA;\n",
    );
    let mut n = 0usize;
    let mut put = |s: &mut String, x: String| {
        n += 1;
        writeln!(s, "#{n} = {x};").unwrap();
        n
    };
    let verts: Vec<usize> = points
        .iter()
        .map(|&p| {
            let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
            put(&mut s, format!("VERTEX_POINT('', #{c})"))
        })
        .collect();
    let mut edges = std::collections::BTreeMap::new();
    let mut out = Vec::new();
    for f in faces {
        let mut loops = Vec::new();
        for i in 0..f.len() {
            let (a, b) = (f[i], f[(i + 1) % f.len()]);
            let key = (a.min(b), a.max(b));
            let e = *edges.entry(key).or_insert_with(|| {
                let (p, q) = (points[key.0], points[key.1]);
                let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
                let d = put(&mut s, format!("DIRECTION('', {})", t(unit(sub(q, p)))));
                let v = put(&mut s, format!("VECTOR('', #{d}, 1.0)"));
                let l = put(&mut s, format!("LINE('', #{c}, #{v})"));
                put(
                    &mut s,
                    format!(
                        "EDGE_CURVE('', #{}, #{}, #{l}, .T.)",
                        verts[key.0], verts[key.1]
                    ),
                )
            });
            loops.push(format!(
                "#{}",
                put(
                    &mut s,
                    format!(
                        "ORIENTED_EDGE('', *, *, #{e}, {})",
                        if a < b { ".T." } else { ".F." }
                    )
                )
            ));
        }
        let (p, q, r) = (
            points[f[0]],
            points[f[1]],
            points[f[f.len() / 2 + usize::from(f.len() == 3)]],
        );
        let (x, z) = (unit(sub(q, p)), unit(cross(sub(q, p), sub(r, p))));
        let c = put(&mut s, format!("CARTESIAN_POINT('', {})", t(p)));
        let (dz, dx) = (
            put(&mut s, format!("DIRECTION('', {})", t(z))),
            put(&mut s, format!("DIRECTION('', {})", t(x))),
        );
        let a = put(
            &mut s,
            format!("AXIS2_PLACEMENT_3D('', #{c}, #{dz}, #{dx})"),
        );
        let plane = put(&mut s, format!("PLANE('', #{a})"));
        let el = put(&mut s, format!("EDGE_LOOP('', ({}))", loops.join(", ")));
        let fb = put(&mut s, format!("FACE_OUTER_BOUND('', #{el}, .T.)"));
        out.push(format!(
            "#{}",
            put(&mut s, format!("ADVANCED_FACE('', (#{fb}), #{plane}, .T.)"))
        ));
    }
    let shell = put(&mut s, format!("CLOSED_SHELL('', ({}))", out.join(", ")));
    let solid = put(&mut s, format!("MANIFOLD_SOLID_BREP('part', #{shell})"));
    let c = put(&mut s, "CARTESIAN_POINT('', (0.0, 0.0, 0.0))".into());
    let (dz, dx) = (
        put(&mut s, "DIRECTION('', (0.0, 0.0, 1.0))".into()),
        put(&mut s, "DIRECTION('', (1.0, 0.0, 0.0))".into()),
    );
    let ax = put(
        &mut s,
        format!("AXIS2_PLACEMENT_3D('', #{c}, #{dz}, #{dx})"),
    );
    let m = put(
        &mut s,
        "( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )".into(),
    );
    let r = put(
        &mut s,
        "( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )".into(),
    );
    let sr = put(
        &mut s,
        "( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )".into(),
    );
    let u = put(
        &mut s,
        format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps:.6E}), #{m}, 'distance_accuracy_value', '')"
        ),
    );
    let ctx = put(
        &mut s,
        format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{u})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{m}, #{r}, #{sr})) REPRESENTATION_CONTEXT('Context #1', '3D') )"
        ),
    );
    let rep = put(
        &mut s,
        format!("ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{solid}), #{ctx})"),
    );
    let ac = put(
        &mut s,
        "APPLICATION_CONTEXT('core data for automotive mechanical design processes')".into(),
    );
    let pc = put(&mut s, format!("PRODUCT_CONTEXT('', #{ac}, 'mechanical')"));
    let pr = put(&mut s, format!("PRODUCT('part', 'part', '', (#{pc}))"));
    let pf = put(
        &mut s,
        format!("PRODUCT_DEFINITION_FORMATION('', '', #{pr})"),
    );
    let pdc = put(
        &mut s,
        format!("PRODUCT_DEFINITION_CONTEXT('part definition', #{ac}, 'design')"),
    );
    let pd = put(
        &mut s,
        format!("PRODUCT_DEFINITION('design', '', #{pf}, #{pdc})"),
    );
    let ps = put(&mut s, format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd})"));
    put(
        &mut s,
        format!("SHAPE_DEFINITION_REPRESENTATION(#{ps}, #{rep})"),
    );
    s.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    s
}
fn ring(r: f64, z: f64, n: usize) -> Vec<P> {
    (0..n)
        .map(|i| {
            let a = core::f64::consts::TAU * i as f64 / n as f64;
            [r * a.cos(), r * a.sin(), z]
        })
        .collect()
}
/// The dot product.
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// Over pairs of faces that share an edge: the least far corner off the other's plane, how many pairs have it in (1, K) widths, how many at most 1, of how many.
fn far(points: &[P], faces: &[Vec<usize>], eps: f64) -> (f64, usize, usize, usize) {
    let normal = |f: &Vec<usize>| {
        let mut n = [0.0; 3];
        for i in 1..f.len() - 1 {
            let c = cross(
                sub(points[f[i]], points[f[0]]),
                sub(points[f[i + 1]], points[f[0]]),
            );
            for k in 0..3 {
                n[k] += c[k];
            }
        }
        unit(n)
    };
    let ns: Vec<P> = faces.iter().map(normal).collect();
    let mut by = std::collections::BTreeMap::<(usize, usize), Vec<usize>>::new();
    for (k, f) in faces.iter().enumerate() {
        for i in 0..f.len() {
            let (a, b) = (f[i], f[(i + 1) % f.len()]);
            by.entry((a.min(b), a.max(b))).or_default().push(k);
        }
    }
    let off = |a: usize, b: usize| {
        faces[a]
            .iter()
            .map(|&v| dot(sub(points[v], points[faces[b][0]]), ns[b]).abs())
            .fold(0.0, f64::max)
    };
    let (mut least, mut band, mut zero) = (f64::MAX, 0, 0);
    for p in by.values() {
        assert_eq!(p.len(), 2);
        let d = off(p[0], p[1]).max(off(p[1], p[0])) / eps;
        least = least.min(d);
        if d <= 1.0 {
            zero += 1
        } else if d < 10.0 {
            band += 1
        }
    }
    (least, band, zero, by.len())
}
/// A sphere of `n` facets round and `m` from pole to pole.
fn sphere(r: f64, n: usize, m: usize) -> (Vec<P>, Vec<Vec<usize>>) {
    let mut p = Vec::new();
    for j in 1..m {
        let a = core::f64::consts::PI * j as f64 / m as f64;
        p.extend(ring(r * a.sin(), -r * a.cos(), n));
    }
    let (s, t) = (p.len(), p.len() + 1);
    p.push([0.0, 0.0, -r]);
    p.push([0.0, 0.0, r]);
    let mut f = Vec::new();
    for i in 0..n {
        let j = (i + 1) % n;
        f.push(vec![s, j, i]);
        f.push(vec![(m - 2) * n + i, (m - 2) * n + j, t]);
        for k in 0..m - 2 {
            let (a, b) = (k * n, (k + 1) * n);
            f.push(vec![a + i, a + j, b + j, b + i]);
        }
    }
    (p, f)
}
/// A spherical cap `2w` wide and `h` high in `k` rings of triangles, on a flat base.
fn cap(w: f64, h: f64, k: usize) -> (Vec<P>, Vec<Vec<usize>>) {
    let rr = (w * w + h * h) / (2.0 * h);
    let at = |q: usize| if q == 0 { 0 } else { 1 + 3 * q * (q - 1) };
    let mut p = vec![[0.0, 0.0, h]];
    for q in 1..=k {
        let r = w * q as f64 / k as f64;
        let z = if q == k {
            0.0
        } else {
            (rr * rr - r * r).sqrt() - (rr - h)
        };
        p.extend(ring(r, z, 6 * q));
    }
    let mut f = vec![(at(k)..at(k) + 6 * k).rev().collect()];
    for q in 1..=k {
        let (o, i) = (at(q), at(q - 1));
        let inner = |x: usize| if q == 1 { 0 } else { i + x % (6 * (q - 1)) };
        for s in 0..6 {
            for j in 0..q {
                let (a, b) = (o + s * q + j, o + (s * q + j + 1) % (6 * q));
                f.push(vec![a, b, inner(s * (q - 1) + j)]);
                if j + 1 < q {
                    f.push(vec![b, inner(s * (q - 1) + j + 1), inner(s * (q - 1) + j)]);
                }
            }
        }
    }
    (p, f)
}
/// A cone, or a frustum up to radius `s`, of `n` facets.
fn fan(r: f64, s: Option<f64>, h: f64, n: usize) -> (Vec<P>, Vec<Vec<usize>>) {
    let mut p = ring(r, 0.0, n);
    let mut f: Vec<Vec<usize>> = vec![(0..n).rev().collect()];
    if let Some(s) = s {
        p.extend(ring(s, h, n));
        f.push((n..2 * n).collect());
        for i in 0..n {
            let j = (i + 1) % n;
            f.push(vec![i, j, n + j, n + i]);
        }
    } else {
        p.push([0.0, 0.0, h]);
        for i in 0..n {
            f.push(vec![i, (i + 1) % n, n]);
        }
    }
    (p, f)
}
/// **A cone and a countersink of 100 facets import**, 2 mm and 3 mm in
/// radius at ε = 1e-6: every face of the file is a face of the body. A
/// facet's far corner stands 7.3ε and 8.4ε off its neighbour's plane.
#[test]
fn a_cone_and_a_countersink_of_a_hundred_facets_import() {
    let eps = Tol::witness().eps();
    let n = 100;
    let mut cone = ring(2e3 * eps, 0.0, n);
    cone.push([0.0, 0.0, 5e3 * eps]);
    let mut cone_faces: Vec<Vec<usize>> = vec![(0..n).rev().collect()];
    cone_faces.extend((0..n).map(|i| vec![i, (i + 1) % n, n]));
    let mut sink = ring(3e3 * eps, 0.0, n);
    sink.extend(ring(2e3 * eps, 1e3 * eps, n));
    let mut sink_faces: Vec<Vec<usize>> = vec![(0..n).rev().collect(), (n..2 * n).collect()];
    sink_faces.extend((0..n).map(|i| {
        let j = (i + 1) % n;
        vec![i, j, n + j, n + i]
    }));
    for (what, points, faces) in [
        ("cone", cone, cone_faces),
        ("countersink", sink, sink_faces),
    ] {
        let text = step(&points, &faces, eps);
        match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => {
                assert_eq!(body.faces().count(), faces.len(), "{what}");
            }
            other => panic!("the {what} imports: {other:?}"),
        }
    }
}

/// A probe, and no row: the solid the variable `ITEM` names (`cone 100`,
/// `sphere 48`, `cap 10`), its far corners in ε and what import says.
#[test]
fn one_faceted_solid_by_name() {
    let item = std::env::var("ITEM").unwrap_or_else(|_| "cone 24".into());
    let (kind, n) = item.split_once(' ').unwrap();
    let n: usize = n.parse().unwrap();
    let (p, f) = match kind {
        "cone" => fan(2e-3, None, 5e-3, n),
        "sink" => fan(3e-3, Some(2e-3), 1e-3, n),
        "cyl" => fan(2e-3, Some(2e-3), 5e-3, n),
        "sphere" => sphere(5e-3, n, n / 2),
        "cap" => cap(5e-3, 1e-3, n),
        other => panic!("{other}"),
    };
    let eps = Tol::witness().eps();
    let (least, band, zero, all) = far(&p, &f, eps);
    let text = step(&p, &f, eps);
    let t0 = std::time::Instant::now();
    let r = import_step(&text, &ImportOptions::default(), Tol::witness());
    let s: String = match r {
        Ok(StepImport::Solid { body, .. }) => format!(
            "OK f{}{}",
            body.faces().count(),
            if body.faces().count() == f.len() {
                ""
            } else {
                " JOINED"
            }
        ),
        Ok(_) => "WIRE".into(),
        Err(e) => format!("{e:?}").chars().take(230).collect(),
    };
    println!(
        "@@ {kind} {n} faces {} least {least:.2} inband {band} zero {zero} of {all} [{:.0}s] :: {s}",
        f.len(),
        t0.elapsed().as_secs_f64()
    );
}
