//! **The cyl×cyl germ arm**: what the intersecting equal-radius
//! cylinder family does at the join, and why the Steinmetz pose is not
//! the fixture it looks like.
//!
//! The family's two walls meet in the two bisector-plane ellipses, and
//! those ellipses are not two disjoint loci. The bisector planes'
//! common line runs through the axes' meeting point `p` along
//! `â₁ × â₂`, is perpendicular to both axes, and therefore meets BOTH
//! walls at `p ± r·n̂`, where `n̂ = unit(â₁ × â₂)` — so the two
//! ellipses CROSS there, at every pose and every angle between the
//! axes. Four arcs, two valence-4 PINCH vertices, always.
//!
//! The UNIT is not decoration: `‖â₁ × â₂‖ = sin θ`, so off the
//! perpendicular pose the raw cross product lands well inside the
//! walls and is not a pinch point at all. Every row below normalizes,
//! and the door's own message says `n̂` for the same reason.
//!
//! Two consequences run through every row below.
//!
//! - **The classic Steinmetz pose puts both operands' seams ON the
//!   pinch points.** An extruded circle's seam rulings sit at azimuth
//!   0 and π of its own chart, which for the axis-aligned pair is
//!   exactly `x = ±1` — the pinch. Each seam is TANGENT to the partner
//!   wall there, where its two bisector-plane crossings are one: the
//!   sweep splits it once at the node, and the node is minted at the
//!   split vertices. Turning each operand about its OWN axis moves the
//!   seams off the pinch without moving either SURFACE.
//! - **The nodes are built, not refused.** Each germ rides one arc of
//!   the section value, its component named where it is minted (a node's
//!   germ from the arc end it leaves along), and the join's carried lane
//!   chords each wall along that arc. A node in
//!   both operands' faces is minted in the reduction as a ring in both
//!   walls, four struts paired across the operands, so every arc of
//!   the section runs node to node and every boolean of the pair builds
//!   at its closed form, for rods and bores in any pairing. A node the
//!   placement cannot certify inside or outside both faces refuses
//!   typed (`NodeUnbuilt`). Branch stubs,
//!   whose nodes miss a face, build without a ring
//!   (`bisector_lane_stubs`); the full family is `bisector_nodes`.
//!
//! Every row is paired with the same fixture under a `transform_rigid`
//! off every axis plane. A pose whose direct-extruded and re-posed
//! copies disagree is a defect by construction, so the pairing is the
//! assertion rather than a convenience.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use sweep::ExtrudeSide;

use crate::common::crossed_cylinders::{self as crossed, Cylinder, Op};
use crate::common::differential::outcome;
use crate::common::germ_pair::{cyl, repose, same_door, seams_off_the_pinch, spin, steinmetz};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{Extrusion, extrude};
use topo::{Body, BooleanError};

/// The single cylinder surface of an operand built by [`cyl`].
fn wall(b: &Body<f64>) -> (Point3<f64>, Vec3<f64>, f64) {
    let mut found = None;
    for (_, s) in b.described_surfaces() {
        if let topo::Surface::Cylinder { frame, radius, .. } = s {
            let (origin, axis) = (frame.origin(), frame.axis());
            assert!(found.is_none(), "the fixture has one wall surface");
            found = Some((origin, axis, radius.get()));
        }
    }
    found.expect("the fixture has a wall")
}

