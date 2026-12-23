#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]
use geom_core::{Band, Point2, Tol};
use topo::Body;

fn report(label: &str, body: &Body<f64>, tol: Tol) {
    let band = Band::linear(tol).unwrap();
    eprintln!(
        "PROBE == {label}: validate_geometric {:?}",
        topo::validate_geometric(body, tol)
    );
    for (e, _) in body.edges() {
        let (s, t) = body.edge_vertices(e).unwrap();
        let p = |v| topo::readback::vertex_point(body, v).unwrap();
        let (a, b) = (p(s), p(t));
        if a.x.abs() < 1e-5
            && a.y.abs() < 1e-5
            && b.x.abs() < 1e-5
            && b.y.abs() < 1e-5
            && (a.z - b.z).abs() > 1e-3
        {
            let c = body
                .get_curve_geom(body.get_edge(e).unwrap().curve)
                .unwrap()
                .certified()
                .unwrap();
            eprintln!(
                "PROBE    {:?} desc {:?} wedge {:?}",
                a,
                c.description(),
                topo::edge_wedge(body, e, band)
            );
        }
    }
}

fn build(verts: Vec<(f64, f64, f64)>) -> Result<Body<f64>, String> {
    std::panic::catch_unwind(|| {
        sweep::test_support::prism(
            verts
                .into_iter()
                .map(|(x, y, b)| (Point2::new(x, y), b))
                .collect(),
            1.0,
            Tol::witness(),
        )
    })
    .map_err(|e| e.downcast_ref::<String>().cloned().unwrap_or_default())
}

