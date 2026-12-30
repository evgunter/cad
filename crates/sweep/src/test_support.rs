//! Test-support vocabulary: fixtures this crate's tests build on,
//! kept in one place so no suite mints its own copy.
//!
//! # The gate (stated once for this crate)
//!
//! The module declaration in `lib.rs` carries
//! `#[cfg(any(test, feature = "test-support"))]`. Both arms are
//! consumers that must be able to name these items:
//!
//! - **`test`** — the in-crate `mod tests` pins. (Cargo unifies the
//!   self dev-dependency's features into that build too, so this arm is
//!   belt-and-braces: it keeps the gate true of any in-crate test build
//!   without depending on how features resolve.) The sites several of
//!   them cover are private to their modules, so those pins cannot
//!   live in `tests/`; hosting the fixtures here rather than inside
//!   one of the test modules that uses them keeps neither module the
//!   owner of the other's fixture.
//! - **`feature = "test-support"`** — the `tests/` binaries that build
//!   on these fixtures. A `tests/` file is a **separate crate** that
//!   links the library as an ordinary dependency, so it can name
//!   neither a `#[cfg(test)]` item (that cfg is off when the library is
//!   built as a dependency) nor a `pub(crate)` one. `cfg(test)` alone
//!   therefore cannot serve as this module's gate: under it alone,
//!   every integration suite that wants a fixture declares its own.
//!   The feature is off by default and turned on only from
//!   **`[dev-dependencies]`** — this crate's self dev-dependency
//!   (`sweep = { path = ".", features = ["test-support"] }`), and the
//!   same spelling wherever another crate's suites want a body this
//!   one already owns. So it is on exactly when some crate's TESTS
//!   compile the library, and off for every non-test build of every
//!   dependent. A crate joins by adding that one line; there is
//!   nothing else to wire.
//!
//!   **No list of those crates is kept here**, deliberately: the set
//!   changes whenever a suite wants a fixture, nothing recomputes a
//!   sentence, and a hand-written census that has gone stale is the
//!   defect this module exists to remove rather than a description of
//!   it. `scripts/gates/test-features-dev-only.sh` reads the manifests
//!   and is the authority on where the edge is; `cargo tree -e dev -i
//!   sweep` answers the same question locally.
//!
//!   A fixture lives at the narrowest home all of its consumers can
//!   reach, by the routing rule `sweep`'s own `tests/common` module
//!   states, and that rule governs. So a fixture lives HERE only when
//!   a consumer outside this crate needs it, or an in-crate `mod
//!   tests` does (neither can reach `tests/common`); one that only this
//!   crate's `tests/` suites share, however many, lives in
//!   `tests/common`. The crate-PRIVATE seams a suite reads through —
//!   [`ring_clearance`] and [`walked_chains`] — sit here too: they are
//!   not fixtures but the only way a `tests/` crate can observe a
//!   `pub(crate)` phase.
//!
//! # The extrusion family
//!
//! [`extruded`] is the primitive — loops on a plane, pushed along its
//! normal — and [`prism_on`], [`prism`] and [`prism_at`] are its named
//! specializations. All of them are generic in the scalar, because the
//! `Interval` and `Probe` lanes build the same bodies as the `f64` one
//! and the only alternative is a second copy at each scalar: a
//! per-scalar copy per suite is what this family was before it was
//! one. A shape that is not here yet joins by naming the primitive and
//! its own loops — it needs no new door, no new gate and no new
//! manifest edge beyond the one its crate already has.
//!
//! **The axis-aligned box is not one of them.** [`brick`] is
//! `topo::test_support::brick`, and [`block`] and [`cube`] are its two
//! views — by extent from the origin, and with one extent. The box has
//! one construction in this tree and it lives in `topo`, below every
//! crate that wants one: a second construction here would be a second
//! body that is the same solid, differing only in the order its curve
//! arena holds twelve keys and in which way round four of its twelve
//! edges name the surfaces they intersect. Those three doors are
//! generic in the scalar like the rest of this module and take their
//! extents as `f64` at every scalar, for the reason [`corners`] gives.
//!
//! # The loft family
//!
//! The skinned bodies are `f64` only, and not by omission:
//! [`Section`](crate::Section) is `Vec<ProfileLoop<f64>>`, so
//! `loft_body` has one scalar and so does everything built on it.
//! [`loft_prism_sections`] is that family's primitive — the three
//! sections — and [`loft_prism_at`] and [`loft_prism`] are its named
//! placements.
//!
//! **The sections door is not a convenience over the body door**, and
//! the split is not arbitrary: a suite reaches for the sections when
//! the body is not what it is measuring. Two kinds do. One varies the
//! PLACEMENT — stacking against the base normal, re-spacing 1 : 2,
//! carrying the stack through a rotation — where the placement is the
//! subject and belongs on the line that reads it. The other needs the
//! PRE-BODY artifact the solid has already discarded: the [`Lofted`]
//! handoff's wall and cap keys, the geometry `loft_geometry` returns,
//! or the `(sections, places)` pair a row compares against a second
//! section set. Neither kind can be served by handing it a `Body`.
//!
//! # Editing a fixture here re-authors committed bytes
//!
//! `step-export`'s `examples/export_fixtures` regenerates that crate's
//! committed `.step` corpus from its `tests/common` module, and that
//! module's boxes are this module's, and so is its [`loft_prism`]. So
//! a change to [`brick`], [`block`], [`cube`], [`extruded`],
//! [`loft_prism`] or [`pocket_die`] changes files that are checked in,
//! and is not the tests-only edit the gate on this module might
//! suggest.
//!
//! That is a coupling accepted rather than overlooked, and it is
//! guarded: `step-export`'s `committed_fixtures_are_byte_golden` runs
//! on every PR over the same builders, so the change that would move
//! the bytes reddens the branch that makes it rather than surfacing at
//! the next regeneration. Per the repo's baseline rule the answer is
//! then to decide whether the new body is right and re-baseline
//! saying what moved -- never to restore the old bytes.
//!
//! Existence and visibility coincide here, so one gate states both:
//! nothing in this module has a non-test consumer, unlike `topo`'s
//! `test_support_impl`, whose `ArenaCounts` the debug postcondition
//! also needs and which is therefore compiled wider than it is exported.
//!
//! Neither arm is satisfied by `cargo build [--release]`, so this
//! module is absent from every shipped build. `cargo test --release`
//! satisfies `test` — which is why `cfg(debug_assertions)` cannot
//! serve as the gate either.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{NurbsCurve3, NurbsSurface};
use geom_core::{Affine3, Band, Decide, Point2, Point3, Real, RigidMotion, Vec2, Vec3};
use profile::{End, Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use std::sync::Arc;
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{Body, EdgeKey, FaceKey, LoopBoundary};

use crate::blend::BlendKind;
use crate::blend::arms::ArmRecord;
use crate::blend::battery::{BlendRequest, Resolved, resolve_link, run_battery};
use crate::blend::build::Blended;
use crate::blend::chain::{Chain, Link, walk_chains};
pub use crate::blend::reach::{GrownBand, grown_reach, region_reach};
pub use crate::blend::reach::{
    ReachDepth, band_neighbours_for_tests as band_neighbours, band_reach_for_tests as band_reach,
    reach_depths_for_tests as reach_depths,
};
pub use crate::blend::surgery::ring_clearance_for_tests as ring_clearance;
use crate::skin::{Section, segment_curve};
use crate::{Extrusion, Lofted, SketchSegment, extrude, sweep_body};
use geom_core::{Interval, Tol};

/// The cube side the in-crate pins build on, meters.
pub const L: f64 = 1.0;
/// The blend radius, meters.
pub const R: f64 = 0.1;

/// An axis-aligned cube of side `l` with a corner at the origin:
/// eight trivalent corners, every one of them geometrically CONVEX.
pub fn cube<T: Decide + topo::AtRestPolicy>(l: f64, tol: Tol) -> Body<T> {
    block(l, l, l, tol)
}

/// An axis-aligned box of extents `w` x `d` x `h` with its low corner
/// at the origin.
///
/// **The second view of [`brick`], not a second body**: the suites are
/// written in two vocabularies for one box — by bounds (`brick`) and
/// by extent from the origin (this, and [`cube`] with one extent) —
/// and both reach the same construction through the same door.
pub fn block<T: Decide + topo::AtRestPolicy>(w: f64, d: f64, h: f64, tol: Tol) -> Body<T> {
    brick((0.0, w), (0.0, d), (0.0, h), tol)
}

/// **The pocketed die's two operands**: the unit block at
/// `(x0, y0, z0)` and the centred `0.5` cutter that opens through its
/// top face, overshooting above so the pocket is a through-mouth
/// rather than a coplanar kiss.
///
/// Handed back as a pair, not as a finished body, because the two
/// suites that build this die do different things with the boolean:
/// one wants the body, the other measures the RESULT — its contact
/// lists — and a door that returns only a `Body` cannot serve the
/// second. The geometry is the shared thing; the boolean is the
/// caller's row.
pub fn pocket_die_parts(x0: f64, y0: f64, z0: f64, tol: Tol) -> (Body<f64>, Body<f64>) {
    (
        brick((x0, x0 + 1.0), (y0, y0 + 1.0), (z0, z0 + 1.0), tol),
        brick(
            (x0 + 0.25, x0 + 0.75),
            (y0 + 0.25, y0 + 0.75),
            (z0 + 0.5, z0 + 1.5),
            tol,
        ),
    )
}

/// **The pocketed die**: [`pocket_die_parts`] subtracted. Exact volume
/// `0.875`; the top face carries a ring, the pocket mouth.
///
/// `f64` only, for the reason [`rod_with_flat`] gives: the boolean
/// door's scalar bound is a compound this file is not ratified to
/// spell.
pub fn pocket_die(x0: f64, y0: f64, z0: f64, tol: Tol) -> Body<f64> {
    let (block, cutter) = pocket_die_parts(x0, y0, z0, tol);
    realized(BooleanOp::Subtract, &block, &cutter, tol)
}

/// An axis-aligned box spanning `x` x `y` x `z`, as the half-open
/// intervals `(lo, hi)` — the plainest body in the kernel and the one
/// its acceptance suites reach for first.
///
/// **`topo`'s construction, named here.** The box is built by the
/// Euler sequence `topo::test_support::brick` runs, not by this
/// module's extrusion primitive; this door exists so that a suite
/// which already depends on `sweep` does not reach past it for the
/// plainest body there is.
pub fn brick<T: Decide + topo::AtRestPolicy>(
    x: (f64, f64),
    y: (f64, f64),
    z: (f64, f64),
    tol: Tol,
) -> Body<T> {
    topo::test_support::brick(x, y, z, tol)
}

/// **A sliver of a rod**: the unit disc extruded 2 along `z`, met by a
/// slab turned 0.05 about `y` whose edge sits 0.01 inside the wall at
/// mid-height. The intersection's cylinder face is about two lattice
/// cells across, between two section-ellipse arcs whose plane faces have
/// no interior point, so each joins the points of its arc freely and
/// the tessellation splits sides of them where the patches join. One home
/// for `mesh`'s chart-lane and join rows and `editor_core`'s pick-memo
/// row.
///
/// # Panics
///
/// If a construction door refuses: a statement about the fixture.
#[must_use]
pub fn rod_sliver(tol: Tol) -> Body<f64> {
    let disc = Profile::new(
        SketchPlane::xy(),
        vec![
            profile::circle(Point2::new(0.0, 0.0), 1.0, tol)
                .expect("a unit circle")
                .into(),
        ],
    )
    .validate(tol)
    .expect("a disc");
    let depth = Extrusion::straight(2.0, crate::ExtrudeSide::Along);
    let rod = finished(
        "the rod",
        extrude(&disc, depth, tol)
            .expect("the rod")
            .body
            .into_body(),
        tol,
    );
    let pose = Affine3::translation(Vec3::new(0.99, 0.0, 1.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), 0.05);
    let slab = finished(
        "the slab",
        topo::transform_rigid(
            &brick((0.0, 6.0), (-3.0, 3.0), (-0.4, 0.4), tol),
            &geom_core::test_support::rigid(&pose, tol),
        )
        .expect("the slab placed"),
        tol,
    );
    let met = topo::intersect(&rod, &slab, tol).expect("the sliver");
    Body::clone(&met.body().expect("a sliver").body)
}

/// **Every boolean output is a legal boolean operand** (DESIGN,
/// "Maximal faces"): asserts that `body` is a finished body and passes
/// the next boolean's operand gates, by uniting it with a unit brick at
/// `[50, 51]³` that it does not touch, so nothing but those gates runs
/// on it. Panics naming `what` and the refusal. The suites' bodies lie
/// well inside `|x| < 50`; a body that reached the brick would be read
/// as an overlap, not as a gate.
pub fn assert_legal_operand(what: &str, body: &Body<f64>, tol: Tol) {
    let body = topo::finish(topo::Built::of(body.clone()), tol)
        .unwrap_or_else(|e| panic!("{what}: the result is no finished body: {e:?}"));
    let far = finished(
        "the far brick",
        brick::<f64>((50.0, 51.0), (50.0, 51.0), (50.0, 51.0), tol),
        tol,
    );
    if let Err(e) = topo::union(&body, &far, tol) {
        panic!("{what}: the result is no legal operand: {e:?}");
    }
}

pub use topo::test_support::finished;

/// **A sweep door's leaf, taken** through the one taker door
/// ([`topo::take`]), for rows that hand a door's result to a door that
/// takes finished bodies.
///
/// # Errors
///
/// The finish's findings, at the box scalars.
pub fn taken<T: topo::AtRestPolicy>(
    leaf: T::Leaf,
    tol: Tol,
) -> Result<T::Finished, topo::NotFinished> {
    topo::take::<T>(&std::sync::Arc::new(leaf), tol).map(std::sync::Arc::unwrap_or_clone)
}

/// `body`, cloned and finished ([`finished`]): the operand of ONE blend
/// door call on a fixture held by reference. Each call clones and pays
/// tier 3, so a body handed to several doors is finished once with
/// [`finished`] and that operand reused.
///
/// # Panics
///
/// As [`finished`], where the gate refuses the body, naming the
/// caller's line.
#[must_use]
#[track_caller]
pub fn at_rest<T: topo::AtRestPolicy>(body: &Body<T>, tol: Tol) -> T::Finished {
    let caller = core::panic::Location::caller();
    finished(&format!("the blend operand at {caller}"), body.clone(), tol)
}

/// **A declared cusp**: the lune between the internally tangent circles
/// `(0,1) r 1` and `(0,2) r 2`, closed by a straight run up the y axis
/// from the kiss's far side, `.cusp()` at the kiss. Extruded, its kiss
/// is a strut whose two walls meet at wedge 0 (a knife edge), and its
/// line's two ends are struts at a definite angle.
///
/// # Panics
///
/// If the profile door refuses the construction, a fixture bug.
#[must_use]
pub fn lune(tol: Tol) -> ProfileLoop<f64> {
    use profile::{Start, start};
    start(Point2::new(0.0, 4.0))
        .angle(-core::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .line(2.0, tol)
        .unwrap()
        .turn(core::f64::consts::FRAC_PI_2, tol)
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.0),
            },
            tol,
        )
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol)
        .unwrap()
        .into()
}

/// **Whether a blend read a requested edge as tangent**: the edge's
/// wedge fold read some requested edge's faces meeting smoothly — a
/// smooth seam the verbs leave silently, a knife (a cusp or slit) whose
/// link's convexity is the end the fold read (`geom_brep::WedgeRead::CuspSide`)
/// rather than a corner's sign, or a lamina the blend refuses — or the
/// request (`outcome`) refused at a knife's room or at a lamina. A row
/// that guards a transverse corner against a false tangency asks this
/// rather than for one of them.
#[must_use]
pub fn read_as_tangent(
    body: &Body<f64>,
    edges: &[EdgeKey],
    size: f64,
    outcome: &Result<Blended<f64>, crate::blend::BlendError>,
    tol: Tol,
) -> bool {
    use crate::blend::{BlendDecision, BlendError, UnsettledWedge};
    let tangent = |e: &BlendError| {
        matches!(
            e,
            BlendError::KnifeEdge { .. }
                | BlendError::WedgeUnsettled {
                    wedge: UnsettledWedge::Lamina,
                    ..
                }
        )
    };
    if outcome.as_ref().is_err_and(tangent) {
        return true;
    }
    let band = Band::linear(tol).expect("the run's band");
    edges.iter().any(|&edge| {
        match resolve_link(
            body,
            edge,
            geom_core::Size::fixture(size),
            band,
            BlendKind::Fillet,
        ) {
            Ok(Resolved::Smooth(..)) => true,
            Ok(Resolved::Link(link)) => {
                link.convexity_margin.predicate == BlendDecision::KnifeEnd.predicate()
            }
            Err(e) => tangent(&e),
        }
    })
}

/// What a blend result is, entity for entity: its face, edge and vertex
/// keys and the faces it minted. Two results with one shape are one
/// result (the surgery is deterministic in its request).
#[must_use]
pub fn blend_shape(out: &Blended<f64>) -> impl PartialEq + core::fmt::Debug {
    (
        body_keys(&out.body),
        out.blend_faces.clone(),
        out.corner_faces.clone(),
        out.band_faces.clone(),
    )
}

/// `body`'s face, edge and vertex keys, in arena order.
#[must_use]
pub fn body_keys(body: &Body<f64>) -> (Vec<topo::FaceKey>, Vec<EdgeKey>, Vec<topo::VertexKey>) {
    (
        body.faces().map(|(k, _)| k).collect(),
        body.edges().map(|(k, _)| k).collect(),
        body.vertices().map(|(k, _)| k).collect(),
    )
}

