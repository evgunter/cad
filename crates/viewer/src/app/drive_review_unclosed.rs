//! **Reviewer's rows, in the running app**: outlines grown a row at a
//! time, every leg drawn clicked, and what a dead end and a failed
//! profile show. `PICS=dir` writes a picture of each step.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr,
    clippy::unwrap_used
)]

use core::f64::consts::{FRAC_PI_2, PI};

use eframe::egui;
use pncad::geom_core::{ArcSweep, Notation, Point2, Tol};
use pncad::profile::{ArcData, ArcSide, SketchPlane, Step, Target};

use super::Driver;
use crate::drafts::RowEdit;
use crate::session::SessionOp;

fn at(x: f64, y: f64) -> Step<f64> {
    Step::At(Point2::new(x, y))
}
fn to(x: f64, y: f64) -> Step<f64> {
    Step::LineTo(Target::Point(Point2::new(x, y)))
}
fn fillet(radius: f64) -> Step<f64> {
    Step::Fillet { radius }
}

/// The app on a document holding one profile of `steps`, selected.
fn started(steps: &[Step<f64>]) -> Driver {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefs = std::env::temp_dir().join(format!(
        "review-9791-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut driver = Driver::start(prefs, Tol::witness()).expect("starts");
    let program =
        crate::sketch::path_program(steps, Notation::CANONICAL, &|_, _| None).expect("lowers");
    driver.app.perform_batch(vec![SessionOp::AddProfile {
        loops: vec![program],
    }]);
    driver.settle().expect("settles");
    driver
}

fn edit(driver: &mut Driver, row: RowEdit) {
    driver
        .app
        .drafts
        .profile_edit
        .as_mut()
        .expect("editing")
        .edit_row(0, row, Notation::CANONICAL)
        .expect("written");
    driver.move_to(egui::pos2(1590.0, 990.0));
    driver.settle().expect("settles");
}

fn window_pos(driver: &Driver, [x, y]: [f64; 2]) -> egui::Pos2 {
    let rect = driver.viewport().expect("a viewport");
    let viewport = crate::input::ViewportSize {
        width_px: f64::from(rect.width()),
        height_px: f64::from(rect.height()),
    };
    let ndc = driver
        .app
        .camera
        .project(
            pncad::geom_core::Point3::new(x, y, 0.0),
            viewport.aspect().unwrap(),
        )
        .unwrap()
        .expect("in view");
    let pixel = viewport.cursor_of([ndc[0], ndc[1]]).expect("in view");
    egui::pos2(rect.min.x + pixel[0] as f32, rect.min.y + pixel[1] as f32)
}

fn picture(driver: &Driver, name: &str) {
    let Ok(dir) = std::env::var("PICS") else {
        return;
    };
    let (device, queue) = pollster::block_on(super::picture_device()).expect("a device");
    let shot = driver.picture(&device, &queue).expect("a picture");
    let file =
        std::fs::File::create(std::path::Path::new(&dir).join(format!("{name}.png"))).unwrap();
    let mut png = png::Encoder::new(file, shot.size[0], shot.size[1]);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(&shot.rgba)
        .unwrap();
}

/// The profile editor's sentences on screen.
fn said(driver: &Driver) -> Vec<String> {
    driver
        .screen()
        .iter()
        .filter(|l| l.visible().is_some())
        .map(|l| l.text.clone())
        .filter(|t| {
            [
                "not closed",
                "drawn",
                "refuse",
                "cusp",
                "fillet,",
                "fit",
                "corner",
                "step ",
            ]
            .iter()
            .any(|w| t.contains(w))
        })
        .collect()
}

/// The point halfway along a polyline by length.
fn middle(points: &[[f64; 2]]) -> [f64; 2] {
    let len = |w: &[[f64; 2]]| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
    let half = points.windows(2).map(len).sum::<f64>() / 2.0;
    let mut run = 0.0;
    for w in points.windows(2) {
        let l = len(w);
        if run + l >= half && l > 0.0 {
            let t = (half - run) / l;
            return [
                w[0][0] + t * (w[1][0] - w[0][0]),
                w[0][1] + t * (w[1][1] - w[0][1]),
            ];
        }
        run += l;
    }
    points[0]
}

fn outlines() -> Vec<(&'static str, Vec<Step<f64>>)> {
    vec![
        (
            "fused",
            vec![
                Step::ArcFillet {
                    spec: ArcData::Center {
                        c: Point2::new(0.0, 0.02),
                        winding: ArcSweep::Ccw,
                        target: Target::Point(Point2::new(0.0, 0.0)),
                    },
                    radius: 0.004,
                },
                at(0.0, 0.03),
                Step::Angle(PI),
                fillet(0.004),
                at(-0.03, 0.02),
                Step::Angle(-FRAC_PI_2),
                fillet(0.004),
                at(-0.02, -0.01),
                Step::Angle(0.0),
                Step::Line(0.01),
                Step::LineTo(Target::Start),
            ],
        ),
        (
            "arc_between",
            vec![
                at(0.0, 0.0),
                Step::Angle(0.0),
                Step::FilletArc {
                    radius: 0.002,
                    spec: ArcData::Center {
                        c: Point2::new(0.02, 0.01),
                        winding: ArcSweep::Ccw,
                        target: Target::Point(Point2::new(0.04, 0.01)),
                    },
                },
                Step::ArcFillet {
                    spec: ArcData::Radius {
                        r: 0.02,
                        side: ArcSide::Left,
                    },
                    radius: 0.002,
                },
                at(0.01, 0.02),
                Step::Angle(PI),
                fillet(0.002),
                at(-0.01, 0.01),
                Step::Angle(-FRAC_PI_2),
                fillet(0.002),
                Step::CloseTo,
            ],
        ),
        (
            "mid_fused",
            vec![
                at(0.0, 0.0),
                to(0.04, 0.0),
                Step::Tangent,
                Step::ArcFillet {
                    spec: ArcData::Sweep {
                        r: 0.015,
                        side: ArcSide::Left,
                        angle: FRAC_PI_2,
                    },
                    radius: 0.004,
                },
                at(0.03, 0.025),
                Step::Angle(PI),
                fillet(0.004),
                at(-0.005, 0.012),
                Step::Angle(-FRAC_PI_2),
                Step::Line(0.004),
                Step::LineTo(Target::Start),
            ],
        ),
    ]
}

/// **Every leg drawn while an outline grows opens the row that wrote
/// it**: the middle of each leg is clicked after each row is added.
#[test]
fn review_every_leg_of_a_growing_outline_opens_its_row() {
    let tol = Tol::witness();
    let (mut bad, mut clicked) = (Vec::new(), 0);
    for (name, steps) in outlines() {
        let mut driver = started(&steps);
        edit(&mut driver, RowEdit::Clear);
        for (row, &step) in steps.iter().enumerate() {
            edit(&mut driver, RowEdit::Insert { at: row, step });
            picture(&driver, &format!("{name}-{row:02}"));
            let written = vec![steps[..=row].to_vec()];
            let preview = crate::sketch::preview(SketchPlane::xy(), &written, tol, 1.0e-6);
            eprintln!(
                "{name} row {row} {:?}: {:?} | {:?}",
                step.verb(),
                crate::sketch::leg_steps(&written, tol)[0],
                said(&driver)
            );
            if row + 1 == steps.len() {
                assert!(
                    preview.as_ref().is_ok_and(|p| p.hold().is_none()),
                    "{name} finishes: {preview:?}"
                );
            }
            let Ok(preview) = preview else { continue };
            let owners = crate::sketch::leg_steps(&written, tol)[0]
                .clone()
                .expect("mapped");
            for (leg, &owner) in owners.iter().enumerate() {
                let mid = middle(&crate::sketch::leg_points(&preview.loops[0], leg));
                driver.app.drafts.step_lit = None;
                driver
                    .click_at(
                        window_pos(&driver, mid),
                        egui::PointerButton::Primary,
                        egui::Modifiers::default(),
                        1,
                    )
                    .expect("settles");
                clicked += 1;
                let lit = driver.app.drafts.step_lit;
                if lit != Some((0, owner)) {
                    bad.push(format!(
                        "{name} row {row}: leg {leg} at {mid:?} is step {owner}'s, held {lit:?}"
                    ));
                }
            }
        }
    }
    eprintln!("{clicked} legs clicked");
    assert!(clicked > 60, "{clicked} legs clicked");
    assert!(bad.is_empty(), "{bad:#?}");
}

/// **The first minute of an outline**: from a profile with no rows, a
/// straight, an arc and a rounded outline are written a row at a time in
/// the app, and the editor's verdict is read after each. Until the row
/// that closes it, the one verdict is that the loop is not closed, and
/// that nothing is drawn while no side has both its ends written.
///
/// Red if the pane says anything of a step nobody has written, or says
/// a refusal of an outline that goes on to close.
#[test]
fn review_the_first_minute_of_an_outline_says_only_what_is_missing() {
    let not_closed = "loop 0 is not closed: its last row has to end at \"Start (close)\"";
    let nothing_yet = format!("{not_closed}; {}", crate::pane::profile::NOTHING_DRAWN_YET);
    let side = |x: f64, y: f64, th: f64| [at(x, y), Step::Angle(th), fillet(0.006)];
    let mut rounded = [
        side(0.03, 0.0, 0.0),
        side(0.06, 0.02, FRAC_PI_2),
        side(0.03, 0.04, PI),
        side(0.0, 0.02, -FRAC_PI_2),
    ]
    .concat();
    rounded.push(Step::CloseTo);
    // Each outline, and how many rows it takes until a side is drawn.
    let starts = [
        (
            "straight",
            vec![
                at(0.0, 0.0),
                to(0.04, 0.0),
                to(0.04, 0.03),
                to(0.0, 0.03),
                Step::LineTo(Target::Start),
            ],
            2,
        ),
        (
            "arc",
            vec![
                at(0.0, 0.0),
                Step::ArcTo(ArcData::Via {
                    q: Point2::new(0.02, -0.01),
                    target: Target::Point(Point2::new(0.04, 0.0)),
                }),
                to(0.04, 0.03),
                to(0.0, 0.03),
                Step::LineTo(Target::Start),
            ],
            2,
        ),
        ("rounded", rounded, 5),
    ];
    for (name, steps, draws_at) in starts {
        let mut driver = started(&steps);
        edit(&mut driver, RowEdit::Clear);
        let empty = said(&driver);
        eprintln!("{name}, no rows: {empty:?}");
        assert!(
            empty.iter().any(|t| t.contains("it has no rows yet")),
            "{name}: {empty:?}"
        );
        for (row, &step) in steps.iter().enumerate() {
            edit(&mut driver, RowEdit::Insert { at: row, step });
            let read = said(&driver);
            let rows = row + 1;
            eprintln!("{name}, row {rows} {:?}: {read:?}", step.verb());
            // The camera's button, a row's own verb and the placement's
            // line are no verdict on the outline.
            let others = [
                "Zoom to fit",
                "fillet corner",
                "drawn free, in its own coordinates",
            ];
            let verdicts: Vec<&str> = (read.iter().map(String::as_str))
                .filter(|t| !others.contains(t))
                .collect();
            let want = if rows == steps.len() {
                "1 loop(s), drawn in the viewport"
            } else if rows < draws_at {
                &nothing_yet
            } else {
                not_closed
            };
            assert_eq!(verdicts, [want], "{name}, after {rows} rows");
        }
    }
}

/// Prints and pictures a cusp that no later step can finish, a side at
/// a time, and a failed profile's stand-in.
#[test]
#[ignore = "prints and pictures; asserts nothing"]
fn review_picture_dead_ends_and_stand_ins() {
    let seed = outlines()[0].1.clone();
    let cusped = vec![
        at(0.0, 0.0),
        to(0.04, 0.0),
        Step::Cusp,
        Step::Line(0.02),
        Step::Angle(FRAC_PI_2),
        fillet(0.002),
        at(0.0, 0.03),
        Step::Angle(PI),
        fillet(0.002),
        at(-0.02, 0.01),
    ];
    let mut driver = started(&seed);
    edit(&mut driver, RowEdit::Clear);
    for (row, &step) in cusped.iter().enumerate() {
        edit(&mut driver, RowEdit::Insert { at: row, step });
        picture(&driver, &format!("cusp-{row:02}"));
        eprintln!("cusp row {row} {:?}: {:?}", step.verb(), said(&driver));
    }
    let side = |x: f64, y: f64, th: f64, r: f64| [at(x, y), Step::Angle(th), fillet(r)];
    for (name, radii) in [
        ("second", [0.006, 1.0, 0.006, 0.006]),
        ("third", [0.006, 0.006, 1.0, 0.006]),
        ("seam", [0.006, 0.006, 0.006, 1.0]),
    ] {
        let mut steps = [
            side(0.03, 0.0, 0.0, radii[0]),
            side(0.06, 0.02, FRAC_PI_2, radii[1]),
            side(0.03, 0.04, PI, radii[2]),
            side(0.0, 0.02, -FRAC_PI_2, radii[3]),
        ]
        .concat();
        steps.push(Step::CloseTo);
        let mut driver = started(&steps);
        driver
            .app
            .perform_batch(vec![SessionOp::Select(crate::session::Selection::None)]);
        driver.settle().expect("settles");
        picture(&driver, &format!("stand-{name}"));
        let node = *driver.app.session.committed_doc().ids().last().unwrap();
        let shown = driver.app.display_view();
        eprintln!(
            "stand-in {name}: site {:?} | {:?}",
            driver.index().and_then(|i| i.stand_in_site(node, &shown)),
            said(&driver)
        );
    }
}
