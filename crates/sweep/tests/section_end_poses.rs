//! **A section chord's pin read in band is the input's where its
//! carrier resolves the edge, and a kernel limitation where the carrier's
//! own rounding can account for it**, at the split and at the Boolean.
//!
//! The join mints each curved section chord on its conic, and the
//! attachment gate pins the carrier's ends to the chord's vertices. Two
//! readings of the input put an end one rounding past the band:
//!
//! - a vertex read on the plane at the zero band's edge: a cylinder cut
//!   through its seam vertex `d` off it, the plane tilted `t` off square;
//! - a plane read square to the wall's axis in its zero band, `t·r = ε`:
//!   the table stands the axis-normal circle in for the section, and a
//!   vertex on the plane misses that circle's plane by the tilt; at the
//!   Boolean, a block's face across the cylinder turned `t`.
//!
//! (A frustum's rim vertex and a box face passing the seam vertex at the
//! band's edge are read upstream now, against the section they end:
//! `topo::VertexSectionRead::Side`.)
//!
//! Each refuses typed with its lever, and the lever builds: the vertex
//! moved onto the plane or clearly off it; the plane square or clearly
//! off square. The planes nearly along the axis cut elongated ellipses
//! whose centres lie about `r/θ` off the face, so the carrier resolves
//! its arc only to `u` times that distance: their in-band ends are a
//! kernel limitation, with no lever.
//!
//! Every pose was measured at its row
//! (`examples/section_end_census_probe.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::CertCheck;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use topo::splitting::{SplitError, split};
use topo::{AtRestBody, Body, BooleanError, JoinError, SectionEndReading, SectionPinMiss};

fn finished(body: Body<f64>, tol: Tol) -> AtRestBody<f64> {
    topo::finish(topo::Built::of(body), tol).expect("a valid operand")
}

/// The unit cylinder about `z`, `0 ≤ z ≤ 1`, its seam vertices at
/// `(±1, 0, 0)` and `(±1, 0, 1)`.
fn cylinder(tol: Tol) -> AtRestBody<f64> {
    finished(
        sweep::test_support::prism(
            vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
            1.0,
            tol,
        ),
        tol,
    )
}

/// `(row, d/ε)`: the cylinder by the plane through `(1, 0, d)` with
/// normal `(t, 0, 1)`, read square, `t·r = ε`, far from any vertex,
/// refuses at its row as a section read square to the axis. (Its seam
/// vertex on the zero band's edge is [`BAND_EDGE`]; inside the
/// escalation band clear of both edges, at `3ε`, the split refuses the
/// vertex itself as a sliver before any section is minted.)
const SPLITS: [(&str, f64); 7] = [
    ("1e-9", 50.0),
    ("1e-9", 1e3),
    ("1e-9", 1e5),
    ("1e-6", 50.0),
    ("1e-6", 1e5),
    ("least", 50.0),
    ("least", 1e3),
];

/// `(row, t, d/ε)`: splits whose seam vertex stands on the zero band's edge.
/// The decided quantity is the vertex's distance from the section's
/// point on its own ruling, which the plane through `(1, 0, d)` puts at
/// height `d`: `|d| = ε` exactly, the band's edge, so the verdict rides
/// on the last bits of the end's parameter and point (a relative `1e-6`
/// of `t` flips it, either way for either sign of `d`). (The vertex's
/// distance from the plane, `|d|/√(1 + t²)`, is not what the pin reads.)
/// Each is pinned either way: it builds, or it refuses as the vertex on
/// the plane with its lever; and its lever builds.
const BAND_EDGE: [(&str, f64, f64); 10] = [
    ("1e-9", 1e-3, 1.0),
    ("1e-9", 1e-3, -1.0),
    ("1e-6", 1e-1, 1.0),
    ("1e-6", 1e-1, -1.0),
    ("least", 1e-2, 1.0),
    ("least", 1e-2, -1.0),
    ("least", 1e-1, 1.0),
    ("least", 1e-1, -1.0),
    ("1e-9", 1e-2, 1.0),
    ("1e-9", 1e-2, -1.0),
];

const ON_PLANE: &str = "whether an edge along the cut lies on both faces it bounds is undecided";

const ON_PLANE_LEVER: &str = "Recourse: move the split plane or the geometry so each edge and \
                              vertex that meets the plane lies clearly on it or clearly off it, \
                              and an edge that ends on it leaves it at a clear angle";

const SQUARE: &str =
    "whether a section read square to a curved face's axis ends at its vertex is undecided";

const SQUARE_LEVER: &str = "Recourse: move the geometry so each plane that cuts a curved face \
                            runs clearly square to its axis or clearly off square, and each \
                            vertex that meets it lies clearly on it or clearly off it";

/// Clearly off the plane: past the band, `Kε = 10ε`.
const CLEARLY_OFF: f64 = 50.0;

/// Clearly off square at every row: a centiradian reads the tilt, and the
/// ellipse it makes, definite (a milliradian leaves the ellipse's axes in
/// band of equal at ε = 1e-6).
const CLEARLY_TILTED: f64 = 1e-2;

