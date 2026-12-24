//! Reviewer's battery (PR 9591): shared by base and head. Dumps one line
//! per row to `$REVIEW_OUT`.
#![allow(clippy::unwrap_used, clippy::panic, clippy::type_complexity)]

use core::f64::consts::PI;
use geom_core::{Band, Point3, Vec3};

use super::circle_roots::CircleRoots;
use super::conic_oracle;

pub struct Row {
    pub label: String,
    pub carrier: geom::Curve3<f64>,
    pub surface: geom::Surface<f64>,
    pub eps: f64,
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 && v.norm() < 1.0 {
                return v.normalize();
            }
        }
    }
}

pub fn circle(c: [f64; 3], n: [f64; 3], u: [f64; 3], rad: f64) -> geom::Curve3<f64> {
    let n = Vec3::from_array(n).normalize();
    let u = Vec3::from_array(u);
    let u = u - n * u.dot(n);
    let u = if u.norm() < 1e-3 {
        n.orthonormal_basis().0
    } else {
        u.normalize()
    };
    geom::Curve3::Circle(geom::Circle::new(
        geom::Frame::new(Point3::from_array(c), n, u),
        geom_core::Size::fixture(rad),
    ))
}

fn ellipse(c: [f64; 3], n: [f64; 3], u: [f64; 3], a: f64, b: f64) -> geom::Curve3<f64> {
    let nn = Vec3::from_array(n).normalize();
    let uu = Vec3::from_array(u);
    let uu = uu - nn * uu.dot(nn);
    let u = if uu.norm() < 1e-3 {
        nn.orthonormal_basis().0.to_array()
    } else {
        u
    };
    conic_oracle::ellipse(c, n, u, a, b)
}

fn sphere(c: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::from_array(c),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

fn wall(o: [f64; 3], r: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::from_array(o),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    }
}

const EPS: [f64; 3] = [1e-8, 1e-9, 1e-12];

