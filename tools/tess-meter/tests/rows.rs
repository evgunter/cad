//! The rows, end to end: a real body tessellated with the meter armed,
//! turned into the rows a sweep writes.
//!
//! What is checked is what this crate is responsible for — that EVERY
//! face gets a row (the question "which face IS the scene's cost" is
//! unanswerable if only the Hessian-sized lane reports), that the rows
//! account for every triangle in the mesh, and that the sizing columns
//! belong to the Hessian-sized lane and to no other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::SurfaceKind;
use geom_core::Tol;
use mesh::budget::{self, FaceMeasure, Mode};
// The `loft_prism` corpus body (#212): squares at z = 0 and 2, the
// non-affine trapezoid at z = 1, v-degree 2 — NURBS walls and planar
// caps in one body, which is the mix the row rules are about. It is
// `sweep::test_support`'s, shared with the mesher's golden and budget
// rows that meter the same solid.
use sweep::test_support::loft_prism;
use tess_meter::{Bound, FaceName, FaceNames, Sizing, best_split_cells, divisions, face_rows};
use test_utils::vacuity::Exposure;

#[test]
fn every_face_gets_a_row_and_only_nurbs_faces_get_sizing() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        6e-3,
        tol,
    )
    .expect("tessellates");
    let measures = budget::take();
    let rows = face_rows(6e-3, &body, &mesh, &measures, None);

    assert_eq!(
        rows.len(),
        body.faces().count(),
        "one row per face, planar caps included"
    );
    assert_eq!(
        rows.iter().map(|r| r.triangles).sum::<usize>(),
        mesh.patches
            .iter()
            .map(|p| p.triangles.len())
            .sum::<usize>(),
        "the rows account for every triangle in the mesh"
    );
    // THE FIXTURE'S PREMISE, asserted rather than assumed: this loft is
    // planar caps and spline walls and nothing else. It is what makes
    // the single assertion below cover both directions at once — on a
    // body carrying an `approx` face, which the sized lane also takes,
    // `chart == Nurbs` stops being the right right-hand side, and this
    // is the line that says so first rather than the one below saying
    // it as a sizing failure.
    let mut charts: Vec<&str> = rows.iter().map(|r| r.chart.name()).collect();
    charts.sort_unstable();
    charts.dedup();
    assert_eq!(
        charts,
        ["nurbs", "plane"],
        "the loft_prism corpus body is planar caps and spline walls"
    );
    for r in &rows {
        // ONE proposition, spelled once. `Sizing` has two states and
        // this body has two charts, so `columns().is_some()`,
        // `!matches!(r.sizing, Sizing::OffLane)`, `chart == Nurbs` and
        // `chart != Plane` are all the same claim here; a second
        // spelling of it would read as a second check and be neither.
        assert_eq!(
            r.sizing.columns().is_some(),
            r.chart == SurfaceKind::Nurbs,
            "face {}: chart {} took {:?} — sizing columns belong to the \
             Hessian-sized lane and to no other",
            r.face,
            r.chart.name(),
            r.sizing
        );
    }

    let walls: Vec<_> = rows.iter().filter_map(|r| r.sizing.columns()).collect();
    assert!(!walls.is_empty(), "the loft's walls are NURBS faces");
    for n in &walls {
        assert!(n.grid_cells > 0.0 && n.span_opt_cells > 0.0, "{n:?}");
        // (Positivity is about the PARTS. The composition they are
        // parts of — the split derivation at the call's own sizing
        // target — is asserted in
        // `the_reported_cells_are_the_split_derivation_at_the_calls_sizing_target`.)
        //
        // (No ordering assertion between `span_opt_cells` and either
        // cell count. Both candidates are vacuous HERE, for one
        // mechanism: `best_split_cells` seeds its running minimum with
        // the lane's own steps, so an inequality against the schedule
        // those steps produced holds by construction of the loop, not
        // by anything about the answer. `opt_cells <= patch_cells` is
        // vacuous for every body; `span_opt_cells <= grid_cells`
        // separates from its seed only when a face has more than one
        // knot-span cell, so that the BAND takes a max the per-cell
        // ideal does not — and every NURBS face of this fixture has
        // `cells = 1`. Multi-cell faces are not rare (56 of the
        // committed tour baseline's 64 NURBS rows), but a fixture
        // built from one would buy a guard rather than a detector:
        // over those 56 the ratio `span_opt_cells / grid_cells` runs
        // 0.16 to 0.73, and the one mechanism that could invert it is
        // the per-cell `ceil` named just below.)
        //
        // (THE 56, THE 64 AND THAT RANGE ARE A READING OF THE COMMITTED
        // BASELINE, NOT OF THIS FIXTURE, AND NOTHING RE-TAKES THEM.
        // `docs/tess-budget-data/` is re-cut deliberately, by
        // `scripts/tess_budget_sweep.sh`, and every re-cut moves these
        // three — a scene added to the tour changes them without
        // touching this file, and no run compares them against anything.
        // They are here to say why the missing assertion is a judgement
        // about REACH rather than an oversight, and that argument holds
        // at any distribution in which multi-cell faces are common. A
        // reader who needs the current figures reads the baseline, which
        // carries its own `# tess-budget-cut:` line naming the tree it
        // came from; that stamp is the guard on the reading's age, and
        // it is a guard this comment does not have.)
        //
        // (No `grid_cells <= patch_cells` assertion either: the
        // per-cell schedule pays a `ceil` per cell, and a face with
        // many near-empty cells can honestly cost a few cells MORE
        // than the whole-patch grid — #547 measured exactly that on
        // the swept blades, span 0.9x.)
        // **A PLANAR face certifies exactly zero.** `mesh::budget`'s
        // `worst_cert` names two readings of a `0.0` — a genuinely
        // tight face, and one that certified nothing — and names the
        // caller's own `tessellate` result as the discriminant, which
        // this fixture took above. Since the C9 ring became a newtype
        // over the backend it pads only where an operation is inexact,
        // so a plane's second-derivative bound is exactly `0` where it
        // used to be subnormal-positive, and its certificate with it.
        assert!(
            n.worst_cert.is_finite() && n.worst_cert >= 0.0,
            "the face's worst certificate is recorded: {n:?}"
        );
        // What a bug can still break, which the strict `> 0.0` above
        // was standing in for: a CURVED face certifying exactly zero
        // is a bound nothing computed, not a tight one.
        assert!(
            n.worst_cert > 0.0 || (n.muu == 0.0 && n.muv == 0.0 && n.mvv == 0.0),
            "a face whose second-derivative bound is nonzero certified EXACTLY zero, \
             so its certificate is one nothing computed rather than a tight face: {n:?}"
        );
        assert!(
            n.worst_dev.is_nan() && n.dev_samples == 0,
            "Mode::Sizing does not resample: {n:?}"
        );
    }
}