/// **A requested smooth edge is a silent no-op**: `verb` on `edges` of
/// `body` at `size` gives what it gives with the edges in `smooth` left
/// out of the request: the same refusal, or the same result entity for
/// entity. Where nothing is left, the result is `body` itself, key for
/// key.
///
/// # Panics
///
/// Where the two disagree.
#[track_caller]
pub fn assert_blends_as_without(
    verb: crate::blend::BlendKind,
    body: &Body<f64>,
    edges: &[EdgeKey],
    smooth: &[EdgeKey],
    size: f64,
    tol: Tol,
) {
    let run = |edges: &[EdgeKey]| {
        let operand = at_rest(body, tol);
        match verb {
            crate::blend::BlendKind::Fillet => {
                crate::blend::build::fillet_edges(&operand, edges, size, tol)
            }
            crate::blend::BlendKind::Chamfer => {
                crate::blend::build::chamfer_edges(&operand, edges, size, tol)
            }
        }
        .map_err(|r| r.error)
    };
    let without: Vec<EdgeKey> = edges
        .iter()
        .copied()
        .filter(|e| !smooth.contains(e))
        .collect();
    let with = run(edges);
    if without.is_empty() {
        let out = with.unwrap_or_else(|e| panic!("a request of smooth edges alone refused: {e}"));
        assert_eq!(
            body_keys(&out.body),
            body_keys(body),
            "the body comes back as it is"
        );
        assert!(
            out.blend_faces.is_empty() && out.corner_faces.is_empty() && out.band_faces.is_empty(),
            "a request of smooth edges alone minted a face"
        );
        return;
    }
    match (with, run(&without)) {
        (Ok(a), Ok(b)) => assert_eq!(
            blend_shape(&a),
            blend_shape(&b),
            "the smooth edges changed the result"
        ),
        (a, b) => assert_eq!(
            format!("{:?}", a.map(|o| body_keys(&o.body))),
            format!("{:?}", b.map(|o| body_keys(&o.body))),
            "the smooth edges changed the outcome"
        ),
    }
}

/// **The margin a smooth seam was read at**: `edge` requested alone of
/// the battery at `size`, which must leave it as a smooth seam, and of
/// the fillet door, which must return `body` as it is, key for key (a
/// silent no-op). The margin its class was decided smooth on
/// (`geom_brep::WedgeRead::Wedge`) is handed back for the row to pin: `None` where the
/// fold read the seam by its faces' identity, as it reads a seam whose
/// two sides are one surface.
///
/// # Panics
///
/// If either refuses, or `edge` is not the one smooth seam.
#[must_use]
#[track_caller]
pub fn smooth_reading(
    body: &Body<f64>,
    edge: EdgeKey,
    size: f64,
    tol: Tol,
) -> Option<crate::blend::ClassifiedMargin> {
    let band = Band::linear(tol).expect("the run's band");
    let req = BlendRequest {
        body,
        records: &topo::ContactRecords::default(),
        meets: crate::blend::Meet::edges(vec![edge]),
        size: geom_core::Size::fixture(size),
    };
    let verdict =
        run_battery(&req, band).unwrap_or_else(|e| panic!("a smooth seam is no refusal, got {e}"));
    let [(seam, margin)] = verdict.smooth[..] else {
        panic!("{edge:?} is the one smooth seam, got {:?}", verdict.smooth)
    };
    assert_eq!(seam, edge, "the battery names the requested seam");
    assert_blends_as_without(
        crate::blend::BlendKind::Fillet,
        body,
        &[edge],
        &[edge],
        size,
        tol,
    );
    margin
}

/// The square of side `l` with a corner at the origin, counter-clockwise
/// from that corner, as profile vertices — the one spelling of the block
/// outline the fixtures here build on when they need the loop rather
/// than the body.
fn square<T: Decide>(l: f64) -> Vec<(Point2<T>, T)> {
    corners(&[(0.0, 0.0), (l, 0.0), (l, l), (0.0, l)])
}

/// Profile vertices from xy pairs, every bulge zero — the straight
/// polygon vocabulary the suites' own copies of these builders are
/// written in.
///
/// Takes `f64` pairs at every scalar, like [`waisted_at`]: a fixture's
/// outline is a set of chosen constants, and a chosen constant is an
/// `f64` whatever the lane's arithmetic is.
pub fn corners<T: Decide>(pts: &[(f64, f64)]) -> Vec<(Point2<T>, T)> {
    pts.iter()
        .map(|&(x, y)| {
            (
                Point2::new(x, y).map(geom_core::test_support::fixture::<T>),
                T::zero(),
            )
        })
        .collect()
}

/// Every edge of `body` resolved by the fillet battery, in edge
/// order.
pub fn all_links(body: &Body<f64>, tol: Tol) -> Vec<Link<f64>> {
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    let verdict = run_battery(
        &BlendRequest {
            body,
            records: &topo::ContactRecords::default(),
            meets: crate::blend::Meet::edges(edges),
            size: geom_core::Size::fixture(R),
        },
        Band::linear(tol).unwrap(),
    )
    .expect("the battery resolves every edge of a cube");
    let mut links: Vec<Link<f64>> = verdict
        .chains
        .iter()
        .flat_map(|c| c.links().cloned())
        .collect();
    links.sort_by_key(|l| l.edge());
    links
}

/// A closed sketch loop revolved about the sketch **y-axis** — the one
/// home for the revolve fixtures the rim suites build on, so that no
/// suite keeps a copy to drift from the others.
pub fn revolved_about_y(
    verts: Vec<(Point2<f64>, f64)>,
    rev: crate::Revolution<f64>,
    tol: Tol,
) -> Body<f64> {
    revolved_about_y_at(verts, rev, tol)
}

/// [`revolved_about_y`] at any scalar the revolve door takes — the
/// interval twins build their fixtures through this, so the two lanes
/// differ in the scalar and in nothing else. The bound is the door's
/// own (`crate::revolve`'s), carrying no bracket read of its own.
pub fn revolved_about_y_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    rev: crate::Revolution<T>,
    tol: Tol,
) -> Body<T> {
    try_revolved_about_y_at(verts, rev, tol).unwrap()
}

/// [`revolved_about_y_at`] with the revolve door's refusal handed back,
/// for a row that pins one.
///
/// # Errors
///
/// The revolve door's.
pub fn try_revolved_about_y_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    rev: crate::Revolution<T>,
    tol: Tol,
) -> Result<Body<T>, crate::RevolveError> {
    keyed::try_revolved_about_y_at(verts, rev, tol).map(|r| r.body)
}

/// **A solid of a spheroid between two planes across its axis**: the
/// spheroid about the origin of radius `a` across y and `c` along it, from
/// the latitude `lo` to `hi`, turned about y. A latitude at a pole is the
/// pole, and has no plane. A sphere's where `a` is `c`.
pub fn spheroid_zone<T: Decide + topo::AtRestPolicy>(
    (a, c): (f64, f64),
    (lo, hi): (f64, f64),
    turn: crate::Revolution<f64>,
    tol: Tol,
) -> Body<T> {
    use core::f64::consts::FRAC_PI_2;
    let f = geom_core::test_support::fixture::<T>;
    let p = |x: f64, y: f64| Point2::new(f(x), f(y));
    let (centre, sweep) = (p(0.0, 0.0), f(hi - lo));
    let wall = if a == c {
        profile::Segment::Arc(geom_core::Arc2 {
            centre,
            radius: f(a),
            sweep,
        })
    } else {
        profile::Segment::Ellipse(geom_core::Ellipse2 {
            centre,
            principal: geom_core::UnitVec2::exact_x(),
            semi_u: f(a),
            semi_v: f(c),
            sweep,
        })
    };
    let pole = |v: f64| v.abs() == FRAC_PI_2;
    let line = profile::Segment::Line;
    let mut chain = Vec::new();
    if pole(lo) {
        chain.push((p(0.0, -c), wall));
    } else {
        chain.push((p(0.0, c * Real::sin(lo)), line));
        chain.push((p(a * Real::cos(lo), c * Real::sin(lo)), wall));
    }
    if !pole(hi) {
        chain.push((p(a * Real::cos(hi), c * Real::sin(hi)), line));
    }
    let top = if pole(hi) { c } else { c * Real::sin(hi) };
    chain.push((p(0.0, top), line));
    let profile = Profile::new(SketchPlane::xy(), vec![RawLoop::new(chain)])
        .validate(tol)
        .unwrap();
    let axis = crate::RevolveAxis {
        origin: centre,
        dir: Vec2::new(T::zero(), T::one()),
    };
    let turn = match turn {
        crate::Revolution::Full => crate::Revolution::Full,
        crate::Revolution::Partial(by) => crate::Revolution::Partial(f(by)),
    };
    use topo::LeafBody as _;
    crate::revolve(&profile, axis, turn, tol)
        .unwrap()
        .body
        .into_body()
}

/// **A full revolve's one-face ball cut into its two lunes**, in place:
/// a meridian from pole to pole along the azimuth opposite the face's
/// wrap edge (`mef`), and the wrap edge, now between the two lunes,
/// restated as a plain chart edge. The ball a half-turn pair of
/// meridians bounds: the rows whose subject is two faces of one sphere
/// (seam siblings, a lune flipped alone, a seam region) stand on it.
///
/// # Panics
///
/// Where `body` is not one sphere face whose loop walks one meridian
/// pole to pole and back.
pub fn two_lunes(body: &mut Body<f64>, tol: Tol) {
    use topo::construction::{Construct, FaceSurface, MefSite};
    let spheres: Vec<FaceKey> = body
        .faces()
        .filter(|(f, _)| matches!(body.face_surface(*f), Ok(geom::Surface::Sphere { .. })))
        .map(|(k, _)| k)
        .collect();
    let [whole] = spheres[..] else {
        panic!("a full revolve's ball is one sphere face, got {spheres:?}");
    };
    let Ok(&geom::Surface::Sphere { frame, radius, .. }) = body.face_surface(whole) else {
        unreachable!("filtered on the sphere just above")
    };
    let (centre, pole) = (frame.origin(), frame.axis().normalize());
    let face = body.get_face(whole).unwrap();
    let surface = face.surface;
    let (_, hes) =
        topo::props::loop_edges(body.cycle_loop(face.outer).expect("a cycle loop")).unwrap();
    let wrap = body.get_half_edge(hes[0]).unwrap().edge;
    let c = body
        .get_curve_geom(body.get_edge(wrap).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (t0, t1) = c.params();
    let mid = c.carrier().eval(0.5 * (t0 + t1)) - centre;
    let off = mid - pole * mid.dot(pole);
    let dir = -off / off.norm();
    let mut spec = c.restated_spec();
    let at_point = |q: Point3<f64>| {
        *hes.iter()
            .find(|&&h| {
                let v = body.get_half_edge(h).unwrap().start;
                (*body.get_point(body.get_vertex(v).unwrap().point).unwrap() - q).norm() < 1e-9
            })
            .expect("a pole vertex on the loop")
    };
    let (he1, he2) = (
        at_point(centre + pole * radius.get()),
        at_point(centre - pole * radius.get()),
    );
    let circle = geom::Curve3::circle(
        centre,
        pole.cross(dir),
        geom_core::Size::fixture(radius.get()),
        pole,
    );
    body.mef(
        MefSite::Chords { he1, he2 },
        geom_brep::EdgeCurveSpec::arc_of_circle(
            geom_brep::StatedCurve::new(circle),
            0.0,
            core::f64::consts::PI,
        )
        .unwrap()
        .at_rest_in_chart(surface, false),
        FaceSurface::Inherit,
        tol,
    )
    .expect("the opposite meridian halves the ball");
    // Between two lunes the meridian is no longer a wrap edge.
    spec.description = geom_brep::EdgeDescriptionSpec::chart(surface);
    body.restate_stored_edge(wrap, spec.description, tol)
        .expect("the meridian restates as a chart edge between the lunes");
}

/// **The dome**: a sphere zone of radius `r` from the equator up 45°,
/// on a flat base annulus, bored on-axis at `r/2` so the profile stays
/// ANNULAR — which is what makes the full revolve mint one wall per
/// profile segment and CLOSED latitude rims. Its equator is the
/// canonical one-edge closed plane–sphere rim.
pub fn dome(r: f64, tol: Tol) -> Body<f64> {
    keyed::dome(r, tol).body
}

/// [`dome_profile`]'s vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0. The two BORE rims share radius
/// `r/2`; the record tells them apart by the vertex that made them.
pub mod dome_rims {
    /// `(r/2, 0)`: the bore meets the base.
    pub const BORE_FOOT: usize = 0;
    /// `(r, 0)`: the base meets the sphere.
    pub const EQUATOR: usize = 1;
    /// `(r·√2/2, r·√2/2)`: the sphere meets the top.
    pub const SHOULDER: usize = 2;
    /// `(r/2, r·√2/2)`: the top meets the bore.
    pub const BORE_MOUTH: usize = 3;
}

/// [`dome`]'s profile, so a suite can revolve it PARTIALLY for the
/// differential pair.
pub fn dome_profile(r: f64) -> Vec<(Point2<f64>, f64)> {
    let a45 = core::f64::consts::FRAC_1_SQRT_2;
    let bulge = geom_core::Real::tan(core::f64::consts::FRAC_PI_4 / 4.0);
    vec![
        (Point2::new(0.5 * r, 0.0), 0.0),
        (Point2::new(r, 0.0), bulge),
        (Point2::new(r * a45, r * a45), 0.0),
        (Point2::new(0.5 * r, r * a45), 0.0),
    ]
}

/// **An L prism's reflex vertical edge and one floor edge of its
/// corner**: the edge of `body` standing at plan point `(x, y)` and the
/// edge in the floor `z = 0` from that corner along `y = const`, each
/// matched within `1e-9`. The pair is the mixed corner's odd edge with
/// one other, which the chamfer builds and the fillet refuses.
///
/// # Panics
///
/// Where either is not exactly one edge.
#[must_use]
pub fn reflex_edge_and_floor_leg(body: &Body<f64>, (x, y): (f64, f64)) -> [EdgeKey; 2] {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let ends = |e: EdgeKey| {
        let (a, b) = body.edge_vertices(e).expect("a live edge's ends");
        let p = |v| {
            *body
                .get_point(body.get_vertex(v).expect("a live vertex").point)
                .expect("a vertex's point")
        };
        (p(a), p(b))
    };
    let at_corner = |p: Point3<f64>| near(p.x, x) && near(p.y, y);
    let one = |what: &str, keep: &dyn Fn(Point3<f64>, Point3<f64>) -> bool| {
        let found: Vec<EdgeKey> = topo::query::all_edges(body)
            .into_iter()
            .filter(|&e| {
                let (a, b) = ends(e);
                keep(a, b)
            })
            .collect();
        assert_eq!(found.len(), 1, "one {what} at ({x}, {y})");
        found[0]
    };
    let reflex = one("reflex vertical edge", &|a, b| at_corner(a) && at_corner(b));
    let floor_leg = one("floor edge of the reflex corner", &|a, b| {
        near(a.z, 0.0)
            && near(b.z, 0.0)
            && near(a.y, y)
            && near(b.y, y)
            && (at_corner(a) || at_corner(b))
    });
    [reflex, floor_leg]
}

/// **The waisted body**: two cones meeting at radius `0.5` —
/// `(0,0)→(1,0)→(0.5,0.5)→(1,1)→(0,1)` revolved fully. The waist rim is
/// CONCAVE (the void wedge at the waist vertex is 90°) and the base and
/// top rims are convex; pole-touching, and every rim one closed edge
/// on the walls' seam vertex. The closed-rim suites' concave
/// fixture, beside its own convex twins.
///
/// Its rims ([`waisted_rims`]): waist `(0.5, 0.5)`, base `(1, 0)`,
/// top `(1, 1)`. Its volume is two frusta, `7π/12`.
pub fn waisted(tol: Tol) -> Body<f64> {
    waisted_at(tol)
}

/// [`waisted`] at any scalar: the same five dyadic vertices (every one
/// exactly representable, so the fixture's enclosures are points at a
/// certified scalar) through the same doors.
pub fn waisted_at<T: Decide + topo::AtRestPolicy>(tol: Tol) -> Body<T> {
    keyed::waisted_at(tol).body
}

/// [`waisted`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0.
pub mod waisted_rims {
    /// `(1, 0)`: the base rim, convex.
    pub const BASE: usize = 1;
    /// `(0.5, 0.5)`: the waist, concave.
    pub const WAIST: usize = 2;
    /// `(1, 1)`: the top rim, convex.
    pub const TOP: usize = 3;
}

/// **A flat-floored dome cavity with a bore** — the plane–sphere fold's
/// fourth quadrant, `(sphere pocket, chain concave)`, which no other
/// fixture reaches. A block of revolution (radius 1, height 1) holds a
/// cavity whose FLOOR is the plane `y = 0.3` out to a rim of radius
/// `0.5` and whose CEILING is the hemisphere of radius `0.5` centred on
/// the axis at the floor's level; a bore of radius `0.2` runs from where
/// it meets the ceiling up through the top, which is what keeps the body
/// one shell. Material lies BELOW the floor and OUTSIDE the sphere, so
/// the sphere face's sense is `false` (a pocket) while the rim — where
/// the floor and the ceiling meet — is the UNION of the two material
/// half-spaces, a wedge of 3π/2: CONCAVE. Boss and pip are the other
/// two mixed quadrants; the dome is the fourth.
pub fn domed_cavity(tol: Tol) -> Body<f64> {
    keyed::domed_cavity(tol).body
}

/// [`domed_cavity`]'s profile vertices by the rim each revolves to,
/// for [`RevolvedBody::rim`] on loop 0.
pub mod domed_cavity_rims {
    /// `(1, 0)`: the block's base rim.
    pub const BASE: usize = 1;
    /// `(1, 1)`: the block's top rim.
    pub const TOP: usize = 2;
    /// `(0.2, 1)`: the bore's mouth in the top.
    pub const BORE_MOUTH: usize = 3;
    /// Where the bore meets the ceiling.
    pub const BORE_FOOT: usize = 4;
    /// `(0.5, 0.3)`: the floor meets the ceiling — the concave rim.
    pub const FLOOR: usize = 5;
}

/// A radius-`r` ball centred at `c` with its polar axis along `+y`:
/// the half-disc lamina — the semicircle out of `(0, -r)` and the
/// straight diameter back — revolved a full turn about the sketch
/// y-axis, which is where the revolve puts a ball's poles, then
/// translated to `c`. [`ball_poled_z`] is the same ball turned onto
/// `+z` before it is placed.
pub fn ball_poled_y<T: Decide + topo::AtRestPolicy>(r: T, c: Vec3<T>, tol: Tol) -> Body<T> {
    topo::transform_rigid(
        &ball_about_origin(r, tol),
        &geom_core::RigidMotion::translation(c).unwrap(),
    )
    .unwrap()
}

/// The two ball doors' common first step: the lamina revolved about
/// the sketch y-axis, at the origin.
fn ball_about_origin<T: Decide + topo::AtRestPolicy>(r: T, tol: Tol) -> Body<T> {
    revolved_about_y_at(
        vec![
            (Point2::new(T::zero(), -r), T::one()),
            (Point2::new(T::zero(), r), T::zero()),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// A radius-`r` ball centred at `c` with its polar axis along `+z`: the
/// revolve puts a ball's poles on the sketch axis, and a plane×sphere
/// section against a chart whose polar axis is tilted to the plane is a
/// typed frontier of the boolean's split-join, so a ball meeting a
/// `z`-plane face is charted with its pole along that normal. The die's
/// pips (`slab ∖ ball`) and their concave twin, a boss (`slab ∪ ball`),
/// are both built from this.
pub fn ball_poled_z(r: f64, c: Vec3<f64>, tol: Tol) -> Body<f64> {
    ball_poled_z_at(r, c, tol)
}

/// [`ball_poled_z`] at any scalar the revolve and rigid-motion doors
/// take.
pub fn ball_poled_z_at<T: Decide + topo::AtRestPolicy>(r: T, c: Vec3<T>, tol: Tol) -> Body<T> {
    let poled = topo::transform_rigid(
        &ball_about_origin(r, tol),
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(
                Point3::new(T::zero(), T::zero(), T::zero()),
                Vec3::new(T::one(), T::zero(), T::zero()),
                T::from_f64(core::f64::consts::FRAC_PI_2),
            ),
            tol,
        ),
    )
    .unwrap();
    topo::transform_rigid(&poled, &geom_core::RigidMotion::translation(c).unwrap()).unwrap()
}

/// A radius-`r` ball centred at `c` with its POLAR AXIS along `pole`, of
/// any length, however little it is off `±y`: the turn is read off the
/// cross product, which holds a small angle that a cosine rounds away.
///
/// The axis matters: `revolve` puts the ball's poles on the sketch
/// axis, and a plane×sphere section is polar for the ball's chart only
/// when the plane is normal to that axis. A pip is cut by a face plane,
/// so its ball is charted with the pole along that face's normal and
/// the section stays polar by construction: each face is a band between
/// two latitudes of its own chart.
/// [`ball_poled_y`] and [`ball_poled_z`] name the two poles suites use
/// most; this door takes any.
pub fn ball_poled(r: f64, c: Vec3<f64>, pole: Vec3<f64>, tol: Tol) -> Body<f64> {
    let ball = ball_about_origin(r, tol);
    let y = Vec3::new(0.0, 1.0, 0.0);
    let axis = y.cross(pole);
    let turn = geom_core::Real::atan2(axis.norm(), y.dot(pole));
    let placed = if axis.norm() == 0.0 {
        if y.dot(pole) > 0.0 {
            ball
        } else {
            topo::transform_rigid(
                &ball,
                &geom_core::test_support::rigid(
                    &Affine3::rotation_about_axis(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        core::f64::consts::PI,
                    ),
                    tol,
                ),
            )
            .unwrap()
        }
    } else {
        topo::transform_rigid(
            &ball,
            &geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis.normalize(), turn),
                tol,
            ),
        )
        .unwrap()
    };
    topo::transform_rigid(&placed, &geom_core::RigidMotion::translation(c).unwrap()).unwrap()
}

/// **The toroidal spool**: an annular meridian whose outer wall is an
/// off-axis 60° ARC, revolved about the sketch y-axis by `rev`.
///
/// That wall is a ring TORUS, which meets the base plane in a latitude
/// circle: two coaxial surfaces of revolution.
///
/// The arc is 60° about `(1.5, 0)` of radius `0.5`, so it meets the base
/// at a square corner and the top at a 30° one — neither joint tangent,
/// which is what keeps the profile's own validator out of the way. The
/// bore is on-axis at `0.5`. Takes `rev` because the partial revolve is
/// a different refusal's fixture.
pub fn spool(rev: crate::Revolution<f64>, tol: Tol) -> Body<f64> {
    let bulge = geom_core::Real::tan(core::f64::consts::FRAC_PI_6 / 2.0);
    let (ex, ey) = (1.75, 0.25 * 3.0f64.sqrt());
    revolved_about_y(
        vec![
            (Point2::new(0.5, 0.0), 0.0),
            (Point2::new(2.0, 0.0), bulge),
            (Point2::new(ex, ey), 0.0),
            (Point2::new(0.5, ey), 0.0),
        ],
        rev,
        tol,
    )
}

/// **The crowned post**: an annular meridian whose shoulder is a shallow
/// 50° arc about a centre nearer the axis than its own radius, so the
/// circle, revolved, crosses the axis and the wall is one sheet of a
/// SPINDLE torus ([`geom::Surface::Spindle`]).
///
/// The wall meets the cone below it and the flat above it in latitude
/// circles, so both pairs are coaxial; the blend's sheet reduction does
/// not trace a spindle sheet, so both rims are refused on KIND. The rims
/// are the profile's corners 2 and 3.
pub fn crowned_post(tol: Tol) -> RevolvedBody<f64> {
    let bulge = geom_core::Real::tan(50.0f64.to_radians() / 4.0);
    keyed::revolved_about_y_at(
        vec![
            (Point2::new(0.5, 0.0), 0.0),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(1.6, 0.6), bulge),
            (Point2::new(1.1, 1.1), 0.0),
            (Point2::new(0.5, 1.1), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// **The extrusion door**: the closed `loops` on `plane`, extruded
/// `h` along the plane normal.
///
/// This is the whole family's primitive, and the reason it is spelled
/// here rather than inside one of them. Every body fixture in this
/// repo that is "a sketch pushed along its normal" — the cube, the
/// brick, the L-prism, the holed plate, the skewed block, the turned
/// box — is these six lines with a different loop set, and they were
/// copied rather than called because the six lines are shorter than
/// the reach to a home. A fixture joins by naming this door and its
/// own loops; nothing about it is specific to a shape, a scalar or a
/// crate, so a shape that is not in this module today needs no
/// redesign to move here, only a name.
pub fn extruded<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    loops: Vec<ProfileLoop<T>>,
    h: T,
    tol: Tol,
) -> Body<T> {
    keyed::extruded(plane, loops, h, tol).body
}

geom_core::decisions! {
    /// What a FIXTURE decides.
    pub enum FixtureRead {
        /// A computed frame axis has a direction. One decision for both
        /// axes of [`sketch_from_axes`]: which axis a refusal is about is
        /// the refusal's own field, and a fixture that refuses has a bug
        /// rather than a story.
        FrameAxis,
    }
}

/// **A sketch plane from a computed pair**, orthonormalized at the
/// run's band — the fixtures' one spelling of the frame mint, for a
/// plane that is tilted, rotated or deliberately noisy.
///
/// An axis-aligned fixture does not come here: it needs no decision.
/// It is a world frame (`SketchPlane::from_frame(RigidMotion::axes_xy(o))`
/// and its `yz`, `zx` siblings, or [`SketchPlane::xy_at`]), or a
/// written turn about an exact axis (`RigidMotion::turned`), composed
/// where one turn is not enough.
///
/// # Panics
///
/// If the band cannot be formed, or if the two directions span no
/// plane — a fixture whose axes are parallel is a broken fixture, not
/// a case under test.
pub fn sketch_from_axes<T: Decide>(
    o: Point3<T>,
    u: Vec3<T>,
    v: Vec3<T>,
    tol: Tol,
) -> SketchPlane<T> {
    SketchPlane::from_frame(
        RigidMotion::gram_schmidt(
            o,
            u,
            v,
            FixtureRead::FrameAxis,
            Band::linear(tol).expect("the fixture's tolerance forms a band"),
        )
        .expect("the fixture's two axes span a plane"),
    )
}

/// **The spine frame the tube doors take**: ring centre, spine axis,
/// and the reference radial the window's angles start from.
///
/// The axis is decided and KEPT — it is the frame's `w`, stored
/// verbatim — and the reference yields whatever component of it lies
/// along the axis.
///
/// # Panics
///
/// If the band cannot be formed, if the axis has no direction, or if
/// the reference lies along it. A fixture that wants to exercise one
/// of those refusals calls the mint itself.
pub fn tube_frame<T: Decide>(
    center: Point3<T>,
    axis: Vec3<T>,
    u_ref: Vec3<T>,
    tol: Tol,
) -> geom_core::RigidMotion<T> {
    RigidMotion::from_axis_and_reference(
        center,
        axis,
        u_ref,
        FixtureRead::FrameAxis,
        Band::linear(tol).expect("the fixture's tolerance forms a band"),
    )
    .expect("the fixture's spine axis has a direction and its reference radial is off it")
}

/// The world xy sketch plane lifted to station `z0`, the placement
/// every axis-aligned fixture here extrudes from.
pub fn sketch_at<T: Decide>(z0: T) -> SketchPlane<T> {
    SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(T::zero(), T::zero(), z0)))
}

/// **A prism on an arbitrary sketch plane**: one closed loop of
/// `verts`, extruded `h` along that plane's normal.
pub fn prism_on<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    verts: Vec<(Point2<T>, T)>,
    h: T,
    tol: Tol,
) -> Body<T> {
    extruded(plane, vec![bulge_loop(verts)], h, tol)
}

