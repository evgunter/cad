//! The five scenarios PERF-PLAN §5 names, and a loft with rational walls.
//!
//! # What this lane is for
//!
//! PERF-PLAN §2.3 gates every micro-optimization on a measurement that
//! did not exist, which made the gate a deadlock rather than a
//! deferral. These benchmarks (the washer and the torus are each
//! tessellated at two chordal tolerances, so five scenarios are eight
//! rows, and the lens loft's two rows beside them) are the first
//! per-kernel wall-clock numbers this repository has had.
//!
//! **Reporting, never gating** — `memories/perf-measurement-lane.md`.
//! No CI row fails on a millisecond here. The lane's product is the
//! append-only history under `docs/perf-data/criterion/`, and a
//! regression is read off the trend.
//!
//! # Read the noise floor before believing a delta
//!
//! Criterion's per-run confidence interval is a within-run statistic and
//! it UNDERSTATES what a comparison across two runs can resolve. Three
//! consecutive runs on a quiet 4-core box (2026-08-27) spread as follows,
//! against within-run intervals of ±2-3%:
//!
//! | row | run 1 | run 2 | run 3 | spread |
//! |---|---|---|---|---|
//! | `tessellate/washer/1e-4` | 10.33 ms | 10.75 ms | 9.68 ms | ~5% |
//! | `tessellate/washer/1e-6` | 614 ms | 643 ms | 680 ms | ~5% |
//! | `validate/tier23_washer` | 20.5 µs | 24.3 µs | 21.7 µs | ~9% |
//! | `mass_props/washer` | 1.59 µs | 1.52 µs | 1.49 µs | ~3% |
//!
//! (Those two rows were taken before the face walk had a thread count;
//! they are the bare ids, which is why the bare ids are still the
//! one-thread rows. The `/t4` twins have no such history yet.)
//! | `build/extrude` | 18.5 µs | 20.1 µs | 17.5 µs | ~7% |
//! | `boolean/two_bricks` | 127 µs | 132 µs | 121 µs | ~4% |
//!
//! A hosted 2-vCPU runner has a fatter tail than that box does. Treat a
//! move under ~10% as noise unless several consecutive entries agree,
//! which is the same instruction `docs/perf-data/rebuild-latency/`
//! carries and for the same reason.
//!
//! **THE `tessellate/*` ROWS ARE READINGS AT A THREAD COUNT, and
//! the table above is a serial one.** `mesh::tessellate`'s per-face
//! dispatch is D9 idiom 1 — an indexed parallel map over the face arena
//! — so those rows now scale with the box, and a sample taken at one
//! thread count does not compare with one taken at another. The count
//! is not in the row ids (`scripts/criterion-emit.py`'s roster is a
//! fixed list, and an id that moved with the runner's size would read
//! as a renamed benchmark): it is in the environment block, as
//! `rayon_num_threads` with `nproc` as its default, and
//! [`tessellation`] prints it at the top of the run so a raw log says
//! it too. The `kernel/*` rows are unaffected — nothing under them is
//! parallel.
//!
//! # Why these scenarios
//!
//! Each row is a cost center PERF-PLAN §1.3 ranks, sited where the plan
//! says the cost is:
//!
//! * `tessellate/washer/*` — the CDT insertion path (finding 7b), and
//!   the row a `spade` bulk-load adoption (§2.1) would have to move.
//!   Two tolerances because the finding is about the QUADRATIC: the
//!   1e-4 -> 1e-6 ratio is the shape, not either number alone.
//! * `tessellate/torus/*` — the doubly-curved chart, whose grid is
//!   sized by `mesh::sizing::torus_grid_steps` from a two-direction
//!   chord bound: the row that moves when that bound's constant moves.
//!   The body is the tour's `hollowring` outer wall and 1e-4 is the
//!   viewer's δ, so the row is the ring document's own tessellation
//!   cost; 1e-3 gives the 1/δ shape.
//! * `tessellate/lens_loft/*` — a wall whose section holds an arc, so its
//!   mesh is sized and certified from the rational bound
//!   (`geom_brep::patch_bound::chart_sups`), which is most of what it
//!   costs. `first` meshes a loft no iteration has met, `again` one that
//!   has been meshed: the two rows are what a person waits after an edit
//!   that changes the walls and after one that does not.
//! * `validate/tier23_washer` — the commit lane's validation ladder on a
//!   revolved body (findings 4, 5, 16).
//! * `mass_props/washer` and `validate/tier23_washer`, each with a
//!   `/t4` twin — per-face flux quadrature, §2.2's canonical
//!   idiom-1-then-idiom-2 target, now built: `topo::props` decides
//!   faces in an indexed parallel map and folds the slots in arena
//!   order. The bare id is the ONE-THREAD row, which is the serial walk
//!   these two columns have always measured, so the history continues
//!   on it; `/t4` is a new column. The washer's faces are all closed
//!   forms, so the pair does not measure a speed-up — it measures the
//!   PRICE of the shape on a body that cannot use it: the per-face
//!   detached frame, the slot vector and rayon's own dispatch, against
//!   a walk whose whole cost is microseconds. That is the row a
//!   regression would show up in first, which is why both thread counts
//!   are here rather than one.
//! * `build/extrude` — Euler-op surgery through the sweep front door
//!   (finding 9's kill-direction arena scans).
//! * `boolean/two_bricks` — the boolean commit path: join (finding 13),
//!   `graft_solid` (14), the double tier-1 gate (4), `StableName`
//!   nesting (15).
//!
//! Authored through `pncad::prelude` alone, as a library consumer would:
//! a scenario that cannot be written that way is a finding about the
//! library (`memories/demo-purpose.md`), not a licence to reach past it.
//!
//! # The wall-clock budget
//!
//! The per-group sample counts below are set deliberately low rather
//! than left at criterion's default of 100, and the reason is the noise
//! floor above rather than parsimony: extra samples narrow a WITHIN-run
//! interval that the cross-run spread swamps anyway, so past a handful
//! they buy resolution the trend cannot use, with Actions minutes, every
//! night. One row dominates the budget — the 1e-6 tessellation, which is
//! sub-second an iteration while everything else is microseconds — so
//! `tessellate` carries its own sample count.

