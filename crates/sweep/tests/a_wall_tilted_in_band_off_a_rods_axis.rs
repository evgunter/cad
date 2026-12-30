//! **A wall face tilted in band off a rod's axis refuses typed, and the
//! same in any frame** (C3: plane × cylinder of either kind is read over
//! the region its own faces can share, PR 12113). A rod of radius `0.3`
//! over `z ∈ [−1, 1]`, round, or elliptic (its circle swept along
//! `(0.5, 0.2, 2)`), against a block whose face `x = −0.1` holds the rod's
//! axis, the block turned `t` off that axis. Square (`t = 0`) every Boolean
//! builds; tilted a few `ε` the tilt, levered across the pair's region, is
//! in band of the face holding the axis, so the pair's section, two rulings
//! or a long conic, is undecided
//! (`geom_brep::SectionPoseRead::PlaneCylinderParallel`), and the Boolean
//! refuses as a section coincidence with that margin.
//!
//! The lever is the pair's own, read from the middle of its region's window
//! along the wall's axis (`geom_brep::Reach::foot_on`): measured, `1.04403`
//! times the tilt on the round rod and `1.11110` on the elliptic one, at ε
//! 1e-6, 1e-9 and the least, the same to `10⁻⁴` of itself as built and turned
//! `0.7` about `(1, 2, 3)`. So the tilts that escalate are those whose
//! margin, the tilt times that lever, lies between the band's zero and its
//! escalation. Read over the operation's region (before PR 12113), the
//! lever turned on the frame: unturned it was about `0.64` on the round
//! rod, so a tilt of `ε` read in the zero band and built as two rulings,
//! while turned the same pose refused (measured by the PR 12113 review).
//! The band of tilts that escalate moved with the lever: the unturned tilt
//! of `ε` that built over the operation's region refuses here, typed, as
//! it does turned.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanError};

fn tol() -> Tol {
    Tol::witness()
}

