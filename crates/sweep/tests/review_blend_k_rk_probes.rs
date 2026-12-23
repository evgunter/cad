//! **Review probes, BLEND unit K** — the cap-rim crossover varied on
//! both sides of `K* = √φ`, by the tilt's direction against the short
//! chord, and by the sketch plane's pose; each row re-execs this binary
//! at a chosen `CAD_AMBIGUITY_K` (the `fillet_h6_cap_rim` pattern) and
//! reads the outcome back off `RKPROBE` lines.
//!
//! The algebra the rows pin: the worst admitted vector `(ε, 0, K·ε)`
//! tilts a line wall whose chord is PERPENDICULAR to the in-plane
//! component by `sin θ = K/√(K² + 1)`. Levered at a rim of chord
//! `f·K·ε` the wedge would be `f·K·sin θ` (in ε), Smooth at `≤ 1` below
//! the crossover; levered at the faces' extent (`topo::wedge_reach`),
//! at least the wall's distance `ε·√(K² + 1)` to its far rim, it is at
//! least the extrusion's height `K·ε` and transverse at every K, every
//! tilt and every plane. A chord PARALLEL to the in-plane component has
//! `sin θ = 1`.
//!
//! `f` is the gap between the slab's two long walls, in `K·ε`: at
//! `f = 1.002` they stand just past the band, the tightest arm at which
//! they are two places and not one. Tilted across the short chord they
//! stand upright and the rectangle is `f·K·ε` across. Tilted along it
//! both lean by `θ` and a rectangle that wide would stand them
//! `f·K·ε·sin θ` apart, within ε at K = 1.1, so there the rectangle is
//! `f·K·ε/sin θ` across ([`short_side`]).
//!
//! The in-plane component is built at [`IN_PLANE`]·ε rather than at ε
//! exactly: `extrusion_obliquity`'s band is OPEN at ε, so a vector one
//! ulp over the threshold escalates rather than being admitted, and on
//! a tilted sketch plane — whose frame axes are irrational — building
//! `u·ε + n·K·ε` and reading its in-plane part back rounds. It came
//! back one ulp high at ε = 1e-12, and the gate refused it, correctly.
//! The normal component, `K·ε`, is the extrusion's height gate's
//! escalation itself, and read back off a tilted frame it rounds to
//! either side of it. These rows want a vector both gates ADMIT, so each
//! component sits a billionth on the admitted side of its threshold
//! (the normal one at `K·ε/`[`IN_PLANE`]) instead of exactly on it;
//! every margin above is unchanged to twelve digits. On the tilted
//! plane the slab stands a further [`TILTED_ROUNDING`] thick, a length
//! and not a fraction of ε, which moves those margins by about a part
//! in 10⁵ at ε = 1e-9, far inside the 0.2 % of `f = 1.002`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::cap_rims::chart_counts;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::test_support::sketch_from_axes;
use sweep::{Extrusion, extrude};
use topo::validate_geometric;

/// The in-plane component's size as a fraction of ε (module docs): as
/// close to the obliquity threshold as a rotated frame can be read
/// back from, and below it on every frame and every ε row.
const IN_PLANE: f64 = 1.0 - 1e-9;

/// What the tilted slab's height adds over `K·ε/`[`IN_PLANE`], in
/// metres: four times the tilted frame's rounding. Its coordinates are
/// irrational and of order 1 m, so a certified enclosure of the caps'
/// gap falls short of the gap by a few of their ulps whatever ε is:
/// 3.0e-15 m, measured at ε = 1e-9, K = 1.1, where a billionth of `K·ε`
/// is 1.1e-18 m. On `xy` the caps are level and nothing is added.
const TILTED_ROUNDING: f64 = 1.2e-14;

fn rect(plane: SketchPlane<f64>, sx: f64, sy: f64) -> ValidatedProfile<f64> {
    Profile::new(
        plane,
        vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(sx, 0.0),
            Point2::new(sx, sy),
            Point2::new(0.0, sy),
        ])],
    )
    .validate(Tol::witness())
    .unwrap()
}

