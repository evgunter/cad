import sys, pathlib
root = pathlib.Path(sys.argv[1])
def append_before_last_brace(path, text):
    p = root / path
    s = p.read_text().rstrip()
    assert s.endswith("}")
    p.write_text(s[:-1] + text + "}\n")

append_before_last_brace("crates/topo/src/clearance/part_distance.rs", r'''
    /// REVIEW PROBE (claim 2): floors at and across each singular set,
    /// spindles included, against a sampled distance.
    #[test]
    fn review_probe_floors_at_singular_sets() {
        let tol = Tol::witness();
        let o = Point3::new(0.3, -0.2, 0.1);
        let frame = geom::Frame::new(o, Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0));
        let (a, u) = (frame.axis_unit().get(), frame.u_ref());
        let v = a.cross(u);
        // (name, surface, signed R for a tube family or 0, r)
        let surfaces: Vec<(&str, Surface<f64>, Option<(f64, f64)>)> = vec![
            ("cylinder", Surface::Cylinder { frame, radius: geom::Radius::fixture(0.7, tol) }, None),
            ("sphere", Surface::Sphere { frame, radius: geom::Radius::fixture(0.7, tol) }, None),
            ("cone", Surface::Cone { frame, half_angle: geom::HalfAngle::fixture(0.4) }, None),
            ("torus", Surface::Torus { frame, ring: geom::RingTorus::fixture(1.0, 0.3, tol) }, None),
            ("apple", Surface::Spindle { frame, sheet: geom::SpindleSheet::fixture(0.4, 1.0, tol) }, Some((0.4, 1.0))),
            ("lemon", Surface::Spindle { frame, sheet: geom::SpindleSheet::fixture(-0.4, 1.0, tol) }, Some((-0.4, 1.0))),
        ];
        let around = |p: Point3<f64>| {
            let w = p - o;
            let h = w.dot(a);
            ((w - a * h).norm(), h)
        };
        let truth = |surface: &Surface<f64>, tube: Option<(f64, f64)>, p: Point3<f64>| -> f64 {
            match tube {
                None => distance(surface, p),
                Some((big, small)) => {
                    let (rho, h) = around(p);
                    (0..=40_000)
                        .filter_map(|i| {
                            let t = -std::f64::consts::PI + std::f64::consts::TAU * f64::from(i) / 40_000.0;
                            let (rv, hv) = (big + small * t.cos(), small * t.sin());
                            (rv >= 0.0).then(|| ((rho - rv).powi(2) + (h - hv).powi(2)).sqrt())
                        })
                        .fold(f64::INFINITY, f64::min)
                }
            }
        };
        let mut wrong = Vec::new();
        let mut checked = 0;
        for (name, surface, tube) in &surfaces {
            let lifted = surface.map_scalar(geom_core::lift::Certified);
            let core = tube.map_or(1.0, |(big, _)| big.abs());
            let mut specials = vec![
                ("origin", o),
                ("axis+0.2", o + a * 0.2),
                ("axis-0.5", o - a * 0.5),
                ("axis+1.2", o + a * 1.2),
                ("core", o + u * core),
                ("core-v", o - v * core),
                ("r0.7", o + u * 0.7),
            ];
            let mut x = 0.377_f64;
            let mut next = || {
                x = (x * 3.917 + 0.31).fract();
                2.0 * x - 1.0
            };
            for _ in 0..60 {
                specials.push(("random", o + u * (1.6 * next()) + v * (1.6 * next()) + a * (1.6 * next())));
            }
            for (what, p) in &specials {
                for delta in [0.0, 1e-12, 1e-9, 1e-4, 0.02] {
                    let b = Point3::new(
                        Interval::from_bounds(p.x - delta, p.x + delta),
                        Interval::from_bounds(p.y - delta, p.y + delta),
                        Interval::from_bounds(p.z - delta, p.z + delta),
                    );
                    let mut least = f64::INFINITY;
                    for i in -2..=2 {
                        for j in -2..=2 {
                            for k in -2..=2 {
                                let q = Point3::new(
                                    p.x + delta * f64::from(i) / 2.0,
                                    p.y + delta * f64::from(j) / 2.0,
                                    p.z + delta * f64::from(k) / 2.0,
                                );
                                least = least.min(truth(surface, *tube, q));
                            }
                        }
                    }
                    let floor = carrier_floor(&lifted, &b);
                    checked += 1;
                    if floor.is_nan() || floor > least + 1e-4 * tube.map_or(1e-8, |_| 1.0) {
                        wrong.push(format!("{name} {what} box ±{delta:e}: floor {floor:e} past the least {least:e}"));
                    }
                }
                // Pieces through the special point: segments in six directions, two lengths.
                for dir in [u, v, a, u + v, u + a * 0.5, v - a * 0.3] {
                    for len in [1e-6, 0.1, 0.6] {
                        let d = dir * (1.0 / dir.norm());
                        let start = *p - d * (0.5 * len);
                        let curve = Curve3::line(start, UnitVec3::squared(d));
                        const N: usize = 800;
                        let least = (0..=N)
                            .map(|i| truth(surface, *tube, curve.eval(len * i as f64 / N as f64)))
                            .fold(f64::INFINITY, f64::min);
                        let slack = 2.0 * len / N as f64 + tube.map_or(1e-10, |_| 2e-4);
                        let icurve = curve.map_scalar(geom_core::lift::Certified);
                        let floor = piece_of(&icurve, (0.0, len), &lifted).floor;
                        checked += 1;
                        if floor.is_nan() || floor > least + slack {
                            wrong.push(format!("{name} {what} segment len {len:e}: floor {floor:e} past the least {least:e}"));
                        }
                    }
                }
            }
            // Arcs about the carrier's own axis: on the core circle, a hair off the axis, and at 0.7.
            for (rad, height) in [(core, 0.0), (1e-9, 0.2), (0.7, 0.0), (0.7, 0.3), (core, 0.05), (2e-3, 0.0)] {
                for span in [(0.0, 0.3), (0.0, 3.0), (1.0, 7.0)] {
                    let circle = Curve3::circle(o + a * height, a, geom_core::Size::fixture(rad), u);
                    const N: usize = 800;
                    let least = (0..=N)
                        .map(|i| truth(surface, *tube, circle.eval(span.0 + (span.1 - span.0) * i as f64 / N as f64)))
                        .fold(f64::INFINITY, f64::min);
                    let slack = 2.0 * rad * (span.1 - span.0) / N as f64 + tube.map_or(1e-10, |_| 2e-4);
                    let icurve = circle.map_scalar(geom_core::lift::Certified);
                    let floor = piece_of(&icurve, span, &lifted).floor;
                    checked += 1;
                    if floor.is_nan() || floor > least + slack {
                        wrong.push(format!("{name} arc r {rad:e} h {height} span {span:?}: floor {floor:e} past the least {least:e}"));
                    }
                }
            }
        }
        eprintln!("[probe] floors checked {checked}, wrong {}", wrong.len());
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    /// REVIEW PROBE (claim 4): a face whose every cell reads Outside and
    /// whose boundary is empty: what does the reading answer?
    #[test]
    fn review_probe_a_face_with_nothing_kept() {
        use super::super::{Cell, CellRegion, FaceRead, RegionAnswer, RegionAsk, Regions};
        use super::distance_to_face;
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        };
        let lifted = plane.map_scalar(geom_core::lift::Certified);
        let boundary = crate::injective::Boundary::default();
        let keyed = crate::injective::near_run::Keyed::of(&boundary);
        let w = FaceRead {
            face: crate::FaceKey::default(),
            surface: &lifted,
            boundary: &boundary,
            root: Cell { u: (0.0, 1.0), v: (0.0, 1.0), enc: super::super::enclosure(&lifted, (0.0, 1.0), (0.0, 1.0)), capped: false },
            posed: false,
            side_b: true,
            cell_on: Box::new(|_, _| unreachable!("no cell is cut")),
        };
        for (name, answer) in [("outside", CellRegion::Outside), ("inside", CellRegion::Inside)] {
            let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
                RegionAsk::Station(_) => RegionAnswer::Station(None),
                RegionAsk::Cell(_) => RegionAnswer::Cell(answer),
                RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
            };
            let zero = Interval::from_bounds(0.5, 0.5);
            let h = Interval::from_bounds(1e-12, 1e-12);
            let got = distance_to_face(
                &crate::injective::near_run::PartAt::Point(Point3::new(zero, zero, h)),
                &w,
                &keyed,
                &mut Regions { read: &mut read },
                band,
            );
            eprintln!("[probe] a point 1e-12 over a face all {name}, empty boundary: {got:?}");
        }
        eprintln!("[probe] past_the_band(inf) = {}", super::past_the_band(f64::INFINITY, band));
    }
''')