use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use pncad::prelude::*;
use pncad::tolerance::Tol;
use std::hint::black_box;
use std::time::Duration;

/// The run's tolerance; a run whose environment sets one the kernel
/// refuses stops here, timing nothing.
fn run_tol() -> Tol {
    Tol::try_witness().unwrap_or_else(|e| {
        eprintln!("{e}");
        std::process::exit(1)
    })
}

/// An axis-aligned rectangle, authored through the PATHS lattice.
fn rect(x: (f64, f64), y: (f64, f64)) -> ClosedLoop<f64> {
    start(p2(x.0, y.0))
        .line_to(p2(x.1, y.0), run_tol())
        .and_then(|t| t.line_to(p2(x.1, y.1), run_tol()))
        .and_then(|t| t.line_to(p2(x.0, y.1), run_tol()))
        .and_then(|t| t.line_to(Start, run_tol()))
        .expect("the rectangle authors")
}

/// The washer: rectangle [1,2]x[0,1] revolved fully — genus 1, slit
/// annuli and full-2π cylinder walls. The tessellation suite's own
/// standard body, so the row is comparable with what that suite reports.
fn washer() -> pncad::topo::AtRestBody<f64> {
    let profile = validated(
        SketchPlane::<f64>::xy(),
        vec![rect((1.0, 2.0), (0.0, 1.0)).into()],
        run_tol(),
    )
    .expect("the washer profile validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        Revolution::Full,
        run_tol(),
    )
    .expect("the washer revolves")
    .body
}

/// An axis-aligned box [x0,x1]x[y0,y1]x[z0,z1], built by extrusion.
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Body<f64> {
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3::<f64>(0.0, 0.0, z.0)));
    let profile =
        validated(plane, vec![rect(x, y).into()], run_tol()).expect("the slab profile validates");
    extrude(
        &profile,
        Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along),
        run_tol(),
    )
    .expect("the slab extrudes")
    .body
    .into_body()
}