/// **A prism**: one closed profile loop extruded `h` along `+z`.
///
/// Takes the vertices rather than a shape so the L-prism, the
/// arc-sided prism and the turned box are all one door;
/// panics on an invalid loop, which is a fixture bug, not an outcome.
pub fn prism<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    h: T,
    tol: Tol,
) -> Body<T> {
    prism_at(verts, T::zero(), h, tol)
}

/// [`prism`] with its sketch plane lifted to station `z0`: the loop
/// is extruded from `z0` up by `h`. The one home of the lifted
/// extrusion, so a fixture that stacks a prism on or into another body
/// does not re-spell the plane.
pub fn prism_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    z0: T,
    h: T,
    tol: Tol,
) -> Body<T> {
    prism_on(sketch_at(z0), verts, h, tol)
}

/// **The #935 zone**: a sphere zone off the equator — sphere `R = 2`
/// about the origin, sliced at `y = −0.5` and `y = 1`, bored on-axis
/// at `bore` — the body issue 935 was filed on. Annular, so the full
/// revolve mints four walls and every latitude rim as ONE closed edge;
/// its two sphere rims share the sphere wall, its cap rims the caps.
///
/// Its rims ([`sphere_zone_rims`]): sphere-lo `(√3.75, −0.5)`, sphere-hi
/// `(√3, 1)`, bore-lo `(bore, −0.5)`, bore-hi `(bore, 1)`.
pub fn sphere_zone(bore: f64, rev: crate::Revolution<f64>, tol: Tol) -> Body<f64> {
    keyed::sphere_zone(bore, rev, tol).body
}

/// [`sphere_zone`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0.
pub mod sphere_zone_rims {
    /// `(bore, −0.5)`: the bore's lower rim.
    pub const BORE_LO: usize = 0;
    /// `(√3.75, −0.5)`: the sphere's lower rim.
    pub const SPHERE_LO: usize = 1;
    /// `(√3, 1)`: the sphere's upper rim.
    pub const SPHERE_HI: usize = 2;
    /// `(bore, 1)`: the bore's upper rim.
    pub const BORE_HI: usize = 3;
}

/// **The BLEND-1 lantern**: a pole-touching solid of revolution —
/// base disk, unit-sphere belly to the 3-4-5 shoulder `(0.8, 0.6)`,
/// cone to the lip `(0.2, 1.2)`, top disk — every wall one band and
/// every latitude rim one closed edge on its wall's seam vertex.
///
/// Its rims ([`lantern_rims`]): neck `(1, 0)`, shoulder
/// `(0.8, 0.6)`, lip `(0.2, 1.2)`.
pub fn lantern(tol: Tol) -> Body<f64> {
    keyed::lantern(tol).body
}

/// [`lantern`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0.
pub mod lantern_rims {
    /// `(1, 0)`: the neck, where the base meets the belly.
    pub const NECK: usize = 1;
    /// `(0.8, 0.6)`: the shoulder, where the belly meets the cone.
    pub const SHOULDER: usize = 2;
    /// `(0.2, 1.2)`: the lip, where the cone meets the top.
    pub const LIP: usize = 3;
    /// The three, neck to lip.
    pub const ALL: [usize; 3] = [NECK, SHOULDER, LIP];
}

/// **The lentil**: the solid between two unit spheres centred at
/// `(0, ∓0.6)`, bored on-axis at `0.6` so the profile stays annular and
/// every latitude rim is one closed edge. Its equator, radius `0.8`, is
/// a convex sphere×sphere rim; every crossing is a 3-4-5 point of its
/// own sphere, exact in binary.
pub fn lentil(tol: Tol) -> Body<f64> {
    keyed::lentil(tol).body
}

/// [`lentil`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0.
pub mod lentil_rims {
    /// `(0.6, −0.2)`: the bore meets the lower wall.
    pub const BORE_LO: usize = 0;
    /// `(0.8, 0)`: the two spheres meet.
    pub const EQUATOR: usize = 1;
    /// `(0.6, 0.2)`: the upper wall meets the bore.
    pub const BORE_HI: usize = 2;
}

// ---------------------------------------------------------------------
// The swept elbow — the corpus's one curved-path `sweep_body`.
// ---------------------------------------------------------------------

/// The elbow path's radius, meters.
pub const ELBOW_R: f64 = 3.0;
/// The elbow's square cross-section half-width, meters.
pub const ELBOW_H: f64 = 0.25;
/// The station count the elbow is skinned at.
pub const ELBOW_STATIONS: usize = 9;
/// The v-degree the elbow's stations are interpolated at.
pub const ELBOW_V_DEGREE: usize = 3;

/// The arc from `a` to `b` with `bulge` as a `geom-brep` sketch
/// segment, carrying the carrier and sweep the profile's arc lowering
/// (`arc_to(Bulge)`'s, through [`bulge_loop`]) stores — no arithmetic
/// of its own.
///
/// # Panics
///
/// If `bulge` is exactly zero, which lowers to a line.
pub fn bulge_arc(a: Point2<f64>, b: Point2<f64>, bulge: f64) -> SketchSegment<f64> {
    let lp = bulge_loop(vec![(a, bulge), (b, 0.0)]);
    let profile::Segment::Arc(arc) = lp.segments()[0] else {
        panic!("a zero bulge lowers to a line, not an arc");
    };
    SketchSegment::Arc { a, b, arc }
}

/// **The elbow's path**: a quarter circle of radius [`ELBOW_R`] in the
/// world YZ plane, starting at the origin with tangent `+z` — so the
/// identity-placed profile, which lies in the world XY plane, is
/// already perpendicular to it — and ending at `(0, R, R)`. Its centre
/// is `(0, R, 0)` and its axis of revolution is the world-x direction
/// through that centre.
///
/// The sketch arc runs `(0,0) → (R,R)` with `bulge = tan(θ/4) =
/// tan(π/8)`, i.e. a 90° turn, lowered as the profile lowers it
/// ([`bulge_arc`]); the placement rotates the sketch plane by −π/2
/// about the world y-axis, sending sketch `(x, y)` to world
/// `(0, y, x)`.
pub fn elbow_path() -> NurbsCurve3<f64> {
    let place = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        -core::f64::consts::FRAC_PI_2,
    );
    segment_curve(bulge_arc(
        Point2::new(0.0, 0.0),
        Point2::new(ELBOW_R, ELBOW_R),
        geom_core::Real::tan(core::f64::consts::PI / 8.0),
    ))
    .expect("the elbow path is a well-formed quarter arc")
    .map_points(|p| place.transform_point(p))
}

/// The elbow's section: a `2·`[`ELBOW_H`]-sided square centred on the
/// profile plane's origin, unit weights — the plainest integral
/// profile there is.
pub fn elbow_section() -> Section {
    vec![ProfileLoop::polygon(
        [
            (-ELBOW_H, -ELBOW_H),
            (ELBOW_H, -ELBOW_H),
            (ELBOW_H, ELBOW_H),
            (-ELBOW_H, ELBOW_H),
        ]
        .into_iter()
        .map(|(x, y)| Point2::new(x, y)),
    )]
}

/// **The swept elbow** — [`elbow_section`] carried along
/// [`elbow_path`] at [`ELBOW_STATIONS`] stations, v-degree
/// [`ELBOW_V_DEGREE`]: walls of degree 1×3 whose stations lie exactly
/// on the quarter torus of square cross-section, so the body's volume
/// converges to that torus's Pappus volume `(2h)²·R·π/2`.
///
/// This is the tree's ONE curved-path swept body. It is the corpus
/// constant for the STEP fixture, the tessellation rows and the
/// skin-integrality bracket alike, and it lives here so those suites
/// meter the same solid rather than six independent re-derivations of
/// the same six constants. A suite that needs the halves separately —
/// the path under a different section, the section under a different
/// path — takes them from the two functions above.
///
/// Returns the whole [`Lofted`] handoff, because a suite that checks
/// ORIENTATION needs the wall and cap keys and not only the body;
/// [`swept_elbow`] is the body alone, for the suites that do not.
pub fn swept_elbow_lofted(tol: Tol) -> Lofted<f64> {
    sweep_body::<f64>(
        &elbow_section(),
        SketchPlane::xy(),
        &elbow_path(),
        ELBOW_STATIONS,
        ELBOW_V_DEGREE,
        tol,
    )
    .expect("the curved-path sweep body builds")
}

/// [`swept_elbow_lofted`] with every wall stored as its net, the two flat
/// ones in the bend's plane too, for the suites that read a wall's chart.
pub fn swept_elbow_on_nets(tol: Tol) -> Lofted<f64> {
    sweep_body_on_nets::<f64>(
        &elbow_section(),
        SketchPlane::xy(),
        &elbow_path(),
        ELBOW_STATIONS,
        ELBOW_V_DEGREE,
        tol,
    )
    .expect("the curved-path sweep body builds")
}

/// [`swept_elbow_lofted`]'s body alone.
pub fn swept_elbow(tol: Tol) -> Body<f64> {
    swept_elbow_lofted(tol).body.into_body()
}

