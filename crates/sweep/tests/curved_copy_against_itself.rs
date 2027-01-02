//! **A curved body against an identical copy is that body.** Nothing
//! crosses and each shell lies on the other, so the boolean takes the
//! no-crossings path: the sphere extent scan and the section pass hold
//! each refusing pair the reduction settled one carrier for the shells'
//! `On` verdict, and read the sweep's touches as their events. A cone is
//! read by the carrier ladder, so the glue door settles a cone face with
//! its copy rather than asking the tangency lane about it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::revert_ops::subtract_both_orders_and_intersect;
use core::f64::consts::{FRAC_1_SQRT_2, PI};
use geom_core::{Affine3, Real as _, Tol, Vec3};
use sweep::test_support::{
    ball_poled_z, corners, dome, finished, lantern, revolved_about_y, waisted,
};
use topo::{Body, BooleanError, BooleanOp, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

/// The bodies that build against a copy, each with its closed-form
/// volume.
fn bodies() -> [(&'static str, Body<f64>, f64); 4] {
    let a = FRAC_1_SQRT_2;
    [
        (
            "a ball",
            ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
            4.0 * PI / 3.0,
        ),
        // The unit sphere's zone over `[0, 1/√2]` less the bore of
        // radius ½.
        (
            "a dome",
            dome(1.0, tol()),
            PI * (0.75 * a - a.powi(3) / 3.0),
        ),
        // The unit sphere's zone over `[0, 0.6]`, then the frustum from
        // radius 0.8 to 0.2 over 0.6.
        (
            "a lantern",
            lantern(tol()),
            PI * (0.6 - 0.6f64.powi(3) / 3.0) + PI * 0.6 / 3.0 * (0.64 + 0.16 + 0.04),
        ),
        (
            "a frustum",
            revolved_about_y(
                corners(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)]),
                sweep::Revolution::Full,
                tol(),
            ),
            7.0 * PI / 12.0,
        ),
    ]
}

fn shifted(body: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    topo::transform_rigid(
        body,
        &geom_core::test_support::rigid(&Affine3::translation(by), tol()),
    )
    .unwrap()
}

/// Every op on `(a, b)`, `∪` first.
fn every_op(
    a: &Body<f64>,
    b: &Body<f64>,
) -> Vec<(&'static str, Result<BooleanResult<f64>, BooleanError>)> {
    let (fa, fb) = (
        finished("A", a.clone(), tol()),
        finished("B", b.clone(), tol()),
    );
    let mut got = vec![("A ∪ B", topo::union(&fa, &fb, tol()))];
    got.extend(subtract_both_orders_and_intersect(a, b));
    got
}

/// `r` is one sound body of volume `want`: tier 3 and 3′, one shell.
fn one_body(label: &str, r: Result<BooleanResult<f64>, BooleanError>, want: f64) {
    let Ok(BooleanResult::Body(bb)) = r else {
        panic!("{label}: one body: {r:?}");
    };
    assert_eq!(
        topo::validate_geometric(&bb.body, tol()),
        Ok(()),
        "{label}: tier 3"
    );
    assert_eq!(
        topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
        Ok(()),
        "{label}: tier 3′"
    );
    assert_eq!(bb.body.shells().count(), 1, "{label}: one shell");
    let m = topo::test_support::pinned_volume(label, &bb.body, tol());
    assert!(
        (m.volume - want).abs() <= m.volume_pad + 1e-9 * want,
        "{label}: volume {} ± {} against the closed form {want}",
        m.volume,
        m.volume_pad
    );
}

/// `body` against an identical copy: `∪` and `∩` are the body at its
/// closed-form volume `want`, through tier 3 and 3′; each difference is
/// nothing.
fn against_its_copy(label: &str, body: &Body<f64>, want: f64) {
    for (op, r) in every_op(body, body) {
        let label = format!("{label} against its copy, {op}");
        if op.contains('∖') {
            assert!(
                matches!(r, Ok(BooleanResult::Empty)),
                "{label}: one body less itself is nothing: {r:?}"
            );
        } else {
            one_body(&label, r, want);
        }
    }
}