/// The torus rows on a torus about `o` with axis z.
fn torus_rows(out: &mut Vec<Row>, o: [f64; 3], big: f64, r: f64, rng: &mut Rng) {
    let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
    let surface = || {
        conic_oracle::torus(
            Point3::from_array(o),
            Vec3::new(0.0, 0.0, 1.0),
            big,
            r,
            geom_core::Tol::witness(),
        )
    };
    let tag = format!("T[{big}/{r}@{}]", o[0]);
    let mut push = |label: String, carrier: geom::Curve3<f64>| {
        for eps in EPS {
            out.push(Row {
                label: format!("{tag} {label}"),
                carrier: carrier.clone(),
                surface: surface(),
                eps,
            });
        }
    };
    let ux = [1.0, 0.3, 0.1];
    // F1: along the tube's top circle, tilted, at a stand-off.
    for s in [-1e-5, -1e-7, 1e-7, 1e-5, 1e-3] {
        for tau in [2e-4, 1e-2] {
            for dx in [0.0, 1e-2] {
                push(
                    format!("along s={s:e} tau={tau:e} dx={dx:e}"),
                    circle(at(dx, 0.0, r + s), [0.0, tau, 1.0], ux, big),
                );
                push(
                    format!("along-ell s={s:e} tau={tau:e} dx={dx:e}"),
                    ellipse(
                        at(dx, 0.0, r + s),
                        [0.0, tau, 1.0],
                        ux,
                        big * (1.0 + 1e-4),
                        big,
                    ),
                );
            }
        }
        // The outer equator, tilted.
        push(
            format!("equator s={s:e}"),
            circle(at(1e-3, 0.0, 0.0), [0.0, 1e-3, 1.0], ux, big + r + s),
        );
    }
    // F2: winding round the tube.
    for s in [-1e-5, -1e-6, -1e-7, 1e-7, 1e-6, 1e-5] {
        for tau in [0.0, 1e-3, 0.05] {
            for dx in [0.0, 1e-3 * r] {
                push(
                    format!("wind s={s:e} tau={tau:e} dx={dx:e}"),
                    circle(
                        at(big + dx, 0.0, 0.0),
                        [tau, 1.0, 0.0],
                        [0.2, 0.0, 1.0],
                        r + s,
                    ),
                );
            }
        }
        for eta in [1e-2, 1e-4, 1e-6] {
            push(
                format!("wind-ell s={s:e} eta={eta:e}"),
                ellipse(
                    at(big, 0.0, 0.0),
                    [0.0, 1.0, 0.0],
                    [1.0, 0.0, 0.0],
                    (r + s) * (1.0 + eta),
                    r + s,
                ),
            );
        }
    }
    // F3: Villarceau, its radius moved.
    let th = (r / big).asin();
    for s in [-1e-5, -1e-7, 0.0, 1e-7, 1e-5] {
        push(
            format!("villarceau s={s:e}"),
            circle(at(0.0, r, 0.0), [th.sin(), 0.0, th.cos()], ux, big + s),
        );
        push(
            format!("villarceau-tilt s={s:e}"),
            circle(at(0.0, r, 0.0), [th.sin(), 1e-4, th.cos()], ux, big + s),
        );
    }
    // F4: near or through the axis.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3] {
        for (c, h, rad) in [
            (big, 0.0, 2.0 * big - 0.5 * r),
            (big, 0.0, 1.5 * big),
            (0.3 * big, 0.2 * r, big),
            (0.5 * big, 0.0, big + 0.5 * r),
            (big, 0.3 * r, 2.0 * big + 0.9 * r),
        ] {
            push(
                format!("axis d={d:e} c={c} h={h} rad={rad}"),
                circle(at(c, d, h), [0.0, 1.0, 0.0], [1.0, 0.0, 0.0], rad),
            );
            push(
                format!("axis-u d={d:e} c={c} h={h} rad={rad}"),
                circle(at(c, d, h), [0.0, 1.0, 0.0], [0.37, 0.0, 1.0], rad),
            );
            push(
                format!("axis-ell d={d:e} c={c} h={h} rad={rad}"),
                ellipse(
                    at(c, d, h),
                    [0.0, 1.0, 0.0],
                    [1.0, 0.0, 0.3],
                    rad,
                    0.8 * rad,
                ),
            );
        }
    }
    // F5: near or through the core circle.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3 * r] {
        for rad in [0.5 * r, 3.0 * r, 1.5 * r] {
            push(
                format!("core d={d:e} rad={rad}"),
                circle(at(big + rad, 0.0, d), [0.0, 1.0, 0.0], [1.0, 0.0, 0.2], rad),
            );
            push(
                format!("core-skew d={d:e} rad={rad}"),
                circle(at(big + rad, 0.0, d), [0.3, 1.0, 0.1], [1.0, 0.0, 0.2], rad),
            );
        }
        // The core circle itself, tilted out of the tube or not.
        for tau in [1e-3, 0.5 * r / big, 2.0 * r / big, 0.7] {
            push(
                format!("corecircle d={d:e} tau={tau:e}"),
                circle(at(0.0, 0.0, d), [0.0, tau.sin(), tau.cos()], ux, big),
            );
            push(
                format!("corecircle-ell d={d:e} tau={tau:e}"),
                ellipse(
                    at(0.0, 0.0, d),
                    [0.0, tau.sin(), tau.cos()],
                    ux,
                    big * 1.3,
                    big,
                ),
            );
        }
    }
    // F6: random.
    for i in 0..40 {
        let reach = 1.5 * (big + r);
        let c = at(
            rng.range(-reach, reach),
            rng.range(-reach, reach),
            rng.range(-r, r),
        );
        let n = rng.unit().to_array();
        let u = rng.unit().to_array();
        let rad = (big + r) * 10f64.powf(rng.range(-1.5, 0.5));
        if i % 2 == 0 {
            push(format!("rand-circle {i}"), circle(c, n, u, rad));
        } else {
            let b = rad * rng.range(0.2, 1.0);
            push(format!("rand-ellipse {i}"), ellipse(c, n, u, rad, b));
        }
    }
    // F8: tangent from outside at the outer equator: a circle in a
    // meridian-ish plane, touching at stand-off s.
    for s in [-1e-6, -1e-8, -1e-10, 1e-10, 1e-8, 1e-6] {
        for rad in [0.3 * r, 2.0 * r, 5.0 * big] {
            push(
                format!("touch-out s={s:e} rad={rad}"),
                circle(
                    at(big + r + rad + s, 0.0, 0.0),
                    [0.0, 1.0, 0.02],
                    [1.0, 0.0, 0.5],
                    rad,
                ),
            );
            push(
                format!("touch-out-ell s={s:e} rad={rad}"),
                ellipse(
                    at(big + r + rad + s, 0.0, 0.0),
                    [0.0, 0.1, 1.0],
                    [1.0, 0.0, 0.0],
                    rad,
                    0.6 * rad,
                ),
            );
        }
    }
}

