//! **A thin slab's end face is read whole.** The body pin of
//! `present_plane`'s whole-face reading: the tight rim's slab
//! (`review_fillet_h6_r1_probes`), the rectangle `2 × f·Kε` extruded by
//! `(0.9ε, 0, h·Kε)`. Its two end faces are `f·Kε × h·Kε` parallelograms.
//! Every cell walked about one holds all four of its edges at every
//! depth (no edge is cleared from its reach past the band), so no
//! presentation of one, two or three edges reads it, and the embedding
//! question then halves it against a neighbour until the pair budget runs
//! out. Read whole, the slab is embedded wherever its caps stand past the
//! band.
//!
//! Every slab is placed as built, turned about a generic axis, a hundred
//! units out and at non-dyadic coordinates, and mirrored across a generic
//! plane, at `f64` and at `Interval`, and every one is a finished body
//! that reaches the question: the lean is `0.9ε`, under the extrude door's
//! obliquity band whatever the rounding. The first four are extruded in
//! place, except that a turned slab is the finished as-built slab turned
//! where the doors do not decide it extruded in the turned frame: at
//! height `Kε`, which rounds to either side of the band at the extrude
//! door, and at `Interval`, where the finish does not decide the sign of
//! its volume (the row
//! `a-turned-extrusion-one-band-thin-is-refused-orientation-undecided-at-interval`).
//!
//! **On the edge (`h = 1`)** the caps `1v1` and `2v1` stand exactly `Kε`
//! apart, and so does the long wall `3v1`'s far edge from the cap `1v1`
//! ([`stands_at_the_band`]). Placed off the origin the rounding puts that
//! distance on either side of the band, and the pair may refuse.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};
use topo::clearance::{Budgets, CellBudget, Embedding, EngineRefusal, embedded};
use topo::{AtRestBody, FaceKey, FinishedBody as _, Isometry, Reflection};

/// The pair budget the embedding question is asked at: the cavity door's
/// and the document door's (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
const MAX_CELL_PAIRS: usize = 65_536;

/// The slabs: `(f, h)`, the end face's width and the slab's height in
/// `Kε`. The witness's three widths at `h = 1`, and off that edge.
const SLABS: [(f64, f64); 5] = [
    (1.002, 1.0),
    (1.1, 1.0),
    (1.5, 1.0),
    (1.002, 1.01),
    (1.5, 1.1),
];

/// Each slab's lean along its length, in `ε`: past none of the extrude
/// door's bands in any placement.
const LEAN: f64 = 0.9;

/// Each slab's verdict at the default `ε` and `f64`, as measured. A pair
/// refused at `h = 1` stands at `Kε` itself, on the side of it the
/// placement's rounding left it (at `f64`, `6e-7·Kε` inside the band a
/// hundred units out, within `1e-8·Kε` of its edge turned or mirrored).
const AT_F64: [&str; 25] = [
    "(1.002, 1.0) as built: Embedded",
    "(1.002, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.002, 1.0) a hundred units out: Sliver 1v1/3v1",
    "(1.002, 1.0) at non-dyadic coordinates: Embedded",
    "(1.002, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.1, 1.0) as built: Embedded",
    "(1.1, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.1, 1.0) a hundred units out: Sliver 1v1/3v1",
    "(1.1, 1.0) at non-dyadic coordinates: Embedded",
    "(1.1, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.5, 1.0) as built: Embedded",
    "(1.5, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.5, 1.0) a hundred units out: Sliver 1v1/3v1",
    "(1.5, 1.0) at non-dyadic coordinates: Embedded",
    "(1.5, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.002, 1.01) as built: Embedded",
    "(1.002, 1.01) turned about a generic axis: Embedded",
    "(1.002, 1.01) a hundred units out: Embedded",
    "(1.002, 1.01) at non-dyadic coordinates: Embedded",
    "(1.002, 1.01) mirrored across a generic plane: Embedded",
    "(1.5, 1.1) as built: Embedded",
    "(1.5, 1.1) turned about a generic axis: Embedded",
    "(1.5, 1.1) a hundred units out: Embedded",
    "(1.5, 1.1) at non-dyadic coordinates: Embedded",
    "(1.5, 1.1) mirrored across a generic plane: Embedded",
];