#[test]
fn zz_probe() {
    let tol = Tol::witness();
    let (w, s) = (1e-7, 5e-5);
    let cases = vec![
        (
            "strip",
            vec![
                (-1.0, 0.0, 0.0),
                (0.0, 0.0, 0.0),
                (w, w * s, 0.0),
                (w, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
            ],
        ),
        ("sliver flat on rod", {
            // rod r=1e-3 centred (0, r c): chord y=0 from (-s r,0) to (s r,0)
            let (r, a) = (1e-3f64, 1e-4f64);
            let h = r * a.sin();
            // major arc: sweep 2pi - 2a, split in two
            let half = (core::f64::consts::TAU - 2.0 * a) / 2.0;
            let b = (half / 4.0).tan();
            vec![(-h, 0.0, 0.0), (h, 0.0, b), (0.0, r * a.cos() + r, b)]
        }),
        ("wide turning away", {
            let (r, a) = (1e-3f64, 1e-4f64);
            let q = core::f64::consts::FRAC_PI_2 - a;
            let c = (-r * a.sin(), r * a.cos());
            vec![
                (-1.0, 0.0, 0.0),
                (0.0, 0.0, (q / 4.0).tan()),
                (c.0 + r, c.1, 0.0),
                (c.0 + r, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
            ]
        }),
        ("right-angle corner on small radius", {
            let r = 1e-3f64;
            vec![
                (-1.0, 0.0, 0.0),
                (0.0, 0.0, (core::f64::consts::PI / 8.0).tan()),
                (-r, r, 0.0),
                (-r, 1.0, 0.0),
                (-1.0, 1.0, 0.0),
            ]
        }),
    ];
    {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let _ = topo::test_support::prism_ops(
            &mut body,
            &[(-1.0, 0.0), (0.0, 0.0), (w, w * s), (w, 1.0), (-1.0, 1.0)],
            (0.0, 1.0),
            |x, y, z| geom_core::Point3::new(x, y, z),
            topo::test_support::FaceGeometry::Certified,
            tol,
        );
        report("strip prism_ops plain", &body, tol);
        topo::test_support::describe_as_intersections(&mut body, tol);
        report("strip prism_ops", &body, tol);
    }
    for (l, v) in cases {
        match build(v) {
            Ok(b) => report(l, &b, tol),
            Err(e) => eprintln!("PROBE == {l}: build refused {e}"),
        }
    }
}

fn as_tangencies(label: &str, body: &Body<f64>, tol: Tol) {
    use topo::construction::Construct as _;
    let band = Band::linear(tol).unwrap();
    eprintln!(
        "PROBE == {label}: validate_geometric {:?}",
        topo::validate_geometric(body, tol)
    );
    let keys: Vec<_> = body.edges().map(|(k, _)| k).collect();
    for e in keys {
        let c = body
            .get_curve_geom(body.get_edge(e).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .clone();
        let geom_brep::EdgeDescription::Intersection { pair, .. } = c.description() else {
            continue;
        };
        let v = topo::edge_wedge(body, e, band);
        let text = format!("{v:?}");
        let mut spec = c.restated_spec();
        let (t0, t1) = c.params();
        spec.description = geom_brep::EdgeDescriptionSpec::TangentIntersection {
            pair: *pair,
            witness: c.carrier().mid_point(t0, t1),
        };
        let mut b = Body::clone(body);
        let got = b
            .set_edge_curve(e, spec, tol)
            .map(|_| topo::validate_geometric(&b, tol).is_ok());
        let got = format!("{got:?}");
        eprintln!(
            "PROBE    as tangency: {} || wedge {}",
            got.chars().take(260).collect::<String>(),
            text.chars().take(160).collect::<String>()
        );
    }
}

#[test]
fn zz_tangency() {
    use crate::common::shell_operands::nearly_domed_vessel;
    let tol = Tol::witness();
    for g in [1e-3, 0.5] {
        let (b, _, _) = nearly_domed_vessel(0.5, 0.6, g * tol.eps());
        as_tangencies(&format!("revolved dome gap {g} eps"), &b, tol);
    }
}

#[test]
fn zz_same_side() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    // A sliver of material between y = 0 and y = s x, 0 < x < w, off the corner of a block.
    for (w, s) in [(1e-7, 5e-5), (2e-7, 1e-4), (1e-3, 1e-4), (1e-7, 0.5)] {
        let mut body = Body::<f64>::new();
        let _ = topo::test_support::prism_ops(
            &mut body,
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (w, 1.0), (w, w * s)],
            (0.0, 1.0),
            |x, y, z| geom_core::Point3::new(x, y, z),
            topo::test_support::FaceGeometry::Certified,
            tol,
        );
        topo::test_support::describe_as_intersections(&mut body, tol);
        let v = topo::validate_geometric(&body, tol);
        eprintln!("PROBE == same side planar w {w:e} s {s:e}: {v:?}");
        for (e, _) in body.edges() {
            let (a, b) = body.edge_vertices(e).unwrap();
            let p = |v| topo::readback::vertex_point(&body, v).unwrap();
            let (a, b) = (p(a), p(b));
            if a.x.abs() < 1e-12 && b.x.abs() < 1e-12 {
                eprintln!("PROBE    wedge {:?}", topo::edge_wedge(&body, e, band));
            }
        }
        let door = build(vec![
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.0),
            (1.0, 1.0, 0.0),
            (w, 1.0, 0.0),
            (w, w * s, 0.0),
        ]);
        eprintln!(
            "PROBE    extrude: {}",
            door.map_or_else(
                |e| e.chars().take(300).collect::<String>(),
                |b| format!(
                    "{:?} edges {}",
                    topo::validate_geometric(&b, tol),
                    b.edges().count()
                )
            )
        );
    }
    // The segment between a chord and its arc, r = 1e-3, 2e-7 wide.
    let (r, a) = (1e-3f64, 1e-4f64);
    let door = build(vec![
        (-r * a.sin(), 0.0, (a / 2.0).tan()),
        (r * a.sin(), 0.0, 0.0),
        (0.0, 1e-3, 0.0),
    ]);
    eprintln!(
        "PROBE == segment-adjacent: {}",
        door.map_or_else(
            |e| e.chars().take(300).collect::<String>(),
            |b| format!("{:?}", topo::validate_geometric(&b, tol))
        )
    );
}

#[test]
fn zz_split_poses() {
    use geom_core::{Point3, Vec3};
    let tol = Tol::witness();
    let circle = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let cylinder = topo::finish(
        topo::Built::of(sweep::test_support::prism(circle, 1.0, tol)),
        tol,
    )
    .unwrap();
    for (psi, phi, l) in [
        (1e-5f64, 0.0f64, 0.0f64),
        (1e-5, 0.4, 0.3),
        (1e-5, 2.2, 0.1),
        (3e-6, 0.4, 0.3),
        (3e-6, 2.2, 0.1),
        (1e-4, 0.0, 0.0),
        (1e-3, 0.0, 0.0),
        (1e-3, 0.4, 0.3),
    ] {
        let (c, s) = (phi.cos(), phi.sin());
        let normal = Vec3::new(c * psi.cos(), s * psi.cos(), psi.sin());
        let at = Point3::new(c, s, 0.0) + Vec3::new(-s, c, 0.0) * l;
        let plane = topo::test_support::split_plane(at, normal, tol);
        let got = topo::splitting::split(&cylinder, &plane, tol)
            .map(|p| p.above.body().map(|b| b.edges().count()));
        eprintln!(
            "PROBE split psi {psi:e} phi {phi} L {l}: {}",
            format!("{got:?}").chars().take(700).collect::<String>()
        );
    }
}
