//! Shared helpers for the revolve acceptance suites (M2 PR 5).
//! Each `revolve_*.rs` suite includes this via `mod revolve_common;`,
//! so it is loaded once per suite inside the crate's one aggregated
//! test binary (`tests/all.rs`).
#![allow(dead_code)]
// one instance per binary; no single consumer uses all of it
// Why a helper tree allows these: `crates/editor-core/tests/fixture/mod.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

use geom_brep::{EdgeAuthority, EdgeDescription};
use geom_core::Tol;
use geom_core::{Point2, Point3, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
use sweep::RevolveAxis;
use topo::readback::{EulerCounts, euler_counts};
use topo::{Body, EdgeKey, LoopBoundary, LoopKey, validate, validate_closed};

pub fn eps() -> f64 {
    Tol::witness().get().eps
}

pub fn validated(loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    validated_on(SketchPlane::xy(), loops)
}

/// [`validated`] on another sketch plane.
pub fn validated_on(
    plane: SketchPlane<f64>,
    loops: Vec<ProfileLoop<f64>>,
) -> ValidatedProfile<f64> {
    Profile::new(plane, loops).validate(Tol::witness()).unwrap()
}

/// The y-axis of the sketch plane (the canonical test axis: profiles
/// live in x ≥ 0).
/// The donut's meridian: a circle of radius `1/2` centred at `ρ = 2`,
/// authored as two cocircular arcs — a torus of radii `R = 2, r = 1/2`
/// once revolved a full turn about `y`. Shared by `mass_props`'s
/// closed-form row and `revert_periodic_wrap`'s two-arc torus.
pub fn donut_profile() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(2.0, -0.5), 1.0),
        (Point2::new(2.0, 0.5), 1.0),
    ])
}

/// The football of the spindle sheet `(R, r)` about the sketch `y` axis,
/// its centre `by` up the axis: the arc from its lower apex to its upper
/// through the circle's widest point, closed down the axis. Revolved
/// whole, two sheet faces, each a π-band between meridians ending at
/// both apexes.
pub fn football(big: f64, r: f64, by: f64) -> ProfileLoop<f64> {
    let h = half_length(big, r);
    let v_star = (-big / r).acos();
    bulge_loop(vec![
        (Point2::new(0.0, by - h), (v_star / 2.0).tan()),
        (Point2::new(0.0, by + h), 0.0),
    ])
}

/// The football's half-length along the axis: half the chord the axis
/// cuts from the sheet's circle `(R, r)`.
pub fn half_length(big: f64, r: f64) -> f64 {
    ((r - big) * (r + big)).sqrt()
}

/// A horn's needle tip: the horn of radius 1 (its centre `(1, 0)`, its
/// cusp at the origin) reached at its cusp from one side, its arc
/// `sweep` radians of the circle from the cusp, closed by a line to the
/// axis and down it. At `sweep = π/2` the arc meets the disc tangent.
pub fn needle_tip(sweep: f64) -> ProfileLoop<f64> {
    let (s, c) = sweep.sin_cos();
    bulge_loop(vec![
        (Point2::new(0.0, 0.0), -(sweep / 4.0).tan()),
        (Point2::new(1.0 - c, s), 0.0),
        (Point2::new(0.0, s), 0.0),
    ])
}

/// A needle cone: profile `(0, 0), (tan α, 0), (0, 1)` revolved about
/// `y`, whole or over `window` radians, apex `(0, 1, 0)`, finished.
pub fn needle(deg: f64, window: Option<f64>, tol: Tol) -> topo::AtRestBody<f64> {
    let r = deg.to_radians().tan();
    let lp = bulge_loop(
        [(0.0, 0.0), (r, 0.0), (0.0, 1.0)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol)
        .unwrap();
    let rev = window.map_or(sweep::Revolution::Full, sweep::Revolution::Partial);
    let body = sweep::revolve(&vp, axis_y(), rev, tol).unwrap().body;
    sweep::test_support::finished("needle", body, tol)
}

pub fn axis_y() -> RevolveAxis<f64> {
    RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    }
}

pub fn assert_all_tiers(body: &Body<f64>) {
    assert_eq!(validate(body), Ok(()));
    assert_eq!(validate_closed(body), Ok(()));
    assert_eq!(
        topo::test_support::validate_completed(body, Tol::witness()),
        Ok(())
    );
}

