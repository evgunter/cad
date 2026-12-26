//! REVIEW PROBE (B5b): measure the ACTUAL relative volume agreement
//! against the independently re-run oracle numbers.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};

/// (fixture, oracle volume mm3) — from MY OWN freecadcmd re-run on the
/// UPSTREAM candidates/ originals, not from the committed sidecars.
const REORACLE: [(&str, f64); 9] = [
    ("adafruit/328_2500mAh_battery.step", 22986.629999999997),
    ("adafruit/1982_MPR121.step", 987.4217718980681),
    ("adafruit/805_slide_switch.step", 279.23999999999995),
    ("adafruit/931_OLED_128x32_I2C.step", 1401.7572671999997),
    ("adafruit/64_Halfsize_Breadboard.step", 44986.25),
    ("nist/nist_ftc_09_asme1_rd.stp", 136445.10482466163),
    ("stepcode/sg1-c5-214.stp", 355877.88282913784),
    // The two band-class fixtures (imports-class since M7-5's seam
    // re-mint; freecadcmd re-run 2026-08-07 on the upstream
    // candidates/ originals). "Imported but unmeasurable" —
    // RingOnCurvedFace — is exactly the state the old band refusal
    // existed to keep out, so these two rows are the re-mint's
    // imported⇒measurable obligation, executed.
    ("nist/nist_ftc_11_asme1_rb.stp", 5129.38613642268),
    ("occ-oss/cq_red_cube_blue_cylinder.step", 1785.3981633974481),
];

#[test]
fn measured_relative_volume_agreement() {
    let eps = geom_core::Tol::witness().get().eps;
    let mut worst = 0.0f64;
    let mut compared = 0;
    for (name, oracle) in REORACLE {
        let path = format!("{}/tests/fixtures/wild/{name}", env!("CARGO_MANIFEST_DIR"));
        let text = std::fs::read_to_string(path).unwrap();
        // Outside the wild corpus's certifying window (`[1e-10, 1e-8]`,
        // tabulated in `wild.rs`) some of these refuse typed — at
        // ε = 1e-12 `nist_ftc_09` refuses at the D7 ladder, the
        // documented floor, and that is the CORRECT answer there. This
        // probe's claim is about agreement, so it narrows to the
        // fixtures that reached a volume and holds those to the same
        // budget: a real assertion at every ε, rather than either a
        // failure on a documented refusal or a green tick for nothing.
        let body = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(other) => panic!("{name}: a solid, got {other:?}"),
            Err(e) => {
                println!(
                    "{name}: refuses typed at ambient ε {eps:e}: {e_at}",
                    e_at = e.render()
                );
                continue;
            }
        };
        // A body that DID import must still be measurable. "Imported,
        // but declines to compute a volume" is precisely the state the
        // periodic-band refusal exists to keep out of this corpus.
        let v = topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished(
                "the measured body",
                body.clone().into_body(),
                Tol::witness(),
            ),
            Tol::witness(),
        )
        .volume
            * 1e9;
        let rel = (v - oracle).abs() / oracle.abs();
        worst = worst.max(rel);
        compared += 1;
        println!("{name}: kernel {v} vs re-run oracle {oracle} -> rel {rel:e}");
    }
    println!("WORST relative disagreement over {compared} fixtures: {worst:e}");
    assert!(compared > 0, "no fixture reached a volume at ε {eps:e}");
    assert!(worst <= 1e-11, "claimed budget 1e-11 relative");
}

