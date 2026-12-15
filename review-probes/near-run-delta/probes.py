import sys, pathlib
root = pathlib.Path(sys.argv[1])
def append(path, text):
    p = root / path
    s = p.read_text().rstrip()
    assert s.endswith("}")
    p.write_text(s[:-1] + text + "}\n")

append("crates/topo/src/near_run_bodies/mod.rs", r'''
    /// REVIEW PROBE (delta claim 2): the cap table over more charts and depths.
    #[test]
    fn review_probe_cap_table() {
        let tol = Tol::witness();
        let band = band();
        let depths = [0.5, 0.9, 1.02, 1.05, 1.1, 1.2, 1.5, 2.0, 3.0, 5.0, 10.0, 30.0, 100.0, 1000.0, 1e5];
        let only: Option<String> = std::env::var("NR_CHART").ok();
        for chart in ["pole", "antipole", "seam", "tilt", "nearpole", "rimpole", "tilt2"] {
            if only.as_deref().is_some_and(|o| o != chart) {
                continue;
            }
            let mut line = String::new();
            let t = std::time::Instant::now();
            for k in depths {
                let h = k * band;
                let z = h - 1.0;
                let r = (1.0 - z * z).sqrt();
                let frame = match chart {
                    "pole" => Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    "antipole" => Frame::new(Point3::origin(), -Vec3::unit_z(), Vec3::unit_x()),
                    "seam" => Frame::new(Point3::origin(), Vec3::unit_y(), -Vec3::unit_z()),
                    "tilt" => Frame::new(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
                    "tilt2" => Frame::new(Point3::origin(), Vec3::new(0.3, -1.0, 0.2), Vec3::new(1.0, 0.3, 0.0)),
                    "nearpole" => Frame::new(Point3::origin(), Vec3::new(1e-6, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0)),
                    _ => Frame::new(Point3::origin(), Vec3::new(r, 0.0, z), Vec3::new(0.0, 1.0, 0.0)),
                };
                let got = std::panic::catch_unwind(|| {
                    let (body, cap) = crate::test_support_fixtures::sphere_cap_framed(z, frame, tol);
                    let disc = body.faces().map(|(f, _)| f).find(|&f| f != cap).unwrap();
                    [[disc, cap], [cap, disc]].map(|faces| match body.asks_of(faces, Band::linear(tol).unwrap()) {
                        Ok(None) => 'C',
                        Ok(Some(EngineRefusal::Budget { stop: CellBudget::WitnessCells { .. }, .. })) => 'W',
                        Ok(Some(EngineRefusal::Budget { stop: CellBudget::RunCuts { .. }, .. })) => 'R',
                        Ok(Some(EngineRefusal::Sliver { .. })) => 'S',
                        Ok(Some(_)) => '?',
                        Err(_) => 'n',
                    })
                });
                let cell = match got {
                    Ok([a, b]) => format!("{a}{b}"),
                    Err(_) => "PP".to_string(),
                };
                line.push_str(&format!(" {k}:{cell}"));
            }
            eprintln!("[probe] cap {chart}:{line} ({:.1?})", t.elapsed());
        }
    }
''')