/// The poses of `all` pinned at the row of `eps` ([`test_utils::eps_row`]).
fn rows<R: Copy>(all: &[R], row_of: impl Fn(&R) -> &'static str, eps: f64) -> Vec<R> {
    let row = test_utils::eps_row(eps);
    let rows: Vec<R> = all.iter().filter(|r| row_of(r) == row).copied().collect();
    assert!(
        !rows.is_empty(),
        "no poses are pinned at ε = {eps:e}: the rows are ε = 1e-9, 1e-6 and the least"
    );
    rows
}

/// At each ε row, each split pose refuses
/// [`JoinError::SectionEndEscalated`] with its reading, its question
/// and its lever, on an end pin or on the stood-in circle's residual off
/// a surface, whose miss is the same tilt off square (at 1e-12 the
/// residual reads `ε·(1 + 1e-13)` at a sample before the end pin is
/// read); and the lever builds: the vertex onto the plane or clearly off
/// it, or the plane square or clearly off square.
#[test]
fn a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_split_and_its_lever_builds() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let cyl = cylinder(tol);
    let cut = |t: f64, d: f64| {
        let normal = Vec3::new(t, 0.0, 1.0);
        let plane =
            topo::test_support::split_plane(Point3::new(1.0, 0.0, d), normal / normal.norm(), tol);
        split(&cyl, &plane, tol)
    };
    let mut wrong = Vec::new();
    for (_, d) in rows(&SPLITS, |r| r.0, eps) {
        let (t, d) = (eps, d * eps);
        let tag = format!("t{t:e} d{d:e}");
        match cut(t, d) {
            Err(SplitError::Join(
                e @ JoinError::SectionEndEscalated {
                    reading: SectionEndReading::SquareToAxis,
                    ..
                },
            )) => {
                let text = e.render(geom_brep::recourse::Reading::Build);
                let pin = matches!(
                                    e,
                                    JoinError::SectionEndEscalated { ref diag, .. }
                                        if matches!(
                                            diag.decided::<geom_brep::CertifyRead>(),
                 Some(
                 geom_brep::CertifyRead::EndpointStart | geom_brep::CertifyRead::EndpointEnd | geom_brep::CertifyRead::OnSurface1 | geom_brep::CertifyRead::OnSurface2
                )
                                        )
                                );
                if !text.starts_with(SQUARE) || !text.ends_with(SQUARE_LEVER) || !pin {
                    wrong.push(format!("{tag}: reads otherwise: {e:?}: {text}"));
                }
            }
            other => wrong.push(format!("{tag}: want SquareToAxis, got {:?}", other.err())),
        }
        for moved in [0.0, CLEARLY_TILTED, -CLEARLY_TILTED] {
            if let Err(e) = cut(moved, d) {
                wrong.push(format!("{tag} moved to t{moved:e}: {e:?}"));
            }
        }
    }
    for (_, t, d) in rows(&BAND_EDGE, |r| r.0, eps) {
        let d = d * eps;
        match cut(t, d) {
            Ok(_) => {}
            Err(SplitError::Join(
                e @ JoinError::SectionEndEscalated {
                    reading: SectionEndReading::OnPlane,
                    ..
                },
            )) if {
                let text = e.render(geom_brep::recourse::Reading::Build);
                text.starts_with(ON_PLANE) && text.ends_with(ON_PLANE_LEVER)
            } => {}
            other => wrong.push(format!(
                "t{t:e} d{d:e}: on the band's edge, want a build or the vertex on the plane, got \
                 {:?}",
                other.err()
            )),
        }
        for moved in [0.0, CLEARLY_OFF * eps, -CLEARLY_OFF * eps] {
            if let Err(e) = cut(t, moved) {
                wrong.push(format!("t{t:e} d{d:e} moved to d{moved:e}: {e:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Which Boolean pose, against the cylinder: each a block whose one face
/// across the cylinder is turned `t` about `y`, read square to the axis
/// at `t·r = ε`.
#[derive(Clone, Copy, Debug)]
enum Against {
    /// The box `[−3, 3]² × [−1, 0.5]`, turned about `(0, 0, 0.5)`.
    SquareBox,
    /// The slab `[1 + dd, 3] × [−2, 2] × [0.25, 0.75]`, its face at
    /// `x = 1 + dd` just inside the wall, turned about `(1 + dd, 0, 0.5)`.
    WallTilt { dd: f64 },
}

/// `(row, pose, t)`: each refuses at its row in every op and order. At
/// ε = 1e-12 none reaches the join in band: the square box builds at
/// `t = ε`, and the slab refuses downstream
/// (`work/hone/a-section-read-square-at-its-band-edge-refuses-downstream-at-1e-12.md`).
const BOOLEANS: [(&str, Against, f64); 6] = [
    ("1e-9", Against::SquareBox, 1e-9),
    ("1e-9", Against::WallTilt { dd: -5e-8 }, 1e-9),
    ("1e-9", Against::WallTilt { dd: -1e-6 }, 1e-9),
    ("1e-6", Against::SquareBox, 1e-6),
    ("1e-6", Against::WallTilt { dd: -5e-5 }, 1e-6),
    ("1e-6", Against::WallTilt { dd: -1e-3 }, 1e-6),
];

type Op =
    fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<topo::BooleanResult<f64>, BooleanError>;

const OPS: [(&str, Op); 3] = [
    ("U", topo::union),
    ("I", topo::intersect),
    ("S", topo::subtract),
];

/// The slab poses whose wall face the operation reads first, by ε and
/// order: `x = 1 + dd` turned `t` about `y` leans `t` off the axis it
/// runs along, and that tilt, levered across the region the wall face and
/// the cylinder's own faces can share (C3: read by its window along the
/// wall's axis, about `1.118·t`; across the operation's region, which the
/// pair was read over before, it was `2.03·t`), reads in band of the face holding the axis, so the
/// pair's section, two rulings or a conic, is undecided
/// (`geom_brep::SectionPoseRead::PlaneCylinderParallel`) before any end is read on the face read
/// square, with the margin each reads. Every other pose and order
/// refuses as the face read square.
const WALL_FIRST: [(f64, &str, &str); 6] = [
    (
        1e-9,
        "WallTilt { dd: -5e-8 } t1e-9 ab",
        "1.118034001749895e-9",
    ),
    (
        1e-9,
        "WallTilt { dd: -5e-8 } t1e-9 ba",
        "1.118034001749895e-9",
    ),
    (
        1e-9,
        "WallTilt { dd: -1e-6 } t1e-9 ab",
        "1.1180340017498941e-9",
    ),
    (
        1e-9,
        "WallTilt { dd: -1e-6 } t1e-9 ba",
        "1.1180340017498941e-9",
    ),
    (
        1e-6,
        "WallTilt { dd: -5e-5 } t1e-6 ba",
        "1.1180469886997084e-6",
    ),
    (
        1e-6,
        "WallTilt { dd: -0.001 } t1e-6 ba",
        "1.1180469877497084e-6",
    ),
];

/// At each ε row, each Boolean pose refuses in every op and order as
/// [`SectionEndReading::SquareToAxis`] with its question and lever, or,
/// where the slab's wall face is read first ([`WALL_FIRST`]), as that
/// face's section undecided; and the lever builds: the face square, or
/// clearly off square.
#[test]
fn a_section_end_at_the_band_edge_refuses_as_the_inputs_at_the_boolean_and_its_lever_builds() {
    let tol = Tol::witness();
    let eps = tol.eps();
    if eps == test_utils::least_eps() {
        test_utils::vacuity::stood_down(
            "the least ε",
            "no Boolean pose reaches the join in band at 1e-12, where it was measured; the \
             square box builds and the slab refuses downstream \
             (work/hone/a-section-read-square-at-its-band-edge-refuses-downstream-at-1e-12.md)",
        );
        return;
    }
    let cyl = cylinder(tol);
    let rect = |x0: f64, y0: f64, x1: f64, y1: f64| {
        [(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec()
    };
    let block = |pose: Against, t: f64| {
        let (upright, about) = match pose {
            Against::SquareBox => (
                sweep::test_support::prism_at(rect(-3.0, -3.0, 3.0, 3.0), -1.0, 1.5, tol),
                Point3::new(0.0, 0.0, 0.5),
            ),
            Against::WallTilt { dd } => (
                sweep::test_support::prism_at(rect(1.0 + dd, -2.0, 3.0, 2.0), 0.25, 0.5, tol),
                Point3::new(1.0 + dd, 0.0, 0.5),
            ),
        };
        let turned = topo::transform_rigid(
            &upright,
            &geom_core::test_support::rigid(
                &Affine3::rotation_about_axis(about, Vec3::new(0.0, 1.0, 0.0), t),
                tol,
            ),
        )
        .unwrap();
        finished(turned, tol)
    };
    let mut wrong = Vec::new();
    for (_, pose, t) in rows(&BOOLEANS, |r| r.0, eps) {
        let other = block(pose, t);
        for (order, a, b) in [("ab", &cyl, &other), ("ba", &other, &cyl)] {
            let pose_tag = format!("{pose:?} t{t:e} {order}");
            let wall_first = WALL_FIRST
                .iter()
                .find(|&&(row, tag, _)| (row - eps).abs() <= 1e-3 * eps && tag == pose_tag)
                .map(|&(_, _, margin)| format!("MarginDiag(Value({margin}, None, ZeroWord(0)))"));
            for (op, f) in OPS {
                let tag = format!("{pose_tag} {op}");
                let got = f(a, b, tol);
                if matches!(
                    got.as_ref().err().and_then(BooleanError::escalated),
                    Some((
                        topo::BooleanDecision::Coincidence(
                            topo::Coincide::Section,
                            topo::DeclarationRead::Moot,
                        ),
                        diag,
                    )) if wall_first.as_ref() == Some(&format!("{:?}", diag.margin))
                        && diag.predicate
                            == geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()
                ) {
                    continue;
                }
                match got {
                    Err(e @ BooleanError::Join(_))
                        if wall_first.is_none()
                            && matches!(
                                &e,
                                BooleanError::Join(j) if matches!(j.error(),
                                JoinError::SectionEndEscalated {
                                    reading: SectionEndReading::SquareToAxis,
                                    ..
                                })
                            ) =>
                    {
                        let text = e.render(geom_brep::recourse::Reading::Build);
                        if !text.contains(SQUARE) || !text.ends_with(SQUARE_LEVER) {
                            wrong.push(format!("{tag}: reads otherwise: {text}"));
                        }
                    }
                    got => wrong.push(format!("{tag}: got {:?}", got.err())),
                }
            }
        }
        for t in [0.0, CLEARLY_TILTED, -CLEARLY_TILTED] {
            let other = block(pose, t);
            for (order, a, b) in [("ab", &cyl, &other), ("ba", &other, &cyl)] {
                for (op, f) in OPS {
                    if let Err(e) = f(a, b, tol) {
                        wrong.push(format!("{pose:?} moved to t{t:e} {order} {op}: {e:?}"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Planes nearly along the cylinder's axis, `θ` = 1e-6 … 3e-4 off it,
/// through `(w·cos φ, w·sin φ, z)` with normal `(cos φ, sin φ, θ)`,
/// `φ = 0.4 + 0.7·k` as the census spells it: no vertex lies near any of
/// them, and at the least ε each escalates a chord's end pin on its own
/// rounding, in band or definitely past it, whichever its end's last
/// bits give, save the [`MAP_RESIDUAL`] and [`BUILDS`] poses, whose ends
/// join. A pose whose ends pin meets that rounding
/// downstream instead refuses untyped
/// (`an-unresolved-section-carrier-refuses-downstream-untyped-at-1e-12`).
const AXIAL: [(f64, u8, f64, f64); 16] = [
    (0.3, 0, 1e-5, 0.5),
    (0.3, 4, 3e-5, 0.3),
    (0.7, 2, 3e-5, 0.3),
    (0.95, 1, 3e-5, 0.3),
    (0.7, 7, 1e-4, 0.5),
    (0.95, 2, 1e-4, 0.5),
    (0.7, 3, 3e-4, 0.3),
    (0.95, 3, 3e-4, 0.5),
    (0.3, 0, 3e-6, 0.5),
    (0.3, 3, 1e-6, 0.5),
    (0.3, 7, 3e-6, 0.5),
    (0.7, 1, 1e-6, 0.3),
    (0.7, 4, 3e-6, 0.3),
    (0.7, 7, 1e-5, 0.3),
    (0.95, 1, 1e-6, 0.3),
    (0.95, 4, 1e-6, 0.3),
];

/// The [`AXIAL`] pose whose ends join at the least ε, its section held on
/// its arc reading its end vertices at the foot of their perpendicular,
/// and whose result then escalates the section's pcurve's map residual
/// (`2.002e-12`, pinned in `(1.9e-12, 2.1e-12)`): the residual of the
/// map's frame read through the section's `1/θ = 1e4` elongation, a
/// cost of the chart and not of its end.
const MAP_RESIDUAL: [PinnedMargin; 1] = [((0.7, 7, 1e-4, 0.5), (1.9e-12, 2.1e-12))];

/// The [`AXIAL`] poses whose ends join at the least ε and whose result
/// builds.
const BUILDS: [(f64, u8, f64, f64); 3] = [
    (0.7, 3, 3e-4, 0.3),
    (0.95, 2, 1e-4, 0.5),
    (0.95, 3, 3e-4, 0.5),
];

fn axial_split(
    cyl: &AtRestBody<f64>,
    (w, k, th, z): (f64, u8, f64, f64),
    tol: Tol,
) -> Result<topo::SplitResult<f64>, SplitError> {
    let phi = 0.4 + f64::from(k) * 0.7;
    let (c, s) = (phi.cos(), phi.sin());
    let normal = Vec3::new(c, s, th);
    let plane =
        topo::test_support::split_plane(Point3::new(c * w, s * w, z), normal / normal.norm(), tol);
    split(cyl, &plane, tol)
}

/// **The volumes above and below an [`AXIAL`] pose's plane**, in closed
/// form. The plane meets the unit disk at height `z` where its `(cos φ,
/// sin φ)` reach is `d(z) = w + θ·(z₀ − z)`, so the part below has area
/// `A(d) = acos(−d) + d·√(1 − d²)` there, and its volume is `A`
/// integrated over `z` in `[0, 1]`: `(F(d(0)) − F(d(1)))/θ`, where
/// `F(d) = d·acos(−d) + √(1 − d²) − (1 − d²)^{3/2}/3`. Read at `f64`,
/// the division by `θ` costs a few `1e-13` of the answer.
fn axial_volumes((w, _, th, z0): (f64, u8, f64, f64)) -> (f64, f64) {
    let f = |d: f64| {
        let r = (1.0 - d * d).sqrt();
        d * (-d).acos() + r - r * r * r / 3.0
    };
    let below = (f(w + th * z0) - f(w + th * (z0 - 1.0))) / th;
    (core::f64::consts::PI - below, below)
}

/// A pose of [`AXIAL`] beside the margin range its escalation is pinned in.
type PinnedMargin = ((f64, u8, f64, f64), (f64, f64));

/// The cause an in-band end pin on an unresolved carrier states, then
/// D4 ¶1 (i)'s last resort, and no lever.
const UNRESOLVED: &str = "The section curve's own rounding over this edge is too coarse to read this miss as the model's.";

/// The cause a definite end miss within the carrier's resolution states.
const WITHIN: &str = "The section curve's own rounding over this edge can account for this miss.";

/// **The section's own rounding is never offered as the input's, nor
/// called a defect.** At every ε row, no plane nearly along the axis
/// refuses as a reading of the input. At the least ε each [`AXIAL`] pose
/// refuses with an end pin the carrier's rounding
/// covers, in band or definitely past it (which of the two rides on the
/// end parameter's last bits: a section held on its arc misses its end
/// vertex by its coordinates' rounding read back along the arc,
/// `speed_hi/speed_lo` times over): each a kernel limitation, in exactly
/// its words. The [`MAP_RESIDUAL`] pose is cut there instead, and its
/// result refuses; the [`BUILDS`] poses build.
#[test]
fn a_section_ends_own_rounding_is_a_kernel_limitation() {
    let tol = Tol::witness();
    let cyl = cylinder(tol);
    let mut wrong = Vec::new();
    let limit = geom_core::KERNEL_LIMIT_RECOURSE;
    for pose in AXIAL {
        let got = axial_split(&cyl, pose, tol);
        if tol.eps() != test_utils::least_eps() {
            if let Err(SplitError::Join(e @ JoinError::SectionEndEscalated { .. })) = got {
                wrong.push(format!("{pose:?}: read as the input's: {e:?}"));
            }
            continue;
        }
        if let Some(&(_, margin)) = MAP_RESIDUAL.iter().find(|(p, _)| *p == pose) {
            let pinned = matches!(
                &got,
                Err(SplitError::Finish(topo::splitting::SplitFinishError::ResultNotAtRest {
                    findings,
                    ..
                })) if !findings.as_slice().is_empty()
                    && findings.as_slice().iter().all(|f| matches!(
                        f,
                        topo::ValidationError::Pcurve { finding }
                            if crate::common::frame_cost::pcurve_escalates(
                                finding,
                                geom_brep::EnvelopeRead::MapResidual.erased(),
                                margin,
                            )
                    ))
            );
            if !pinned {
                wrong.push(format!(
                    "{pose:?}: pinned to cut, then escalate its pcurve's map residual in \
                     {margin:?}: {:?}",
                    got.as_ref().err()
                ));
            }
            continue;
        }
        if BUILDS.contains(&pose) {
            match &got {
                Ok(r) => {
                    let (want_above, want_below) = axial_volumes(pose);
                    for (side, part, want) in [
                        ("above", &r.above, want_above),
                        ("below", &r.below, want_below),
                    ] {
                        match part {
                            topo::splitting::SplitPart::Body(b) => {
                                let v = topo::test_support::pinned_volume(side, b, tol).volume;
                                if (v - want).abs() > 1e-9 {
                                    wrong.push(format!(
                                        "{pose:?} {side}: volume {v} against {want}"
                                    ));
                                }
                            }
                            topo::splitting::SplitPart::Empty => {
                                wrong.push(format!("{pose:?} {side}: empty"));
                            }
                        }
                    }
                }
                Err(e) => wrong.push(format!("{pose:?}: pinned to build: {e:?}")),
            }
            continue;
        }
        let want = match &got {
            Err(SplitError::Join(JoinError::SectionUnresolved {
                miss:
                    SectionPinMiss::Undecided {
                        check: CertCheck::EndpointStart | CertCheck::EndpointEnd,
                        diag,
                        ..
                    },
                ..
            })) => Some(
                diag.undecided(
                    "whether a section curve's end meets its vertex",
                    format!("{UNRESOLVED} {limit}"),
                )
                .to_string(),
            ),
            Err(SplitError::Join(JoinError::SectionUnresolved {
                miss:
                    SectionPinMiss::Past {
                        check: check @ (CertCheck::EndpointStart | CertCheck::EndpointEnd),
                        sample,
                        margin,
                    },
                ..
            })) => Some(format!(
                "a section curve's end misses its vertex: {check} at sample {sample} is \
                 {margin:e}, definitely past the tolerance. {WITHIN} {limit}"
            )),
            _ => None,
        };
        match (want, &got) {
            (Some(want), Err(SplitError::Join(e)))
                if e.render(geom_brep::recourse::Reading::Build) == want => {}
            (_, got) => wrong.push(format!("{pose:?}: {:?}", got.as_ref().err())),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The unit cylinder about `z`, its axis at `(x0, 0)` and its base at
/// `z0`, cut by the plane through `(x0 + 1, 0, z)` with normal `(t, 0, 1)`
/// at `z` and at the lever's moves of `z`.
fn moved_cut(
    (x0, z0): (f64, f64),
    t: f64,
    tol: Tol,
) -> impl Fn(f64) -> Result<topo::SplitResult<f64>, SplitError> {
    let cyl = finished(
        sweep::test_support::prism_at(
            vec![
                (Point2::new(x0 + 1.0, 0.0), 1.0),
                (Point2::new(x0 - 1.0, 0.0), 1.0),
            ],
            z0,
            1.0,
            tol,
        ),
        tol,
    );
    move |z: f64| {
        let normal = Vec3::new(t, 0.0, 1.0);
        let plane = topo::test_support::split_plane(
            Point3::new(x0 + 1.0, 0.0, z),
            normal / normal.norm(),
            tol,
        );
        split(&cyl, &plane, tol)
    }
}

/// `t` at each ε row of the translation pins, and whether the row runs.
fn translation_tilt(eps: f64) -> Option<f64> {
    if eps == test_utils::least_eps() {
        Some(1e-2)
    } else if (eps - 1e-9).abs() <= 1e-12 {
        Some(1e-3)
    } else {
        println!("SKIPPED at this ε: the rows are the least ε and 1e-9");
        None
    }
}

/// **Where the part sits across the miss does not move the reading.**
/// The seam vertex off a plane tilted `t` off square (`1e-2` at
/// ε = 1e-12, `1e-3` at 1e-9), on the unit cylinder moved `x0` across the
/// miss (0, 30, 123, 900 and −500 m, shifts most of which round), both
/// signs of the offset. At `3ε` along its ruling, inside the escalation
/// band clear of both its edges, every `x0` and both signs refuse alike,
/// the split's vertex read a sliver of the plane, before any section is
/// minted. At `ε`, the band's edge, each builds or refuses as the vertex
/// on the plane with its lever ([`BAND_EDGE`]), whichever its last bits
/// give, and never as the kernel's, which a resolution read from the
/// world origin once made the far poses (`SectionUnresolved` at 900 and
/// −500 m). Every lever builds.
#[test]
fn a_section_end_reads_the_same_wherever_the_part_sits() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let Some(t) = translation_tilt(eps) else {
        return;
    };
    let mut wrong = Vec::new();
    for x0 in [0.0, 30.0, 123.0, 9e2, -5e2] {
        let cut = moved_cut((x0, 0.0), t, tol);
        for (d, edge) in [(3.0, false), (-3.0, false), (1.0, true), (-1.0, true)] {
            let d = d * eps;
            match cut(d) {
                Ok(_) if edge => {}
                Err(SplitError::Reduce(topo::splitting::SplitReduceError::SliverVertex {
                    ..
                })) if !edge => {}
                Err(SplitError::Join(
                    e @ JoinError::SectionEndEscalated {
                        reading: SectionEndReading::OnPlane,
                        ..
                    },
                )) if edge
                    && e.render(geom_brep::recourse::Reading::Build)
                        .ends_with(ON_PLANE_LEVER) => {}
                other => wrong.push(format!("x0 {x0} d {d:e}: {:?}", other.err())),
            }
        }
        for d in [0.0, CLEARLY_OFF * eps, -CLEARLY_OFF * eps] {
            if let Err(e) = cut(d) {
                wrong.push(format!("x0 {x0} moved to d{d:e}: {e:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Along the miss, the vertex and the section end read one offset.**
/// The same pose with the cylinder's base at `z0` (30 m and 900 m at
/// ε = 1e-12, 900 m at 1e-9), so the miss runs along the large
/// coordinate. The plane passes the vertex by the two offsets `z0`'s
/// grid holds either side of ε. The vertex's reading off the plane and
/// the section end's miss read that one offset, to within far less than
/// the grid's spacing (`3.6e-15` at 30 m), so no grid point lands
/// between them: the offset at or under ε builds, and the one over it
/// refuses as the input's at the vertex, with its lever — never as the
/// kernel's, and never past the join's pin at a rounding of the part's
/// extent. The lever's moves build.
#[test]
fn along_the_miss_the_vertex_and_its_section_end_read_one_offset() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let Some(t) = translation_tilt(eps) else {
        return;
    };
    let at: &[f64] = if t == 1e-2 { &[30.0, 9e2] } else { &[9e2] };
    let mut wrong = Vec::new();
    for &z0 in at {
        let cut = moved_cut((0.0, z0), t, tol);
        let near = z0 + eps;
        let next = f64::from_bits(near.to_bits() + 1);
        let prev = f64::from_bits(near.to_bits() - 1);
        let (under, over) = if near - z0 <= eps {
            (near, next)
        } else {
            (prev, near)
        };
        if let Err(e) = cut(under) {
            wrong.push(format!("z0 {z0}, {:e} off: {e:?}", under - z0));
        }
        match cut(over) {
            Err(e @ SplitError::Reduce(topo::SplitReduceError::SliverVertex { .. })) => {
                let text = e.render(geom_brep::recourse::Reading::Build);
                if !text.contains("Recourse: move") {
                    wrong.push(format!("z0 {z0}, {:e} off: no lever: {text}", over - z0));
                }
            }
            other => wrong.push(format!("z0 {z0}, {:e} off: {:?}", over - z0, other.err())),
        }
        for d in [0.0, CLEARLY_OFF * eps, -CLEARLY_OFF * eps] {
            if let Err(e) = cut(z0 + d) {
                wrong.push(format!("z0 {z0} moved to d{d:e}: {e:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `(row, h)`: the ring torus `R = 2`, `r = 0.5` about `y` against a block
/// whose face `y = h` is turned `ε/(R + r)` about `z`, read square to the
/// axis, refuses at its row.
const TORUS_SQUARE: [(&str, f64); 5] = [
    ("1e-9", 0.0),
    ("1e-9", 0.2),
    ("1e-6", 0.0),
    ("1e-6", 0.2),
    ("least", 0.2),
];

/// The ring torus `R = 2`, `r = 0.5` about `y`.
fn square_torus(tol: Tol) -> AtRestBody<f64> {
    finished(
        sweep::test_support::revolved_about_y(
            vec![(Point2::new(2.0, -0.5), 1.0), (Point2::new(2.0, 0.5), 1.0)],
            sweep::Revolution::Full,
            tol,
        ),
        tol,
    )
}

/// The block whose face `y = h` is turned `t` about `z`.
fn square_block(h: f64, t: f64, tol: Tol) -> AtRestBody<f64> {
    let rect = [(-4.0, -4.0), (4.0, -4.0), (4.0, h), (-4.0, h)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let upright = sweep::test_support::prism_at(rect, -4.0, 8.0, tol);
    let turned = topo::transform_rigid(
        &upright,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::new(0.0, h, 0.0), Vec3::unit_z(), t),
            tol,
        ),
    )
    .unwrap();
    finished(turned, tol)
}

/// What a result of the square torus and block holds: each face with its
/// carrier's kind and the number of edges of each of its loops, and the
/// operand faces that each is named by.
fn held(r: &topo::BooleanResult<f64>) -> String {
    let out = r.body().expect("a body");
    let edges = |l| match out.body.get_loop(l).expect("a loop").boundary {
        topo::LoopBoundary::Cycle { first } => out.body.loop_cycle(first).expect("a cycle").len(),
        topo::LoopBoundary::Empty { .. } => 0,
    };
    let faces: Vec<_> = (out.body.faces())
        .map(|(key, f)| {
            let kind = out.body.get_surface(f.surface).expect("a surface").kind();
            let rings: Vec<_> = f.rings.iter().map(|&l| edges(l)).collect();
            (key, kind, edges(f.outer), rings)
        })
        .collect();
    format!("{faces:?} {:?} {:?}", out.holdings, out.naming)
}

/// Whether the block's face turned `ε/(R + r)` through the torus's centre
/// built what the square face `y = 0` cuts: the same faces, loops and names
/// by [`held`], valid, and half the torus parted from the block within `ε`
/// over the section.
fn is_the_square_cut(
    what: &str,
    got: &topo::BooleanResult<f64>,
    square: &topo::BooleanResult<f64>,
    (torus_first, op): (bool, &str),
    tol: Tol,
) -> Result<(), String> {
    if held(got) != held(square) {
        return Err(format!("{}\nand square\n{}", held(got), held(square)));
    }
    let body = &got.body().expect("a body").body;
    topo::validate_geometric(body, tol).map_err(|e| format!("invalid {e:?}"))?;
    let (half, block) = (core::f64::consts::PI.powi(2) / 2.0, 256.0);
    let want = match op {
        "U" => block + half,
        "S" if !torus_first => block - half,
        _ => half,
    };
    // The section is the annulus between `R ± r`.
    let section = 4.0 * core::f64::consts::PI;
    let read = topo::test_support::pinned_volume(what, body, tol).volume;
    if (read - want).abs() > section * tol.eps() {
        return Err(format!("volume {read} for {want}"));
    }
    Ok(())
}

/// The face `y = h` turned `ε/(R + r)`, read square, refuses in every op
/// and order as [`SectionEndReading::SquareToAxis`] with its question and
/// lever. Through the torus's centre (`h = 0`) it stands off the rim by
/// exactly `ε`, the band's zero, and a build is as good an answer: it is then
/// the square cut ([`is_the_square_cut`]). It may refuse at the rings' homing
/// there too.
fn torus_read_square(torus: &AtRestBody<f64>, h: f64, tol: Tol, wrong: &mut Vec<String>) {
    let other = square_block(h, tol.eps() / 2.5, tol);
    let square = square_block(h, 0.0, tol);
    for torus_first in [true, false] {
        let order = if torus_first { "ab" } else { "ba" };
        for (op, f) in OPS {
            let tag = format!("h{h} {order} {op}");
            let of = |block| {
                if torus_first {
                    f(torus, block, tol)
                } else {
                    f(block, torus, tol)
                }
            };
            match of(&other) {
                Ok(got) if h == 0.0 => {
                    let square = of(&square).expect("the square face cuts it");
                    if let Err(e) = is_the_square_cut(&tag, &got, &square, (torus_first, op), tol) {
                        wrong.push(format!("{tag}: {e}"));
                    }
                }
                Err(e @ BooleanError::Join(_))
                    if matches!(
                        &e,
                        BooleanError::Join(j) if matches!(j.error(),
                        JoinError::SectionEndEscalated {
                            reading: SectionEndReading::SquareToAxis,
                            ..
                        })
                    ) =>
                {
                    let text = e.render(geom_brep::recourse::Reading::Build);
                    if !text.contains(SQUARE) || !text.ends_with(SQUARE_LEVER) {
                        wrong.push(format!("{tag}: reads otherwise: {text}"));
                    }
                }
                // The rings' homing reads the stand-off first, and
                // whether it reads Zero or in band is the frames' last
                // bit.
                Err(BooleanError::Join(j))
                    if h == 0.0
                        && matches!(j.error(), JoinError::RingHoming(e)
                            if format!("{e:?}").contains(topo::LoopRead::Plane.key())) => {}
                got => wrong.push(format!("{tag}: got {:?}", got.err())),
            }
        }
    }
}

/// The face `y = h` moved square builds in every op and order.
fn torus_moved_square(torus: &AtRestBody<f64>, h: f64, tol: Tol, wrong: &mut Vec<String>) {
    let square = square_block(h, 0.0, tol);
    for (order, a, b) in [("ab", torus, &square), ("ba", &square, torus)] {
        for (op, f) in OPS {
            if let Err(e) = f(a, b, tol) {
                wrong.push(format!("h{h} moved square {order} {op}: {e:?}"));
            }
        }
    }
}

/// The face `y = h` turned clearly off square cuts the spiric quartic,
/// which the section value marches: each op marches the tilted face's
/// section, so ∪ and ∩ in one order and at one tilt stand for the lever
/// (`work/orbit/the-torus-square-lever-row-reads-one-tilt-one-order.md`
/// names what they stand for), held valid at the block's volume and a
/// quadrature of the torus past its face.
fn torus_square_lever(torus: &AtRestBody<f64>, h: f64, tol: Tol, wrong: &mut Vec<String>) {
    let tilted = square_block(h, CLEARLY_TILTED, tol);
    let (st, ct) = CLEARLY_TILTED.sin_cos();
    let past = crate::germ_plane_torus_frame::torus_past_a_plane(
        Point3::new(0.0, h, 0.0),
        Vec3::new(-st, ct, 0.0),
    );
    let (torus_v, block_v) = (core::f64::consts::PI.powi(2), 64.0 * (h + 4.0));
    for (op, got, want) in [
        ("∪", topo::union(torus, &tilted, tol), block_v + past),
        ("∩", topo::intersect(torus, &tilted, tol), torus_v - past),
    ] {
        match got {
            Ok(r) => match r.body() {
                Some(b) => {
                    if let Err(e) = topo::validate_geometric(&b.body, tol) {
                        wrong.push(format!("h{h} turned off square, {op}: invalid {e:?}"));
                    }
                    let v = topo::test_support::pinned_volume(op, &b.body, tol).volume;
                    if (v - want).abs() > 1e-5 * torus_v {
                        wrong.push(format!(
                            "h{h} turned off square, {op}: volume {v} against {want}"
                        ));
                    }
                }
                None => wrong.push(format!("h{h} turned off square, {op}: empty")),
            },
            Err(e) => wrong.push(format!("h{h} turned off square, {op}: {e:?}")),
        }
    }
}

/// **A torus cut square to its axis is read square, and its lever
/// builds**, at each ε row of [`TORUS_SQUARE`]. Through the torus's centre
/// (`h = 0`), where the face stands off the rim by exactly the band's
/// zero, the face turned `ε/(R + r)` builds the square cut's body, or
/// refuses as [`SectionEndReading::SquareToAxis`], with its question and
/// lever, or at the rings' homing; the face moved square builds in every op and
/// order; turned clearly off square, the union and the intersection
/// build valid bodies at their volumes. Off the centre (`h = 0.2`) the
/// face moved square builds; its read square and its lever are their own
/// rows, [`a_torus_section_read_square_off_its_centre_refuses_as_the_inputs`]
/// and [`the_torus_square_lever_off_its_centre_builds_at_its_volumes`].
#[test]
fn a_torus_section_read_square_refuses_as_the_inputs_and_its_lever_builds() {
    let tol = Tol::witness();
    let torus = square_torus(tol);
    let mut wrong = Vec::new();
    for (_, h) in rows(&TORUS_SQUARE, |r| r.0, tol.eps()) {
        if h == 0.0 {
            torus_read_square(&torus, h, tol, &mut wrong);
        }
        torus_moved_square(&torus, h, tol, &mut wrong);
        if h == 0.0 {
            torus_square_lever(&torus, h, tol, &mut wrong);
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Off the torus's centre a face read square refuses as the inputs**:
/// the face `y = 0.2` turned `ε/(R + r)` reads as
/// [`SectionEndReading::SquareToAxis`], with its question and lever, in
/// every op and order.
#[test]
fn a_torus_section_read_square_off_its_centre_refuses_as_the_inputs() {
    let tol = Tol::witness();
    let torus = square_torus(tol);
    let mut wrong = Vec::new();
    torus_read_square(&torus, 0.2, tol, &mut wrong);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Off the torus's centre the square read's lever builds**: the face
/// `y = 0.2` turned clearly off square, the union and the intersection
/// valid at their volumes ([`torus_square_lever`]). At main's least ε the
/// section's marched edge has more spans than one walk's budget.
#[test]
fn the_torus_square_lever_off_its_centre_builds_at_its_volumes() {
    let tol = Tol::witness();
    let torus = square_torus(tol);
    let mut wrong = Vec::new();
    torus_square_lever(&torus, 0.2, tol, &mut wrong);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