/// The same at `Interval`, whose enclosures straddle the band's edge in
/// every placement but as built.
const AT_INTERVAL: [&str; 25] = [
    "(1.002, 1.0) as built: Embedded",
    "(1.002, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.002, 1.0) a hundred units out: BandGap 1v1/3v1",
    "(1.002, 1.0) at non-dyadic coordinates: BandGap 1v1/3v1",
    "(1.002, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.1, 1.0) as built: Embedded",
    "(1.1, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.1, 1.0) a hundred units out: BandGap 1v1/3v1",
    "(1.1, 1.0) at non-dyadic coordinates: BandGap 1v1/3v1",
    "(1.1, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.5, 1.0) as built: Embedded",
    "(1.5, 1.0) turned about a generic axis: BandGap 1v1/3v1",
    "(1.5, 1.0) a hundred units out: BandGap 1v1/3v1",
    "(1.5, 1.0) at non-dyadic coordinates: BandGap 1v1/3v1",
    "(1.5, 1.0) mirrored across a generic plane: BandGap 1v1/3v1",
    "(1.002, 1.01) as built: Embedded",
    "(1.002, 1.01) turned about a generic axis: Embedded",
    "(1.002, 1.01) a hundred units out: Embedded",
    "(1.002, 1.01) at non-dyadic coordinates: Embedded",
    "(1.002, 1.01) mirrored across a generic plane: Embedded",
    "(1.5, 1.1) as built: Embedded",
    "(1.5, 1.1) turned about a generic axis: Embedded",
    "(1.5, 1.1) a hundred units out: Embedded",
    "(1.5, 1.1) at non-dyadic coordinates: Embedded",
    "(1.5, 1.1) mirrored across a generic plane: Embedded",
];

/// A verdict as a word: its kind and the faces it names. Every kind is
/// spelled, so a new one does not compile until it has its word.
fn word(verdict: &Embedding) -> String {
    let refusal = match verdict {
        Embedding::Embedded => return "Embedded".to_owned(),
        Embedding::Crosses(crossing) => {
            let (a, b) = crossing.faces();
            return format!("Crosses {}", pair_word(a, b));
        }
        Embedding::Refused(refusal) => refusal,
    };
    let (kind, a, b) = match refusal {
        EngineRefusal::Sliver { a, b, .. } => ("Sliver", a, b),
        EngineRefusal::BandGap { a, b, .. } => ("BandGap", a, b),
        EngineRefusal::BracketBudget { a, b, .. } => ("BracketBudget", a, b),
        EngineRefusal::Budget { stop, a, b } => (
            match stop {
                CellBudget::Depth { .. } => "Depth",
                CellBudget::Pairs { .. } => "Pairs",
                CellBudget::Resolution => "Resolution",
                CellBudget::RunCuts { .. } => "RunCuts",
                CellBudget::RunFloor => "RunFloor",
                CellBudget::WitnessCells { .. } => "WitnessCells",
                CellBudget::WitnessFloor => "WitnessFloor",
            },
            a,
            b,
        ),
        EngineRefusal::PoisonEnclosure { a, b } => ("PoisonEnclosure", a, b),
        EngineRefusal::Uncertified { a, b, .. } => ("Uncertified", a, b),
        EngineRefusal::OpensWithinBand { a, b, .. } => ("OpensWithinBand", a, b),
        EngineRefusal::TurnContradicted { a, b, .. } => ("TurnContradicted", a, b),
        EngineRefusal::WitnessUnverified { a, b, .. } => ("WitnessUnverified", a, b),
        EngineRefusal::BoxDependent { a, b, .. } => ("BoxDependent", a, b),
        EngineRefusal::Unsupported { face, .. } => return format!("Unsupported {}", name(*face)),
        EngineRefusal::CollapsedChart { face, .. } => {
            return format!("CollapsedChart {}", name(*face));
        }
        EngineRefusal::EmptyScope { .. } => return "EmptyScope".to_owned(),
        EngineRefusal::MaterialUnread { .. } => return "MaterialUnread".to_owned(),
    };
    format!("{kind} {}", pair_word(*a, *b))
}