/// A solid torus: the tour's `hollowring` outer wall (R = 0.30 m,
/// r = 0.07 m) as one revolved circle — the doubly-curved chart, sized
/// by `mesh::sizing::torus_grid_steps`, whose cost is the torus rows'
/// subject. 1e-4 is the viewer's δ = 0.1 mm.
fn torus() -> pncad::topo::AtRestBody<f64> {
    let circle = pncad::profile::circle(p2(0.30, 0.0), 0.07, run_tol())
        .expect("a positive section radius")
        .into();
    let profile = validated(SketchPlane::<f64>::xy(), vec![circle], run_tol())
        .expect("the torus profile validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: p2(0.0, 0.0),
            dir: v2(0.0, 1.0),
        },
        Revolution::Full,
        run_tol(),
    )
    .expect("the torus revolves")
    .body
}

/// A lens (two arcs) lofted through nine stations at degree 3, widest at
/// its middle, where it is `width` across: two rational walls of six knot
/// spans each. A leaf blade, or any swept section with a rounded side.
fn lens_loft(width: f64) -> pncad::topo::AtRestBody<f64> {
    let tol = Tol::witness();
    let section = |half: f64| -> Vec<ProfileLoop<f64>> {
        let arc = |q: f64, p: Point2<f64>| Via { q: p2(0.0, q), p };
        let ridge = Open
            .at(p2(half, 0.0))
            .arc_to(arc(0.03, p2(-half, 0.0)), tol)
            .expect("the ridge arc");
        let keel = Via {
            q: p2(0.0, -0.02),
            p: Start,
        };
        vec![ridge.arc_to(keel, tol).expect("the keel arc").into()]
    };
    let (sections, places): (Vec<_>, Vec<_>) = (0..9)
        .map(|k| {
            let s = f64::from(k) / 8.0;
            let half = 0.5 * (0.1 + 4.0 * (width - 0.1) * s * (1.0 - s));
            let frame = RigidMotion::axes_xy(p3(0.0, 0.0, 1.25 * s));
            (section(half), SketchPlane::from_frame(frame))
        })
        .unzip();
    loft_body::<f64>(
        &sections,
        &places,
        &pncad::sweep::LoftMatch::InOrder,
        3,
        tol,
    )
    .expect("the lens lofts")
    .body
}

/// The tessellation rows. Own group, own sample count: at ~0.7 s an
/// iteration the washer's 1e-6 row is most of the lane's wall clock,
/// and criterion warns rather than overrunning if the budget is short.
fn tessellation(c: &mut Criterion) {
    // The thread count these rows were taken at — in the run's own
    // log, and in a file beside criterion's own output so the committed
    // sample carries it too (the module docs say why it is not in the
    // ids). `rayon`'s global pool is what `mesh::tessellate` runs its
    // per-face map on, and asking it is the EFFECTIVE count:
    // `RAYON_NUM_THREADS` is a request, an unset variable is a number
    // too, and neither is what a reader of the history needs.
    //
    // The path is criterion's own output directory, derived the way
    // criterion derives it, so `scripts/criterion-emit.py` finds it
    // under the `--criterion-dir` it is already given and no workflow
    // has to learn a second path.
    let threads = rayon::current_num_threads();
    println!("# tessellate/* rows taken at {threads} rayon threads");
    let home = std::env::var("CRITERION_HOME").unwrap_or_else(|_| "target/criterion".into());
    let _ = std::fs::create_dir_all(&home);
    let _ = std::fs::write(
        std::path::Path::new(&home).join("rayon-threads"),
        format!("{threads}\n"),
    );
    let body = washer();
    let mut group = c.benchmark_group("tessellate");
    group.sample_size(10).warm_up_time(Duration::from_secs(1));
    for (delta, measure) in [(1e-4_f64, 3), (1e-6_f64, 9)] {
        group.measurement_time(Duration::from_secs(measure));
        group.bench_function(format!("washer/{delta:e}"), |b| {
            b.iter(|| {
                tessellate(black_box(&body), black_box(delta), run_tol())
                    .expect("the washer tessellates")
            });
        });
    }
    let body = torus();
    for (delta, measure) in [(1e-3_f64, 3), (1e-4_f64, 9)] {
        group.measurement_time(Duration::from_secs(measure));
        group.bench_function(format!("torus/{delta:e}"), |b| {
            b.iter(|| {
                tessellate(black_box(&body), black_box(delta), run_tol())
                    .expect("the torus tessellates")
            });
        });
    }
    group.measurement_time(Duration::from_secs(3));
    let mesh = |body: &pncad::topo::AtRestBody<f64>| {
        tessellate(black_box(body), black_box(1e-3), Tol::witness()).expect("the lens tessellates")
    };
    // A bound is held under its wall's numbers, so a first tessellation is
    // of a loft whose numbers no iteration has had: each a nanometre wider.
    let mut width = 0.17;
    let mut unmet = || {
        width += 1e-9;
        lens_loft(width)
    };
    group.bench_function("lens_loft/first", |b| {
        b.iter_batched_ref(&mut unmet, |body| mesh(body), BatchSize::PerIteration);
    });
    let body = lens_loft(0.17);
    mesh(&body);
    group.bench_function("lens_loft/again", |b| b.iter(|| mesh(&body)));
    group.finish();
}