/// The rod of radius `0.3` over `z ∈ [−1, 1]`, its one vertex at azimuth
/// 1: round, or swept along `(0.5, 0.2, 2)` and moved back half of that.
fn rod(elliptic: bool) -> AtRestBody<f64> {
    let rim = profile::RawLoop::new([(
        geom_core::Point2::new(0.3 * 1.0_f64.cos(), 0.3 * 1.0_f64.sin()),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: geom_core::Point2::new(0.0, 0.0),
            radius: 0.3,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let (extent, down) = if elliptic {
        (
            Extrusion::Vector(Vec3::new(0.5, 0.2, 2.0)),
            Vec3::new(-0.25, -0.1, -1.0),
        )
    } else {
        (
            Extrusion::straight(2.0, ExtrudeSide::Along),
            Vec3::new(0.0, 0.0, -1.0),
        )
    };
    let rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    let by = geom_core::test_support::rigid(&Affine3::translation(down), tol());
    finished("the rod", topo::transform_rigid(&rod, &by).unwrap(), tol())
}

/// `b` moved by `m`, finished.
fn moved(what: &str, b: &AtRestBody<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    let m = geom_core::test_support::rigid(m, tol());
    finished(what, topo::transform_rigid(b, &m).unwrap(), tol())
}

/// The block `x ∈ [−0.1, 2]`, `|y| ≤ 2`, `|z| ≤ 0.4`, its face `x = −0.1`
/// holding the rod's axis (turned about `z` to hold the elliptic rod's
/// sweep), then turned `t` through the origin about `y`, or the elliptic
/// block about `(0.5, 0.2, 0)`, which leaves the face `t` off the axis.
fn wall(elliptic: bool, t: f64) -> AtRestBody<f64> {
    let block = finished(
        "the block",
        brick::<f64>((-0.1, 2.0), (-2.0, 2.0), (-0.4, 0.4), tol()),
        tol(),
    );
    let (block, about) = if elliptic {
        let phi = (-0.5_f64).atan2(0.2);
        let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), phi);
        (moved("the block", &block, &m), Vec3::new(0.5, 0.2, 0.0))
    } else {
        (block, Vec3::unit_y())
    };
    if t == 0.0 {
        return block;
    }
    let m = Affine3::rotation_about_axis(Point3::origin(), about, t);
    moved("the block", &block, &m)
}

/// The rod's volume beside the face, square: the disc of radius `r = 0.3`
/// on the side `x ≥ −d`, `d = 0.1`, `r²·acos(−d/r) + d·√(r² − d²)`, times
/// the block's height `0.8` (the elliptic rod's floor section is the same
/// disc, slid along the face).
fn square_volume() -> f64 {
    let (r, d) = (0.3_f64, 0.1_f64);
    0.8 * (r * r * (-d / r).acos() + d * (r * r - d * d).sqrt())
}

/// The margin a refusal reads, where it is the tilt row's.
fn tilt_margin(e: &BooleanError) -> Option<f64> {
    let (decision, diag) = e.escalated()?;
    let section = matches!(
        decision,
        topo::BooleanDecision::Coincidence(topo::Coincide::Section, topo::DeclarationRead::Moot)
    );
    let row = diag.predicate == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased();
    // `MarginDiag(Value(m, ..))`: a point margin.
    let text = format!("{:?}", diag.margin);
    let value = text.strip_prefix("MarginDiag(Value(")?.split(',').next()?;
    (section && row).then(|| value.parse().ok()).flatten()
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>) -> Result<topo::BooleanResult<f64>, BooleanError>;

/// The Booleans asked, each with the volume it builds square.
fn ops() -> [(&'static str, Op, f64); 5] {
    let rod = PI_R2 * 2.0;
    let block = 2.1 * 4.0 * 0.8;
    let v = square_volume();
    [
        ("rod ∩ block", |r, w| topo::intersect(r, w, tol()), v),
        ("block ∩ rod", |r, w| topo::intersect(w, r, tol()), v),
        (
            "rod ∪ block",
            |r, w| topo::union(r, w, tol()),
            rod + block - v,
        ),
        (
            "block ∪ rod",
            |r, w| topo::union(w, r, tol()),
            rod + block - v,
        ),
        ("block − rod", |r, w| topo::subtract(w, r, tol()), block - v),
    ]
}

/// The rod's floor area, `π·0.3²` (its height is 2).
const PI_R2: f64 = core::f64::consts::PI * 0.09;

/// **Square, each Boolean builds at its closed form; tilted `t` of `±ε`,
/// `±1.5ε` or `4ε` each refuses as the tilt row's section coincidence,
/// its margin `t` times the pair's own lever, as built and turned.** Red
/// where plane × cylinder of either kind is read over the operation's
/// region again (unturned, a tilt of `ε` then builds; turned, it reads
/// another lever), or plane × elliptic cylinder alone is.
#[test]
fn a_wall_tilted_in_band_off_a_rods_axis_refuses_with_its_own_lever_in_any_frame() {
    let eps = tol().eps();
    let turn =
        Affine3::rotation_about_axis(Point3::new(0.3, -0.2, 0.7), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let mut wrong = Vec::new();
    for (elliptic, lever) in [(false, 1.04403), (true, 1.11110)] {
        for mult in [0.0, 1.0, -1.0, 1.5, -1.5, 4.0] {
            let t = mult * eps;
            for turned in [false, true] {
                let (mut rod, mut block) = (rod(elliptic), wall(elliptic, t));
                if turned {
                    rod = moved("the rod", &rod, &turn);
                    block = moved("the block", &block, &turn);
                }
                for (op, f, want) in ops() {
                    let pose = format!("elliptic {elliptic}, t {mult}ε, turned {turned}, {op}");
                    match (f(&rod, &block), t == 0.0) {
                        (Ok(r), true) => {
                            let body = r.body().expect("a body").body.clone();
                            let v = topo::mass_properties(
                                &body,
                                tol(),
                                topo::test_support::pinned_resolution(tol()),
                            )
                            .unwrap()
                            .enclosure
                            .volume;
                            if (v - want).abs() > 1e-7 * want {
                                wrong.push(format!("{pose}: volume {v}, the closed form {want}"));
                            }
                        }
                        (Err(e), false) => match tilt_margin(&e) {
                            Some(m) if (m / t / lever - 1.0).abs() < 1e-4 => {}
                            Some(m) => wrong.push(format!(
                                "{pose}: margin {m:e}, {} times the tilt, not {lever}",
                                m / t
                            )),
                            None => wrong.push(format!("{pose}: refused otherwise: {e:?}")),
                        },
                        (Ok(_), false) => wrong.push(format!("{pose}: built")),
                        (Err(e), true) => wrong.push(format!("{pose}: refused: {e:?}")),
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

// ===== PR 12113 fix pass's mutant drive (probe branch only, never merged) =====

/// Runs this binary on `filters` once for each ε and mask, two children at
/// a time, and reports each child's failed rows beside the unmutated ones.
fn r12113_drive(filters: &[&str]) {
    let exe = std::env::current_exe().unwrap();
    let mut runs = Vec::new();
    for eps in ["1e-6", "default", "1.37e-12"] {
        for mask in [0_u8, 1, 2, 4, 8] {
            runs.push((eps, mask));
        }
    }
    let run = |(eps, mask): (&'static str, u8)| {
        let path =
            std::env::temp_dir().join(format!("r12113_{}_{eps}_{mask}.txt", std::process::id()));
        let file = std::fs::File::create(&path).unwrap();
        let mut c = std::process::Command::new(&exe);
        c.args(filters)
            .args(["--skip", "r12113_", "--test-threads", "2"])
            .env("R12113_KMASK", mask.to_string())
            .stdout(std::process::Stdio::from(file))
            .stderr(std::process::Stdio::null());
        if eps == "default" {
            c.env_remove("CAD_TOLERANCE_EPS");
        } else {
            c.env("CAD_TOLERANCE_EPS", eps);
        }
        let start = std::time::Instant::now();
        let status = c.status().unwrap();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let (mut ok, mut failed) = (0, Vec::new());
        for l in text.lines() {
            if let Some(rest) = l.strip_prefix("test ") {
                if rest.ends_with("... ok") {
                    ok += 1;
                } else if rest.ends_with("... FAILED") {
                    failed.push(rest.trim_end_matches(" ... FAILED").to_string());
                }
            }
        }
        (
            eps,
            mask,
            start.elapsed().as_secs(),
            status.code(),
            ok,
            failed,
        )
    };
    let mut out = Vec::new();
    for pair in runs.chunks(2) {
        let got: Vec<_> = std::thread::scope(|s| {
            let hs: Vec<_> = pair.iter().map(|&r| s.spawn(move || run(r))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        out.extend(got);
    }
    let mut lines = Vec::new();
    for (eps, mask, secs, code, ok, failed) in &out {
        let base = out
            .iter()
            .find(|r| r.0 == *eps && r.1 == 0)
            .map(|r| r.5.clone())
            .unwrap_or_default();
        let new: Vec<_> = failed.iter().filter(|f| !base.contains(f)).collect();
        let gone: Vec<_> = base.iter().filter(|f| !failed.contains(f)).collect();
        lines.push(format!(
            "R12113 eps {eps} mask {mask}: {secs} s, exit {code:?}, ok {ok}, failed {}: {failed:?}; red beyond mask 0: {new:?}; green beyond mask 0: {gone:?}",
            failed.len()
        ));
    }
    panic!("R12113 mutants\n{}", lines.join("\n"));
}

#[test]
fn r12113_drive_sweep() {
    r12113_drive(&[
        "a_wall_tilted_in_band_off_a_rods_axis::",
        "two_curved_rims_tangent_at_a_vertex_alone::",
        "section_end_poses::",
        "band_apart_partners_on_a_steep_ellipse::",
        "a_plane_along_an_elliptic_cut::",
        "section_ellipse_seam_poses::",
        "a_keel_ring_in_an_elliptic_section::",
    ]);
}