/// A face's key without its type's name.
fn name(face: FaceKey) -> String {
    let debug = format!("{face:?}");
    debug
        .trim_start_matches("FaceKey(")
        .trim_end_matches(')')
        .to_owned()
}

/// Two faces' keys as one word.
fn pair_word(a: FaceKey, b: FaceKey) -> String {
    format!("{}/{}", name(a), name(b))
}

/// One slab in one placement, and the verdict it reads as a word.
struct Reading {
    slab: (f64, f64),
    how: &'static str,
    verdict: String,
}

impl Reading {
    /// `slab placement: verdict`.
    fn row(&self) -> String {
        format!("{:?} {}: {}", self.slab, self.how, self.verdict)
    }
}

/// The question asked of `$faces` of a finished body, at the doors' budget.
macro_rules! asked {
    ($body:expr, $faces:expr) => {{
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budgets = Budgets {
            max_cell_pairs: MAX_CELL_PAIRS,
            ..Budgets::MIN_SEPARATION
        };
        word(&embedded(&$body.geometric(), $faces, band, budgets).verdict)
    }};
}

/// The pairs whose distance past the band is not read
/// ([`the_loose_pairs`]).
const LOOSE: [(&str, &str); 2] = [("1v1", "6v1"), ("2v1", "4v1")];

/// REVIEW (probe branch only): test-side mutants by env.
fn tmut(which: &str) -> bool {
    std::env::var("THIN_TMUT").is_ok_and(|v| v == which)
}

/// REVIEW: the pairs asked alone, a mutant's where one is set.
fn loose_asked() -> [(&'static str, &'static str); 2] {
    if tmut("loose_atband") {
        [("1v1", "5v1"), ("2v1", "6v1")]
    } else if tmut("loose_clear") {
        [("3v1", "5v1"), ("2v1", "4v1")]
    } else {
        LOOSE
    }
}