/// An OFF-LANE face still gets a row, and its row is the empty-tailed
/// shape — a zero in a sizing column would read as a measured zero.
///
/// The width check runs over both shapes because both are here: this
/// fixture's caps are planar and its walls are splines, so one call
/// produces one of each.
#[test]
fn an_off_lane_face_gets_an_empty_tailed_row() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        6e-3,
        tol,
    )
    .expect("tessellates");
    let measures = budget::take();
    let rows = face_rows(6e-3, &body, &mesh, &measures, None);
    assert_eq!(rows.len(), body.faces().count());

    let caps: Vec<_> = rows
        .iter()
        .filter(|r| r.chart == SurfaceKind::Plane)
        .collect();
    assert!(!caps.is_empty(), "the loft's caps are planar faces");
    let cols = tess_meter::CSV_HEADER.split(',').count();
    for r in &caps {
        assert!(matches!(r.sizing, Sizing::OffLane), "{:?}", r.sizing);
        let head = head_columns();
        assert_eq!(
            r.csv_row("s/b").split(',').skip(head).collect::<Vec<_>>(),
            vec![""; cols - head],
            "an off-lane row's sizing columns are empty, not zero"
        );
    }
    for r in &rows {
        assert_eq!(r.csv_row("s/b").split(',').count(), cols);
    }
}