/// (v, e, f, r) of a body.
pub fn counts(body: &Body<f64>) -> (i64, i64, i64, i64) {
    let EulerCounts { v, e, f, r, .. } = euler_counts(body);
    (v, e, f, r)
}

/// The edge's stored description.
pub fn description(body: &Body<f64>, edge: EdgeKey) -> EdgeDescription<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .description()
        .clone()
}

/// The edge's **authority record** (U2 Q3): who determined its locus.
///
/// This is the datum that survived the `IsoCurve` / `MappedCurve`
/// collapse. Before U2 a revolve suite read the description's VARIANT
/// to tell a natively-derived chart curve from a profile entity's
/// pushforward; both are chart images now, and the difference — who
/// determined the locus — is exactly what this record says.
pub fn authority(body: &Body<f64>, edge: EdgeKey) -> EdgeAuthority<f64> {
    let curve = body.get_edge(edge).unwrap().curve;
    body.get_curve_geom(curve)
        .unwrap()
        .certified()
        .unwrap()
        .authority()
}

/// The chart image an edge's conventional description draws, or a
/// panic naming what it found instead. Read `.surface` for the chart,
/// `.wrap` for D1's wrap edge.
pub fn chart_image(body: &Body<f64>, edge: EdgeKey) -> geom_brep::ChartCurve<f64> {
    match description(body, edge) {
        EdgeDescription::Chart(c) => c,
        other => panic!("expected a conventional chart image, got {other:?}"),
    }
}

/// **A meridian the revolve DECLARED**: an image in the wall's own
/// chart that is not the chart's parameterization seam, carrying the
/// profile entity's pushforward as its authority. The post-collapse
/// spelling of "this edge keeps the conventional `MappedCurve`" — and
/// a stricter one, since it pins the chart as well as the class.
pub fn assert_declared_image_in(body: &Body<f64>, edge: EdgeKey, chart: topo::SurfaceKey) {
    let c = chart_image(body, edge);
    assert_eq!(c.surface, chart, "the image must be drawn in {chart:?}");
    assert!(!c.wrap, "a declared image is not the chart's seam");
    assert!(
        authority(body, edge).is_declared(),
        "a sketch entity under the sweep map determined this locus"
    );
}

/// **The chart's own parameterization seam**: derived by the kernel
/// (no declaring sketch entity) and carrying D1's seam obligation.
/// The post-collapse spelling of "this edge re-describes as `Seam`".
pub fn assert_seam_of(body: &Body<f64>, edge: EdgeKey, chart: topo::SurfaceKey) {
    let c = chart_image(body, edge);
    assert_eq!(c.surface, chart, "the seam must be that of {chart:?}");
    assert!(c.wrap, "the seam obligation must be carried");
    assert!(
        !authority(body, edge).is_declared(),
        "a seam is derived by the kernel, not declared"
    );
}

/// Probe points of a loop in `next` order: each start vertex plus
/// interior carrier samples **in the half-edge's traversal direction**
/// (the mate half runs its carrier backward). Dense enough (7 interior
/// samples) that full-period rim circles polygonalize honestly — the
/// PR 4 review's oracle refined for revolve's closed carriers.
pub fn loop_probe_points(body: &Body<f64>, r#loop: LoopKey) -> Vec<Point3<f64>> {
    let LoopBoundary::Cycle { first } = body.get_loop(r#loop).unwrap().boundary else {
        panic!("loop has no cycle");
    };
    let mut pts = Vec::new();
    for he in body.loop_cycle(first).unwrap() {
        let he_data = body.get_half_edge(he).unwrap();
        pts.push(
            *body
                .get_point(body.get_vertex(he_data.start).unwrap().point)
                .unwrap(),
        );
        let edge = body.get_edge(he_data.edge).unwrap();
        let forward = edge.he_plus == he;
        let ec = body
            .get_curve_geom(edge.curve)
            .unwrap()
            .certified()
            .unwrap();
        let (t0, t1) = ec.params();
        for i in 1..8 {
            let s = f64::from(i) / 8.0;
            let t = if forward {
                t0 + (t1 - t0) * s
            } else {
                t1 + (t0 - t1) * s
            };
            pts.push(ec.carrier().eval(t));
        }
    }
    pts
}