/// **The Steinmetz pair's seams pass through the section's pinch
/// points, and the pair builds.** A seam ruling of A touches the partner
/// wall exactly at `p ± r·n̂`, `n̂ = unit(â₁ × â₂)`, one of the two
/// points where the section crosses itself: tangent there, not crossing.
/// The union holds one vertex at each pinch point where the four arcs
/// and both operands' seams meet, and every operation meets its closed
/// form.
#[test]
fn the_steinmetz_seams_are_tangent_at_the_sections_pinch_points() {
    let (a, b) = steinmetz(2.0);
    // The two pinch points, from the axes alone.
    let (_, a1, r) = wall(&a);
    let (o2, a2, r2) = wall(&b);
    assert!((r - r2).abs() < 1e-15, "the fixture is equal-radius");
    let n = a1.cross(a2).normalize();
    // The axes meet at the origin by construction (both operands are
    // built centred there), so `p` is the origin.
    let p = Point3::new(0.0, 0.0, 0.0);
    let pinches = [p + n * r, p - n * r];

    // Each seam ruling of A's: its closest approach to B's axis, in
    // closed form. The ruling is axis-parallel to A, so its residual
    // against B's wall is a parabola in the span parameter and its
    // vertex is the foot.
    let seams: Vec<_> = a
        .edges()
        .filter_map(|(_, e)| match a.get_curve_geom(e.curve) {
            Some(topo::CurveGeom::Certified(c)) => match *c.carrier() {
                topo::Curve3::Line(geom::Line { origin, dir }) => Some((origin, dir.get())),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(seams.len(), 2, "an extruded circle's wall has two seams");
    let perp = |v: Vec3<f64>| v - a2 * v.dot(a2);
    for (origin, dir) in seams {
        let (wp, dp) = (perp(origin - o2), perp(dir));
        let t = -wp.dot(dp) / dp.norm_squared();
        let touch = origin + dir * t;
        let gap = perp(touch - o2).norm() - r;
        assert!(
            gap.abs() < 1e-15,
            "the seam is tangent to the partner wall, not crossing it: gap {gap}"
        );
        let d = pinches
            .iter()
            .map(|q| (touch - *q).norm())
            .fold(f64::MAX, f64::min);
        assert!(
            d < 1e-15,
            "the tangency sits at a pinch point p ± r·n̂, n̂ = unit(â₁ × â₂); it is {d} away"
        );
    }

    let tol = Tol::witness();
    let (fa, fb) = (
        finished("operand A", a.clone(), tol),
        finished("operand B", b.clone(), tol),
    );
    let union = match topo::union(&fa, &fb, tol) {
        Ok(topo::BooleanResult::Body(out)) => out,
        other => panic!("the Steinmetz union builds, got {other:?}"),
    };
    for q in pinches {
        let at: Vec<usize> = union
            .body
            .vertex_points()
            .filter(|(_, v)| (*v - q).norm() < 1e-9)
            .map(|(v, _)| {
                union
                    .body
                    .half_edges()
                    .filter(|(_, h)| h.start == v)
                    .count()
            })
            .collect();
        assert_eq!(
            at,
            [8],
            "one vertex at the pinch point {q:?}: four arcs and both operands' seams"
        );
    }
    assert_bicylinder_forms(
        four(&a, &b, "the Steinmetz pair"),
        2.0,
        "the Steinmetz pair",
    );
}

/// The same pair re-posed builds the same bodies: `transform_rigid`
/// moves no contact, so each operation's volume agrees with its direct
/// twin's within their certified widths, at the closed forms.
#[test]
fn the_steinmetz_pair_answers_identically_under_a_rigid_re_pose() {
    let (a, b) = steinmetz(2.0);
    let direct = four(&a, &b, "the Steinmetz pair");
    let reposed = four(&repose(&a), &repose(&b), "the re-posed Steinmetz pair");
    assert_bicylinder_forms(reposed, 2.0, "the re-posed Steinmetz pair");
    for (op, ((d, d_pad), (r, r_pad))) in ["∪", "∩", "A∖B", "B∖A"]
        .into_iter()
        .zip(direct.into_iter().zip(reposed))
    {
        assert!(
            (d - r).abs() <= d_pad + r_pad + 1e-9,
            "{op}: direct {d} ± {d_pad}, re-posed {r} ± {r_pad}"
        );
    }
}

/// The four operations of a seams-off pose, `[∪, ∩, A∖B, B∖A]`, each
/// built, as volumes with their certified half-widths.
fn four(a: &Body<f64>, b: &Body<f64>, what: &str) -> [(f64, f64); 4] {
    let tol = Tol::witness();
    let (a, b) = (
        finished("operand A", a.clone(), tol),
        finished("operand B", b.clone(), tol),
    );
    let built = |r: Result<topo::BooleanResult<f64>, BooleanError>, op: &str| match r {
        Ok(topo::BooleanResult::Body(body)) => {
            let m =
                topo::mass_properties(&body.body, tol, topo::test_support::pinned_resolution(tol))
                    .unwrap();
            (m.enclosure.volume, m.enclosure.volume_pad)
        }
        other => panic!("{what}, {op}: the family builds, got {other:?}"),
    };
    [
        built(topo::union(&a, &b, tol), "∪"),
        built(topo::intersect(&a, &b, tol), "∩"),
        built(topo::subtract(&a, &b, tol), "A∖B"),
        built(topo::subtract(&b, &a, tol), "B∖A"),
    ]
}

/// Asserts a perpendicular pair of half-height `h ≥ 1` against its
/// closed forms: the intersection is the bicylinder, `16/3`, whole
/// inside both operands, each of volume `2πh`.
fn assert_bicylinder_forms(got: [(f64, f64); 4], h: f64, what: &str) {
    let (v, cap) = (2.0 * PI * h, 16.0 / 3.0);
    let want = [2.0 * v - cap, cap, v - cap, v - cap];
    for (op, ((g, pad), w)) in ["∪", "∩", "A∖B", "B∖A"]
        .into_iter()
        .zip(got.into_iter().zip(want))
    {
        assert!(
            (g - w).abs() <= pad + 1e-12,
            "{what}, {op}: volume {g} ± {pad}, want {w} (off by {:e})",
            g - w
        );
    }
}

/// **The row this unit exists for.** Turn each operand about its own
/// axis — which changes neither SURFACE, only where its chart seam
/// falls — and the same two solids reach the JOIN: the crossing layer
/// finds the seam rulings' four wall crossings, splits both operands,
/// and the germ pair that comes out is cylinder × cylinder.
///
/// Both nodes lie inside both walls, so each is minted as a ring in
/// both, and every operation builds at the bicylinder's closed forms,
/// in the direct pose and its re-posed twin.
#[test]
fn seams_off_the_pinch_build_every_operation_at_the_closed_form() {
    let h = 1.2;
    let (a, b) = seams_off_the_pinch(h, PI / 4.0);
    assert_bicylinder_forms(four(&a, &b, "direct"), h, "direct");
    assert_bicylinder_forms(four(&repose(&a), &repose(&b), "re-posed"), h, "re-posed");
}

/// **The family, not one pose.** Every intersecting equal-radius pose
/// this suite can author with its seams off the nodes is run at every
/// height and seam angle, against its own re-posed twin, and every
/// operation builds at the closed forms: with the seams off the nodes
/// the crossings are found and the sector sides certify, whatever the
/// operand's height.
#[test]
fn every_pose_of_the_family_builds_at_its_closed_form() {
    for h in [1.05_f64, 1.2, 1.5, 2.0] {
        for deg in [15.0_f64, 30.0, 45.0, 60.0, 75.0] {
            let (a, b) = seams_off_the_pinch(h, deg.to_radians());
            let what = format!("h = {h}, {deg}°");
            assert_bicylinder_forms(four(&a, &b, &what), h, &what);
            let what = format!("{what}, re-posed");
            assert_bicylinder_forms(four(&repose(&a), &repose(&b), &what), h, &what);
        }
    }
}

/// **The differentials the fences promise.** None of the three poses
/// reaches the equal-radius ARM, which is what says that arm is a
/// statement about intersecting equal-radius axes and not about
/// cylinder pairs at large.
///
/// - Unequal radii: the axes still intersect, but the radii decide
///   unequal, so the locus is a space quartic, the skew pair's class:
///   the join reads it on the section value and carries it, marched,
///   and the union builds at the crossed cylinders' sliced volume
///   (`common::crossed_cylinders`), in both poses.
/// - Skew axes: the same, the locus a space quartic.
/// - Parallel equal radii: the crossing events are a rim CIRCLE against
///   a wall, certified by the circle × cylinder root lane; at one height
///   the two pairs of cap discs then overlap in their planes, one plane
///   each by margin, which the boolean glues: the union builds at its
///   closed form, in both poses.
///
/// At ε 1e-6 the unequal radii's enclosure is wider than the row admits,
/// and the row is pinned there.
#[test]
fn the_fenced_poses_keep_their_own_outcomes() {
    // Pinned red at 1e-6: the unequal radii's direct union holds the
    // closed form in an enclosure wider than the row's ceiling
    // (`work/spiricarm/main-red-three-cylinder-pair-volume-pads-pass-the-fixed-budget-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the fenced poses",
        &[
            "unequal radii, direct: OK BAD t2=true t3p=true cert=true operand=true v=14.935301415 pad=7.6e-6 want=14.935301415",
        ],
        the_fenced_poses_keep_their_own_outcomes_row,
    );
}

/// The row [`the_fenced_poses_keep_their_own_outcomes`] runs, under its pin.
fn the_fenced_poses_keep_their_own_outcomes_row() {
    let tol = Tol::witness();
    let a = cyl(1.0, 2.0);
    let quarter = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        PI / 2.0,
    );
    let upright = |r: f64| Cylinder::upright(0.0, 0.0, r, (-2.0, 2.0));

    let unequal = spin(&cyl(0.6, 2.0), Vec3::new(1.0, 0.0, 0.0), PI / 2.0);
    let want = crossed::volume(upright(1.0), upright(0.6).under(quarter), Op::Union);
    union_sound(&a, &unequal, want, "unequal radii");

    // Displaced along the common perpendicular `â₁ × â₂ = x̂`: that is
    // the ONE direction that separates the two axes. Sliding the
    // partner along either axis leaves the lines meeting, which is what
    // the frame dispatch's margin measures.
    let shift = Vec3::new(0.35, 0.0, 0.0);
    let skew = topo::transform_rigid(
        &spin(&cyl(1.0, 2.0), Vec3::new(1.0, 0.0, 0.0), PI / 2.0),
        &geom_core::RigidMotion::translation(shift).unwrap(),
    )
    .unwrap();
    let want = crossed::volume(
        upright(1.0),
        upright(1.0)
            .under(quarter)
            .under(Affine3::translation(shift)),
        Op::Union,
    );
    union_sound(&a, &skew, want, "skew axes");

    // Parallel axes, walls definitely crossing: the rim circle row,
    // whose cap discs are coplanar and glue.
    let lp = profile::circle(Point2::new(1.2, 0.0), 1.0, tol).unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, -2.0));
    let parallel = extrude(
        &Profile::new(plane, vec![lp.into()]).validate(tol).unwrap(),
        Extrusion::Distance {
            depth: 4.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body
    .into_body();
    // The overlap of two unit discs whose centres are 1.2 apart, four
    // high.
    let lens = 2.0 * 0.6_f64.acos() - 0.6 * (4.0_f64 - 1.44).sqrt();
    let want = 4.0 * (2.0 * PI - lens);
    for (pose, a, b) in [
        ("direct", a.clone(), parallel.clone()),
        ("re-posed", repose(&a), repose(&parallel)),
    ] {
        let (a, b) = (finished("operand A", a, tol), finished("operand B", b, tol));
        let built = topo::union(&a, &b, tol);
        let Ok(topo::BooleanResult::Body(bb)) = &built else {
            panic!("parallel-equal-r, {pose}: the union builds: {built:?}");
        };
        let v = topo::test_support::pinned_volume("the measured body", &bb.body, tol).volume;
        assert!(
            (v - want).abs() < 1e-9,
            "parallel-equal-r, {pose}: {v} vs the closed form {want}"
        );
    }
}

/// **`same_door` matches a gate's rejection by its whole reading.** Two
/// rejections of one sign whose margins lie within the zero band of each
/// other are one door; a band-width apart, two; and two whose gates pass
/// different signs are two, whatever their margins.
#[test]
fn same_door_matches_a_rejection_by_its_reading() {
    use geom_core::{Decided, MarginDiag, SizedPass, k_stats::gate_rejection};
    let band = geom_core::Band::linear(Tol::witness()).expect("a linear band");
    let refusal = |sign: geom_core::Sign, m: f64| {
        let passes = match sign {
            geom_core::Sign::Zero => SizedPass::NonZero,
            _ => SizedPass::Zero,
        };
        BooleanError::Escalated {
            decision: topo::BooleanDecision::Coincidence(
                topo::Coincide::Sectors,
                topo::DeclarationRead::Moot,
            ),
            diag: gate_rejection(
                "bool_faces_parallel",
                Decided {
                    sign,
                    margin: MarginDiag::value(m),
                },
                band,
                passes,
            ),
        }
    };
    let (pos, zero) = (geom_core::Sign::Positive, geom_core::Sign::Zero);
    let off = 100.0 * band.escalate();
    assert!(
        same_door(&refusal(pos, off), &refusal(pos, off + 0.5 * band.zero())),
        "two off margins within the zero band of each other are one door"
    );
    assert!(
        !same_door(&refusal(pos, off), &refusal(pos, off + 2.0 * band.zero())),
        "two off margins a band-width apart are two doors"
    );
    assert!(
        same_door(
            &refusal(zero, 0.9 * band.zero()),
            &refusal(zero, 0.2 * band.zero())
        ),
        "two rejected zeros within the zero band of each other are one door"
    );
    let passing = |passes| BooleanError::Escalated {
        decision: topo::BooleanDecision::Coincidence(
            topo::Coincide::Sectors,
            topo::DeclarationRead::Moot,
        ),
        diag: gate_rejection(
            "bool_faces_parallel",
            Decided {
                sign: zero,
                margin: MarginDiag::value(0.5 * band.zero()),
            },
            band,
            passes,
        ),
    };
    assert!(
        !same_door(&passing(SizedPass::NonZero), &passing(SizedPass::Positive)),
        "two gates rejecting one Zero that pass different signs are two doors"
    );
}

/// **A face-interior cylinder record rides the section value**: a thin
/// rod through a drum's one-face wall, its axis square to the drum's and
/// off it, cuts the wall in two loops round the rod, each meeting the
/// rod's wrap edge at one site. The join reads the pair on the section
/// table's value, its two loops marched and carried, so every operation
/// builds, its spline-chorded walls measured by the rotational lane, at
/// the crossed cylinders' sliced volume (`common::crossed_cylinders`),
/// and never at the one-site loop's refusal.
///
/// At ε 1e-6 the union's enclosure is wider than the row admits, and the
/// row is pinned there.
#[test]
fn a_rod_through_a_drum_wall_builds_at_its_sliced_volume() {
    // Pinned red at 1e-6: the union's enclosure holds the closed form and
    // is wider than the row's ceiling
    // (`work/spiricarm/main-red-three-cylinder-pair-volume-pads-pass-the-fixed-budget-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the rod through the drum's wall",
        &[
            "drum ∪ rod: OK BAD t2=true t3p=true cert=true operand=true v=1.667873349 pad=3.7e-7 want=1.667873349",
        ],
        a_rod_through_a_drum_wall_builds_at_its_sliced_volume_row,
    );
}