// ---------------------------------------------------------------------
// The loft prism — the corpus's one NON-AFFINE skinned body.
// ---------------------------------------------------------------------

/// The prism loft's end section: the square `[−1, 1]²`.
pub const PRISM_SQUARE: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// Its middle section: the trapezoid whose two bottom corners flare by
/// ±d, d = 0.375.
///
/// The flare is the whole fixture. It makes the middle section a
/// NON-AFFINE image of the ends, so the four walls are genuinely
/// curved degree-2 nets in v rather than ruled strips — which is why
/// this body, and not a box, is what the NURBS-wall suites measure.
/// `d` is dyadic, so every corner is exact and the ±1.375 spelling and
/// the `±(1 + d)` one are the same bits.
pub const PRISM_TRAPEZOID: [(f64, f64); 4] =
    [(-1.375, -1.0), (1.375, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// The v-degree the prism's three sections are interpolated at: one
/// quadratic Bézier span through all three, which is the lowest degree
/// that can bend.
pub const PRISM_V_DEGREE: usize = 2;

/// The heights [`loft_prism`] places its sections at: unit spacing.
pub const PRISM_Z: [f64; 3] = [0.0, 1.0, 2.0];

/// A closed four-line quad section (one loop) — the plainest INTEGRAL
/// profile: unit weights, no arc anywhere.
fn quad_section(pts: [(f64, f64); 4]) -> Section {
    vec![ProfileLoop::polygon(
        pts.iter().map(|&(x, y)| Point2::new(x, y)),
    )]
}

/// **The prism's three sections**, bottom to top: square, trapezoid,
/// square.
///
/// The door for the suites that keep their own PLACEMENTS, which is
/// the suites for which the finished solid is not the subject.
///
/// Two kinds ask for them. One varies the PLACEMENT and is measuring
/// that: the reversed-stacking probe stacks these down the base
/// normal, the STEP fold re-places them at 1 : 2 spacing. The other
/// keeps the standard [`PRISM_Z`] placement but needs what
/// [`loft_prism`] has already thrown away — the [`Lofted`] handoff's
/// wall and cap keys, the geometry `loft_geometry` returns, or the
/// `(sections, places)` pair a row carries beside a second section
/// set to compare the two. A `Body` cannot serve either.
pub fn loft_prism_sections() -> Vec<Section> {
    vec![
        quad_section(PRISM_SQUARE),
        quad_section(PRISM_TRAPEZOID),
        quad_section(PRISM_SQUARE),
    ]
}

/// **Placements: `zs` as pure `+z` translations** — the one home for
/// the four lines every stacked fixture would otherwise re-spell.
///
/// It sits here rather than in a suite because its callers span
/// crates: a `tests/` module is a different crate to every other
/// crate's suites, and the fixtures here are placed by `mesh`,
/// `step-export` and `tools/tess-meter` as well as by `sweep`'s own
/// (`sweep/tests/common`'s `stacked` delegates here). Only a `src/`
/// home is reachable from all of them.
///
/// Not specific to the loft: [`prism_at`] and [`brick`] place their
/// own sketch planes, and a fixture that stacks anything joins by
/// naming this.
pub fn stacked_at(zs: &[f64]) -> Vec<SketchPlane<f64>> {
    zs.iter().map(|z| sketch_at(*z)).collect()
}

/// `8`-point Gauss–Legendre on each eighth of `[0, 1]`.
fn quadrature(f: impl Fn(f64) -> f64) -> f64 {
    const NODES: [(f64, f64); 4] = [
        (0.183_434_642_495_649_8, 0.362_683_783_378_362),
        (0.525_532_409_916_329, 0.313_706_645_877_887_3),
        (0.796_666_477_413_626_7, 0.222_381_034_453_374_48),
        (0.960_289_856_497_536_3, 0.101_228_536_290_376_26),
    ];
    (0..8)
        .map(|i| {
            let mid = (f64::from(i) + 0.5) / 8.0;
            NODES
                .iter()
                .map(|&(x, w)| w * (f(mid + x / 16.0) + f(mid - x / 16.0)))
                .sum::<f64>()
                / 16.0
        })
        .sum()
}

/// **The volume between a 20 × 10 rectangle at `z = 0` and a circle of
/// radius `r` at `z = h`**, from the definition of the ruled walls and
/// nothing of the kernel's: each wall blends a straight run of the
/// rectangle, of weight one, with a rational-quadratic arc of the circle,
/// in homogeneous coordinates, and the divergence theorem sums them with
/// the top cap (the bottom lies through the origin). Each corner is
/// joined to the middle of its quarter turn, and each end of the circle's
/// level diameter to the middle of the side that faces it.
#[must_use]
pub fn square_to_round_volume(r: f64, h: f64) -> f64 {
    let deg = |a: f64| a.to_radians();
    let walls = [
        ((-10.0, -5.0), (10.0, -5.0), 225.0, 315.0),
        ((10.0, -5.0), (10.0, 0.0), 315.0, 360.0),
        ((10.0, 0.0), (10.0, 5.0), 0.0, 45.0),
        ((10.0, 5.0), (-10.0, 5.0), 45.0, 135.0),
        ((-10.0, 5.0), (-10.0, 0.0), 135.0, 180.0),
        ((-10.0, 0.0), (-10.0, -5.0), 180.0, 225.0),
    ];
    let wall = |(a, b, from, to): ((f64, f64), (f64, f64), f64, f64)| {
        let half = deg((to - from) / 2.0);
        let mid = deg(f64::midpoint(from, to));
        let on = |t: f64, rho: f64| (rho * Real::cos(t), rho * Real::sin(t));
        // The arc's homogeneous control points: weights 1, cos(half), 1.
        let arc = [on(deg(from), r), on(mid, r), on(deg(to), r)];
        let weights = [1.0, Real::cos(half), 1.0];
        quadrature(|u| {
            let b2 = [(1.0 - u).powi(2), 2.0 * u * (1.0 - u), u.powi(2)];
            let d2 = [-2.0 * (1.0 - u), 2.0 - 4.0 * u, 2.0 * u];
            let sum = |basis: [f64; 3]| {
                let mut q = [0.0; 4];
                for i in 0..3 {
                    q[0] += basis[i] * arc[i].0;
                    q[1] += basis[i] * arc[i].1;
                    q[3] += basis[i] * weights[i];
                }
                q[2] = h * q[3];
                q
            };
            let top = sum(b2);
            let top_u = sum(d2);
            let low = [a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1), 0.0, 1.0];
            let low_u = [b.0 - a.0, b.1 - a.1, 0.0, 0.0];
            quadrature(|v| {
                let mix = |x: [f64; 4], y: [f64; 4]| {
                    core::array::from_fn::<f64, 4, _>(|i| (1.0 - v) * x[i] + v * y[i])
                };
                let (x, x_u) = (mix(low, top), mix(low_u, top_u));
                let x_v: [f64; 4] = core::array::from_fn(|i| top[i] - low[i]);
                let p = Vec3::new(x[0] / x[3], x[1] / x[3], x[2] / x[3]);
                let d = |dx: [f64; 4]| (Vec3::new(dx[0], dx[1], dx[2]) - p * dx[3]) / x[3];
                p.dot(d(x_u).cross(d(x_v)))
            })
        })
    };
    let cap = h * core::f64::consts::PI * r.powi(2);
    (walls.into_iter().map(wall).sum::<f64>() + cap) / 3.0
}

/// The pinned-corner fixtures' square's corners: 2×2, corner 0 at
/// (−1, −1), counterclockwise.
pub const PINNED_SQUARE: [(f64, f64); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];

/// **The pinned-corner fixtures' section**: [`PINNED_SQUARE`], one loop.
#[must_use]
pub fn pinned_square() -> Section {
    use profile::RawLoop;
    vec![ProfileLoop::polygon(
        PINNED_SQUARE
            .iter()
            .map(|&(x, y)| geom_core::Point2::new(x, y)),
    )]
}

/// The rotation by `angle` about the axis through `at` along `about`.
#[must_use]
pub fn turn_about(at: [f64; 3], about: [f64; 3], angle: f64) -> geom_core::Affine3<f64> {
    geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::new(at[0], at[1], at[2]),
        geom_core::Vec3::new(about[0], about[1], about[2]),
        angle,
    )
}

/// Each rigid map of `ms` as a section's placement, kept rigid at `tol`.
#[must_use]
pub fn rigid_places(ms: &[geom_core::Affine3<f64>], tol: geom_core::Tol) -> Vec<SketchPlane<f64>> {
    ms.iter()
        .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(m, tol)))
        .collect()
}

/// **Fixture sections at a lane scalar**: each loop of `sections`
/// carried into `T` value by value as the constants a fixture's
/// literals are ([`Real::from_f64`]), for a row that lofts at a scalar
/// other than `f64` ([`crate::loft_body`] takes its sections in the
/// scalar it builds at).
pub fn lift_sections<T: Real>(sections: &[Section]) -> Vec<Section<ProfileLoop<T>>> {
    sections
        .iter()
        .map(|s| {
            s.iter()
                .map(|lp| lp.fixture_at(geom_core::test_support::fixture::<T>))
                .collect()
        })
        .collect()
}

/// [`lift_sections`]' placements, each minted at `T`: a frame crosses
/// no scalar upward, so the fixture's twelve placement constants are
/// admitted again at `T` by the suites' own door
/// ([`geom_core::test_support::rigid`], at `tol`'s linear band).
///
/// # Panics
///
/// When a placement is not admitted at `T`.
pub fn lift_places<T: Decide>(places: &[SketchPlane<f64>], tol: Tol) -> Vec<SketchPlane<T>> {
    places
        .iter()
        .map(|p| {
            SketchPlane::from_frame(geom_core::test_support::rigid(
                &p.placement().map(geom_core::test_support::fixture::<T>),
                tol,
            ))
        })
        .collect()
}

/// [`loft_prism`] with its sections placed at `zs` instead of
/// [`PRISM_Z`]. The spacing is the only thing the fold varies, so it
/// is the only thing this door takes.
pub fn loft_prism_at(zs: &[f64], tol: Tol) -> Body<f64> {
    crate::loft_body::<f64>(
        &loft_prism_sections(),
        &stacked_at(zs),
        &crate::LoftMatch::InOrder,
        PRISM_V_DEGREE,
        tol,
    )
    .expect("the prism's sections skin")
    .body
    .into_body()
}

/// **The loft prism**: [`loft_prism_sections`] stacked at [`PRISM_Z`]
/// and skinned at [`PRISM_V_DEGREE`] — 2 described non-rational NURBS
/// walls, 2 plane walls (the sides whose corners keep to one plane), 2
/// planar caps, NURBS seam carriers on the 4 wall–wall edges,
/// V = 9 m³ exactly (derived in `sweep/tests/m6_loft_body.rs`).
///
/// The corpus's first NURBS-walled body, and the one every downstream
/// suite reaches for when it needs curved walls without an arc: the
/// mesher's goldens and budget rows, the STEP fixture, the editor's
/// corpus document and the tessellation meter are all measuring THIS
/// solid, and were each rebuilding it.
pub fn loft_prism(tol: Tol) -> Body<f64> {
    loft_prism_at(&PRISM_Z, tol)
}

/// [`loft_prism_at`] with every wall stored as its net, the two flat ones
/// too ([`loft_body_on_nets`]).
pub fn loft_prism_on_nets_at(zs: &[f64], tol: Tol) -> Body<f64> {
    loft_body_on_nets::<f64>(
        &loft_prism_sections(),
        &stacked_at(zs),
        &crate::LoftMatch::InOrder,
        PRISM_V_DEGREE,
        tol,
    )
    .expect("the prism's sections skin")
    .body
    .into_body()
}

/// [`loft_prism`] with every wall stored as its net, the two flat ones too.
pub fn loft_prism_on_nets(tol: Tol) -> Body<f64> {
    loft_prism_on_nets_at(&PRISM_Z, tol)
}

/// **A lofted cylinder**: the unit circle as two semicircles (bulge 1)
/// at `z = 0` and `z = h`, skinned straight at degree 1 — π·h m³.
///
/// Each semicircle is two rational quarter arcs joined at a knot of
/// multiplicity two ([`segment_curve`]), and the loft cuts each wall at
/// that joint, so the body has four quarter walls and none carries a
/// crease ([`lofted_cylinder_walls`] keeps the creased surfaces).
pub fn lofted_cylinder(h: f64, tol: Tol) -> Body<f64> {
    let (sections, places) = lofted_cylinder_sections(h);
    crate::loft_body::<f64>(&sections, &places, &crate::LoftMatch::InOrder, 1, tol)
        .expect("the circle lofts")
        .body
        .into_body()
}

/// **[`lofted_cylinder`]'s two skinned surfaces, uncut**
/// ([`crate::loft_geometry`]): each semicircle's surface carries a C⁰
/// crease in `u` at `x = 0`, the sub-arc joint the body is cut at. A
/// creased net for the readers whose crease arms no built face reaches.
pub fn lofted_cylinder_walls(h: f64, tol: Tol) -> Vec<Arc<NurbsSurface<f64>>> {
    let (sections, places) = lofted_cylinder_sections(h);
    crate::loft_geometry(
        &sections,
        &places,
        &crate::LoftMatch::InOrder,
        1,
        &[0.0, 1.0],
        tol,
    )
    .expect("the circle skins")
    .walls
    .remove(0)
}

/// The unit circle as two semicircles at `z = 0` and `z = h`.
fn lofted_cylinder_sections(h: f64) -> (Vec<Section>, Vec<SketchPlane<f64>>) {
    let lp = bulge_loop(vec![
        (Point2::new(1.0, 0.0), 1.0),
        (Point2::new(-1.0, 0.0), 1.0),
    ]);
    (vec![vec![lp.clone()], vec![lp]], stacked_at(&[0.0, h]))
}

// ------------------------------------------------------------------
// Shared assertion helpers for the blend suites — one home each.
// ------------------------------------------------------------------