/// How many columns every row fills whatever its lane: through
/// `triangles`, the last head column. Derived from the header rather
/// than counted by hand, so a head column added there cannot silently
/// shorten the tail this file checks is empty.
fn head_columns() -> usize {
    tess_meter::CSV_HEADER
        .split(',')
        .take_while(|c| *c != "triangles")
        .count()
        + 1
}

/// **A face measured TWICE is a refusal too** — the other half of the
/// same discard, one line up: building the lookup `collect`s into a
/// map, and a map drops a collision, so two readings of one face
/// become whichever one iteration order handed over last.
#[test]
#[should_panic(expected = "distinct faces: a face measured twice")]
fn a_face_measured_twice_refuses() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        6e-3,
        tol,
    )
    .expect("tessellates");
    let mut measures = budget::take();
    measures.push(measures[0].clone());
    let _ = face_rows(6e-3, &body, &mesh, &measures, None);
}

/// **A sized-lane face no measurement covers is a REFUSAL, not an
/// empty-tailed row** — the distinction the empty tail cannot carry.
///
/// The same body and the same mesh as the row above, minus the
/// arming. Every column of the tail would be empty, which is exactly
/// what a planar cap writes, so the CSV would report the loft's four
/// spline walls as faces the Hessian-sized lane never touched — the
/// budget's whole subject, accounted at zero, with nothing anywhere
/// saying a measurement was missing.
///
/// **What makes it reachable is not the build.** `mesh::budget`'s
/// `arm` and `take` exist only under the `budget` feature — the
/// featureless half of that module exports neither — so a tree built
/// without it cannot reach this state through them, and this test
/// could not compile there. The reachable shape is an ARMED run whose
/// measurements are not THIS tessellation's: `take` disarms as it
/// drains, so a slice held across a second `tessellate`, or taken for
/// another body or another δ, misses faces this mesh has. This fixture
/// constructs the degenerate end of that — no measurements at all,
/// which is also what a caller who simply never armed hands over.
#[test]
#[should_panic(expected = "the Hessian-sized lane's, and no measurement covers it")]
fn a_sized_lane_face_with_no_measurement_refuses() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        6e-3,
        tol,
    )
    .expect("tessellates");
    let _ = face_rows(6e-3, &body, &mesh, &[], None);
}

/// The chordal tolerance every row in this file is measured at.
const ROW_DELTA: f64 = 6e-3;

/// The lattice budget the NURBS lane sizes against at chordal tolerance
/// `delta` — `mesh::nurbs_cert::lattice_budget`, the lane's
/// `LATTICE_SHARE` of δ, which is a kernel rule and not a meter one.
///
/// **This is the independent handle the composition assertion below
/// rests on.** It restates the kernel's rule rather than reading
/// `FaceMeasure::delta_s`, so the recomposition's tolerance comes from
/// the tolerance THIS FILE asked for and not from anything
/// `columns()` touched.
fn sizing_target(delta: f64) -> f64 {
    delta * 0.5
}