/// **A ball against its copy is the ball**: every sphere pair is settled
/// one carrier, and the extent scan holds each for the `On` verdict.
#[test]
fn a_ball_against_its_copy_is_one_body() {
    let [(label, body, want), ..] = bodies();
    against_its_copy(label, &body, want);
}

/// **A cone frustum against its copy is the frustum**: the ladder reads
/// the cone face one carrier with its copy.
#[test]
fn a_frustum_against_its_copy_is_one_body() {
    let [.., (label, body, want)] = bodies();
    against_its_copy(label, &body, want);
}

/// **A dome and a lantern against their copies**: a sphere zone meets a
/// plane face of the copy along their shared rim, which the section
/// certificate clears by the sweep's touch there (W4); the lantern's
/// cone and sphere are settled one carrier each.
#[test]
fn a_dome_and_a_lantern_against_their_copies_are_one_body() {
    let [_, dome, lantern, _] = bodies();
    for (label, body, want) in [dome, lantern] {
        against_its_copy(label, &body, want);
    }
}

/// **The waisted body against its copy refuses at the line × cone
/// lane.** Its cones are settled one carrier with their copies, so the
/// sweep reads each edge against each face: a ruling of the upper cone
/// runs parallel to a generator of the lower cone's other nappe, and
/// meets it only at the waist. The quadratic degenerates there, which
/// the lane does not answer
/// (`work/germ/a-line-parallel-to-a-cone-generator-has-no-root-lane.md`).
#[test]
fn the_waisted_body_against_its_copy_refuses_at_the_line_cone_lane() {
    let body = waisted(tol());
    for (op, r) in every_op(&body, &body) {
        let label = format!("the waisted body against its copy, {op}");
        let Err(BooleanError::CurvedPierceUnsupported { face, edge, .. }) = r else {
            panic!("{label}: {r:?}");
        };
        // Both operands are the one body, so either's keys read it.
        let surface = body.face_surface(face).cloned();
        let carrier = body
            .get_edge(edge)
            .and_then(|e| body.get_curve_geom(e.curve))
            .and_then(|g| g.certified())
            .map(|c| c.carrier().clone());
        let (Ok(geom::Surface::Cone(cone)), Some(geom::Curve3::Line(geom::Line { dir, .. }))) =
            (surface, carrier)
        else {
            panic!("{label}: a line edge against a cone face");
        };
        let axis = cone.axis();
        // The line × cone quadratic's lead coefficient is
        // `(d̂·a)² − cos²α`: zero, the lane's degenerate pose.
        let lead = (dir.get().normalize().dot(axis)).powi(2) - cone.slope().cos().powi(2);
        assert!(
            lead.abs() < 1e-12,
            "{label}: the refused edge runs parallel to a generator of the face's cone: {lead}"
        );
    }
}