/// The rectangle's short side for long walls `f·K·ε` apart (module docs).
fn short_side(f: f64, tilt: &str, tol: Tol) -> f64 {
    let (eps, k) = (tol.eps(), tol.k());
    let sin_theta = match tilt {
        "y" => k / k.hypot(1.0),
        _ => 1.0,
    };
    f * k * eps / sin_theta
}

/// The sketch plane under `RK_PLANE`: `xy` (default) or `tilted` (the
/// frame `fillet_h6_cap_rim`'s tilted row uses), with what the slab's
/// height adds there for the frame's rounding.
fn plane_under_env() -> (SketchPlane<f64>, f64) {
    match std::env::var("RK_PLANE").as_deref() {
        Ok("tilted") => (
            sketch_from_axes(
                Point3::new(0.3, -0.2, 0.7),
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(-1.0, 1.0, 2.0),
                Tol::witness(),
            ),
            TILTED_ROUNDING,
        ),
        _ => (SketchPlane::xy(), 0.0),
    }
}

/// Prints the body at the run's K: `rect(2, `[`short_side`]`)` on the chosen
/// plane, extruded by `u·ε + n·K·ε` (`RK_TILT=x`, perpendicular to the
/// short chord) or `v·ε + n·K·ε` (`RK_TILT=y`, along it), each component
/// a billionth on its admitted side, and the tilted plane's height
/// [`TILTED_ROUNDING`] more (module docs).
#[test]
#[ignore]
fn print_rk_probe() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    println!("RKPROBE k={k}");
    let f: f64 = std::env::var("H6_ARM_FACTOR")
        .expect("H6_ARM_FACTOR")
        .parse()
        .expect("a float");
    let (plane, rounding) = plane_under_env();
    let place = plane.placement();
    let [u, v, n] = place.linear.cols();
    let tilt = std::env::var("RK_TILT").unwrap_or_else(|_| "x".to_string());
    let in_plane = match tilt.as_str() {
        "y" => v,
        _ => u,
    };
    let w = in_plane * (IN_PLANE * eps) + n * (k * eps / IN_PLANE + rounding);
    let short = short_side(f, &tilt, tol);
    match extrude(&rect(plane, 2.0, short), Extrusion::Vector(w), tol) {
        Ok(built) => {
            println!("RKPROBE extrude=Ok");
            let (conventional, pair, chart) = chart_counts(&built);
            println!("RKPROBE non_intersection_rims={conventional}");
            println!("RKPROBE pair_rims={pair}");
            println!("RKPROBE chart_rims={chart}");
            match validate_geometric(&built.body, tol) {
                Ok(()) => println!("RKPROBE tier3=Ok"),
                Err(errs) => {
                    println!("RKPROBE tier3=Err n={}", errs.len());
                    for e in &errs {
                        println!("RKPROBE tier3_error={e:?}");
                    }
                }
            }
        }
        Err(e) => {
            println!("RKPROBE extrude=Err {e:?}");
            if let sweep::ExtrudeError::NotFinished { findings } = &e {
                for f in findings.as_slice() {
                    println!("RKPROBE finding={}", finding_word(f));
                }
            }
        }
    }
}

/// A finish gate's finding as the rows read it: `neighbours_in_band`
/// for two neighbouring faces whose coincidence the merge scan left in
/// band, `inside_unknown` for two whose boundaries read in band with no
/// point known inside either face, `other` for anything else.
fn finding_word(f: &topo::ValidationError) -> &'static str {
    match f {
        topo::ValidationError::MergeUndecidedAtRest { refusal, .. } => match refusal.as_ref() {
            topo::MergeCoplanarError::Escalated {
                decision: topo::MergeDecision::NeighbourCoincidence,
                diag,
            } if geom_core::ladder::in_band(diag) => "neighbours_in_band",
            topo::MergeCoplanarError::PairInsideUnknown { diag, .. }
                if geom_core::ladder::in_band(diag) =>
            {
                "inside_unknown"
            }
            _ => "other",
        },
        _ => "other",
    }
}