/// The anchor both divergence folds below measure their tetrahedra
/// from: the bounding-box centre of every probe point on the body.
/// Over ℝ a closed surface's divergence sum is the same from any single
/// anchor, so this is a conditioning choice — ONE anchor, shared by every face, sitting at the body's
/// own scale rather than at whatever distance the body was placed from
/// the world origin.
pub fn probe_anchor(body: &Body<f64>) -> Point3<f64> {
    let mut bbox: Option<(Point3<f64>, Point3<f64>)> = None;
    for face in body.face_views() {
        for (lk, _, _) in face.loops() {
            for p in loop_probe_points(body, lk) {
                bbox = Some(match bbox {
                    None => (p, p),
                    Some((lo, hi)) => (lo.min(p), hi.max(p)),
                });
            }
        }
    }
    match bbox {
        Some((lo, hi)) => lo.mid(hi),
        None => Point3::origin(),
    }
}

/// Independent orientation oracle: signed volume by the divergence
/// fan over every loop of every face (sign is the oracle — chordal on
/// curved faces; the PR 4 review's `signed_volume`).
pub fn signed_volume(body: &Body<f64>) -> f64 {
    let o = probe_anchor(body);
    let mut six_v = 0.0;
    for face in body.face_views() {
        for (lk, _, _) in face.loops() {
            let pts = loop_probe_points(body, lk);
            let p1 = pts[0];
            for i in 1..pts.len() - 1 {
                let a = p1 - o;
                let b = pts[i] - o;
                let c = pts[i + 1] - o;
                six_v += a.dot(b.cross(c));
            }
        }
    }
    six_v / 6.0
}

/// [`signed_volume`] with per-face **lift points**: a face listed in
/// `lifts` is fanned from its lift point over the full cyclic boundary
/// (wrap included) instead of from a boundary vertex.
///
/// Needed wherever a fan from a boundary vertex spans no volume, which
/// happens by two DISTINCT mechanisms — the second one cost a row its
/// meaning before it was named:
///
/// * **Coplanar boundary.** The one-band sphere/cone faces, each bounded
///   by its one wrap meridian walked out and back, so the loop lies in
///   one plane and every fan triangle is degenerate.
/// * **Mirror-paired faces.** The donut's two half-tori are bounded by
///   the same pair of full-period rims plus the two halves of one seam
///   meridian, so their fans are mirror images and cancel each other
///   exactly. Each face's fan is perfectly healthy on its own; it is
///   the SUM over the body that is identically zero. A row asserting
///   `> 0.0` on such a body is reading float noise, not a volume.
///
/// **What the lift may be, stated honestly.** One face's fan is
/// `(q − o)·A_L`, where `A_L` is that loop's own vector area — it is
/// LINEAR in the lift `q`, with no interior-ness anywhere in it. So the
/// old "must be an interior surface point" was an overclaim: what a
/// lift must do is give the pair of mirror faces a non-zero separation
/// along `A_L`, since for the donut the total collapses to
/// `(q₀ − q₁)·A / 6` and depends on the lift DIFFERENCE alone —
/// translating both lifts together changes nothing at all.
///
/// The contract is therefore narrower than it looks, and it is the only
/// thing callers should lean on: **the SIGN tracks the winding.** The
/// magnitude is a chordal artefact of the sampling, and agreement
/// between two different lift pairs is a consequence of that linearity,
/// not independent evidence that the oracle is well conditioned.
pub fn signed_volume_lifted(body: &Body<f64>, lifts: &[(topo::FaceKey, Point3<f64>)]) -> f64 {
    let o = probe_anchor(body);
    let mut six_v = 0.0;
    for face in body.face_views() {
        let lift = lifts
            .iter()
            .find(|(k, _)| *k == face.key())
            .map(|(_, q)| *q);
        for (lk, _, _) in face.loops() {
            let pts = loop_probe_points(body, lk);
            match lift {
                Some(q) => {
                    let n = pts.len();
                    for i in 0..n {
                        let a = q - o;
                        let b = pts[i] - o;
                        let c = pts[(i + 1) % n] - o;
                        six_v += a.dot(b.cross(c));
                    }
                }
                None => {
                    let p1 = pts[0];
                    for i in 1..pts.len() - 1 {
                        let a = p1 - o;
                        let b = pts[i] - o;
                        let c = pts[i + 1] - o;
                        six_v += a.dot(b.cross(c));
                    }
                }
            }
        }
    }
    six_v / 6.0
}