/// Each slab in each placement and mirrored, its verdict at `$t`, an `f64`
/// read into `$t` by `$c`; and for each mirrored on-edge slab the verdict
/// of each of [`LOOSE`] asked alone. A slab no door builds panics.
/// `$turn_after` turns every finished as-built slab in place of extruding
/// it turned, and not only those at the band's edge.
macro_rules! verdicts {
    ($t:ty, $c:expr, $turn_after:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let c = $c;
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let p3 = |x: f64, y: f64, z: f64| Point3::new(c(x), c(y), c(z));
        let axis = UnitVec3::new(v3(1.0, 2.0, 3.0), "a slab's placement", band).expect("an axis");
        let turn = RigidMotion::<$t>::rotation(axis, c(0.7)).expect("a turn");
        let shift = |v| RigidMotion::<$t>::translation(v).expect("a shift");
        let (eps, k) = (tol.eps(), tol.k());
        let slab = |(f, h): (f64, f64), how: &str, frame: RigidMotion<$t>| -> AtRestBody<$t> {
            let w = f * k * eps;
            let profile = Profile::new(
                SketchPlane::from_frame(frame),
                vec![ProfileLoop::polygon([
                    Point2::new(c(0.0), c(0.0)),
                    Point2::new(c(2.0), c(0.0)),
                    Point2::new(c(2.0), c(w)),
                    Point2::new(c(0.0), c(w)),
                ])],
            )
            .validate(tol)
            .expect("the rectangle validates");
            let along = frame.transform_vec(v3(LEAN * eps, 0.0, h * k * eps));
            let built = extrude(&profile, Extrusion::Vector(along), tol)
                .unwrap_or_else(|e| panic!("({f}, {h}) {how}: the slab extrudes: {e:?}"));
            topo::test_support::finished("the slab", built.body, tol)
        };
        let reflection =
            Reflection::across(p3(0.1, -0.2, 0.3), v3(1.0, 2.0, 3.0), tol).expect("a mirror");
        let mut out = Vec::new();
        let mut loose = Vec::new();
        for fh in SLABS {
            let as_built = slab(fh, "as built", RigidMotion::identity());
            let turned = if $turn_after || stands_at_the_band(fh.1) {
                as_built
                    .moved_by(&Isometry::Proper(turn), tol)
                    .expect("a turn keeps it finished")
            } else {
                slab(fh, TURNED, turn)
            };
            let far = slab(fh, FAR, shift(v3(100.0, -100.0, 100.0)));
            let off_grid = slab(fh, OFF_GRID, shift(v3(1.0 / 3.0, 0.13, -0.7)));
            let mirrored = as_built
                .mirrored(&reflection, tol)
                .expect("a mirror keeps it finished");
            if stands_at_the_band(fh.1) {
                for (a, b) in loose_asked() {
                    let faces = mirrored
                        .faces()
                        .map(|(key, _)| key)
                        .filter(|&key| [a, b].contains(&name(key).as_str()))
                        .collect();
                    loose.push((format!("{fh:?} {a}/{b}"), asked!(mirrored, faces)));
                }
            }
            for (how, body) in [
                (AS_BUILT, as_built),
                (TURNED, turned),
                (FAR, far),
                (OFF_GRID, off_grid),
                (MIRRORED, mirrored),
            ] {
                if tmut("drop_pose") && how == FAR && fh == (1.1, 1.0) {
                    continue;
                }
                let faces = body.faces().map(|(key, _)| key).collect();
                out.push(Reading {
                    slab: fh,
                    how,
                    verdict: asked!(body, faces),
                });
            }
        }
        (out, loose)
    }};
}

/// The placements, by name.
const AS_BUILT: &str = "as built";
const TURNED: &str = "turned about a generic axis";
const FAR: &str = "a hundred units out";
const OFF_GRID: &str = "at non-dyadic coordinates";
const MIRRORED: &str = "mirrored across a generic plane";

/// **Whether a slab of height `h·Kε` stands at the band's edge**, to two
/// ulps of `Kε`. In closed form: the long wall's far edge runs at height
/// `h·Kε` over `x` in `[0.9ε, 2 + 0.9ε]`, with its feet for `x ≤ 2` on the
/// cap's own edge, so it stands exactly `h·Kε` from the cap, as the caps
/// do from each other.
fn stands_at_the_band(h: f64) -> bool {
    let tol = Tol::witness();
    let edge = tol.k() * tol.eps();
    (h * tol.k() * tol.eps() - edge).abs() <= 2.0 * f64::EPSILON * edge
}

/// A verdict a slab of height `h·Kε` may read in any placement at any `ε`
/// row: embedded, or, at the band's edge ([`stands_at_the_band`]), a
/// refusal of a pair whose distance is `Kε` itself: the caps `1v1`/`2v1`,
/// or the wall `3v1` against the cap `1v1`. `[topology.tiers]` asks for
/// more than the band, so there the rounding of the placement decides
/// which side is read, and either is right.
fn a_verdict_the_slab_may_read(h: f64, verdict: &str) -> bool {
    verdict == "Embedded"
        || ((stands_at_the_band(h) || tmut("widen"))
            && !verdict.starts_with("Crosses")
            && (verdict.ends_with(" 1v1/2v1") || verdict.ends_with(" 1v1/3v1")))
}