/// **A curved body against its copy moved by half the band or by ten
/// bands** builds or refuses typed, and what it builds is right. Within
/// the band the copy is the body: `∪` and `∩` are the body at its closed
/// form, and a difference is nothing; the ball, the frustum and the dome
/// moved across its axis build every op. Ten bands off, an answer
/// that builds is a sound body: the union and the intersection sum to
/// the two volumes, and a difference with the intersection to one.
#[test]
fn a_copy_moved_within_or_past_the_band_builds_right_or_refuses() {
    let eps = tol().eps();
    for (label, body, want) in bodies() {
        for (by, within) in [
            (Vec3::new(0.5 * eps, 0.0, 0.0), true),
            (Vec3::new(0.0, 0.5 * eps, 0.0), true),
            (Vec3::new(10.0 * eps, 0.0, 0.0), false),
            (Vec3::new(0.0, 10.0 * eps, 0.0), false),
        ] {
            // Within the band the ball and the frustum build either
            // way, the dome moved across its axis; the rest refuse in
            // band today.
            let builds = within
                && (matches!(label, "a ball" | "a frustum") || (label == "a dome" && by.x > 0.0));
            let copy = shifted(&body, by);
            let mut volumes = Vec::new();
            for (op, r) in every_op(&body, &copy) {
                let label = format!("{label} against its copy moved {by:?}, {op}");
                match r {
                    Err(BooleanError::ClassificationInvariant { what }) => {
                        panic!("{label}: a kernel invariant: {what}")
                    }
                    Err(e) => assert!(!builds, "{label}: builds: {e:?}"),
                    Ok(BooleanResult::Empty) => {
                        assert!(op.contains('∖'), "{label}: only a difference is nothing");
                        volumes.push((op, 0.0));
                    }
                    r @ Ok(BooleanResult::Body(_)) if within => {
                        assert!(!op.contains('∖'), "{label}: within the band, nothing");
                        one_body(&label, r, want);
                    }
                    Ok(BooleanResult::Body(bb)) => {
                        assert_eq!(
                            topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol()),
                            Ok(()),
                            "{label}: tier 3′"
                        );
                        let m = topo::test_support::pinned_volume(&label, &bb.body, tol());
                        volumes.push((op, m.volume));
                    }
                }
            }
            if within {
                continue;
            }
            let v = |op| volumes.iter().find(|(o, _)| *o == op).map(|&(_, v)| v);
            let slack = 1e-6 * want;
            if let (Some(u), Some(i)) = (v("A ∪ B"), v("A ∩ B")) {
                assert!(
                    (u + i - 2.0 * want).abs() <= slack,
                    "{label} moved {by:?}: ∪ {u} and ∩ {i} against twice {want}"
                );
            }
            for d in ["A ∖ B", "B ∖ A"] {
                if let (Some(d), Some(i)) = (v(d), v("A ∩ B")) {
                    assert!(
                        (d + i - want).abs() <= slack,
                        "{label} moved {by:?}: a difference {d} and ∩ {i} against {want}"
                    );
                }
            }
        }
    }
}