/// A byte-comparable dump of the body's arenas plus the key bundle
/// (the D9 rebuild oracle; the PR 4 review's `dump` shape).
pub fn dump(t: &sweep::Revolved<f64>) -> String {
    let mut s = String::new();
    for (k, p) in t.body.points() {
        s.push_str(&format!("{k:?} {p:?}\n"));
    }
    for (k, c) in t.body.curves() {
        // Sweep bodies carry certified carriers only (no M3 null
        // scaffolding); dump the whole entry so a scaffolding entry
        // would still show loudly rather than being skipped.
        match c.certified() {
            Some(c) => s.push_str(&format!(
                "{k:?} {:?} {:?} {:?}\n",
                c.description(),
                c.params(),
                c.certificate()
            )),
            None => s.push_str(&format!("{k:?} {c:?}\n")),
        }
    }
    for (k, srf) in t.body.described_surfaces() {
        s.push_str(&format!("{k:?} {srf:?}\n"));
    }
    for (k, f) in t.body.faces() {
        s.push_str(&format!("{k:?} {f:?}\n"));
    }
    for (k, l) in t.body.loops() {
        s.push_str(&format!("{k:?} {l:?}\n"));
    }
    for (k, h) in t.body.half_edges() {
        s.push_str(&format!("{k:?} {h:?}\n"));
    }
    s.push_str(&format!("{:?} {:?} {:?}\n", t.walls(), t.rims, t.kind));
    s
}

/// The kernel-coupled Pappus MAGNITUDE oracle, promoted from the PR 5
/// review suite (M2 PR 7): `V = |θ|/2 · |∮ r² dz|` with r/z measured
/// against the placed axis, the meridian line integral sampled densely
/// (256 chords per edge) along each meridian edge's stored carrier in
/// `he_plus` order. Independent of faces, loops, and the closed-form
/// divergence formulation — the sanity cross-check for revolved
/// bodies' exact mass properties (never the source of truth: it is a
/// converging quadrature, not a closed form).
pub fn meridian_pappus_volume(
    body: &Body<f64>,
    meridians: &[EdgeKey],
    angle: f64,
    axis_o: Point3<f64>,
    axis_d: geom_core::Vec3<f64>,
) -> f64 {
    let d = axis_d.normalize();
    let n = 256;
    let mut integral = 0.0;
    for &ek in meridians {
        let e = body.get_edge(ek).unwrap();
        let c = body.get_curve_geom(e.curve).unwrap().certified().unwrap();
        let (t0, t1) = c.params();
        let mut prev = c.carrier().eval(t0);
        for i in 1..=n {
            let t = t0 + (t1 - t0) * (f64::from(i) / f64::from(n));
            let p = c.carrier().eval(t);
            let r_mid = {
                let m = prev.lerp(p, 0.5);
                let w = m - axis_o;
                let w_perp = w - d * w.dot(d);
                w_perp.norm()
            };
            let dz = (p - axis_o).dot(d) - (prev - axis_o).dot(d);
            integral += r_mid * r_mid * dz;
            prev = p;
        }
    }
    (angle.abs() / 2.0) * integral.abs()
}

/// [`meridian_pappus_volume`] for the canonical y-axis full revolves,
/// taking the meridian chain out of the key bundle (omitted on-axis
/// segments contribute nothing).
pub fn full_pappus_y(t: &sweep::Revolved<f64>) -> f64 {
    let sweep::RevolvedKind::Full { meridians, .. } = &t.kind else {
        panic!("full revolve expected")
    };
    let meridians = &meridians[0];
    // A run's segments share its one meridian: each edge once.
    let mut chain: Vec<EdgeKey> = Vec::new();
    for m in meridians.iter().flatten() {
        if !chain.contains(m) {
            chain.push(*m);
        }
    }
    meridian_pappus_volume(
        &t.body,
        &chain,
        core::f64::consts::TAU,
        Point3::origin(),
        geom_core::Vec3::new(0.0, 1.0, 0.0),
    )
}