append("crates/topo/src/clearance/part_distance.rs", r'''
    /// REVIEW PROBE (delta claims 2, 4).
    #[test]
    fn review_probe_delta_fixtures() {
        use super::super::{Cell, CellRegion, FaceRead, RegionAnswer, RegionAsk, Regions, enclosure};
        use super::{a_point_clear_of, distance_to_face, past_the_band};
        use crate::injective::near_run::{Keyed, PartAt};
        let tol = Tol::witness();
        let band = geom_core::Band::linear(tol).unwrap();
        let b = band.escalate();
        let plane_at = |z: f64| {
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            }
            .map_scalar(geom_core::lift::Certified)
        };
        let boundary = crate::injective::Boundary::default();
        let keyed = Keyed::of(&boundary);
        let lower = plane_at(0.0);
        let read_of = |s: &'_ Surface<Interval>, side_b: bool| -> FaceRead<'_> {
            unreachable!("{:?}{side_b}", s.point_jet(0.0, 0.0).point)
        };
        let _ = read_of;
        fn face<'a>(s: &'a Surface<Interval>, b: &'a crate::injective::Boundary, side_b: bool) -> super::super::FaceRead<'a> {
            super::super::FaceRead {
                face: crate::FaceKey::default(),
                surface: s,
                boundary: b,
                root: super::super::Cell { u: (0.0, 1.0), v: (0.0, 1.0), enc: super::super::enclosure(s, (0.0, 1.0), (0.0, 1.0)), capped: false },
                posed: false,
                side_b,
                cell_on: Box::new(move |u, v| super::super::Cell { u, v, enc: super::super::enclosure(s, u, v), capped: false }),
            }
        }
        let _ = (enclosure, Cell { u: (0.0, 1.0), v: (0.0, 1.0), enc: enclosure(&lower, (0.0, 1.0), (0.0, 1.0)), capped: false });
        // 1. A face with nothing kept and no boundary.
        for (name, answer) in [("outside", CellRegion::Outside), ("inside", CellRegion::Inside)] {
            let mut read = |_: &FaceRead<'_>, ask: RegionAsk| match ask {
                RegionAsk::Station(_) => RegionAnswer::Station(None),
                RegionAsk::Cell(_) => RegionAnswer::Cell(answer),
                RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
            };
            let half = Interval::from_bounds(0.5, 0.5);
            let h = Interval::from_bounds(1e-12, 1e-12);
            let got = distance_to_face(&PartAt::Point(Point3::new(half, half, h)), &face(&lower, &boundary, true), &keyed, &mut Regions { read: &mut read }, band);
            eprintln!("[probe] a point 1e-12 over a face all {name}, empty boundary: {got:?}");
        }
        eprintln!("[probe] past_the_band(inf) = {}", past_the_band(f64::INFINITY, band));
        // 2. Floors of unbounded boxes.
        let whole = Interval::from_bounds(f64::NEG_INFINITY, f64::INFINITY);
        let halfline = Interval::from_bounds(1.0, f64::INFINITY);
        let top = Interval::from_bounds(f64::MAX, f64::INFINITY);
        for (name, surface) in carriers() {
            let lifted = surface.map_scalar(geom_core::lift::Certified);
            for (what, bx) in [("whole", Point3::new(whole, whole, whole)), ("half", Point3::new(halfline, halfline, halfline)), ("top", Point3::new(top, top, top))] {
                let f = carrier_floor(&lifted, &bx);
                eprintln!("[probe] floor of the {what} box off a {name}: {f:e}{}", if f == f64::INFINITY { "  <-- INFINITE" } else { "" });
            }
        }
        // 3. The witness search on a plateau 0.9 bands over a face with a hole.
        let upper = plane_at(0.9 * b);
        for (name, (cx, cy, hw)) in [("hole on a dyadic centre", (0.75, 0.25, 0.01)), ("hole between stations", (0.7131, 0.2987, 0.001)), ("hole between stations, wide", (0.7131, 0.2987, 0.004))] {
            let hole = move |u: f64, v: f64| (u - cx).abs() < hw && (v - cy).abs() < hw;
            let mut asks = (0u32, 0u32);
            let mut read = |of: &FaceRead<'_>, ask: RegionAsk| {
                if !of.side_b {
                    return match ask {
                        RegionAsk::Cell(_) => RegionAnswer::Cell(CellRegion::Inside),
                        RegionAsk::Station(_) => RegionAnswer::Station(Some(crate::FaceContainment::In)),
                        RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
                    };
                }
                match ask {
                    RegionAsk::Cell(c) => {
                        asks.0 += 1;
                        let inside_hole = c.u.0 > cx - hw && c.u.1 < cx + hw && c.v.0 > cy - hw && c.v.1 < cy + hw;
                        let apart = c.u.1 < cx - hw || c.u.0 > cx + hw || c.v.1 < cy - hw || c.v.0 > cy + hw;
                        RegionAnswer::Cell(if inside_hole { CellRegion::Outside } else if apart { CellRegion::Inside } else { CellRegion::Undecided })
                    }
                    RegionAsk::Station((u, v)) => {
                        asks.1 += 1;
                        RegionAnswer::Station(Some(if hole(u, v) { crate::FaceContainment::Out } else { crate::FaceContainment::In }))
                    }
                    RegionAsk::Part(..) => RegionAnswer::Part(super::super::PartGap::Unread),
                }
            };
            // Is the point over the hole's middle clear, read alone?
            let over = Point3::new(Interval::from_bounds(cx, cx), Interval::from_bounds(cy, cy), Interval::from_bounds(0.9 * b, 0.9 * b));
            let alone = distance_to_face(&PartAt::Point(over), &face(&lower, &boundary, true), &keyed, &mut Regions { read: &mut read }, band);
            let t = std::time::Instant::now();
            let found = a_point_clear_of((&keyed, &face(&upper, &boundary, false)), &[], &face(&lower, &boundary, true), &keyed, &mut Regions { read: &mut read }, band);
            eprintln!("[probe] plateau, {name} (half-width {hw}): the point over the hole alone reads {alone:?}; the witness search finds a clear point: {found} ({:.1?}, {} cell asks)", t.elapsed(), asks.0);
        }
    }
''')
print("ok")