/// **A curved body and its copy moved by less than ε are that body**, whichever
/// way it moves: the two stand within the band all over. A copy's tangent plane
/// at a line's middle turns by the move over the radius that the face bends at,
/// so read over a line longer than that radius it parts by more than the move.
/// Red where a side beside a line is read as far out as the line runs. The caps
/// of a rod say the same of their rims' turn at a corner, read over the rim's
/// reach: red where the caps' shared area is asked of their rims alone.
///
/// *Not yet*: the dome and the lantern moved far enough along their axis refuse
/// in band at a rim.
#[test]
fn a_curved_body_moved_by_less_than_the_band_is_one_with_its_copy() {
    let turned = |profile: &[(f64, f64, f64)]| {
        let at = |&(x, y, bulge)| (geom_core::Point2::new(x, y), bulge);
        let profile = profile.iter().map(at).collect();
        revolved_about_y(profile, sweep::Revolution::Full, tol())
    };
    let slanted = Vec3::new(0.48, 0.6, 0.64);
    let ways = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z(), slanted];
    let more = [
        (
            "a great ball",
            ball_poled_z(10.0, Vec3::new(0.0, 0.0, 0.0), tol()),
            4000.0 * PI / 3.0,
        ),
        (
            "a rod",
            turned(&[
                (0.0, 0.0, 0.0),
                (1.0, 0.0, 0.0),
                (1.0, 2.0, 0.0),
                (0.0, 2.0, 0.0),
            ]),
            2.0 * PI,
        ),
        // Thirty times as long as it bends.
        (
            "a thin rod",
            turned(&[
                (0.0, 0.0, 0.0),
                (0.2, 0.0, 0.0),
                (0.2, 6.0, 0.0),
                (0.0, 6.0, 0.0),
            ]),
            0.24 * PI,
        ),
        (
            "a cone",
            turned(&[(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]),
            PI / 3.0,
        ),
        // Sixty times as long as its foot's radius.
        (
            "a slender cone",
            turned(&[(0.0, 0.0, 0.0), (0.1, 0.0, 0.0), (0.0, 6.0, 0.0)]),
            0.02 * PI,
        ),
        // A tube of radius 0.05 about a circle of radius 1.55.
        (
            "a thin torus",
            turned(&[(1.5, 0.0, 1.0), (1.6, 0.0, 1.0)]),
            2.0 * PI * PI * 1.55 * 0.0025,
        ),
        // A tube of radius 0.4 about a circle of radius 1.4.
        (
            "a torus",
            turned(&[(1.0, 0.0, 1.0), (1.8, 0.0, 1.0)]),
            2.0 * PI * PI * 1.4 * 0.16,
        ),
    ];
    let eps = tol().eps();
    for (label, body, want) in bodies().into_iter().chain(more) {
        for way in ways {
            for share in [0.3, 0.5, 0.9] {
                // A thin body takes seconds an operation, and one pose of it
                // says whether its reach or its bend is what is read.
                let thin = matches!(label, "a slender cone" | "a thin torus");
                if thin && (share != 0.5 || way.z > 0.0) {
                    continue;
                }
                let along_its_axis = way.y > 0.0 && share * way.y > 0.4;
                let capped = matches!(label, "a dome" | "a lantern") && along_its_axis;
                let copy = shifted(&body, way * (share * eps));
                for (op, r) in every_op(&body, &copy) {
                    let label = format!("{label} moved {share} ε along {way:?}, {op}");
                    if capped && r.is_err() {
                        // Whether the two rims' faces face opposite ways where they
                        // touch, and no other reading.
                        let in_band = matches!(r, Err(BooleanError::Escalated(..)));
                        let opposed = format!("{r:?}").contains("ContactVerifyRead::Opposed");
                        assert!(in_band && opposed, "{label}: {r:?}");
                    } else if op.contains('∖') {
                        let nothing = matches!(r, Ok(BooleanResult::Empty));
                        assert!(nothing, "{label}: nothing: {r:?}");
                    } else {
                        one_body(&label, r, want);
                    }
                }
            }
        }
    }
}

/// **The least of it**: a ball moved half an `ε` along `y`, whose walls alone
/// say the two are one, and a rod along `z`, whose caps are asked as well. Red
/// for the ball where a side is read as far out as its line runs, and for the
/// rod where its caps' shared area is asked of their rims alone.
#[test]
fn a_ball_and_a_rod_moved_by_half_the_band_are_one_with_their_copies() {
    let ball = ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol());
    let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)];
    let profile = corners.map(|(x, y)| (geom_core::Point2::new(x, y), 0.0));
    let rod = revolved_about_y(profile.to_vec(), sweep::Revolution::Full, tol());
    for (label, body, way, want) in [
        ("a ball", &ball, Vec3::unit_y(), 4.0 * PI / 3.0),
        ("a rod", &rod, Vec3::unit_z(), 2.0 * PI),
    ] {
        let copy = shifted(body, way * (0.5 * tol().eps()));
        let union = topo::union(
            &finished(label, body.clone(), tol()),
            &finished(label, copy, tol()),
            tol(),
        );
        one_body(label, union, want);
    }
}

/// **A rod turned by a third of `ε` about a line across its middle is one with its
/// copy**: no point of it moves by more than half an `ε`. Its caps are flat and
/// their rims are not, and a cap leans by the turn from the copy's, which over the
/// rim's whole extent reads in band. Red where a side is read within the faces'
/// bends alone, past the line's.
#[test]
fn a_rod_turned_by_part_of_the_band_is_one_with_its_copy() {
    let corners = corners(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)]);
    let rod = revolved_about_y(corners, sweep::Revolution::Full, tol());
    let middle = geom_core::Point3::new(0.0, 1.0, 0.0);
    for about in [Vec3::unit_x(), Vec3::unit_z()] {
        let turn = Affine3::rotation_about_axis(middle, about, tol().eps() / 3.0);
        let turn = geom_core::test_support::rigid(&turn, tol());
        let copy = topo::transform_rigid(&rod, &turn).unwrap();
        let union = topo::union(
            &finished("a rod", rod.clone(), tol()),
            &finished("its copy", copy, tol()),
            tol(),
        );
        one_body(&format!("about {about:?}"), union, 2.0 * PI);
    }
}