/// **A body's volume, signed**: the kernel's mass properties at
/// `Tol::witness()`, which reads each face's flux under its stored sense,
/// so an inverted body reads negative (or is refused) where a Pappus
/// oracle over the meridian (`full_pappus_y`, unsigned) still reads the
/// magnitude.
pub fn measured_volume(body: &Body<f64>) -> f64 {
    let tol = geom_core::Tol::witness();
    topo::mass_properties(
        &topo::test_support::finished("the measured body", Body::clone(body), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap_or_else(|e| panic!("the body measures: {e:?}"))
    .enclosure
    .volume
}

/// **The containment suites' probe offset**, in one home.
///
/// A probe has two jobs — definitely outside the ambiguity band, and
/// definitely inside (or outside) the body it means — and every
/// containment door suite has needed the same expression for the first
/// of them. It had four copies before this was written; what varies
/// between suites is not the expression but the SHELL each one has to
/// clear, which stays with the suite that measures it.
///
/// The shared part of the argument:
///
/// * it scales with ε, because a probe that does not is a probe that
///   means something different in each tolerance row;
/// * the FLOOR keeps it clear of the escalation shells, which are wider
///   than `K·ε` wherever a discriminant decays to a multiple root (the
///   cone's apex shell goes as `√ε`; the torus's tangency shell as the
///   cube root);
/// * the CEILING keeps it inside a unit-sized body: an offset scaling
///   freely with ε reaches 1.0 at the 1e-6 row, and a probe "just inside
///   the wall" at that distance is out the other side.
///
/// **The clamp saturates at every shipped ε row** — `1e6·ε` lands inside
/// `[1e-3, 0.1]` only for `ε ∈ (1e-9, 1e-7)` and no row of the matrix
/// draws one — so what governs the offsets the gated rows actually use
/// is the clamp, not the ε-scaling. The scaling is kept because it is
/// the right law between the bounds, not because a gated run exercises
/// it.
///
/// Two suites deliberately do NOT call this and should not be pointed at
/// it: `bool2_r2_probes` re-derives the expression twice because it is a
/// reviewer probe CHECKING it (one that called the code under test would
/// check nothing), and `bool2_r1_probes` uses a `√`-scaled variant with
/// its own bounds, sized to the cone's apex shell rather than to the
/// band. `m5_pr9c_sphere_doors` uses a different expression entirely.
pub fn probe_offset() -> f64 {
    (1e6 * Tol::witness().get().eps).clamp(1e-3, 0.1)
}

/// **A half turn's caps are one face on the start cap's record, with the
/// row naming it twice.** `start_record` is the plane the same profile's
/// start cap wears where the caps stay two records (a turn short of π
/// with the same sign): the start cap's plane depends on the turn's sign
/// alone, so the record that survives must state it bit for bit, and an
/// act that kept the end cap's record (the turned plane) fails here. The
/// merge the half turn ends with absorbed one cap into the other.
pub fn assert_half_turn_caps(t: &sweep::Revolved<f64>, start_record: &geom::Surface<f64>) {
    let sweep::RevolvedKind::Partial {
        caps,
        closing_merge,
        ..
    } = &t.kind
    else {
        panic!("a partial revolve");
    };
    let [
        sweep::WedgeCaps {
            start: start_cap,
            end: end_cap,
            ..
        },
    ] = &caps[..]
    else {
        panic!("one region, so one pair of caps: {caps:?}");
    };
    assert_eq!(start_cap, end_cap, "the caps are one face");
    let cap = t.body.get_face(*start_cap).expect("the one cap is live");
    let kept = t.body.get_surface(cap.surface).unwrap();
    assert!(
        kept.shares_content_by(start_record, |a, b| a == b),
        "the start cap's record survives: kept {kept:?}, start cap's {start_record:?}"
    );
    let closing = closing_merge
        .as_ref()
        .expect("the half turn reports its closing merge");
    let [row] = &closing.caps[..] else {
        panic!("the caps' coincidence is recorded once: {:?}", closing.caps);
    };
    let cells = row.cells.map(|c| match c {
        topo::Cell::Face(f) => Some(f),
        _ => None,
    });
    assert_eq!(
        cells,
        [Some(*start_cap); 2],
        "the row names the one cap twice: {row:?}"
    );
    let merge = &closing.merge;
    assert!(
        merge
            .groups
            .iter()
            .any(|g| g.kept == *start_cap && g.absorbed.len() == 1),
        "one cap absorbed the other: {merge:?}"
    );
}

/// The start cap's record of a partial revolve, as a surface value.
pub fn start_cap_record(t: &sweep::Revolved<f64>) -> geom::Surface<f64> {
    let sweep::RevolvedKind::Partial { caps, .. } = &t.kind else {
        panic!("a partial revolve");
    };
    let key = t.body.get_face(caps[0].start).unwrap().surface;
    t.body.get_surface(key).unwrap().clone()
}