fn quadric_rows(out: &mut Vec<Row>, o: [f64; 3], r: f64, rng: &mut Rng) {
    let at = |x: f64, y: f64, z: f64| [o[0] + x, o[1] + y, o[2] + z];
    let tag = format!("Q[{r}@{}]", o[0]);
    let mut push = |label: String, carrier: geom::Curve3<f64>, surface: geom::Surface<f64>| {
        for eps in EPS {
            out.push(Row {
                label: format!("{tag} {label}"),
                carrier: carrier.clone(),
                surface: surface.clone(),
                eps,
            });
        }
    };
    for s in [-1e-5, -1e-7, -1e-9, 1e-9, 1e-7, 1e-5] {
        // An ellipse grazing the sphere at its vertex.
        for (a, b) in [(2.0 * r, 0.5 * r), (0.3 * r, 0.1 * r), (30.0 * r, 10.0 * r)] {
            push(
                format!("S graze-ell s={s:e} a={a}"),
                ellipse(
                    at(r + a + s, 0.0, 0.0),
                    [0.0, 0.1, 1.0],
                    [1.0, 0.0, 0.0],
                    a,
                    b,
                ),
                sphere(o, r),
            );
            push(
                format!("W graze-ell s={s:e} a={a}"),
                ellipse(
                    at(r + a + s, 0.0, 0.0),
                    [0.0, 0.3, 1.0],
                    [1.0, 0.0, 0.0],
                    a,
                    b,
                ),
                wall(o, r),
            );
            push(
                format!("W graze-circ s={s:e} a={a}"),
                circle(at(r + a + s, 0.0, 0.0), [0.0, 0.3, 1.0], [1.0, 0.4, 0.0], a),
                wall(o, r),
            );
        }
        // Hugging the wall: a circle of the wall's radius, tilted, moved.
        for tau in [1e-4, 1e-2, 0.3] {
            push(
                format!("W hug s={s:e} tau={tau:e}"),
                circle(at(s, 0.0, 0.0), [0.0, tau, 1.0], [1.0, 0.3, 0.0], r),
                wall(o, r),
            );
            push(
                format!("W hug-ell s={s:e} tau={tau:e}"),
                ellipse(
                    at(0.0, 0.0, 0.0),
                    [0.0, tau.sin(), tau.cos()],
                    [1.0, 0.0, 0.0],
                    r + s,
                    r / tau.cos(),
                ),
                wall(o, r),
            );
            push(
                format!("S hug-ell s={s:e} tau={tau:e}"),
                ellipse(
                    at(0.0, 0.0, 0.0),
                    [0.0, tau, 1.0],
                    [1.0, 0.3, 0.0],
                    r + s,
                    r * (1.0 - tau * 1e-3),
                ),
                sphere(o, r),
            );
        }
    }
    // Near or through the centre / the axis.
    for d in [0.0, 1e-12, 1e-9, 1e-6, 1e-3 * r] {
        for (a, b) in [(2.0 * r, 0.7 * r), (1.5 * r, 1.2 * r), (0.9 * r, 0.4 * r)] {
            push(
                format!("S centre-ell d={d:e} a={a}"),
                ellipse(at(a, d, 0.0), [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], a, b),
                sphere(o, r),
            );
            push(
                format!("W axis-ell d={d:e} a={a}"),
                ellipse(at(a, d, 0.1), [0.0, 1.0, 0.2], [1.0, 0.0, 0.0], a, b),
                wall(o, r),
            );
            push(
                format!("W axis-circ d={d:e} a={a}"),
                circle(at(a, d, 0.1), [0.0, 1.0, 0.2], [1.0, 0.0, 0.3], a),
                wall(o, r),
            );
        }
    }
    for i in 0..40 {
        let c = at(
            rng.range(-2.0 * r, 2.0 * r),
            rng.range(-2.0 * r, 2.0 * r),
            rng.range(-r, r),
        );
        let n = rng.unit().to_array();
        let u = rng.unit().to_array();
        let a = r * 10f64.powf(rng.range(-1.0, 1.0));
        let b = a * rng.range(0.2, 1.0);
        push(
            format!("S rand-ell {i}"),
            ellipse(c, n, u, a, b),
            sphere(o, r),
        );
        push(
            format!("W rand-ell {i}"),
            ellipse(c, n, u, a, b),
            wall(o, r),
        );
        push(format!("W rand-circ {i}"), circle(c, n, u, a), wall(o, r));
    }
}

pub fn rows() -> Vec<Row> {
    let mut out = Vec::new();
    let mut rng = Rng(0x5EED);
    let far = [-150.0, 80.0, 40.0];
    for (big, r) in [
        (1.0, 0.25),
        (1.0, 0.9),
        (100.0, 0.01),
        (100.0, 99.9),
        (300.0, 299.99),
        (10.0, 9.9999),
        (5.0, 0.25),
        (300.0, 30.0),
    ] {
        torus_rows(&mut out, [0.0; 3], big, r, &mut rng);
        if big <= 100.0 {
            torus_rows(&mut out, far, big, r, &mut rng);
        }
    }
    for r in [1.0, 0.01, 300.0] {
        quadric_rows(&mut out, [0.0; 3], r, &mut rng);
        quadric_rows(&mut out, far, r, &mut rng);
    }
    out
}