/// The four sub-millisecond rows: validation, mass properties, one
/// Euler-op build, one boolean. Cheap enough to afford real samples.
fn kernel_ops(c: &mut Criterion) {
    let body = washer();
    let base = slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.0));
    // Strictly interior in x and y, poking out of the base's top: the two
    // genuinely interpenetrate and NO pair of faces is coincident, so this
    // is the plain seamed path rather than a declared-contact union.
    let post = slab((0.5, 1.5), (0.5, 1.5), (0.5, 2.0));
    // The boolean's operands, finished once outside the timed loop.
    let finished = |body| {
        pncad::topo::finish(pncad::topo::Built::of(body), run_tol())
            .expect("a brick is a finished body")
    };
    let (base, post) = (finished(base), finished(post));

    let mut group = c.benchmark_group("kernel");
    group
        .sample_size(50)
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_millis(1500));

    // Tier 2 + tier 3: `validate_geometric` runs the structural tiers
    // first (`validate_closed`), then the geometric ones.
    //
    // Both rows are taken at ONE and FOUR threads. The pool is explicit
    // rather than `RAYON_NUM_THREADS`, which configures the global pool
    // once per process and so cannot vary between two rows of one
    // binary; `ThreadPool::install` runs the row on that pool, which is
    // also the pool the walk's own map then uses.
    //
    // THE ONE-THREAD ROW KEEPS THE ORIGINAL ID, and that is not a
    // cosmetic choice: `docs/perf-data/criterion/` is an append-only
    // history keyed on the row id, and `scripts/criterion-emit.py`
    // refuses a run whose rows do not match its roster exactly. A
    // one-thread map IS the serial walk these rows have always
    // measured, so it continues that column; the four-thread row is a
    // NEW column and is rostered as one, in the same diff.
    // The pool rule has one home for the kernel's own suites,
    // `crates/sweep/tests/common::on_pool`; this root is a separate
    // cargo root and cannot reach it, so the two lines are here.
    for threads in [1usize, 4] {
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("the pool builds");
        let id = |row: &str| {
            if threads == 1 {
                row.to_string()
            } else {
                format!("{row}/t{threads}")
            }
        };
        group.bench_function(id("validate/tier23_washer"), |b| {
            b.iter(|| {
                pool.install(|| {
                    validate_geometric(black_box(&body), run_tol()).expect("the washer certifies")
                })
            });
        });
        // The door measures a finished body: the washer as the revolve
        // finished it.
        let at_rest = body.clone();
        // The series is timed at the resolution it was taken at: 1.024 µm
        // of mean boundary displacement, 1024·ε at the witness ε, within
        // 2^16 readings of the washer's surface.
        let resolution =
            pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.024e-6))
                .within(pncad::topo::Budget::readings(65536.0));
        group.bench_function(id("mass_props/washer"), |b| {
            b.iter(|| {
                pool.install(|| {
                    mass_properties(black_box(&at_rest), run_tol(), resolution)
                        .expect("mass properties")
                })
            });
        });
    }
    // The BUILD, not a rebuild of a cached body: profile authoring plus
    // the extrusion's Euler-op sequence, which is what finding 9 is about.
    group.bench_function("build/extrude", |b| {
        b.iter(|| black_box(slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.0))));
    });
    group.bench_function("boolean/two_bricks", |b| {
        b.iter(|| union(black_box(&base), black_box(&post), run_tol()).expect("the union"));
    });
    group.finish();
}

criterion_group!(kernel, tessellation, kernel_ops);
criterion_main!(kernel);