mod zz_cases {
    use geom_core::{Arc2, Band, Point2, Tol, Vec2};
    use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
    use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};

    fn say(
        out: &mut String,
        tag: &str,
        body: Result<topo::AtRestBody<f64>, String>,
        bricks: &[[(f64, f64); 3]],
    ) {
        let tol = Tol::witness();
        let cut = |s: String| s.chars().take(260).collect::<String>();
        let body = match body {
            Ok(b) => b,
            Err(e) => {
                *out += &format!("CASE {tag}: build {}\n", cut(e));
                return;
            }
        };
        let t3 = topo::validate_geometric(&body, tol).map_err(|e| format!("{e:?}"));
        let v = embedded(
            &body.geometric(),
            body.faces().map(|(f, _)| f).collect(),
            Band::linear(tol).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
            },
        )
        .verdict;
        let trip = step_export::step_string(&body, &step_export::StepOptions::default(), tol)
            .map_err(|e| format!("export {e:?}"))
            .and_then(|t| {
                step_import::import_step(&t, &step_import::ImportOptions::default(), tol)
                    .map(|_| ())
                    .map_err(|e| format!("{e}"))
            });
        *out += &format!(
            "CASE {tag}: built t3={} emb={} trip={}\n",
            cut(format!("{t3:?}")),
            cut(format!("{v:?}")),
            cut(format!("{trip:?}"))
        );
        let band = Band::linear(tol).unwrap();
        for (e, _) in body.edges() {
            let w = topo::edge_wedge(&body, e, band);
            if let Some(
                w @ (geom_brep::WedgeVerdict::InBand(_) | geom_brep::WedgeVerdict::Mixed(_)),
            ) = w
            {
                *out += &format!("CASE {tag}:   edge {e:?} {}\n", cut(format!("{w:?}")));
            }
        }
        for &[x, y, z] in bricks {
            let tool = topo::finish(
                topo::Built::of(topo::test_support::brick::<f64>(x, y, z, tol)),
                tol,
            )
            .unwrap();
            let r = topo::subtract(&body, &tool, tol)
                .map(|_| ())
                .map_err(|e| format!("{e:?}"));
            *out += &format!(
                "CASE {tag}:   minus brick {x:?} {y:?} {z:?}: {}\n",
                cut(format!("{r:?}"))
            );
        }
    }

    fn valid(
        pts: Vec<(Point2<f64>, Segment<f64>)>,
    ) -> Result<profile::ValidatedProfile<f64>, String> {
        Profile::new(SketchPlane::xy(), vec![ProfileLoop::new(pts)])
            .validate(Tol::witness())
            .map_err(|e| format!("profile {e:?}"))
    }

    fn line_arc(
        l: f64,
        r: f64,
        s: f64,
        lean: f64,
        turn: f64,
        x: f64,
    ) -> Result<profile::ValidatedProfile<f64>, String> {
        let t = |px: f64, py: f64| {
            Point2::new(
                px * turn.cos() - py * turn.sin() + x,
                px * turn.sin() + py * turn.cos(),
            )
        };
        let far = (r * s.cos() - r, l + r * s.sin());
        valid(vec![
            (t(l * lean, 0.0), Segment::Line),
            (
                t(0.0, l),
                Segment::Arc(Arc2 {
                    centre: t(-r, l),
                    radius: r,
                    sweep: s,
                }),
            ),
            (t(far.0, far.1), Segment::Line),
            (t(far.0 - 0.3, 0.0), Segment::Line),
        ])
    }

    #[test]
    fn zz_cases() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let mut out = String::new();
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let turn = |p: &profile::ValidatedProfile<f64>, r: Revolution<f64>| {
            revolve(p, axis, r, tol)
                .map(|r| r.body)
                .map_err(|e| format!("{e:?}"))
        };
        let up = |p: &profile::ValidatedProfile<f64>| {
            extrude(p, Extrusion::straight(0.4, ExtrudeSide::Along), tol)
                .map(|r| r.body)
                .map_err(|e| format!("{e:?}"))
        };
        for d in [1e-8, -1e-8, 1e-7, -1e-7] {
            for (how, rev) in [
                ("full", Revolution::Full),
                ("part", Revolution::Partial(1.0)),
            ] {
                // (a) a wall leaned a hair off the axis
                let box_ = valid(vec![
                    (Point2::new(6.0 + d, 0.0), Segment::Line),
                    (Point2::new(6.0, 1.0), Segment::Line),
                    (Point2::new(5.0, 1.0), Segment::Line),
                    (Point2::new(5.0, 0.0), Segment::Line),
                ]);
                say(
                    &mut out,
                    &format!("a-box {d:e} {how}"),
                    box_.and_then(|p| turn(&p, rev)),
                    &[],
                );
                say(
                    &mut out,
                    &format!("a-linearc turned {d:e} {how}"),
                    line_arc(1.0, 5.0, 0.3, 0.0, d, 8.0).and_then(|p| turn(&p, rev)),
                    &[],
                );
                say(
                    &mut out,
                    &format!("a-linearc leaned {d:e} {how}"),
                    line_arc(1.0, 5.0, 0.3, d, 0.0, 8.0).and_then(|p| turn(&p, rev)),
                    &[],
                );
                // (c) arc into arc
                let (r0, r1, s) = (0.05_f64, 1.0_f64, 0.05_f64);
                let c0 = Point2::new(4.0 - r0, 0.5);
                let dir = |a: f64| Vec2::new(a.cos(), a.sin());
                let c1 = Point2::new(4.0 - r1 * d.cos(), 0.5 - r1 * d.sin());
                let start = c0 + dir(-1.0) * r0;
                let end = c1 + dir(d + s) * r1;
                let arcs = valid(vec![
                    (
                        start,
                        Segment::Arc(Arc2 {
                            centre: c0,
                            radius: r0,
                            sweep: 1.0,
                        }),
                    ),
                    (
                        Point2::new(4.0, 0.5),
                        Segment::Arc(Arc2 {
                            centre: c1,
                            radius: r1,
                            sweep: s,
                        }),
                    ),
                    (end, Segment::Line),
                    (Point2::new(3.5, end.y), Segment::Line),
                    (Point2::new(3.5, start.y), Segment::Line),
                ]);
                say(
                    &mut out,
                    &format!("c {d:e} {how}"),
                    arcs.and_then(|p| turn(&p, rev)),
                    &[],
                );
            }
        }
        // (b) two lines a hair off collinear
        for k in [-2.0, -1.0, 1.0, 2.0] {
            let x = k * eps;
            let p = valid(vec![
                (Point2::new(x, 0.0), Segment::Line),
                (Point2::new(0.0, 1.0), Segment::Line),
                (Point2::new(0.0, 6.0), Segment::Line),
                (Point2::new(-3.0, 6.0), Segment::Line),
                (Point2::new(-3.0, 0.0), Segment::Line),
            ]);
            say(&mut out, &format!("b {k}eps"), p.and_then(|p| up(&p)), &[]);
        }
        // (d) a brick face through the strut, square to the straight leg
        for lean in [0.0, 3.0 * eps, 5.0 * eps, 10.0 * eps, 1e-5, 1e-2] {
            say(
                &mut out,
                &format!("d {lean:e}"),
                line_arc(0.05, 1.0, 0.3, lean, 0.0, 0.0).and_then(|p| up(&p)),
                &[
                    [(-9.0, 9.0), (0.05, 9.0), (-1.0, 1.0)],
                    [(-9.0, 9.0), (-9.0, 0.05), (-1.0, 1.0)],
                    [(-9.0, 9.0), (0.05, 9.0), (0.1, 0.2)],
                ],
            );
        }
        panic!("\n{out}");
    }
}