/// The `k`-th arc of row `i`.
pub fn arc_of(i: usize, k: u64) -> (f64, f64) {
    let mut rng = Rng(0xA5C0 ^ ((i as u64) << 8) ^ k);
    let t0 = rng.range(-PI, PI);
    (t0, t0 + rng.range(0.2, 5.0))
}

pub fn run(row: &Row) -> (String, Vec<f64>) {
    run_on(row, (-PI, PI))
}

pub fn run_on(row: &Row, (t0, t1): (f64, f64)) -> (String, Vec<f64>) {
    let band = Band::new(row.eps, 10.0 * row.eps).unwrap();
    let shape = |got: Result<CircleRoots<f64>, crate::roots::Unsettled>| match got {
        Ok(CircleRoots::Certified(found)) => ("CERT".to_string(), found.roots().to_vec()),
        Ok(CircleRoots::Miss) => ("MISS".to_string(), vec![]),
        Ok(CircleRoots::On(_)) => ("ON".to_string(), vec![]),
        Err(why) => (format!("UNSETTLED {why:?}"), vec![]),
    };
    let caught = std::panic::catch_unwind(|| match (&row.carrier, &row.surface) {
        (geom::Curve3::Circle(..), geom::Surface::Torus { .. }) => {
            match super::circle_torus::circle_torus_roots(&row.carrier, t0, t1, &row.surface, band)
            {
                Ok(got) => shape(got),
                Err(why) => (format!("DOOR {why:?}"), vec![]),
            }
        }
        (geom::Curve3::Ellipse(..), geom::Surface::Torus { .. }) => {
            match super::ellipse_torus::ellipse_torus_roots(
                &row.carrier,
                t0,
                t1,
                &row.surface,
                band,
            ) {
                Ok(got) => shape(got),
                Err(why) => (format!("DOOR {why:?}"), vec![]),
            }
        }
        _ => match super::conic_quadric::conic_quadric_roots(
            &row.carrier,
            t0,
            t1,
            &row.surface,
            band,
        ) {
            Ok(got) => shape(got),
            Err(why) => (format!("DOOR {why:?}"), vec![]),
        },
    });
    caught.unwrap_or_else(|_| ("PANIC".to_string(), vec![]))
}

#[test]
fn zz_probe_dump() {
    use std::io::Write;
    let Ok(path) = std::env::var("REVIEW_OUT") else {
        return;
    };
    let mut f = std::fs::File::create(path).unwrap();
    for (i, row) in rows().iter().enumerate() {
        let (verdict, roots) = run(row);
        let verdict = verdict.replace(['\n', '\t'], " ");
        let roots: Vec<String> = roots
            .iter()
            .map(|r| format!("{:016x}", r.to_bits()))
            .collect();
        writeln!(
            f,
            "{i}\t{}\t{:e}\t{verdict}\t{}",
            row.label,
            row.eps,
            roots.join(",")
        )
        .unwrap();
    }
}

#[test]
fn zz_row_debug() {
    let Ok(which) = std::env::var("REVIEW_ROW") else {
        return;
    };
    let rows = rows();
    for i in which.split(',').map(|s| s.parse::<usize>().unwrap()) {
        let row = &rows[i];
        eprintln!("ROW {i} {} eps {:e}", row.label, row.eps);
        eprintln!("  carrier {:?}", row.carrier);
        eprintln!("  surface {:?}", row.surface);
        eprintln!("  verdict {:?}", run(row));
        for k in 0..3u64 {
            let arc = arc_of(i, k);
            eprintln!("  arc {k} {arc:?} -> {:?}", run_on(row, arc));
            #[cfg(any())]
            eprintln!("  truth {:?}", ());
        }
    }
}

#[test]
fn zz_probe_dump_arcs() {
    use std::io::Write;
    let Ok(path) = std::env::var("REVIEW_OUT_ARCS") else {
        return;
    };
    let mut f = std::fs::File::create(path).unwrap();
    for (i, row) in rows().iter().enumerate() {
        if i % 4 != 0 {
            continue;
        }
        for k in 0..3u64 {
            let arc = arc_of(i, k);
            let (verdict, roots) = run_on(row, arc);
            let verdict = verdict.replace(['\n', '\t'], " ");
            let roots: Vec<String> = roots
                .iter()
                .map(|r| format!("{:016x}", r.to_bits()))
                .collect();
            writeln!(
                f,
                "{i}\t{k}\t{}\t{:e}\t{verdict}\t{}",
                row.label,
                row.eps,
                roots.join(",")
            )
            .unwrap();
        }
    }
}