/// `columns()`' two split derivations, spelled here as the composition
/// they are meant to be: the whole-patch bound over the trim box, and
/// the per-cell bounds over their clipped sub-boxes, each at
/// `delta_s`.
///
/// The per-cell sum accumulates in `cells` order because the quantity
/// it reproduces does, and the comparison is bit for bit.
///
/// **This is a TRANSCRIPTION of `columns()`' shape, and only `delta_s`
/// is independent of it.** Every other input — which three second
/// derivatives make the whole-patch bound, which steps it carries,
/// which box each cell is clipped to — is copied from the same
/// `FaceMeasure` fields `columns()` reads, so a change to what
/// `columns()` composes reds the assertion below whether or not any
/// sizing target moved. That is the price of pinning a composition
/// bit for bit and it is not a defect of this row; what the row buys
/// for it is the one input the recomposition does NOT copy, and the
/// tally at the end of the assertion is what proves that input is
/// load-bearing.
fn recomposed_cells(m: &FaceMeasure, delta_s: f64) -> (f64, f64) {
    let (du, dv) = (m.u.1 - m.u.0, m.v.1 - m.v.0);
    let patch = Bound {
        muu: m.muu,
        muv: m.muv,
        mvv: m.mvv,
        steps: m.patch_steps,
    };
    let mut span_opt = 0.0;
    for c in &m.cells {
        let cdu = c.u.1.min(m.u.1) - c.u.0.max(m.u.0);
        let cdv = c.v.1.min(m.v.1) - c.v.0.max(m.v.0);
        if cdu <= 0.0 || cdv <= 0.0 {
            continue; // cell outside the trim box
        }
        span_opt += best_split_cells(Bound::from(c), cdu, cdv, delta_s);
    }
    (best_split_cells(patch, du, dv, delta_s), span_opt)
}

/// **The reported cell counts ARE the derivation at the call's own
/// sizing target** — asserted on the COMPOSITION, because the parts
/// being positive leaves the call site free.
///
/// `columns()` hands `FaceMeasure::delta_s` to `best_split_cells` and
/// to the per-cell sum, and nothing about either of those functions
/// says which tolerance reaches them. A retune there — a factor on
/// `δ_s`, a target of its own — leaves every column finite and
/// positive, so the pre-existing row above stays green while the
/// reported cell count moves by up to +100%.
///
/// So this row spells the intended composition and compares bit for
/// bit, at a `δ_s` it derives from [`ROW_DELTA`] through
/// [`sizing_target`] rather than reading off the measurement. The
/// recomposition supplies the SHAPE — which bound, which box, which
/// per-cell clip — and the kernel's lattice share supplies the
/// tolerance, which is the half a call-site retune moves.
///
/// The tally is the tightness check the equality needs: an equality
/// that would hold at any `δ_s` says nothing about the one the call
/// site passed, so each face is also recomposed at a different target
/// and the answers are required to separate.
#[test]
fn the_reported_cells_are_the_split_derivation_at_the_calls_sizing_target() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        ROW_DELTA,
        tol,
    )
    .expect("tessellates");
    let measures = budget::take();
    let rows = face_rows(ROW_DELTA, &body, &mesh, &measures, None);
    let delta_s = sizing_target(ROW_DELTA);

    let mut seen = Exposure::new("δ_s sensitivity");
    let mut nurbs_rows = 0usize;
    for (ordinal, patch) in mesh.patches.iter().enumerate() {
        let Some(n) = rows[ordinal].sizing.columns() else {
            continue;
        };
        nurbs_rows += 1;
        let m = measures
            .iter()
            .find(|m| m.face == patch.face)
            .expect("a filled sizing column came from a measurement");
        assert_eq!(
            m.delta_s.to_bits(),
            delta_s.to_bits(),
            "the lane sized face {ordinal} against {} and not against its lattice budget {delta_s}",
            m.delta_s
        );

        let (du, dv) = (m.u.1 - m.u.0, m.v.1 - m.v.0);
        let (opt, span_opt) = recomposed_cells(m, delta_s);
        // The two SIZED columns — the row's subject, and the only two
        // a retune of the target `columns()` passes can move.
        assert_eq!(
            (n.opt_cells.to_bits(), n.span_opt_cells.to_bits()),
            (opt.to_bits(), span_opt.to_bits()),
            "face {ordinal}'s cell counts are no longer the split derivation at \
             δ_s = {delta_s}: {n:?}"
        );
        // The PASS-THROUGH columns, asserted apart because no sizing
        // target reaches them: `divisions` takes an extent and a step,
        // and `grid_cells` is the lane's own count widened. They are
        // pinned here because nothing else pins them, and separating
        // them is what makes a failure say which kind broke — a
        // retune, or a change to what `columns()` copies.
        assert_eq!(
            (
                n.grid_cells.to_bits(),
                n.nu.to_bits(),
                n.nv.to_bits(),
                n.patch_cells.to_bits()
            ),
            (
                (m.grid_cells as f64).to_bits(),
                divisions(du, m.patch_steps.0).to_bits(),
                divisions(dv, m.patch_steps.1).to_bits(),
                (divisions(du, m.patch_steps.0) * divisions(dv, m.patch_steps.1)).to_bits()
            ),
            "face {ordinal}'s counterfactual columns are no longer the lane's own: {n:?}"
        );

        let (other_opt, other_span) = recomposed_cells(m, delta_s * 0.5);
        if other_opt != opt {
            seen.note("opt_cells moves with δ_s");
        }
        if other_span != span_opt {
            seen.note("span_opt_cells moves with δ_s");
        }
    }
    assert!(nurbs_rows > 0, "the loft's walls are NURBS faces");
    seen.report();
    seen.require_each(
        &["opt_cells moves with δ_s", "span_opt_cells moves with δ_s"],
        1,
        "an equality that holds at every sizing target cannot see a retune of the one \
         `columns()` passes",
    );
}