/// The default `ε` row's tolerance, at which the verdicts were measured.
fn at_the_default_eps() -> bool {
    Tol::witness().eps() == geom_core::tolerance::DEFAULT_EPS
}

/// The readings against what each slab may read at every `ε` row, and
/// against `measured` at the default one.
fn hold(got: &[Reading], measured: &[&str]) {
    assert_eq!(got.len(), 5 * SLABS.len(), "each slab in each placement");
    for reading in got.iter().filter(|r| r.how == AS_BUILT) {
        assert_eq!(
            reading.verdict,
            "Embedded",
            "the as-built slab reads whole: {}",
            reading.row()
        );
    }
    let refused: Vec<String> = got
        .iter()
        .filter(|r| !a_verdict_the_slab_may_read(r.slab.1, &r.verdict))
        .map(Reading::row)
        .collect();
    assert!(
        refused.is_empty(),
        "verdicts the slab may not read: {refused:#?}"
    );
    if at_the_default_eps() {
        let rows: Vec<String> = got.iter().map(Reading::row).collect();
        assert_eq!(rows, measured, "each slab's verdict at the default eps");
    }
}

/// **A thin slab whose end faces are no wider than twice the band reads
/// them whole**, at `f64`: at every `ε` row the as-built slab is embedded
/// and every other verdict is one [`a_verdict_the_slab_may_read`] admits;
/// at the default row every verdict is the measured one. Red where a cell
/// holding a convex face whole is read by no presentation, where only a
/// face no wider than the band is read whole (the as-built `(1.002, 1.0)`,
/// its end a hair wider): the lower guard of `present_plane`'s factor 2;
/// and where a wall's far edge is read nearer the cap than it stands.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose() {
    let (got, loose) = verdicts!(f64, |x: f64| x, false);
    hold(&got, &AT_F64);
    the_loose_pairs(&loose);
}

/// The same at `Interval`.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose_at_interval() {
    let (got, loose) = verdicts!(Interval, Interval::from_f64, true);
    hold(&got, &AT_INTERVAL);
    the_loose_pairs(&loose);
}

/// **Two pairs a loose bound refuses.** An end wall's far edge whose feet
/// fall `0.9ε` outside the cap stands `√(K² + 0.81)·ε` from it, `1.00404·Kε`
/// at `K = 10`, past the band. In the mirrored slab the pair refuses all
/// the same: nothing certifies where a moved body's trim lies, so no
/// reading places the edge's feet outside the cap (the row
/// `placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`).
/// **Red here with `Embedded` is the bound tightened: re-pin it so.**
/// Each asked verdict comes with the pair it asked.
fn the_loose_pairs(got: &[(String, String)]) {
    assert_eq!(got.len(), 6, "two pairs of each slab at the band's edge");
    for (asked, verdict) in got {
        let pair = asked.rsplit(' ').next().expect("a pair");
        assert!(
            verdict.ends_with(&format!(" {pair}")) && !verdict.starts_with("Crosses"),
            "{asked}, a pair a loose bound refuses, reads {verdict}"
        );
    }
}

/// **The admission is the closed form's edge alone**: a refusal the slab
/// may read at `h = 1` is one it may not read a hundredth of the band off
/// it, and no height admits a refusal naming an end face or a crossing.
#[test]
fn a_refusal_is_admitted_only_at_the_bands_edge() {
    for (_, h) in SLABS {
        for verdict in ["BandGap 1v1/3v1", "Sliver 1v1/3v1", "Pairs 1v1/2v1"] {
            assert_eq!(
                a_verdict_the_slab_may_read(h, verdict),
                h == 1.0,
                "{verdict} at h = {h}"
            );
        }
        for verdict in ["Pairs 1v1/6v1", "BandGap 4v1/5v1", "Crosses 1v1/3v1"] {
            assert!(
                !a_verdict_the_slab_may_read(h, verdict),
                "{verdict} at h = {h}"
            );
        }
    }
}