type Record = Vec<(
    geom_core::decision::Predicate,
    geom_core::Sign,
    geom_core::k_stats::Role,
)>;

/// A disc of unit height and radius `1 + wider`, and the same `moved` along x:
/// each operation of the two, its record, and how many readings it left open.
fn disc_and_its_copy<T>(wider: T, moved: T) -> [(BooleanOp, Record, usize); 3]
where
    T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let r = T::one() + wider;
    let disc = |x: T| {
        let end = |x| (geom_core::Point2::new(x, T::zero()), T::one());
        let body =
            sweep::test_support::prism_at(vec![end(x - r), end(x + r)], T::zero(), T::one(), tol());
        topo::test_support::finished("a disc", body, tol())
    };
    let (a, b) = (disc(T::zero()), disc(moved));
    [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract].map(|op| {
        let (built, run) = geom_core::k_stats::detached(|| {
            topo::boolean_op_with(op, &a, &b, topo::SweepStrategy::Realized, tol()).map(|_| ())
        });
        built.unwrap_or_else(|e| panic!("{op:?}: {e:?}"));
        let recorded = run.recorded();
        let verdicts = recorded.verdicts.iter();
        let record = verdicts.map(|v| (v.predicate, v.sign, v.role)).collect();
        (op, record, recorded.escalations.len())
    })
}

/// **Over a box that moves the copy within ε, and over one that widens both
/// discs half an ε apart, each operation takes the record of its members whole
/// and leaves nothing open.**
#[test]
fn a_disc_and_its_near_copy_are_read_over_a_box_as_at_its_members() {
    use geom_core::{Interval, ParamSymbol, Sym};
    let eps = tol().eps();
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let over = |half: f64, run: &dyn Fn(Sym<Interval>) -> [(BooleanOp, Record, usize); 3]| {
        let rules = geom_core::SymRules::shipped();
        geom_core::sym::with_session_rules(budget, rules, || {
            let t = Interval::from_bounds(-half, half);
            run(Sym::<Interval>::param_over(
                ParamSymbol::new(1),
                t,
                -half,
                half,
            ))
        })
        .0
    };
    let fixed = |x: f64| Sym::<Interval>::from_f64(x);
    // A micron, or a thousand `ε` where that is less: over a wider box than that
    // the disc itself does not certify.
    let (near, wide) = (0.3 * eps, (1e3 * eps).min(1e-6));
    let moving = over(near, &|t| {
        disc_and_its_copy(fixed(0.0), fixed(0.5 * eps) + t)
    });
    let widening = over(wide, &|t| disc_and_its_copy(t, fixed(0.5 * eps)));
    let member = |wider, moved| disc_and_its_copy::<f64>(wider, moved);
    for share in [-1.0, -0.3, 0.0, 1.0] {
        for (what, over, at) in [
            ("moving", &moving, member(0.0, 0.5 * eps + share * near)),
            ("widening", &widening, member(share * wide, 0.5 * eps)),
        ] {
            for ((op, over, open), (_, at, left)) in over.iter().zip(&at) {
                let part = at.iter().zip(over).position(|(a, b)| a != b);
                assert!(
                    (*open, *left) == (0, 0) && at == over,
                    "{what}, {op:?} at {share}: {open} open over the box, {left} at the member, \
                     parting at {part:?}: {:?} against {:?}",
                    part.map(|i| at[i]),
                    part.map(|i| over[i])
                );
            }
        }
    }
}