/// **A name table the caller hands over covers every face, or it is
/// not this body's table** — and the whole point of a name column is
/// that its token belongs to the face on its row.
///
/// `None` is the honest absence and is a row (the tour's scenes that
/// hold no evaluation write it); a table with a hole in it is the
/// other thing, because an N4 table names every boundary entity of the
/// node's output body, so a miss means the caller paired an evaluation
/// with a body that did not come out of it — and then every name it
/// DID carry is on the wrong face.
#[test]
#[should_panic(expected = "is another body's table")]
fn a_name_table_that_misses_a_face_refuses() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        ROW_DELTA,
        tol,
    )
    .expect("tessellates");
    let measures = budget::take();
    let mut names: FaceNames = body
        .faces()
        .map(|(k, _)| (k, FaceName::new(format!("{k:?}")).expect("one field")))
        .collect();
    let dropped = *names.keys().next().expect("the body has faces");
    names.remove(&dropped);
    let _ = face_rows(ROW_DELTA, &body, &mesh, &measures, Some(&names));
}

/// The same table, whole: every row carries the name of ITS face, and
/// no row carries another's.
#[test]
fn a_whole_name_table_names_every_row_and_names_it_once() {
    let tol = Tol::witness();
    let body = loft_prism(tol);
    budget::arm(Mode::Sizing);
    let mesh = mesh::tessellate(
        &sweep::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        ROW_DELTA,
        tol,
    )
    .expect("tessellates");
    let measures = budget::take();
    let names: FaceNames = body
        .faces()
        .map(|(k, _)| (k, FaceName::new(format!("{k:?}")).expect("one field")))
        .collect();
    let rows = face_rows(ROW_DELTA, &body, &mesh, &measures, Some(&names));
    let mut seen = std::collections::HashSet::new();
    for (row, patch) in rows.iter().zip(&mesh.patches) {
        let want = names.get(&patch.face).expect("the table is whole");
        assert_eq!(
            row.name.as_ref(),
            Some(want),
            "row {} wears another face's name",
            row.face
        );
        assert!(seen.insert(row.name.clone()), "a name reached two rows");
    }
    // …and the unnamed call is the other outcome, on the same body.
    let plain = face_rows(ROW_DELTA, &body, &mesh, &measures, None);
    assert!(
        plain.iter().all(|r| r.name.is_none()),
        "a caller with no name source writes no names"
    );
}