append_before_last_brace("crates/topo/src/near_run_bodies/mod.rs", r'''
    /// REVIEW PROBE (claims 6, 13): caps of several depths, both orders,
    /// both charts, timed.
    #[test]
    fn review_probe_thin_caps() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap().escalate();
        let frames = [
            ("pole", Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())),
            ("seam", Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z())),
        ];
        let only: Option<f64> = std::env::var("NR_CAP").ok().and_then(|s| s.parse().ok());
        for (name, frame) in frames {
            for k in [0.5, 1.2, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1000.0, 1e5] {
                if only.is_some_and(|o| o != k) {
                    continue;
                }
                let h = k * band;
                let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, tol);
                let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                for (order, faces) in [("disc,cap", [disc, cap]), ("cap,disc", [cap, disc])] {
                    let t = std::time::Instant::now();
                    let read = body.asks_of(faces, Band::linear(tol).unwrap());
                    eprintln!(
                        "[probe] cap {name} {k} bands deep, asked {order}: {} in {:.2?}",
                        match &read {
                            Ok(None) => "None (clear)".to_string(),
                            Ok(Some(r)) => r.payload(),
                            Err(e) => format!("no window: {}", e.payload()),
                        },
                        t.elapsed()
                    );
                }
            }
        }
    }
''')