/// The row [`a_rod_through_a_drum_wall_builds_at_its_sliced_volume`] runs, under its pin.
fn a_rod_through_a_drum_wall_builds_at_its_sliced_volume_row() {
    let tol = Tol::witness();
    let drum = finished("the drum", cyl(0.5, 1.0), tol);
    let rod = spin(
        &cyl(0.1, 2.0),
        Vec3::new(0.0, 1.0, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    let shift = Vec3::new(0.0, 0.2, 0.3);
    let rod = topo::transform_rigid(
        &rod,
        &geom_core::test_support::rigid(&Affine3::translation(shift), tol),
    )
    .unwrap();
    let rod = finished("the rod", rod, tol);
    let truth = |op| {
        crossed::volume(
            Cylinder::upright(0.0, 0.0, 0.5, (-1.0, 1.0)),
            Cylinder::upright(0.0, 0.0, 0.1, (-2.0, 2.0))
                .under(Affine3::rotation_about_axis(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    core::f64::consts::FRAC_PI_2,
                ))
                .under(Affine3::translation(shift)),
            op,
        )
    };
    for (label, r, want) in [
        (
            "drum ∪ rod",
            topo::union(&drum, &rod, tol),
            truth(Op::Union),
        ),
        (
            "rod ∪ drum",
            topo::union(&rod, &drum, tol),
            truth(Op::Union),
        ),
        (
            "drum ∖ rod",
            topo::subtract(&drum, &rod, tol),
            truth(Op::Subtract),
        ),
        (
            "drum ∩ rod",
            topo::intersect(&drum, &rod, tol),
            truth(Op::Intersect),
        ),
    ] {
        let line = outcome(r, want, tol);
        assert!(line.starts_with("OK SOUND"), "{label}: {line}");
    }
}

/// The union of `a` and `b`, direct and re-posed, is SOUND at `want`
/// (`differential::outcome`).
fn union_sound(a: &Body<f64>, b: &Body<f64>, want: f64, what: &str) {
    let tol = Tol::witness();
    for (pose, a, b) in [
        ("direct", a.clone(), b.clone()),
        ("re-posed", repose(a), repose(b)),
    ] {
        let (a, b) = (finished("operand A", a, tol), finished("operand B", b, tol));
        let line = outcome(topo::union(&a, &b, tol), want, tol);
        assert!(line.starts_with("OK SOUND"), "{what}, {pose}: {line}");
    }
}

/// MEASUREMENT ONLY (lens-exits): every pose of the family, each marked
/// in `TMP_LOG` before its four operations, so the census door's lines
/// that follow name the pose.
#[test]
fn lensexits_probe_family_marked() {
    let mark = |what: &str| {
        if let Some(path) = std::env::var_os("TMP_LOG") {
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
            writeln!(f, "TMPPOSE {what}").unwrap();
        }
    };
    for h in [1.05_f64, 1.2, 1.5, 2.0] {
        for deg in [15.0_f64, 30.0, 45.0, 60.0, 75.0] {
            let (a, b) = seams_off_the_pinch(h, deg.to_radians());
            let what = format!("h = {h}, {deg}°");
            mark(&what);
            let _ = four(&a, &b, &what);
            let what = format!("{what}, re-posed");
            mark(&what);
            let _ = four(&repose(&a), &repose(&b), &what);
        }
    }
}

/// **A lens cell whose plane side its enclosure leaves undecided is
/// split, never refused at once**: the family's re-posed pose at
/// `h = 2`, seams turned 45°. Every solid of its four operations is
/// asked the injectivity question alone. In two of them, cell pairs at
/// depth 10 hold a node of the two walls' lens. Those cells reach about
/// 0.64 and 0.75 of the radius, far past the ball the pencil concedes
/// (5.5e-5), and reach no other boundary. Over cells that wide, each
/// arc plane's rate across its arc straddles zero, so the pencil reads
/// no side. A smaller cell holding the node decides it, so the pencil
/// answers `Smaller` and the walk splits. Every solid is `Embedded`.
/// Red if the pencil answers an undecided side `Unread`: those two
/// solids then refuse `SecondOrder` at the node.
#[test]
fn a_lens_cell_whose_plane_side_is_undecided_is_split_not_refused() {
    use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let (a, b) = seams_off_the_pinch(2.0, 45.0_f64.to_radians());
    let (a, b) = (
        finished("operand A", repose(&a), tol),
        finished("operand B", repose(&b), tol),
    );
    for (op, got) in [
        ("∪", topo::union(&a, &b, tol)),
        ("∩", topo::intersect(&a, &b, tol)),
        ("A∖B", topo::subtract(&a, &b, tol)),
        ("B∖A", topo::subtract(&b, &a, tol)),
    ] {
        let Ok(topo::BooleanResult::Body(res)) = got else {
            panic!("{op}: the pose builds, got {got:?}");
        };
        let of = res.body.geometric();
        for (solid, _) in of.body().solids() {
            let faces = of.body().faces_of_solid(solid).unwrap_or_default();
            let budgets = Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 1 << 16,
            };
            let verdict = embedded(&of, faces, band, budgets).verdict;
            assert!(
                matches!(verdict, Embedding::Embedded { .. }),
                "{op}, {solid:?}: embedded, got {verdict:?}"
            );
        }
    }
}