fn at(k: &str, f: &str, tilt: &str, plane: &str) -> String {
    let exe = std::env::current_exe().expect("this test binary's own path");
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::print_rk_probe"),
        None => "print_rk_probe".to_string(),
    };
    let out = std::process::Command::new(&exe)
        .args([probe.as_str(), "--ignored", "--exact", "--nocapture"])
        .env("CAD_AMBIGUITY_K", k)
        .env("H6_ARM_FACTOR", f)
        .env("RK_TILT", tilt)
        .env("RK_PLANE", plane)
        .output()
        .expect("the re-exec runs");
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(
        text.contains(&format!("RKPROBE k={k}")),
        "K = {k} did not reach the child process:\n{text}",
    );
    eprintln!("--- K={k} f={f} tilt={tilt} plane={plane}\n{text}");
    text
}

fn assert_all_transverse_and_valid(text: &str, label: &str) {
    for needle in ["RKPROBE extrude=Ok", "RKPROBE non_intersection_rims=0"] {
        assert!(
            text.contains(needle),
            "{label}: expected {needle:?}:\n{text}"
        );
    }
    assert!(
        text.contains("RKPROBE tier3=Ok"),
        "{label}: the body must validate at rest:\n{text}"
    );
}

/// **Either side of `K* = √φ ≈ 1.272`, at the tightest admitted arm
/// and a comfortable one**: at `f = 1.002` a rim levered at its own
/// chord would read 0.814 at K = 1.1 and 1.033 at K = 1.3 (Smooth, then
/// in band); levered at the faces' extent every rim is transverse and
/// the body valid at rest.
#[test]
fn the_crossover_sits_where_the_algebra_says() {
    for k in ["1.1", "1.2", "1.25", "1.28", "1.3"] {
        assert_all_transverse_and_valid(&at(k, "1.002", "x", "xy"), k);
    }
    for k in ["1.1", "1.3"] {
        assert_all_transverse_and_valid(&at(k, "1.5", "x", "xy"), k);
    }
}

/// **The tilt along the short chord reaches no smooth rim at any K.**
/// With `w = (0, ε, K·ε)` the short walls' normal is exactly the sketch
/// x-axis (`sin θ = 1`, margin the short chord `f·K·ε/sin θ`, past `K·ε`
/// by the lean as well as the arm's own 0.2 %) and the LONG rims carry
/// the tilt against a 2 m arm. The long walls lean, so their gap is the
/// short chord times `sin θ`; the chord is wider here than across the
/// tilt to hold that gap at `f·K·ε` ([`short_side`]).
#[test]
fn the_tilt_along_the_short_chord_leaves_every_rim_transverse() {
    for k in ["1.1", "1.2", "1.3"] {
        assert_all_transverse_and_valid(&at(k, "1.002", "y", "xy"), k);
    }
}

/// **On a tilted sketch plane the same rows read the same**: every rim
/// transverse and the body valid at rest, as on `xy`, but for one probe
/// at the band's edge.
///
/// The tilt along the short chord at K = 1.1 leans each long wall off
/// its neighbour's plane by `K·ε` less a billionth (module docs), and
/// the tilted frame rounds that to within the band
/// (`[ε, 1.1·ε]`) at ε 1e-9 and 1e-12, and past it at 1e-6. The finish
/// gate reads two neighbouring faces one plane only when every point of
/// each stands within the band of the other's plane, and two only when a
/// point known on one stands past it. The walls are `K·ε` tall, so their
/// boundaries' points read in band and no point inside either wall can be
/// placed: the pair is unread. There the body is refused with exactly
/// that finding, and nothing else.
#[test]
fn a_tilted_sketch_plane_moves_nothing() {
    assert_all_transverse_and_valid(&at("1.1", "1.002", "x", "tilted"), "tilted K=1.1");
    assert_all_transverse_and_valid(&at("1.3", "1.002", "x", "tilted"), "tilted K=1.3");
    let text = at("1.1", "1.002", "y", "tilted");
    if Tol::witness().eps() >= 1e-6 {
        assert_all_transverse_and_valid(&text, "tilted y K=1.1");
    } else {
        let words: Vec<&str> = text
            .lines()
            .filter_map(|l| l.trim().strip_prefix("RKPROBE finding="))
            .collect();
        assert!(
            text.contains("RKPROBE extrude=Err NotFinished")
                && !words.is_empty()
                && words.iter().all(|&w| w == "inside_unknown"),
            "tilted y K=1.1: refused with no point known inside the walls and nothing else:\n{text}"
        );
    }
}