/// **A curved body against its copy turned about its own axis**, the
/// same point set in another chart (the ball's pole turned off its axis
/// too): `∪` and `∩` are the body, each difference nothing.
#[test]
fn a_curved_body_against_its_copy_in_another_chart_is_one_body() {
    use geom_core::Point3;
    let about =
        |axis: Vec3<f64>, angle: f64| Affine3::rotation_about_axis(Point3::origin(), axis, angle);
    let [ball, ..] = bodies();
    let pole_turned = (
        ball.0,
        ball.1,
        ball.2,
        about(Vec3::new(1.0, 1.0, 0.0).normalize(), 0.7),
    );
    let cases = bodies().into_iter().map(|(label, body, want)| {
        let axis = if label == "a ball" {
            Vec3::unit_z()
        } else {
            Vec3::unit_y()
        };
        (label, body, want, about(axis, 1.0))
    });
    for (label, body, want, turn) in cases.chain([pole_turned]) {
        let turned =
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&turn, tol())).unwrap();
        for (op, r) in every_op(&body, &turned) {
            let label = format!("{label} against its copy turned, {op}");
            if op.contains('∖') {
                assert!(
                    matches!(r, Ok(BooleanResult::Empty)),
                    "{label}: one body less itself is nothing: {r:?}"
                );
            } else {
                one_body(&label, r, want);
            }
        }
    }
}

/// A cube flush with one side of a slab that holds it, and the slab with four
/// cones that stand off it, each axis aimed at the middle of one of that side's
/// edges and `slid` along it. A cone's foot stands `0.25` from the edge, as far
/// as it is wide, so the foot's box reaches the edge where it is slid no farther.
fn a_cube_and_a_slab_with_aimed_cones<T>(slid: T) -> [T::Finished; 2]
where
    T: geom_core::Decide + topo::AtRestPolicy,
{
    let f = geom_core::test_support::fixture::<T>;
    let block = |x, y, z| sweep::test_support::brick::<T>(x, y, z, tol());
    let done = |what, body| topo::test_support::finished(what, body, tol());
    let cube = done("the cube", block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0)));
    let slab = done("the slab", block((-0.1, 1.1), (0.0, 1.1), (-0.1, 1.1)));
    let cone = sweep::test_support::revolved_about_y_at::<T>(
        corners(&[(0.0, 0.0), (0.25, 0.0), (0.0, 0.2)]),
        sweep::Revolution::Full,
        tol(),
    );
    let mut all = topo::Assembled::<T>::new();
    all.graft_finished(&slab, None, tol()).unwrap();
    let axis = Vec3::<f64>::unit_y();
    for (at, out) in [
        (Vec3::new(0.5, 0.0, 1.0), Vec3::unit_z()),
        (Vec3::new(0.5, 0.0, 0.0), -Vec3::unit_z()),
        (Vec3::new(1.0, 0.0, 0.5), Vec3::unit_x()),
        (Vec3::new(0.0, 0.0, 0.5), -Vec3::unit_x()),
    ] {
        // The cone's axis is `y`. It points out of the slab's corner.
        let away = (out - axis) * FRAC_1_SQRT_2;
        let about = axis.cross(out).map(f);
        let turn = Affine3::rotation_about_axis(geom_core::Point3::origin(), about, f(0.75 * PI));
        // First about its own axis, so that its rim's vertex lies along the edge
        // and not at the point where the rim comes nearest to it.
        let spin = f(if out.z == 0.0 { 0.5 * PI } else { 0.0 });
        let spin = Affine3::rotation_about_axis(geom_core::Point3::origin(), axis.map(f), spin);
        let turned = [spin, turn].iter().fold(cone.clone(), |cone, turn| {
            let turn = geom_core::test_support::rigid(turn, tol());
            topo::transform_rigid(&cone, &turn).unwrap()
        });
        let foot = at.map(f) + away.map(f) * (f(0.25) + slid);
        let to = geom_core::RigidMotion::translation(foot).unwrap();
        let cone = done("a cone", topo::transform_rigid(&turned, &to).unwrap());
        all.graft_finished(&cone, None, tol()).unwrap();
    }
    [cube, topo::finish_assembled(all, tol()).unwrap().body]
}