/// The faces across the edges of `face`'s outer cycle, deduplicated —
/// a band's NEIGHBOURS, which is how a door is proved rather than
/// inferred: the ladder's band sits between one plane face and the
/// ring-free cap, the annulus's between the two walls.
pub fn faces_around<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<FaceKey> {
    let LoopBoundary::Cycle { first } = body
        .get_loop(body.get_face(face).unwrap().outer)
        .unwrap()
        .boundary
    else {
        panic!("a band's outer loop is a cycle")
    };
    let mut out: Vec<FaceKey> = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .map(|he| {
            let mate = body.mate(he).unwrap();
            body.face_of_half_edge(mate)
                .expect("a band edge's mate bounds a face")
        })
        .filter(|&f| f != face)
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// **A blend record no surgery wrote**, for a row that plants its own
/// rows to reach a reading no blend run makes.
#[must_use]
pub fn unwritten_blend_naming() -> crate::blend::BlendNaming {
    crate::blend::BlendNaming::unwritten()
}

/// **Naming totality on any blend result — open bands, corners and
/// closed-rim bands — in every direction the birth records owe.**
///
/// (a) Every output face, edge and vertex is a recorded mint or a
/// survivor of the source; (b) every recorded retirement names a SOURCE
/// key that did not survive; (c) every source entity ABSENT from the
/// output is a recorded retirement — a dead edge or vertex, or an edge a
/// band or blend row replaced; (d) every recorded mint is PRESENT in the
/// output (a stale row naming an entity a later split subdivided away
/// is the shape this direction exists for); (e) no mint is recorded
/// twice, and no mint reuses a source key — except a split FRAGMENT
/// (`meridian_remnants`, `slits`), whose key may be its own parent's,
/// because `split_edge` hands the parent key to one child. (c) is the
/// direction (a) and (b) do not imply: a retirement the surgery forgets
/// to record is invisible to both and to the census delta alike. Also:
/// the band and blend rows together name exactly `requested`. The
/// blend ends with the join (`BlendNaming::edge_joins`): an edge or
/// vertex a join killed is its row there, so (c) and (d) read it as
/// accounted for, mint or source alike. The
/// per-row COUNTS (feet, splits, retired seam vertices) stay in the
/// rows, because they are the fixture's, not the walk's.
pub fn assert_naming_totality<T: topo::AtRestPolicy>(
    source: &Body<T>,
    out: &Blended<T>,
    requested: &[EdgeKey],
    what: &str,
) {
    let rec = &out.naming;
    // Every birth row of every band — the blank phase's, the ruled
    // band's and the rim phase's — so the walk is total over whatever
    // the request carved.
    let mut minted_faces: Vec<FaceKey> = rec
        .blends
        .iter()
        .map(|(f, _)| *f)
        .chain(rec.corners.iter().map(|(f, _)| *f))
        .chain(rec.bands.iter().map(|(f, _)| *f))
        .collect();
    let mut minted_edges: Vec<EdgeKey> = rec
        .rim_trims
        .iter()
        .map(|(e, _, _)| *e)
        .chain(rec.meridian_remnants.iter().map(|(e, _)| *e))
        .chain(rec.slits.iter().map(|(e, _, _)| *e))
        .chain(rec.sections.iter().map(|(e, _, _)| *e))
        .chain(rec.trims.iter().map(|(e, _, _)| *e))
        .chain(rec.arcs.iter().map(|(e, _, _)| *e))
        .chain(rec.mitres.iter().map(|(e, _)| *e))
        .collect();
    let mut minted_vertices: Vec<topo::VertexKey> = rec
        .rim_feet
        .iter()
        .map(|(v, _)| *v)
        .chain(rec.meridian_splits.iter().map(|(v, _, _, _)| *v))
        .chain(rec.feet.iter().map(|(v, _, _)| *v))
        .chain(rec.turn_feet.iter().map(|(v, _)| *v))
        .chain(rec.host_feet.iter().map(|(v, _, _)| *v))
        .collect();
    // (e) recorded once each.
    fn once<K: Ord + Copy>(v: &mut Vec<K>, what: &str, kind: &str) {
        let n = v.len();
        v.sort_unstable();
        v.dedup();
        assert_eq!(n, v.len(), "{what}: a {kind} mint was recorded twice");
    }
    once(&mut minted_faces, what, "face");
    once(&mut minted_edges, what, "edge");
    once(&mut minted_vertices, what, "vertex");
    // (e) no mint reuses a key — the split fragments excepted, whose
    // key may be their own parent's and never an unrelated survivor's.
    for f in &minted_faces {
        assert!(
            source.get_face(*f).is_none(),
            "{what}: a minted face reused a key: {f:?}"
        );
    }
    let fragments: Vec<(EdgeKey, EdgeKey)> = rec
        .meridian_remnants
        .iter()
        .copied()
        .chain(rec.slits.iter().map(|(e, m, _)| (*e, *m)))
        .chain(rec.sections.iter().map(|(e, m, _)| (*e, *m)))
        .collect();
    for e in &minted_edges {
        match fragments.iter().find(|(k, _)| k == e) {
            Some((_, parent)) => assert!(
                e == parent || source.get_edge(*e).is_none(),
                "{what}: a split fragment carries a key that is neither its parent's nor fresh: {e:?}"
            ),
            None => assert!(
                source.get_edge(*e).is_none(),
                "{what}: a minted edge reused a key: {e:?}"
            ),
        }
    }
    for v in &minted_vertices {
        assert!(
            source.get_vertex(*v).is_none(),
            "{what}: a minted vertex reused a key: {v:?}"
        );
    }
    // (d) every mint is present, unless the closing join killed it:
    // its `gone` edge and its vertex are its row in `edge_joins`.
    let joined_gone: Vec<EdgeKey> = rec.edge_joins.iter().map(|j| j.gone).collect();
    let joined_vertex: Vec<topo::VertexKey> = rec.edge_joins.iter().map(|j| j.vertex).collect();
    minted_edges.retain(|e| !joined_gone.contains(e));
    minted_vertices.retain(|v| !joined_vertex.contains(v));
    for f in &minted_faces {
        assert!(
            out.body.get_face(*f).is_some(),
            "{what}: a recorded face mint is absent: {f:?}"
        );
    }
    for e in &minted_edges {
        assert!(
            out.body.get_edge(*e).is_some(),
            "{what}: a recorded edge mint is absent from the output (a superseded row survived): {e:?}"
        );
    }
    for v in &minted_vertices {
        assert!(
            out.body.get_vertex(*v).is_some(),
            "{what}: a recorded vertex mint is absent: {v:?}"
        );
    }
    // (a)
    for (k, _) in out.body.faces() {
        assert!(
            minted_faces.contains(&k) || source.get_face(k).is_some(),
            "{what}: output face {k:?} is neither minted nor a survivor"
        );
    }
    for (k, _) in out.body.edges() {
        assert!(
            minted_edges.contains(&k) || source.get_edge(k).is_some(),
            "{what}: output edge {k:?} is neither minted nor a survivor"
        );
    }
    for (k, _) in out.body.vertices() {
        assert!(
            minted_vertices.contains(&k) || source.get_vertex(k).is_some(),
            "{what}: output vertex {k:?} is neither a recorded mint nor a survivor"
        );
    }
    // (b)
    for e in &rec.dead.edges {
        assert!(
            source.get_edge(*e).is_some(),
            "{what}: a retirement names a source edge, got {e:?}"
        );
        assert!(
            out.body.get_edge(*e).is_none() || minted_edges.contains(e),
            "{what}: a retired edge does not survive: {e:?}"
        );
    }
    for v in &rec.dead.vertices {
        assert!(
            source.get_vertex(*v).is_some(),
            "{what}: a retirement names a source vertex, got {v:?}"
        );
        assert!(
            out.body.get_vertex(*v).is_none(),
            "{what}: a retired vertex does not survive: {v:?}"
        );
    }
    // The edges a band replaced: a closed chain's arcs (`bands`) or an
    // open link's edge (`blends`) — together, exactly the request.
    let mut banded: Vec<EdgeKey> = rec
        .bands
        .iter()
        .flat_map(|(_, edges)| edges.iter().copied())
        .chain(rec.blends.iter().map(|(_, e)| *e))
        .collect();
    // (c)
    for (k, _) in source.edges() {
        if out.body.get_edge(k).is_none() {
            assert!(
                rec.dead.edges.contains(&k) || banded.contains(&k) || joined_gone.contains(&k),
                "{what}: source edge {k:?} vanished with no retirement recorded"
            );
        }
    }
    for (k, _) in source.vertices() {
        if out.body.get_vertex(k).is_none() {
            assert!(
                rec.dead.vertices.contains(&k) || joined_vertex.contains(&k),
                "{what}: source vertex {k:?} vanished with no retirement recorded"
            );
        }
    }
    for f in &rec.dead.faces {
        assert!(
            source.get_face(*f).is_some(),
            "{what}: a retirement names a source face, got {f:?}"
        );
        assert!(
            out.body.get_face(*f).is_none(),
            "{what}: a retired face does not survive: {f:?}"
        );
    }
    for (k, _) in source.faces() {
        assert!(
            out.body.get_face(k).is_some() || rec.dead.faces.contains(&k),
            "{what}: source face {k:?} vanished with no retirement recorded — a support \
             shrinks, it does not die"
        );
    }
    banded.sort_unstable();
    let mut want = requested.to_vec();
    want.sort_unstable();
    assert_eq!(
        banded, want,
        "{what}: the band and blend rows name exactly the requested edges"
    );
}

/// **A recourse sentence promises the carve on EITHER material side and
/// hedges on nothing** — the one home of the pin the suites spell
/// against a recourse sentence. The negative half names the hedge
/// SHAPES a conditioned clause would take, so a rewording that keeps
/// the promise but re-conditions it goes red here.
pub fn assert_promises_either_side(sentence: &str) {
    assert!(
        sentence.contains("either material side"),
        "the carve half is promised on both sides: {sentence}"
    );
    for hedge in [
        "CONVEX",
        "convex side",
        "convex only",
        "convex-only",
        "only where",
        "where the rim is",
        "not on a concave",
    ] {
        assert!(
            !sentence.contains(hedge),
            "the carve half conditions on nothing, but carries {hedge:?}: {sentence}"
        );
    }
}

pub mod crossed_run;
/// What a boolean built through a sphere cut-in leaves of the cut:
/// nothing. A check of a built body, here because the `mesh` suites
/// read it too.
pub mod cut_trace;

/// Rims named by the record their builder returns: [`RevolvedBody`],
/// [`ExtrudedBody`], [`RealizedBody`].
pub mod keyed;
pub mod rims;
pub use rims::{
    Cap, CircleAt, ExtrudedBody, RealizedBody, RevolvedBody, Within, assert_circle,
    assert_circle_census, assert_closed_circle, assert_z_rim_census, circle_edges_on, face_edges,
    rim_trim_on,
};

/// The volume a ball shares with a solid of revolution, by a 1-D
/// integral of closed forms with its error stated: the lens a cut-in's
/// rows check their volumes against, from the `sweep` and `mesh` suites.
pub mod lens;

/// A block with boxes cut from it and its hollow's volume, for the shell's
/// rows here and on a body read back from STEP.
pub mod cut_block;
/// A polygon drawn in by a wall, and the walls that a shell leaves of a prism
/// over it, for the shell's rows here and on a body read back from STEP.
pub mod drawn_in;
/// A joint of two rods cut flat, the moves of its flat and its volume, for
/// the offset's rows here and on a body read back from STEP.
pub mod rod_joint;
/// The upright twin of a leaned extrusion and of the planes that cut it:
/// the oracle of a cut's volume, for the suites that cut a leaned body.
pub mod shear;
/// A rod drilled at a slant and its insets' volume, for the shell's rows
/// here and on a body read back from STEP.
pub mod slanted_hole;
/// A rod's end where the inset slides a seam past a corner, for the shell's
/// rows here and on a body read back from STEP.
pub mod slid_seam;
/// An outline of lines and arcs turned about an axis, and what a shell of it
/// should be, for the shell's rows here and on a body read back from STEP.
pub mod turned_outline;

/// **Pappus pieces for a meridian-plane fill or cut**: `(area, ∫x dA)`
/// of the elementary regions a fillet's cross-section decomposes into,
/// so a row can derive a revolved volume delta by hand as
/// `2π Σ ∫x dA` ([`pappus::pappus_volume`]) and compare it to the measured one.
/// Coordinates are the meridian half-plane's `(x, y)` with the axis at
/// `x = 0`. Each piece's centroid is the textbook one; the row states
/// which pieces are added and which subtracted, and why.
pub mod pappus {
    use core::f64::consts::TAU;

    /// A triangle `(a, b, c)`: area `½|(b−a)×(c−a)|`, centroid the mean.
    #[must_use]
    pub fn triangle(a: (f64, f64), b: (f64, f64), c: (f64, f64)) -> (f64, f64) {
        let area = 0.5 * ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
        (area, area * (a.0 + b.0 + c.0) / 3.0)
    }

    /// The MINOR circular sector at `c` of radius `rho` between the rays
    /// to `f1` and `f2` (angle `θ < π`): area `½ρ²θ`, centroid
    /// `4ρ sin(θ/2) / (3θ)` from `c` along the bisector.
    #[must_use]
    pub fn sector(c: (f64, f64), rho: f64, f1: (f64, f64), f2: (f64, f64)) -> (f64, f64) {
        let (u, v) = ((f1.0 - c.0, f1.1 - c.1), (f2.0 - c.0, f2.1 - c.1));
        let theta = angle(u, v);
        let area = 0.5 * rho.powi(2) * theta;
        let d = 4.0 * rho * geom_core::Real::sin(theta / 2.0) / (3.0 * theta);
        let bis = unit((u.0 + v.0, u.1 + v.1));
        (area, area * (c.0 + d * bis.0))
    }

    /// The circular SEGMENT of the circle centred `o` of radius `big_r`
    /// between the chord `a`–`b` and the minor arc: area
    /// `½R²(φ − sin φ)`, centroid `4R sin³(φ/2) / (3(φ − sin φ))` from
    /// `o` along the chord's bisector.
    #[must_use]
    pub fn segment(o: (f64, f64), big_r: f64, a: (f64, f64), b: (f64, f64)) -> (f64, f64) {
        let (u, v) = ((a.0 - o.0, a.1 - o.1), (b.0 - o.0, b.1 - o.1));
        let phi = angle(u, v);
        let area = 0.5 * big_r.powi(2) * (phi - geom_core::Real::sin(phi));
        let d = 4.0 * big_r * geom_core::Real::sin(phi / 2.0).powi(3)
            / (3.0 * (phi - geom_core::Real::sin(phi)));
        let bis = unit((u.0 + v.0, u.1 + v.1));
        (area, area * (o.0 + d * bis.0))
    }

    /// `2π Σ ∫x dA` over signed pieces: the revolved volume of the
    /// region they compose.
    #[must_use]
    pub fn pappus_volume(pieces: &[(f64, (f64, f64))]) -> f64 {
        TAU * pieces.iter().map(|(sign, (_, mx))| sign * mx).sum::<f64>()
    }

    fn angle(u: (f64, f64), v: (f64, f64)) -> f64 {
        let dot = u.0 * v.0 + u.1 * v.1;
        let cross = u.0 * v.1 - u.1 * v.0;
        geom_core::Real::atan2(cross.abs(), dot)
    }

    fn unit(v: (f64, f64)) -> (f64, f64) {
        let n = (v.0 * v.0 + v.1 * v.1).sqrt();
        (v.0 / n, v.1 / n)
    }
}

/// **The waist's material-adding fill, by Pappus** — the 90-degree case
/// of [`wedge_fill`], at the waist's own two generators.
///
/// In the meridian half-plane the waist vertex is `V = (x_v, y_v)`,
/// where the lower generator (from `(1, 0)`, direction `(-1, 1)/2^(1/2)`)
/// meets the upper one (to `(1, 1)`, direction `(1, 1)/2^(1/2)`). The
/// material is on the axis side, so the VOID wedge at `V` opens toward
/// `+x` between the two generators and is 90 degrees; the rim is
/// concave, and the rolling ball rests in that void.
///
/// The fill region is the curvilinear triangle bounded by the two
/// generators and the fillet arc — the kite minus the sector at the
/// ball's centre — which is exactly what [`wedge_fill`] composes for any
/// wedge. This name survives because the waist's own generator
/// directions are worth stating once; the ARITHMETIC has one home.
///
/// **Not bit-identical to the collected algebraic form it replaces**,
/// and measured rather than assumed: the composed value differs by at
/// most `2.6e-17` over `r` in `{0.02, 0.05, 0.1}` — an
/// association-order difference, on fills of order `1e-3`, far under
/// both callers' bars (H4's `1e-14` absolute and its interval twin's
/// `1e-9` enclosure width, both re-run green). Output stability may
/// choose between two spellings; it may not keep a second
/// implementation (`memories/output-stability-as-justification.md`).
#[must_use]
pub fn waist_fill(x_v: f64, r: f64) -> f64 {
    let s2 = core::f64::consts::SQRT_2;
    // The station is not an argument because it cannot matter: Pappus's
    // first moment about the axis is invariant under a shift in `y`, and
    // the wedge's shape is fixed by its two directions.
    wedge_fill((x_v, 0.0), (1.0 / s2, -1.0 / s2), (1.0 / s2, 1.0 / s2), r)
}

/// **The bowl**: a flat floor at `y = 1` from the axis out to radius 1,
/// then a lip rising to `(1.5, 1.5)` and back down the outside to the
/// base — `(0,0) (1.5,0) (1.5,1.5) (1,1) (0,1)` revolved fully.
///
/// Pole-touching; a full revolve builds each disc whole, so its FLOOR
/// rim `(1, 1)` is the plane-hosted closed rim whose crossings
/// are TRIVALENT — one plane face carrying both arcs in its own outer
/// cycle — and it is CONCAVE, an inside corner whose band ADDS material.
/// That is the pairing the closed-rim suites need: every other
/// plane-hosted fixture in the tree is convex.
pub fn bowl(tol: Tol) -> Body<f64> {
    bowl_at(tol)
}

/// [`bowl`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0.
pub mod bowl_rims {
    /// `(1.5, 0)`: the base meets the outside wall.
    pub const BASE: usize = 1;
    /// `(1.5, 1.5)`: the lip.
    pub const LIP: usize = 2;
    /// `(1, 1)`: the floor rim, concave and trivalent.
    pub const FLOOR: usize = 3;
}

/// [`bowl`] at any scalar: the same five dyadic vertices through the
/// same doors, so the interval twin differs in the scalar and nothing
/// else.
pub fn bowl_at<T: Decide + topo::AtRestPolicy>(tol: Tol) -> Body<T> {
    keyed::bowl_at(tol).body
}

/// **The rolling ball's fill at a wedge, by Pappus** — the general form
/// [`waist_fill`] is the 90-degree case of, and the one home both the
/// `f64` rows and their interval twins read.
///
/// `k` is the profile corner and `da`, `db` the two generator
/// directions leaving it, spanning the wedge the ball rests in. The
/// ball of radius `r` touches both rays; the region between the corner
/// and its arc is the kite `k, fa, c, fb` minus the sector at `c`
/// between the feet, and Pappus revolves it.
///
/// **The wedge is the MATERIAL's on a convex rim and the VOID's on a
/// concave one**, and that is the only difference between the two
/// material sides: the region is the same shape, the carve REMOVES it
/// on the convex side and ADDS it on the concave one, so a caller
/// supplies the sign. Nothing of the kernel enters — the corner and the
/// two directions are read off the fixture's own profile.
#[must_use]
pub fn wedge_fill(k: (f64, f64), da: (f64, f64), db: (f64, f64), r: f64) -> f64 {
    let unit = |v: (f64, f64)| {
        let n = (v.0 * v.0 + v.1 * v.1).sqrt();
        (v.0 / n, v.1 / n)
    };
    let (da, db) = (unit(da), unit(db));
    let wedge =
        geom_core::Real::atan2((da.0 * db.1 - da.1 * db.0).abs(), da.0 * db.0 + da.1 * db.1);
    let t = r / geom_core::Real::tan(wedge / 2.0);
    let d = r / geom_core::Real::sin(wedge / 2.0);
    let bis = unit((da.0 + db.0, da.1 + db.1));
    let fa = (k.0 + t * da.0, k.1 + t * da.1);
    let fb = (k.0 + t * db.0, k.1 + t * db.1);
    let c = (k.0 + d * bis.0, k.1 + d * bis.1);
    pappus::pappus_volume(&[
        (1.0, pappus::triangle(k, fa, c)),
        (1.0, pappus::triangle(k, c, fb)),
        (-1.0, pappus::sector(c, r, fa, fb)),
    ])
}

/// **A pole-touching hemisphere of radius `r` on a flat base disc**: the
/// base `(0,0)→(r,0)` and the sphere quarter `(r,0)→(0,r)`, revolved
/// fully. The simplest plane-hosted closed rim there is — one profile
/// segment per support — and its equator, the base disc being built
/// whole, is the hostless-crossing shape with a plane×sphere pair.
pub fn hemisphere_on_flat_base(r: f64, tol: Tol) -> Body<f64> {
    hemisphere_on_flat_base_at(r, tol)
}

/// [`hemisphere_on_flat_base`]'s profile vertex by the rim it revolves
/// to, for [`RevolvedBody::rim`] on loop 0.
pub mod hemisphere_on_flat_base_rims {
    /// `(r, 0)`: the equator, where the base meets the sphere.
    pub const EQUATOR: usize = 1;
}

/// [`hemisphere_on_flat_base`] at any scalar, so the interval twin
/// differs in the scalar and nothing else.
pub fn hemisphere_on_flat_base_at<T: Decide + topo::AtRestPolicy>(r: T, tol: Tol) -> Body<T> {
    keyed::hemisphere_on_flat_base_at(r, tol).body
}

/// **The plane×sphere hostless carve's removed volume, by Pappus** — the
/// unit sphere of radius `big_r` centred at the origin meeting the plane
/// `y = 0` at the rim of radius `big_r`, material above the plane and
/// inside the sphere, filleted at radius `r`.
///
/// The ball rests `r` above the floor and internally tangent to the
/// sphere, so its centre is `C = (sqrt((R-r)^2 - r^2), r)` and its feet
/// are `F_a = (C_x, 0)` and `F_b = C·R/(R-r)`. The removed meridian
/// region is the kite `K, F_a, C, F_b` PLUS the circular segment of the
/// sphere's own circle between the chord `K`–`F_b` and its arc (the arc
/// bulges away from the centre, so the region holds it and the
/// straight-sided kite does not) MINUS the sector at `C` between the
/// feet. One home, because the `f64` rows and the interval twin read the
/// same truth.
#[must_use]
pub fn plane_sphere_cut(big_r: f64, r: f64) -> f64 {
    let k = (big_r, 0.0);
    let cx = ((big_r - r).powi(2) - r.powi(2)).sqrt();
    let c = (cx, r);
    let fa = (cx, 0.0);
    let scale = big_r / (big_r - r);
    let fb = (c.0 * scale, c.1 * scale);
    pappus::pappus_volume(&[
        (1.0, pappus::triangle(k, fa, c)),
        (1.0, pappus::triangle(k, c, fb)),
        (1.0, pappus::segment((0.0, 0.0), big_r, k, fb)),
        (-1.0, pappus::sector(c, r, fa, fb)),
    ])
}

/// **The plane×sphere corner where the ball rests OUTSIDE the sphere**,
/// by Pappus — the sphere of radius `big_r` centred at the origin
/// meeting the plane `y = 0` at the rim of radius `big_r`, with the
/// material on the far side of the sphere from that centre and the
/// fillet ball EXTERNALLY tangent to it at radius `r`.
///
/// The sibling of [`plane_sphere_cut`], and a different closed form: the
/// ball's centre is `‖C‖ = R + r` rather than `R − r`, so
/// `C = (sqrt((R+r)^2 - r^2), r)`, the feet are `F_a = (C_x, 0)` and
/// `F_b = C·R/(R+r)` — and `F_b` now lies BETWEEN the centre and `C`,
/// so the sphere's arc between the chord `K`–`F_b` and itself bulges
/// INTO the kite `K, F_a, C, F_b` and its segment is SUBTRACTED, where
/// the internal case adds it. The sector at `C` is subtracted in both.
///
/// It is the boss's dome rim and the dimple's, exactly: the two are
/// mirror images through the rim's own plane, so one form serves both
/// and the SIGN is the material side — the dome rim's 270° material
/// wedge makes it CONCAVE and the band adds this region, the dimple's
/// 90° wedge makes it CONVEX and the band removes it.
#[must_use]
pub fn plane_sphere_external_cut(big_r: f64, r: f64) -> f64 {
    let k = (big_r, 0.0);
    let cx = ((big_r + r).powi(2) - r.powi(2)).sqrt();
    let c = (cx, r);
    let fa = (cx, 0.0);
    let scale = big_r / (big_r + r);
    let fb = (c.0 * scale, c.1 * scale);
    pappus::pappus_volume(&[
        (1.0, pappus::triangle(k, fa, c)),
        (1.0, pappus::triangle(k, c, fb)),
        (-1.0, pappus::segment((0.0, 0.0), big_r, k, fb)),
        (-1.0, pappus::sector(c, r, fa, fb)),
    ])
}

/// **The boss**: a cylinder of radius 1 and height 1 whose flat top runs
/// in to radius 0.5, where a hemisphere of radius 0.5 rises to the pole
/// — `(0,0) (1,0) (1,1) (0.5,1)[bulge tan(π/8)] (0,1.5)` revolved fully.
/// `up` false is its DIMPLE twin, the same hemisphere dug into the top
/// instead (bulge `−tan(π/8)`, apex `(0, 0.5)`).
///
/// Pole-touching: each wall is minted whole, so the flat top is ONE
/// plane ANNULUS carrying THREE
/// closed rims of three shapes at
/// once, which is why it is the fixture: its BASE rim `(1, 0)` is a
/// hostless annulus on a ring-free host, its TOP OUTER rim `(1, 1)` is a
/// hostless annulus on a host that also carries a RING, and its DOME rim
/// `(0.5, 1)` is that ring and so a LADDER. Census: `V=7 E=10 F=6`.
pub fn boss(up: bool, tol: Tol) -> Body<f64> {
    keyed::boss(up, tol).body
}

/// [`boss`]'s profile vertices by the rim each revolves to, for
/// [`RevolvedBody::rim`] on loop 0 — and [`narrowed_boss`]'s and
/// [`domed_boss`]'s, which move these vertices and keep their order.
pub mod boss_rims {
    /// `(1, 0)`: the base rim, a hostless annulus on a ring-free host.
    pub const BASE: usize = 1;
    /// `(1, 1)`: the top outer rim, on a host that also carries a ring.
    pub const TOP_OUTER: usize = 2;
    /// `(0.5, 1)`: the dome rim, that ring — a ladder.
    pub const DOME: usize = 3;
}

/// **The boss with its flat top narrowed** to outer radius `rr`, so the
/// dome rim's widened trim circle can be made to spill past the host's
/// circular outer boundary: `(0,0) (rr,0) (rr,1) (0.5,1)[dome] (0,1.5)`
/// revolved fully. The dome stays at radius 0.5, so the ladder rim's
/// containment margin against that boundary is `rr − √((0.5 + r)² − r²)`
/// and `rr` is the dial.
pub fn narrowed_boss(rr: f64, tol: Tol) -> Body<f64> {
    keyed::narrowed_boss(rr, tol).body
}

/// **The boss with its dome grown** to radius `a`, so the ring the flat
/// top carries can be made to reach into the strip the top rim's carve
/// excises: `(0,0) (1,0) (1,1) (a,1)[dome] (0,1+a)` revolved fully. The
/// outer radius stays 1, so the hostless annulus rim's containment margin
/// at fillet radius `r` is `(1 − r) − a` and `a` is the dial.
pub fn domed_boss(a: f64, tol: Tol) -> Body<f64> {
    keyed::domed_boss(a, tol).body
}

/// **The bored cylinder** — one extrude, no boolean. The outer loop is
/// the unit circle with its two vertices at azimuths `outer_phi` and
/// `outer_phi + π`; the INNER loop is a circle of radius `a` centred at
/// `(d, 0)` with its two vertices on the `x` axis. Extruded 1 along `z`.
///
/// Its top cap is one plane face whose OUTER cycle is the top rim (a
/// hostless annulus, mate the outer wall's two faces) and whose one
/// RING is the bore's top rim (a ladder rim inside a circular outer
/// boundary). The bore's closest approach to the outer rim is its vertex
/// at `(d + a, 0)`, and with `outer_phi` off the outer rim's own sample
/// lattice (`outer_phi + k·22.5°`) NO sample sits at azimuth 0 — so
/// predicate 2's sampled gap is strictly larger than the true
/// `1 − (d + a)` and the exact ring-clearance forms answer instead. That
/// misalignment is why this fixture reaches the closed-form backstop
/// where every coaxial one is screened first.
pub fn bored_cylinder(a: f64, d: f64, outer_phi: f64, tol: Tol) -> Body<f64> {
    keyed::bored_cylinder(a, d, outer_phi, tol).body
}

/// The rod's radius, meters.
pub const ROD_R: f64 = 0.5;
/// The flat's distance from the rod's axis, meters.
pub const ROD_FLAT: f64 = 0.3;
/// The rod's length, meters. **Unity**, so `A_section · L` and
/// `A_section` coincide on this fixture; the factor is pinned by the
/// `L = 2.5` rod in
/// `review_fillet_h7_r2_probes::r2_the_prism_closed_form_scales_with_the_rod_length`.
pub const ROD_L: f64 = 1.0;
/// The fillet radius the rod rows carve at, meters — one home for the
/// rod's four numbers.
pub const ROD_FILLET: f64 = 0.1;

/// **The chord a flat cuts on the [`ROD_R`] circle, and the two arcs it
/// leaves** — see [`rod_chord_at`].
#[derive(Debug, Clone, Copy)]
pub struct RodChord {
    /// Half the chord's length: the flat's half-width, and the offset
    /// of each of its two ends from the foot of the perpendicular.
    pub half: f64,
    /// The bulge of the arc the flat LEAVES STANDING — the D-profile
    /// rod's cylindrical wall — traversed counter-clockwise about the
    /// circle's centre, from the chord end at `+half` to the one at
    /// `−half`.
    pub wall_bulge: f64,
    /// The bulge of the arc the flat CUTS AWAY — the section that
    /// stands on a block's top edge, or sinks into it — traversed
    /// counter-clockwise, the other way round the same two ends.
    pub section_bulge: f64,
}

/// **The chord a plane `flat` from the axis cuts on the [`ROD_R`]
/// circle.** One home for the D-profile's arithmetic: `half` is
/// `sqrt(ROD_R² − flat²)`, and each arc's bulge is `tan(sweep / 4)` of
/// the angle it subtends at the centre, the two sweeps summing to a
/// turn.
///
/// Every ruled fixture in the tree is this chord at some `flat`: the
/// D-profile rod ([`rod_d_profile_of_length_at`]) extrudes the wall
/// arc, and a rod's section standing on — or sunk into — a block's top
/// edge extrudes the section arc. `flat` may be negative (a flat past
/// the axis), and the two fields keep their meanings there: the wall
/// arc is then the shorter of the two.
#[must_use]
pub fn rod_chord_at(flat: f64) -> RodChord {
    let half = (ROD_R.powi(2) - flat.powi(2)).sqrt();
    let wall = 2.0 * (core::f64::consts::PI - geom_core::Real::atan2(half, flat));
    RodChord {
        half,
        wall_bulge: geom_core::Real::tan(wall / 4.0),
        section_bulge: geom_core::Real::tan((core::f64::consts::TAU - wall) / 4.0),
    }
}

/// **The rod with a flat milled along it** — the `CylinderPlaneCylinder`
/// consumer: a cylinder of radius [`ROD_R`] about `z` over
/// `z ∈ [0, ROD_L]`, minus a box whose face at `x = ROD_FLAT` planes the
/// flat. Two straight creases (cylinder–plane, along the ruling), each
/// ending in the two caps — planes perpendicular to the ruling, the
/// transverse caps the ruled band is cut off at. Built through the
/// public boolean door, as a user would mill it.
///
/// `f64` only: the boolean door's scalar bound is `Decide + Bounds`, a
/// compound this file is not ratified to spell (the bracket-bound
/// allowlist is per file and scans `src/` alone, so a suite under
/// `tests/` may spell it). The interval twin takes the same body through
/// the extrude door instead — [`rod_d_profile_at`].
///
/// Bit-identical to the pre-delegation body only because `ROD_L = 1.0`
/// makes the general form's `2·len` coincide with the old `len + 1.0`;
/// the bit-dump differential is the guard, not the arithmetic.
pub fn rod_with_flat(tol: Tol) -> Body<f64> {
    rod_with_flat_at(ROD_R, ROD_FLAT, ROD_L, 1.0, tol).unwrap_or_else(|e| panic!("{e}"))
}

/// **A rod with a flat at any radius** — [`rod_with_flat`]'s
/// construction with the rod's radius `big_r`, the flat's distance
/// `flat`, the length `len` and the cutter box's half-width
/// `cutter_half` as parameters; the cutter runs from `−len/2` to
/// `3·len/2` along `z`, so `rod_with_flat` is this at
/// `(ROD_R, ROD_FLAT, ROD_L, 1.0)`, bit for bit. The boolean door keeps
/// the cylinder's stored radius exactly `big_r`, which a D-profile
/// through the extrude door does not (it reconstructs the radius from
/// a chord that collapses as the flat nears tangency). The mill's own
/// refusal comes back as text rather than a panic, so a family walk
/// can report an unbuildable member and go on.
///
/// # Errors
///
/// The boolean door's refusal, rendered.
pub fn rod_with_flat_at(
    big_r: f64,
    flat: f64,
    len: f64,
    cutter_half: f64,
    tol: Tol,
) -> Result<Body<f64>, String> {
    let disc =
        profile::circle(Point2::new(0.0, 0.0), big_r, tol).expect("the rod's disc is a valid loop");
    let rod = extruded(SketchPlane::xy(), vec![disc.into()], len, tol);
    let square = bulge_loop(
        [
            (flat, -cutter_half),
            (cutter_half, -cutter_half),
            (cutter_half, cutter_half),
            (flat, cutter_half),
        ]
        .into_iter()
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .collect(),
    );
    let cutter = extruded(sketch_at(-0.5 * len), vec![square], 2.0 * len, tol);
    let rod = topo::finish(topo::Built::of(rod), tol)
        .map_err(|e| format!("the rod is not a finished body: {e:?}"))?;
    let cutter = topo::finish(topo::Built::of(cutter), tol)
        .map_err(|e| format!("the cutter is not a finished body: {e:?}"))?;
    Ok(topo::subtract(&rod, &cutter, tol)
        .map_err(|e| format!("the flat does not mill: {e:?}"))?
        .body()
        .expect("a body remains")
        .body
        .clone()
        .into_body())
}

/// **The `+y` crease of a rod with a flat** (or of any body whose
/// cylinder–plane line edges are a rod's two creases): the one whose
/// `he_plus` starts above the axis. One crease, so a band asked for it
/// cannot collide with the other crease's on the flat.
pub fn rod_upper_crease(body: &Body<f64>) -> EdgeKey {
    let creases: Vec<EdgeKey> = rod_creases(body)
        .into_iter()
        .filter(|&k| {
            let e = body.get_edge(k).expect("a crease");
            let v = body.get_half_edge(e.he_plus).expect("its plus half").start;
            let p = body
                .get_point(body.get_vertex(v).expect("its start").point)
                .expect("its point");
            p.y > 0.0
        })
        .collect();
    assert_eq!(creases.len(), 1, "one crease on the +y side: {creases:?}");
    creases[0]
}

/// **The same rod with a flat, spelled as a D-profile extrude**: the
/// chord at `x = ROD_FLAT` and the major arc of the `ROD_R` circle — ONE
/// cap arc, sweeping past π, so the cap's rim is split nowhere and the
/// far foot's split parameter lies a turn off the carrier's principal
/// branch. Same creases, same caps, same closed form as
/// [`rod_with_flat`]; generic over the scalar for the interval twin
/// (the extrude door's bound is `Decide + AtRestPolicy`, no bracket).
pub fn rod_d_profile_at<T: Decide + topo::AtRestPolicy>(tol: Tol) -> Body<T> {
    rod_d_profile_of_length_at(ROD_L, tol)
}

/// [`rod_d_profile_at`] at any length — the one home for the D-rod of
/// a length other than [`ROD_L`], which the prism factor `A · L` and
/// the cap lever are pinned on.
pub fn rod_d_profile_of_length_at<T: Decide + topo::AtRestPolicy>(len: f64, tol: Tol) -> Body<T> {
    let f = geom_core::test_support::fixture::<T>;
    let c = rod_chord_at(ROD_FLAT);
    let lp = bulge_loop(vec![
        (Point2::new(f(ROD_FLAT), f(c.half)), f(c.wall_bulge)),
        (Point2::new(f(ROD_FLAT), f(-c.half)), f(0.0)),
    ]);
    extruded(SketchPlane::<T>::xy(), vec![lp], f(len), tol)
}

/// **The creases of a rod with a flat**: every straight edge whose two
/// supports are a cylinder and a plane — the ruling edges the band is
/// asked for.
pub fn rod_creases<T: Real>(body: &Body<T>) -> Vec<EdgeKey> {
    use topo::query::{self, CurveKind, CurveKindSet, SurfaceKindSet};
    query::all_edges(body)
        .into_iter()
        .filter(|&k| {
            query::edge_carrier_matches(body, k, CurveKindSet::just(CurveKind::Line))
                && query::edge_adjacent_matches(
                    body,
                    k,
                    SurfaceKindSet::just(geom::SurfaceKind::Cylinder),
                    SurfaceKindSet::just(geom::SurfaceKind::Plane),
                )
        })
        .collect()
}

/// **The cross-section area a ruled band removes at one cylinder–plane
/// crease** — the prism closed form's `A_section`, so a row can derive
/// `ΔV = A_section · L` by hand and compare it to the measured volume.
///
/// In the section normal to the ruling: a circle of radius `R` about
/// the origin (the rod) cut by the line `x = flat` (the flat), the
/// crease at `V = (flat, √(R² − flat²))` on the upper side. The rolling
/// ball of radius `r` rests inside the material at distance `r` from
/// both, so its centre is `c = (flat − r, h)` with
/// `h = √((R − r)² − (flat − r)²)` — the crossing of the offset line
/// and the offset circle, which is the arm's own sheet crossing. Its
/// feet are `f_b = (flat, h)` on the flat and `f_a = c · R/(R − r)` on
/// the rod. The region the band removes is the curvilinear triangle
/// `f_b → V` (along the flat), `V → f_a` (along the rod's circle) and
/// `f_a → f_b` (along the fillet arc, concave toward `c`):
///
/// ```text
/// A = area(quad c, f_b, V, f_a)     the straight-sided hull
///   − ½ r² θ                         minus the fillet sector at c
///   + ½ R² (φ − sin φ)               plus the rod's circular segment
///                                    between chord V–f_a and its arc
/// θ = acos((flat − r)/(R − r))       the sector angle at c
/// φ = θ − acos(flat/R)               the rod arc's sweep V → f_a
/// ```
///
/// (`f_a` lies along `c` from the origin, so `angle(f_a) = θ`.) The
/// quad is traversed counter-clockwise in `(x, y)`, so its shoelace sum
/// is positive as written.
#[must_use]
pub fn rod_section_cut(big_r: f64, flat: f64, r: f64) -> f64 {
    let h = ((big_r - r).powi(2) - (flat - r).powi(2)).sqrt();
    let c = (flat - r, h);
    let f_b = (flat, h);
    let v = (flat, (big_r.powi(2) - flat.powi(2)).sqrt());
    let scale = big_r / (big_r - r);
    let f_a = (c.0 * scale, c.1 * scale);
    let quad = [c, f_b, v, f_a];
    let mut twice = 0.0;
    for i in 0..4 {
        let (p, q) = (quad[i], quad[(i + 1) % 4]);
        twice += p.0 * q.1 - q.0 * p.1;
    }
    let theta = geom_core::Real::acos((flat - r) / (big_r - r));
    let phi = theta - geom_core::Real::acos(flat / big_r);
    0.5 * twice - 0.5 * r.powi(2) * theta + 0.5 * big_r.powi(2) * (phi - geom_core::Real::sin(phi))
}

/// **A disc authored as `n` equal arcs, extruded `h` along `+z`** — a
/// cylinder of radius `r` about the origin whose two rims are each a
/// closed chain of `n` links meeting at `n` junctions, and whose wall
/// is `n` faces of ONE cylinder surface. Every closed-rim suite's
/// revolve fixture splits its rim at exactly one seam (two arcs), so
/// the N-link closed chain for `N ≥ 3` is this builder's shape and no
/// other's. Its raised rim sits in the cap's OUTER cycle and is
/// CONVEX. `n = 2` is the two-semicircle rim the other suites build.
///
/// # Panics
///
/// As [`cylinder_of_arcs_at`].
#[must_use]
pub fn disc_of_arcs(n: usize, r: f64, h: f64, tol: Tol) -> Body<f64> {
    keyed::disc_of_arcs(n, r, h, tol).body
}

/// **A cylinder of radius `r` about `(c.x, c.y)`, from station `z0`
/// up by `h`, whose circle is authored as `n` equal arcs.** The arcs
/// start at azimuth 0 and run counter-clockwise; each spans `2π/n`,
/// so its bulge is `tan(π/(2n))` (a bulge is `tan(θ/4)` for an arc of
/// turning `θ`).
///
/// # Panics
///
/// On `n < 2` — one vertex cannot author a closed loop — or an invalid
/// profile, both fixture bugs.
#[must_use]
pub fn cylinder_of_arcs_at(
    n: usize,
    r: f64,
    c: Point2<f64>,
    z0: f64,
    h: f64,
    tol: Tol,
) -> Body<f64> {
    prism_at(arc_polygon(n, r, c), z0, h, tol)
}

/// **The realized union at each scalar a fixture is built at** (`f64`
/// and `Interval`), so one fixture serves both. One impl per scalar, as
/// `topo::validate::ConstructionFacts` is, so no bound here spells the
/// boolean door's compound scalar bound, which this file is not ratified
/// to spell ([`rod_with_flat`]'s doc).
pub trait Unites: Decide + topo::AtRestPolicy {
    /// `a ∪ b` through the realized boolean: the body, `None` where the
    /// union is empty, or the door's refusal as its text.
    ///
    /// # Errors
    ///
    /// The boolean door's refusal, as its text.
    fn union_of(a: Body<Self>, b: Body<Self>, tol: Tol) -> Result<Option<Body<Self>>, String>;

    /// `a ∪ b` through the realized boolean, as [`realized`] at `f64`.
    ///
    /// # Panics
    ///
    /// If the union refuses or is empty, a fixture bug.
    fn united(a: Body<Self>, b: Body<Self>, tol: Tol) -> Body<Self> {
        Self::union_of(a, b, tol)
            .unwrap_or_else(|e| panic!("the fixture's union builds, got {e}"))
            .expect("the fixture's union is a body")
    }
}

/// [`Unites`] at each scalar it names.
macro_rules! unites {
    ($($t:ty),*) => {$(
        impl Unites for $t {
            fn union_of(
                a: Body<$t>,
                b: Body<$t>,
                tol: Tol,
            ) -> Result<Option<Body<$t>>, String> {
                boolean_op_with(
                    BooleanOp::Union,
                    &finished("the fixture's operand A", a, tol),
                    &finished("the fixture's operand B", b, tol),
                    SweepStrategy::Realized,
                    tol,
                )
                .map(|out| rims::RealizedBody::of(out).map(|made| made.body))
                .map_err(|e| e.to_string())
            }
        }
    )*};
}
unites!(f64, Interval);

/// [`cylinder_of_arcs_at`] at any scalar: the `n` arcs' `f64` vertices
/// and bulges lifted into `T`, which at `f64` are themselves.
///
/// # Panics
///
/// As [`cylinder_of_arcs_at`].
#[must_use]
pub fn cylinder_of_arcs_in<T: Decide + topo::AtRestPolicy>(
    n: usize,
    r: f64,
    c: Point2<f64>,
    z0: f64,
    h: f64,
    tol: Tol,
) -> Body<T> {
    let f = geom_core::test_support::fixture::<T>;
    let verts = arc_polygon(n, r, c)
        .into_iter()
        .map(|(p, bulge)| (p.map(f), f(bulge)))
        .collect();
    prism_at(verts, f(z0), f(h), tol)
}

/// **A slot boss on a round post**: the three-arc unit cylinder about
/// the origin, `z ∈ [0, 1]`, united with the block `x ∈ [-3, 0]`,
/// `y ∈ [-1, 1]`, `z ∈ [0.5, 1]` whose top is the post's. The top rim
/// runs from the block's lines into the post's arcs at `(0, ±1)` and on
/// across the post's period cut at `(1, 0, 1)`, where two faces of the
/// post's one cylinder record meet: two of its links on one support pair
/// inside a mixed chain. At `f64`; [`slot_on_a_post_at`] at either
/// scalar.
///
/// # Panics
///
/// If the union refuses, a fixture bug.
#[must_use]
pub fn slot_on_a_post(tol: Tol) -> Body<f64> {
    slot_on_a_post_at(tol)
}

/// [`slot_on_a_post`] at `T`.
///
/// # Panics
///
/// As [`slot_on_a_post`].
#[must_use]
pub fn slot_on_a_post_at<T: Unites>(tol: Tol) -> Body<T> {
    let post = cylinder_of_arcs_in(3, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, tol);
    let slot = brick((-3.0, 0.0), (-1.0, 1.0), (0.5, 1.0), tol);
    T::united(post, slot, tol)
}

/// **A stadium boss on a round post**: [`slot_on_a_post`] with a second
/// three-arc cylinder about `(-3, 0)`, `z ∈ [0.5, 1]`, rounding the
/// block's far end, so the top rim is one closed mixed chain of lines
/// and arcs that still crosses the post's period cut at `(1, 0, 1)`. At
/// `f64`; [`stadium_on_a_post_at`] at either scalar.
///
/// # Panics
///
/// If a union refuses, a fixture bug.
#[must_use]
pub fn stadium_on_a_post(tol: Tol) -> Body<f64> {
    stadium_on_a_post_at(tol)
}

/// [`stadium_on_a_post`] at `T`.
///
/// # Panics
///
/// As [`stadium_on_a_post`].
#[must_use]
pub fn stadium_on_a_post_at<T: Unites>(tol: Tol) -> Body<T> {
    let end = cylinder_of_arcs_in(3, 1.0, Point2::new(-3.0, 0.0), 0.5, 0.5, tol);
    T::united(slot_on_a_post_at(tol), end, tol)
}

/// **A block with an `n`-arc bore through it**: the `l × l × h` block
/// with a corner at the origin, bored on its centre by a circle of
/// radius `r` authored as `n` equal arcs. Each of its two bore rims is
/// a closed chain of `n` links in a RING of its cap — and CONVEX: a
/// through-bore's cap rim is a 90° material wedge, the same as the
/// disc's, on the other side of the wall.
///
/// # Panics
///
/// As [`cylinder_of_arcs_at`]; `r` reaching the block's sides is a
/// fixture bug too.
#[must_use]
pub fn bored_block_of_arcs(n: usize, l: f64, h: f64, r: f64, tol: Tol) -> Body<f64> {
    keyed::bored_block_of_arcs(n, l, h, r, tol).body
}

/// **A boss on a block**: the cube of side `l` at the origin, unioned
/// with an `n`-arc cylinder of radius `r` on its centre that starts
/// inside the block at `z0 < l` and stands `h` tall, so it protrudes
/// through the top. The boss's FOOT rim, at station `l`, is a closed
/// chain of `n` links in a RING of the block's top face — and
/// CONCAVE, the material-adding twin of [`bored_block_of_arcs`]'s rim.
///
/// # Panics
///
/// On a boss that does not protrude, or a union the boolean refuses —
/// fixture bugs.
#[must_use]
pub fn boss_of_arcs(n: usize, l: f64, r: f64, z0: f64, h: f64, tol: Tol) -> Body<f64> {
    keyed::boss_of_arcs(n, l, r, z0, h, tol).into_body()
}

/// [`boss_of_arcs`]'s body and the records its two rims are read from
/// ([`keyed::boss_of_arcs`]): the FOOT is the union's seam, the TOP the
/// boss's own top rim carried through the union. Each is read when it
/// is asked for, so a caller that wants only the body asks nothing of
/// either.
#[derive(Debug)]
pub struct BossOfArcs {
    made: RealizedBody,
    /// The boss operand's top-cap edges, as its extrusion recorded them.
    boss_top: Vec<EdgeKey>,
}

impl BossOfArcs {
    /// The boolean's record ([`RealizedBody`]).
    #[must_use]
    pub fn made(&self) -> &RealizedBody {
        &self.made
    }

    /// The boss's foot rim, in the block's top face: the union's seam.
    ///
    /// # Panics
    ///
    /// Where the seam is not one rim ([`RealizedBody::seam_rim`]).
    #[must_use]
    pub fn foot(&self) -> Vec<EdgeKey> {
        self.made.seam_rim()
    }

    /// The boss's top rim, carried through the union.
    ///
    /// # Panics
    ///
    /// As [`RealizedBody::b_rim`].
    #[must_use]
    pub fn top(&self) -> Vec<EdgeKey> {
        self.made.b_rim(&self.boss_top)
    }

    /// The body, the records given up.
    #[must_use]
    pub fn into_body(self) -> Body<f64> {
        self.made.into_body()
    }
}

impl core::ops::Deref for BossOfArcs {
    type Target = Body<f64>;
    fn deref(&self) -> &Body<f64> {
        &self.made
    }
}

impl core::ops::DerefMut for BossOfArcs {
    fn deref_mut(&mut self) -> &mut Body<f64> {
        &mut self.made
    }
}

impl topo::test_support::Finishing for BossOfArcs {
    type Scalar = f64;
    #[track_caller]
    fn finished(self, what: &str, tol: Tol) -> <f64 as topo::AtRestPolicy>::Finished {
        topo::test_support::Finishing::finished(self.made, what, tol)
    }
}

/// **A pocket in a block**: the cube of side `l` at the origin, minus
/// an `n`-arc cylinder of radius `r` on its centre from station
/// `floor < l` up past the top. The pocket's FLOOR rim, at station
/// `floor`, is a closed chain of `n` links in the floor face's OUTER
/// cycle — and CONCAVE, the material-adding twin of [`disc_of_arcs`]'s
/// rim.
///
/// # Panics
///
/// On a floor at or above the top, or a subtract the boolean refuses —
/// fixture bugs.
#[must_use]
pub fn pocket_of_arcs(n: usize, l: f64, r: f64, floor: f64, tol: Tol) -> Body<f64> {
    keyed::pocket_of_arcs(n, l, r, floor, tol).into_body()
}

/// [`pocket_of_arcs`]'s body and the records its two rims are read
/// from ([`keyed::pocket_of_arcs`]): the MOUTH is the subtract's seam,
/// the FLOOR the tool's bottom rim carried through the subtract. Each
/// is read when it is asked for.
#[derive(Debug)]
pub struct PocketOfArcs {
    made: RealizedBody,
    /// The tool operand's bottom-cap edges, as its extrusion recorded
    /// them.
    tool_bottom: Vec<EdgeKey>,
}

impl PocketOfArcs {
    /// The boolean's record ([`RealizedBody`]).
    #[must_use]
    pub fn made(&self) -> &RealizedBody {
        &self.made
    }

    /// The pocket's mouth rim, in the block's top face: the seam.
    ///
    /// # Panics
    ///
    /// Where the seam is not one rim ([`RealizedBody::seam_rim`]).
    #[must_use]
    pub fn mouth(&self) -> Vec<EdgeKey> {
        self.made.seam_rim()
    }

    /// The pocket's floor rim: the tool's bottom rim, carried through.
    ///
    /// # Panics
    ///
    /// As [`RealizedBody::b_rim`].
    #[must_use]
    pub fn floor(&self) -> Vec<EdgeKey> {
        self.made.b_rim(&self.tool_bottom)
    }

    /// The body, the records given up.
    #[must_use]
    pub fn into_body(self) -> Body<f64> {
        self.made.into_body()
    }
}

impl core::ops::Deref for PocketOfArcs {
    type Target = Body<f64>;
    fn deref(&self) -> &Body<f64> {
        &self.made
    }
}

impl core::ops::DerefMut for PocketOfArcs {
    fn deref_mut(&mut self) -> &mut Body<f64> {
        &mut self.made
    }
}

impl topo::test_support::Finishing for PocketOfArcs {
    type Scalar = f64;
    #[track_caller]
    fn finished(self, what: &str, tol: Tol) -> <f64 as topo::AtRestPolicy>::Finished {
        topo::test_support::Finishing::finished(self.made, what, tol)
    }
}

/// **The N-arc fixtures' raised or sunk rims, each read off its record
/// and counted against its circle** ([`assert_z_rim_census`]): the body
/// with the rim the closed-chain suites carve. Each takes its fixture's
/// own arguments.
pub mod n_arc_rims {
    use super::{Body, Cap, EdgeKey, Point3, Tol, assert_z_rim_census, keyed};

    /// [`super::disc_of_arcs`] and its top rim, at `z = h`.
    #[must_use]
    pub fn disc_top(n: usize, r: f64, h: f64, tol: Tol) -> (Body<f64>, Vec<EdgeKey>) {
        let disc = keyed::disc_of_arcs(n, r, h, tol);
        let rim = disc.cap_rim(0, Cap::Top);
        let at = Point3::new(0.0, 0.0, h);
        assert_z_rim_census(&disc, &rim, at, r, n, "the disc's top");
        (disc.into_body(), rim)
    }

    /// [`super::bored_block_of_arcs`] and its bore's top rim, at `z = h`.
    #[must_use]
    pub fn bore_top(n: usize, l: f64, h: f64, r: f64, tol: Tol) -> (Body<f64>, Vec<EdgeKey>) {
        let bore = keyed::bored_block_of_arcs(n, l, h, r, tol);
        let rim = bore.cap_rim(1, Cap::Top);
        let at = Point3::new(l / 2.0, l / 2.0, h);
        assert_z_rim_census(&bore, &rim, at, r, n, "the bore's top");
        (bore.into_body(), rim)
    }

    /// [`super::boss_of_arcs`] and its foot rim, the union's seam at
    /// `z = l`.
    #[must_use]
    pub fn boss_foot(
        n: usize,
        l: f64,
        r: f64,
        z0: f64,
        h: f64,
        tol: Tol,
    ) -> (Body<f64>, Vec<EdgeKey>) {
        let boss = keyed::boss_of_arcs(n, l, r, z0, h, tol);
        let rim = boss.foot();
        let at = Point3::new(l / 2.0, l / 2.0, l);
        assert_z_rim_census(&boss, &rim, at, r, n, "the boss's foot");
        (boss.into_body(), rim)
    }

    /// [`super::pocket_of_arcs`] and its floor rim, at `z = floor`.
    #[must_use]
    pub fn pocket_floor(
        n: usize,
        l: f64,
        r: f64,
        floor: f64,
        tol: Tol,
    ) -> (Body<f64>, Vec<EdgeKey>) {
        let pocket = keyed::pocket_of_arcs(n, l, r, floor, tol);
        let rim = pocket.floor();
        let at = Point3::new(l / 2.0, l / 2.0, floor);
        assert_z_rim_census(&pocket, &rim, at, r, n, "the pocket's floor");
        (pocket.into_body(), rim)
    }
}

/// **The realized boolean of two fixtures, as a body** — each operand
/// finished ([`finished`]), then `op` through the public door with no
/// declarations and `SweepStrategy::Realized`, the body unwrapped. The
/// one spelling: a suite that builds a boss, a pip or a bore calls this
/// rather than the eleven lines it replaces.
///
/// # Panics
///
/// If an operand is not a finished body, or the boolean refuses or
/// leaves no body — a fixture bug, louder as a panic than as an empty
/// answer.
#[must_use]
pub fn realized(op: BooleanOp, a: &Body<f64>, b: &Body<f64>, tol: Tol) -> Body<f64> {
    keyed::realized(op, a, b, tol).body
}

/// The bulged vertices of an OPEN run of `k` equal arcs of the circle
/// of radius `r` about `c`, from azimuth `a0` turning `total` (signed,
/// counter-clockwise positive), and its end vertex with bulge 0 — a
/// chain to close with straight legs ([`profile::test_support::bulge_loop`]).
#[must_use]
pub fn arc_run(c: Point2<f64>, r: f64, a0: f64, total: f64, k: usize) -> Vec<(Point2<f64>, f64)> {
    let bulge = geom_core::Real::tan(total / (4.0 * k as f64));
    let at = |a: f64| {
        Point2::new(
            c.x + r * geom_core::Real::cos(a),
            c.y + r * geom_core::Real::sin(a),
        )
    };
    (0..k)
        .map(|i| (at(a0 + total * i as f64 / k as f64), bulge))
        .chain(core::iter::once((at(a0 + total), 0.0)))
        .collect()
}

/// The `n` bulged vertices of a circle of radius `r` about `c`,
/// authored as `n` equal arcs starting at azimuth 0.
#[must_use]
pub fn arc_polygon(n: usize, r: f64, c: Point2<f64>) -> Vec<(Point2<f64>, f64)> {
    assert!(n >= 2, "a closed loop of arcs needs at least two vertices");
    let bulge = geom_core::Real::tan(core::f64::consts::PI / (2.0 * n as f64));
    (0..n)
        .map(|i| {
            let th = 2.0 * core::f64::consts::PI * (i as f64) / (n as f64);
            (
                Point2::new(
                    c.x + r * geom_core::Real::cos(th),
                    c.y + r * geom_core::Real::sin(th),
                ),
                bulge,
            )
        })
        .collect()
}

/// **A full revolve's rim is one closed edge** — the fact a suite
/// states before carving a revolved rim, said once. One is the
/// fixture's shape, not the door's limit: the N-arc rims are
/// `closed_chain_junctions`' subject.
///
/// # Panics
///
/// If `arcs` is not exactly one, naming `name`.
pub fn assert_full_revolve_rim(arcs: &[EdgeKey], name: &str) {
    assert_eq!(
        arcs.len(),
        1,
        "{name}: a full revolve's rim is one closed edge"
    );
}

/// **A bare arm's record, minted as the battery mints it for a `kind`
/// request**: predicate 3's step at `tol`'s band ([`regulated`]), then
/// the one post-battery mint ([`crate::blend::arms::Regulated::mint`]).
/// For rows that read a bare arm's band as an entity.
///
/// # Panics
///
/// If the arm refused, predicate 3 refuses the spine, or the mint
/// refuses: a row minting such a band reads the refusal instead.
#[must_use]
pub fn minted_arm<E: core::fmt::Debug>(
    record: Result<ArmRecord<f64>, E>,
    kind: crate::blend::BlendKind,
    tol: Tol,
) -> crate::blend::EdgeBlend<f64> {
    let record = record.unwrap_or_else(|e| panic!("the arm states its record, got {e:?}"));
    let band = Band::linear(tol).expect("the run's band");
    regulated(record, kind, band)
        .mint()
        .unwrap_or_else(|e| panic!("the band mints, got {e:?}"))
}

/// **`record` as predicate 3's step takes it for a `kind` request on
/// `band`** ([`ArmRecord::regulated_as`]), as the battery asks it.
///
/// # Panics
///
/// Where predicate 3 refuses the spine, or `kind` is not the band's.
#[must_use]
pub fn regulated(
    record: ArmRecord<f64>,
    kind: crate::blend::BlendKind,
    band: Band,
) -> crate::blend::arms::Regulated<f64> {
    record
        .regulated_as(kind, band)
        .unwrap_or_else(|e| panic!("predicate 3 regulates the record, got {e:?}"))
}

/// **[`minted_arm`] as a method**: a bare arm's record minted as the
/// battery mints it, at the caller's `tol`.
pub trait Minted {
    /// The minted band.
    fn minted(self, kind: crate::blend::BlendKind, tol: Tol) -> crate::blend::EdgeBlend<f64>;
}

impl<E: core::fmt::Debug> Minted for Result<ArmRecord<f64>, E> {
    fn minted(self, kind: crate::blend::BlendKind, tol: Tol) -> crate::blend::EdgeBlend<f64> {
        minted_arm(self, kind, tol)
    }
}

/// **The chains the battery's walk builds from `edges`** — each link
/// resolved as a fillet of `size`, then walked into maximal chains —
/// BEFORE any predicate judges them. A suite reads a junction's vertex
/// and its two links off this on a chain the G1 check would refuse as
/// well as on one it admits, which `run_battery`'s verdict cannot show.
///
/// # Panics
///
/// If an edge does not resolve to a link: a fixture whose edge the
/// battery cannot even describe is not one to walk.
#[must_use]
pub fn walked_chains(
    body: &Body<f64>,
    edges: &[EdgeKey],
    size: f64,
    band: Band,
) -> Vec<Chain<f64, ArmRecord<f64>>> {
    walked_links(resolved_links(body, edges, size, band))
}

/// **`edges` resolved as fillet links of `size`**, in request order —
/// [`walked_chains`]' first half, for a suite that edits a link's
/// incidence before walking it ([`walked_links`]).
///
/// # Panics
///
/// If an edge does not resolve to a link.
#[must_use]
pub fn resolved_links(
    body: &Body<f64>,
    edges: &[EdgeKey],
    size: f64,
    band: Band,
) -> Vec<Link<f64, ArmRecord<f64>>> {
    edges
        .iter()
        .map(|&e| {
            match resolve_link(
                body,
                e,
                geom_core::Size::fixture(size),
                band,
                BlendKind::Fillet,
            ) {
                Ok(Resolved::Link(link)) => link,
                Ok(Resolved::Smooth(e, _)) => {
                    panic!("every requested edge resolves to a link, {e:?} is smooth")
                }
                Err(e) => panic!("every requested edge resolves to a link, got {e}"),
            }
        })
        .collect()
}

/// **The battery's walk over `links` as given** — the incidence a
/// suite hands in, which no body need carry. The walk reads a link's
/// `start` and `end` and nothing else, so a row can state an incidence
/// no door builds yet.
#[must_use]
pub fn walked_links(links: Vec<Link<f64, ArmRecord<f64>>>) -> Vec<Chain<f64, ArmRecord<f64>>> {
    walk_chains(links)
}

/// **The two readings a turn's verdict decides** — the gap between the
/// two bands' feet on the third edge, signed positive where `edges[0]`'s
/// is further from their shared vertex, and each band's overrun chord
/// were it the further — from the links `kind` resolves at `size`. The
/// turn is the trivalent vertex the two edges share; its third edge is
/// the vertex's other one.
///
/// # Panics
///
/// If the two edges share no vertex, the vertex is not trivalent, an
/// edge does not resolve, or the readings do not.
#[must_use]
pub fn turn_readings(
    body: &Body<f64>,
    edges: [EdgeKey; 2],
    size: f64,
    kind: BlendKind,
    tol: Tol,
) -> (f64, [f64; 2]) {
    let band = Band::linear(tol).expect("the run's band");
    turn_readings_of(
        body,
        edges,
        edges.map(|e| resolve_link(body, e, geom_core::Size::fixture(size), band, kind)),
    )
}

/// [`turn_readings`] at the certified scalar.
///
/// # Panics
///
/// As [`turn_readings`].
#[must_use]
pub fn turn_readings_interval(
    body: &Body<Interval>,
    edges: [EdgeKey; 2],
    size: Interval,
    kind: BlendKind,
    tol: Tol,
) -> (Interval, [Interval; 2]) {
    let band = Band::linear(tol).expect("the run's band");
    turn_readings_of(
        body,
        edges,
        edges.map(|e| resolve_link(body, e, geom_core::Size::fixture(size), band, kind)),
    )
}

/// [`turn_readings`] on links already resolved, at a trivalent vertex.
fn turn_readings_of<T: Decide>(
    body: &Body<T>,
    edges: [EdgeKey; 2],
    links: [Result<Resolved<T>, crate::blend::BlendError>; 2],
) -> (T, [T; 2]) {
    let ends = |e: EdgeKey| {
        let (v0, v1) = body.edge_vertices(e).expect("an edge");
        [v0, v1]
    };
    let vertex = ends(edges[0])
        .into_iter()
        .find(|v| ends(edges[1]).contains(v))
        .expect("the two edges share a vertex");
    let links = links.map(|l| match l {
        Ok(Resolved::Link(link)) => link,
        Ok(Resolved::Smooth(e, _)) => panic!("a turning edge resolves, {e:?} is smooth"),
        Err(err) => panic!("a turning edge resolves, got {err}"),
    });
    let reading = crate::blend::battery::turn_reading(body, vertex, [&links[0], &links[1]])
        .unwrap_or_else(|err| panic!("the turn reads, got {err}"));
    (reading.gap, reading.chords)
}

/// **The loft doors before their finish's verdict**: [`crate::loft_body`],
/// [`crate::loft_profiles`] and [`crate::sweep_body`] with the built
/// body in construction state, every key kept, its rows completed as the
/// finish completes them ([`topo::test_support::completed`]). For the
/// suites that read a loft's walls at an enclosure scalar whose finish
/// does not run on them: at `Interval`, check 7's quadrature refuses a
/// NURBS wall whose pcurve endpoints are not exact structure, so the door
/// refuses the body, and the walls those suites measure are read here
/// instead.
///
/// # Errors
///
/// The door's own, short of its finish.
///
/// # Panics
///
/// Where the built body's rows do not complete.
pub fn loft_body_construction<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[crate::skin::Section<impl crate::skin::SectionLoop<T>>],
    places: &[profile::SketchPlane<T>],
    matching: &crate::LoftMatch<T>,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    crate::loft::loft_body_construction(sections, places, matching, v_degree, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// **[`crate::loft_body`] with every wall stored as its net, a flat one
/// too**, finished as the door finishes it. A loft stores a flat wall as a
/// plane; its net is the same locus in the form the loft keeps where the
/// kind reads in the band. For the suites whose subject is the general
/// lane over a net and whose fixture is a flat one.
///
/// # Errors
///
/// The door's own.
pub fn loft_body_on_nets<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[crate::skin::Section<impl crate::skin::SectionLoop<T>>],
    places: &[profile::SketchPlane<T>],
    matching: &crate::LoftMatch<T>,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T>, crate::LoftError> {
    crate::loft::loft_body_on_nets(sections, places, matching, v_degree, tol)?.leaf(tol)
}

/// [`loft_body_on_nets`] before its verdict, its rows completed
/// ([`loft_body_construction`]).
///
/// # Errors
///
/// The door's own, short of its finish.
///
/// # Panics
///
/// Where the built body's rows do not complete.
pub fn loft_body_on_nets_construction<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[crate::skin::Section<impl crate::skin::SectionLoop<T>>],
    places: &[profile::SketchPlane<T>],
    matching: &crate::LoftMatch<T>,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    crate::loft::loft_body_on_nets(sections, places, matching, v_degree, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// [`loft_body_on_nets_construction`] matched in order, with no edge read
/// for a turn: the door to a loft whose walls fold through each other,
/// which the loft refuses.
///
/// # Errors
///
/// The door's own, short of reading the turns.
///
/// # Panics
///
/// Where the built body's rows do not complete.
pub fn loft_body_unparted<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[crate::skin::Section<impl crate::skin::SectionLoop<T>>],
    places: &[profile::SketchPlane<T>],
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    let form = crate::loft::WallForm::Net;
    crate::loft::loft_body_unparted(sections, places, v_degree, form, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// [`loft_body_unparted`] with a flat wall stored as its plane, as the loft
/// stores one.
///
/// # Errors
///
/// [`loft_body_unparted`]'s.
///
/// # Panics
///
/// Where the built body's rows do not complete.
pub fn loft_body_unparted_by_kind<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[crate::skin::Section<impl crate::skin::SectionLoop<T>>],
    places: &[profile::SketchPlane<T>],
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    let form = crate::loft::WallForm::Kind;
    crate::loft::loft_body_unparted(sections, places, v_degree, form, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// **A 40 × 30 rectangle at `z = 0` under a centred circle of radius 8
/// at `z = 10`**, the circle drawn as four arcs, its first joint `phase`
/// degrees round from `+x`, and matched in order from the rectangle's
/// lower left corner. How far that corner's joint is turned past it
/// decides the walls' seams: at -135 no seam turns, at -30 each turns from
/// convex to concave where its walls lie flat, at 0 a wall pinches there
/// and at 45 the walls fold.
#[must_use]
pub fn rectangle_to_split_circle(phase: f64) -> (Vec<Section>, Vec<SketchPlane<f64>>) {
    let rectangle = [(-20.0, -15.0), (20.0, -15.0), (20.0, 15.0), (-20.0, 15.0)]
        .map(|(x, y)| (Point2::new(x, y), 0.0));
    let quarter = core::f64::consts::FRAC_PI_2;
    let circle = [0.0, 1.0, 2.0, 3.0].map(|k| {
        let (sin, cos) = Real::sin_cos(phase.to_radians() + quarter * k);
        (Point2::new(8.0 * cos, 8.0 * sin), Real::tan(quarter / 4.0))
    });
    let sections = [rectangle, circle].map(|chain| vec![bulge_loop(chain.to_vec())]);
    (sections.to_vec(), stacked_at(&[0.0, 10.0]))
}

/// **A 20 × 10 rectangle at `z = 0` under a centred circle of radius
/// `r` at `z = h`**, both about the axis, with the struts of the walls
/// their convex hull has ([`vertex_struts`]): a triangle on each side of
/// the rectangle, its tip where the circle faces as the side does, and a
/// piece of a cone from each corner to the quarter of the circle between
/// two tips.
#[must_use]
pub fn rectangle_to_circle(
    r: f64,
    h: f64,
) -> (Vec<Section>, Vec<SketchPlane<f64>>, crate::LoftMatch<f64>) {
    use geom_core::Point2;
    use profile::RawLoop;
    let rectangle = ProfileLoop::polygon(
        [(-10.0, -5.0), (10.0, -5.0), (10.0, 5.0), (-10.0, 5.0)].map(|(x, y)| Point2::new(x, y)),
    );
    // East, north, west, south, each side a quarter turn.
    let quarter = geom_core::Real::tan(core::f64::consts::PI / 8.0);
    let circle = profile::test_support::bulge_loop(
        [(r, 0.0), (0.0, r), (-r, 0.0), (0.0, -r)]
            .map(|(x, y)| (Point2::new(x, y), quarter))
            .to_vec(),
    );
    (
        vec![vec![rectangle], vec![circle]],
        stacked_at(&[0.0, h]),
        vertex_struts(&[&[
            (4, &[0, 0, 1, 1, 2, 2, 3, 3]),
            (4, &[2, 3, 3, 4, 4, 5, 5, 6]),
        ]]),
    )
}

/// **Struts through vertices** ([`crate::LoftMatch::Struts`]),
/// `[loop][section]`: a section's vertex count and the vertex each strut
/// passes through there, counted on past the loop's end.
#[must_use]
pub fn vertex_struts<T: Real>(loops: &[&[(usize, &[usize])]]) -> crate::LoftMatch<T> {
    crate::LoftMatch::Struts(
        loops
            .iter()
            .enumerate()
            .flat_map(|(loop_index, sections)| {
                (0..sections[0].1.len()).map(move |k| crate::Strut {
                    loop_index,
                    ends: sections
                        .iter()
                        .map(|&(n, at)| crate::StrutEnd::Vertex(at[k] % n))
                        .collect(),
                })
            })
            .collect(),
    )
}

/// `lofted` with its body's rows completed.
#[allow(clippy::panic)]
fn completed_loft<T: topo::AtRestPolicy>(
    lofted: crate::Lofted<T, topo::Body<T>>,
    tol: geom_core::Tol,
) -> crate::Lofted<T, topo::Body<T>> {
    let body = topo::test_support::completed(lofted.body, tol)
        .unwrap_or_else(|e| panic!("the loft's rows complete: {e:?}"));
    crate::Lofted { body, ..lofted }
}

/// **A spline-walled body at `T` whose carriers hold `f64` values as
/// points**: the `f64` body [`crate::loft_body`] builds over `sections`
/// and `places`, every carrier value entered at `T` as the point it is,
/// finished as its scalar's leaf with every key kept. A family of one
/// whose member has `f64` values.
///
/// It is NOT the loft of these sections at `T`: that one is built in
/// `T`, and at an enclosure scalar its chord-length parameters are
/// enclosures, and the knots averaged from them a carrier does not hold yet
/// (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
/// This door is for rows that hand SOME spline-walled body at an
/// enclosure scalar to a certifier. No row about the loft may use it,
/// and it goes when the carrier's door lifts
/// (`work/scalar/the-point-carrier-fixture-goes-when-the-carriers-door-lifts.md`).
///
/// # Errors
///
/// [`crate::loft_body`]'s at `f64` short of its finish, the assembly's
/// at `T`, and the finish's there.
pub fn f64_body_held_as_points<
    T: geom_core::Decide + topo::AtRestPolicy + geom_core::PlaneUnitTarget,
>(
    sections: &[Section],
    places: &[profile::SketchPlane<f64>],
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T>, crate::LoftError> {
    crate::loft::f64_body_held_as_points(sections, places, v_degree, tol)?.leaf(tol)
}

/// [`f64_body_held_as_points`] before its verdict: the body with its
/// rows completed, as its finish completes them, for the rows that read
/// its walls at an enclosure scalar whose finish does not run on them.
///
/// # Errors
///
/// [`f64_body_held_as_points`]'s, short of the finish.
pub fn f64_body_held_as_points_construction<
    T: geom_core::Decide + topo::AtRestPolicy + geom_core::PlaneUnitTarget,
>(
    sections: &[Section],
    places: &[profile::SketchPlane<f64>],
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    crate::loft::f64_body_held_as_points(sections, places, v_degree, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// [`loft_body_construction`]'s twin for [`crate::loft_profiles`].
///
/// # Errors
///
/// The door's own, short of its finish.
pub fn loft_profiles_construction<T: geom_core::Decide + topo::AtRestPolicy>(
    sections: &[profile::ValidatedProfile<T>],
    matching: &crate::LoftMatch<T>,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    crate::loft::loft_profiles_construction(sections, matching, v_degree, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// [`loft_body_construction`]'s twin for [`crate::sweep_body`].
///
/// # Errors
///
/// The door's own, short of its finish.
pub fn sweep_body_construction<T: geom_core::Decide + topo::AtRestPolicy>(
    profile: &[impl crate::skin::SectionLoop<T>],
    plane: profile::SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T, topo::Body<T>>, crate::LoftError> {
    crate::loft::sweep_body_construction(profile, plane, path, stations, v_degree, tol)
        .map(|lofted| completed_loft(lofted, tol))
}

/// **[`crate::sweep_body`] with every wall stored as its net, a flat one
/// too** ([`loft_body_on_nets`]'s reasons), finished as the door finishes
/// it.
///
/// # Errors
///
/// The door's own.
pub fn sweep_body_on_nets<T: geom_core::Decide + topo::AtRestPolicy>(
    profile: &[impl crate::skin::SectionLoop<T>],
    plane: profile::SketchPlane<T>,
    path: &geom::NurbsCurve3<f64>,
    stations: usize,
    v_degree: usize,
    tol: geom_core::Tol,
) -> Result<crate::Lofted<T>, crate::LoftError> {
    crate::loft::sweep_body_on_nets(profile, plane, path, stations, v_degree, tol)?.leaf(tol)
}

/// **[`crate::revolve()`] before its finish**: the built body in
/// construction state, every key kept. For the suites that read what
/// the revolve's CONSTRUCTION decides (a `k_stats` bracket over the
/// door), apart from the decisions its finish makes.
///
/// # Errors
///
/// The door's own, short of its finish.
pub fn revolve_construction<T: geom_core::Decide + topo::AtRestPolicy>(
    profile: &profile::ValidatedProfile<T>,
    axis: crate::RevolveAxis<T>,
    revolution: crate::Revolution<T>,
    tol: geom_core::Tol,
) -> Result<crate::Revolved<T, topo::Body<T>>, crate::RevolveError> {
    crate::revolve::revolve_construction(profile, axis, revolution, tol)
}