append_before_last_brace("crates/topo/src/injective/near_run.rs", r'''
    /// REVIEW PROBE (claim 1): a seam, null edges, a lone vertex.
    #[test]
    fn review_probe_seam_null_and_lone() {
        let (shared_key, shared_part) = quarter(0); // edge 1: vertices 1, 2
        let (_, arc) = quarter(2);
        let seam = Part { ends: [vertex(3), vertex(4)], arc: arc.arc.clone(), seam: true };
        let null_off = Part { ends: [vertex(5), vertex(5)], arc: None, seam: false };
        let null_meets = Part { ends: [vertex(6), vertex(1)], arc: None, seam: false };
        let null_lost = Part { ends: [vertex(9), vertex(9)], arc: None, seam: false };
        let mine = Keyed {
            edges: BTreeMap::from([
                (shared_key, shared_part.clone()),
                (edge(5), seam),
                (edge(6), null_off),
                (edge(7), null_meets),
                (edge(8), null_lost),
            ]),
            vertices: BTreeMap::from([
                (vertex(1), at(0)),
                (vertex(2), at(1)),
                (vertex(3), at(2)),
                (vertex(4), at(3)),
                (vertex(5), Point3::new(0.5, 0.5, 0.0)),
                (vertex(6), Point3::new(0.2, 0.2, 0.0)),
                (vertex(7), Point3::new(0.1, 0.0, 0.0)),
            ]),
        };
        let other = face(&[0]);
        let got = keys(&mine.parts_beside(&other));
        eprintln!("[probe] parts: {got:?}");
        assert_eq!(
            got,
            vec![
                StrangerPart::Edge(edge(5)),
                StrangerPart::Edge(edge(6)),
                StrangerPart::Vertex(vertex(3)),
                StrangerPart::Vertex(vertex(4)),
                StrangerPart::Vertex(vertex(5)),
                StrangerPart::Vertex(vertex(6)),
                StrangerPart::Vertex(vertex(7)),
            ]
        );
        let (trim, seams) = mine.trim_parts();
        eprintln!("[probe] trim parts {} seams {seams} all {}", trim.len(), mine.all_parts().len());
    }
''')
print("ok")