/// **A solid that stands clear of the other's lines says nothing of them.** The
/// cube is read in the slab by the four edges of its flush side alone, and the
/// cones' boxes hold those edges' middles. Red where a cone bounds how far out a
/// side is read at a point that it does not hold: its radius there is nothing.
#[test]
fn cones_aimed_at_a_cubes_edges_bound_no_side_of_it() {
    let whole = 1.1 * 1.2 * 1.2 + 4.0 * PI * 0.25 * 0.25 * 0.2 / 3.0;
    for slid in [-1e-5, 1e-5] {
        let [cube, slab] = a_cube_and_a_slab_with_aimed_cones::<f64>(slid);
        for (label, op, a, b, want) in [
            ("slab ∪ cube", BooleanOp::Union, &slab, &cube, whole),
            ("cube ∪ slab", BooleanOp::Union, &cube, &slab, whole),
            ("slab ∩ cube", BooleanOp::Intersect, &slab, &cube, 1.0),
            ("cube ∩ slab", BooleanOp::Intersect, &cube, &slab, 1.0),
            (
                "slab ∖ cube",
                BooleanOp::Subtract,
                &slab,
                &cube,
                whole - 1.0,
            ),
            ("cube ∖ slab", BooleanOp::Subtract, &cube, &slab, 0.0),
        ] {
            let label = format!("{label}, {slid}");
            let r = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
            let got = match r.unwrap_or_else(|e| panic!("{label}: {e:?}")) {
                BooleanResult::Empty => 0.0,
                BooleanResult::Body(b) => {
                    let mass = topo::mass_properties_structural(&b.body, tol());
                    mass.unwrap().volume
                }
            };
            assert!((got - want).abs() < 1e-9, "{label}: {got} for {want}");
        }
    }
}

/// **Whether a cone's box reaches the line is on no record of what lies beside
/// it.** The cones slide by a box, so that their boxes hold the edges' middles at
/// some members and not at others: what an operation reads of where the shells
/// stand is one record over the box and at its members, and it builds. Red
/// where the cones bound the reading: the box refuses then, and a member builds.
#[test]
fn a_cone_that_slides_past_a_lines_box_leaves_its_side_as_it_was() {
    use geom_core::{Interval, ParamSymbol, Sym};
    fn stands<T>(slid: T) -> [(BooleanOp, Record); 2]
    where
        T: geom_core::Decide + geom_core::Bounds + topo::AtRestPolicy,
    {
        let [cube, slab] = a_cube_and_a_slab_with_aimed_cones(slid);
        let of_shells = |name: &geom_core::decision::Predicate| {
            format!("{name:?}").contains("ShellWitnessRead")
        };
        // The cube is the operand that stands off the slab's boundary.
        [BooleanOp::Intersect, BooleanOp::Subtract].map(|op| {
            let (built, run) = geom_core::k_stats::detached(|| {
                let realized = topo::SweepStrategy::Realized;
                topo::boolean_op_with(op, &cube, &slab, realized, tol()).map(|_| ())
            });
            built.unwrap_or_else(|e| panic!("{op:?}: {e:?}"));
            let verdicts = run.recorded().verdicts.iter();
            let read = verdicts.map(|v| (v.predicate, v.sign, v.role));
            (op, read.filter(|v| of_shells(&v.0)).collect())
        })
    }
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let half = 1e-5;
    let rules = geom_core::SymRules::shipped();
    let (over, _) = geom_core::sym::with_session_rules(budget, rules, || {
        let t = Interval::from_bounds(-half, half);
        stands(Sym::<Interval>::param_over(
            ParamSymbol::new(1),
            t,
            -half,
            half,
        ))
    });
    for share in [-1.0, 1.0] {
        assert_eq!(over, stands::<f64>(share * half), "at {share}");
    }
    assert!(over.iter().all(|(_, read)| !read.is_empty()), "the premise");
}
