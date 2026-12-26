//! **The critical gap beside its tangencies** (`geom_brep::pair_section`'s
//! `gap`): a cylinder, a torus or a cone laid so that one critical value
//! of its spine distance stands a drawn distance from tangency, from well
//! inside the zero band to a few times past the band, at three tolerances
//! and as far as 100 m from the world origin. The pipe laid nearly along
//! the core's tangent is among them: there the slope of the squared
//! distance is smallest beside the lengths it is read from.
//!
//! The truth is each pose's own, worked on the numbers it stores in
//! double-double arithmetic (`crate::shared::spine_gap`).
//!
//! ITS PROBE-GATED CODE IS NOT EXECUTED BY CI: it is one more scalar in
//! `no_other_scalar_reads_the_side_the_gap_contradicts`, which runs on
//! every merge at the others. A probe's arithmetic is `f64`'s, so it adds
//! no pose; run that row with `--features probe` to read it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/pair_section/gap.rs",
    "crates/geom-brep/src/pair_section/torus.rs",
    "crates/geom-brep/src/pair_section/cone_torus.rs",
    "crates/geom-brep/tests/shared/"
];

use crate::shared::spine_gap::{Truth, rounding};
use core::f64::consts::TAU;
use geom::Surface;
use geom_brep::{
    ConeTorusPose, ConeTorusRead, ConeTorusRefusal, CylinderTorusPose, KtStance, TorusGap,
    TorusPoseRefusal, TorusQuestion, TorusTorusPose,
};
use geom_core::{Band, Point3, Tol, Vec3};
use test_utils::fuzz;

/// How far from the ambiguity band every gap is decided: past its outer
/// edge by this multiple, and inside its inner one by its reciprocal.
const DECIDED_PAST: f64 = 1.01;

// ---------------------------------------------------------------------
// The poses
// ---------------------------------------------------------------------

fn unit_vector(g: &mut fuzz::Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0));
        let n = v.norm();
        if n > 0.1 && n < 1.0 {
            break v * (1.0 / n);
        }
    }
}

/// A unit vector square to `n`, otherwise random.
fn square_to(g: &mut fuzz::Rng, n: Vec3<f64>) -> Vec3<f64> {
    loop {
        let v = unit_vector(g);
        let w = v - n * v.dot(n);
        if w.norm() > 0.3 {
            break w.normalize();
        }
    }
}

/// `x` turned about the unit `axis` it is square to.
fn turned(x: Vec3<f64>, axis: Vec3<f64>, angle: f64) -> Vec3<f64> {
    x * angle.cos() + axis.cross(x) * angle.sin()
}

struct Pose {
    torus: Surface<f64>,
    partner: Surface<f64>,
    what: String,
}

/// **A pose whose spine distance has a critical value `off` from a
/// level**, before its numbers round. At a drawn core point the offset to
/// the partner's spine is laid square to both spines, which makes it
/// critical, and the partner's radius (the torus's own, against a cone) is
/// set `off` from the level it would be tangent at. `None` where the drawn
/// sizes leave no radius.
fn pose(g: &mut fuzz::Rng, kind: usize, far: f64, off: f64) -> Option<Pose> {
    let tol = Tol::witness();
    let big = g.log_uniform(0.1, 30.0);
    let r = big * g.log_uniform(0.02, 0.6);
    let axis = unit_vector(g);
    let u_ref = square_to(g, axis);
    let center = Point3::new(0.0, 0.0, 0.0) + unit_vector(g) * far;
    let near = g.range(0.0, TAU);
    let v = axis.cross(u_ref);
    let radial = u_ref * near.cos() + v * near.sin();
    let tangent = v * near.cos() - u_ref * near.sin();
    let q = center + radial * big;
    let offset = turned(radial, tangent, g.range(0.0, TAU));
    // A partner nearly along the core's tangent, as often as any other.
    let tilt = if g.unit() < 0.5 {
        g.log_uniform(1e-7, 0.1)
    } else {
        g.range(0.1, 1.5)
    };
    let along = turned(tangent, offset, if g.unit() < 0.5 { tilt } else { -tilt });
    // The offset's length: as a tube on a tube leaves it, or any.
    let d = if g.unit() < 0.5 {
        r * g.log_uniform(1e-4, 1.0)
    } else {
        big * g.log_uniform(0.02, 1.5)
    };
    let foot = q + offset * d;
    let level = d + off;
    let ring = |big: f64, r: f64| geom::RingTorus::fixture(big, r, tol);
    let seat = |g: &mut fuzz::Rng, o, a| geom::Frame::new(o, a, square_to(g, a));
    // The partner's radius that puts one level there.
    let outer = |g: &mut fuzz::Rng| [level - r, r - level, r + level][g.below(3)];
    let (minor, partner) = match kind {
        0 => {
            let rc = outer(g);
            if rc < 1e-3 * big {
                return None;
            }
            let o = foot + along * g.range(-1.0, 1.0) * big;
            let partner = Surface::Cylinder {
                frame: seat(g, o, along),
                radius: geom::Radius::fixture(rc, tol),
            };
            (r, partner)
        }
        1 => {
            let rc = outer(g);
            let big2 = big * g.log_uniform(0.2, 5.0);
            if rc < 1e-3 * big || rc > 0.9 * big2 {
                return None;
            }
            let inward = turned(offset, along, g.range(0.0, TAU));
            let partner = Surface::Torus {
                frame: seat(g, foot + inward * big2, inward.cross(along)),
                ring: ring(big2, rc),
            };
            (r, partner)
        }
        _ => {
            if level < 1e-3 * big || level > 0.9 * big {
                return None;
            }
            let half_angle = g.range(0.15, 1.4);
            let (s, c) = half_angle.sin_cos();
            let slant = big * g.log_uniform(0.05, 3.0);
            // The offset is the cone's normal at the foot, out of either
            // side of the wall.
            let out = if g.unit() < 0.5 { offset } else { -offset };
            let partner = Surface::Cone(geom::Cone::at_apex(
                seat(g, foot - along * slant, along * c - out * s),
                geom::ConeSlope::fixture_half_angle(half_angle),
            ));
            (level, partner)
        }
    };
    let torus = Surface::Torus {
        frame: geom::Frame::new(center, axis, u_ref),
        ring: ring(big, minor),
    };
    let what = format!("kind {kind}, {far} m out, tilt {tilt:e}: {torus:?}, {partner:?}");
    Some(Pose {
        torus,
        partner,
        what,
    })
}

/// `Some(true)` tangent, `Some(false)` transverse, `None` undecided or
/// not a sweep's to read.
fn read(pose: &Pose, band: Band) -> Option<Option<bool>> {
    let of = |gap: TorusGap<f64>| Some(Some(matches!(gap, TorusGap::Tangent { .. })));
    let refused = |e: TorusPoseRefusal| match e {
        TorusPoseRefusal::Undecided {
            question: TorusQuestion::Gap,
            ..
        }
        | TorusPoseRefusal::Spent(_) => Some(None),
        // Refused before the gap is asked.
        _ => None,
    };
    let (t, p) = (&pose.torus, &pose.partner);
    match p {
        Surface::Cylinder { .. } => CylinderTorusPose::decide(p, t, band)
            .unwrap()
            .map_or_else(refused, |x| of(x.gap())),
        Surface::Torus { .. } => TorusTorusPose::decide(t, p, band)
            .unwrap()
            .map_or_else(refused, |x| of(x.gap())),
        _ => ConeTorusPose::decide(p, t, band).unwrap().map_or_else(
            |e| match e {
                ConeTorusRefusal::Spent(_) => Some(None),
                ConeTorusRefusal::Undecided { diag, .. }
                    if diag
                        .predicate
                        .and_then(<ConeTorusRead as geom_core::Decision>::of)
                        .is_some_and(|read| {
                            matches!(
                                read,
                                ConeTorusRead::Gap
                                    | ConeTorusRead::GapClear
                                    | ConeTorusRead::GapSmooth
                                    | ConeTorusRead::GapFloor
                                    | ConeTorusRead::GapStraddle
                            )
                        }) =>
                {
                    Some(None)
                }
                _ => None,
            },
            |x| match x.stance() {
                KtStance::Apart(gap) => of(gap),
                _ => None,
            },
        ),
    }
}

/// **No pose is decided on a side its true gap contradicts, and none is
/// left undecided clear of the ambiguity band.** A tangent reading's gap is
/// within the zero band, and a transverse one's past the band's outer edge,
/// each to the rounding of the pose's own size ([`rounding`]). A gap
/// [`DECIDED_PAST`] either edge is decided.
///
/// Mutants: a line's bound on the third derivative dropped, and a circle's
/// or a cone's far foot not swept (each a wrong side).
#[test]
fn no_pose_beside_a_tangency_reads_a_side_its_gap_contradicts() {
    let mut g = fuzz::start("torus_gap_near_tangent");
    let mut tally = [[0usize; 3]; 3];
    for k in 0..fuzz::scaled(90) {
        let kind = k % 3;
        let eps = [1e-6, 1e-9, 1e-12][(k / 3) % 3];
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        let far = if g.unit() < 0.5 { 0.0 } else { 100.0 };
        let off = g.log_uniform(1e-2 * band.zero(), 30.0 * band.escalate())
            * if g.unit() < 0.5 { 1.0 } else { -1.0 };
        let Some(pose) = pose(&mut g, kind, far, off) else {
            continue;
        };
        let Some(got) = read(&pose, band) else {
            continue;
        };
        let gap = Truth::of(&pose.torus, &pose.partner).gap();
        let lost = rounding(&pose.torus, &pose.partner);
        let said = || {
            format!(
                "pose {k} at ε {eps:e}, laid {off:e} off, its true gap {gap:e}, read {got:?}: {}; {}",
                pose.what,
                fuzz::replay()
            )
        };
        match got {
            Some(true) => assert!(gap <= band.zero() + lost, "{}", said()),
            Some(false) => assert!(gap >= band.escalate() - lost, "{}", said()),
            None => {
                assert!(gap < DECIDED_PAST * band.escalate(), "{}", said());
                assert!(gap > band.zero() / DECIDED_PAST, "{}", said());
            }
        }
        tally[kind][match got {
            Some(true) => 0,
            Some(false) => 1,
            None => 2,
        }] += 1;
    }
    println!("[beside a tangency] tangent, transverse, undecided, by kind: {tally:?}");
}

/// **A gap on the band's outer edge refuses with a type**, and so do the
/// poses an ulp of the minor radius either side, or they read transverse: a
/// cone whose axis the core passes within a cell of, so the least gap alone
/// clears it. The number that does not clear is the number the refusal
/// reads (`Sweep::refusal`).
#[test]
fn a_gap_on_the_bands_outer_edge_refuses_with_a_type() {
    let tol = Tol::witness();
    let band = Band::linear_at(tol, 1e-9).unwrap();
    let axis = Vec3::new(0.8138934148296133, -0.4961363650076479, 0.3023676844737036);
    let partner = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(-34.576807309761094, -2.644545764057532, -12.78611031458336),
            axis,
            axis.orthonormal_basis().0,
        ),
        geom::ConeSlope::fixture_half_angle(0.5933400026550779),
    ));
    let at = |minor: f64| Pose {
        torus: Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.3962673876893218, -0.8829211414473948, -0.2518380738472842),
                Vec3::new(
                    -0.7711867435519656,
                    -0.17122924779263476,
                    -0.6131488818142649,
                ),
            ),
            ring: geom::RingTorus::fixture(27.874120597082527, minor, tol),
        },
        partner: partner.clone(),
        what: format!("minor radius {minor:?}"),
    };
    let edge = 6.655398391865312_f64;
    let read: Vec<_> = (-12..=12)
        .map(|k| {
            let pose = at(f64::from_bits(edge.to_bits().strict_add_signed(k)));
            let got = read(&pose, band).expect("a sweep's to read");
            assert_ne!(got, Some(true), "{}", pose.what);
            got
        })
        .collect();
    assert_eq!(read[0], None, "inside the edge it is undecided");
    assert_eq!(read[24], Some(false), "past the edge it is decided");
}

/// **A reading past an edge of the band is past it by rounding alone**: two
/// torus pairs at ε 1e-12, each within an `f64` of a radius of where its
/// verdict changes, read `0.97` and `0.82` ulps of its size on the wrong
/// side of the outer edge and of the zero one, the most seen. Any verdict
/// passes but one further past an edge than [`rounding`] allows. The true
/// gaps are held to those read at 60 and at 160 digits; the second pair's
/// cores follow each other, with three critical points in `0.008` rad.
#[test]
fn two_pairs_on_an_edge_of_the_band_read_within_the_rounding() {
    let tol = Tol::witness();
    let band = Band::linear_at(tol, 1e-12).unwrap();
    let torus = |origin, axis: Vec3<f64>, u_ref, big, minor| Surface::Torus {
        frame: geom::Frame::new(origin, axis, u_ref),
        ring: geom::RingTorus::fixture(big, minor, tol),
    };
    let about = |origin, axis: Vec3<f64>, big, minor| {
        torus(origin, axis, axis.orthonormal_basis().0, big, minor)
    };
    let outer = (
        torus(
            Point3::new(-74.14892777640095, 25.044952620545473, -62.24698272080912),
            Vec3::new(
                0.9834600812667766,
                0.005990230155765511,
                -0.18102592548424182,
            ),
            Vec3::new(
                -0.09106617324107649,
                0.8802942010119221,
                -0.4656061337181975,
            ),
            1.7281737269203932,
            0.0004612433878999233,
        ),
        about(
            Point3::new(-76.56948494250346, 25.55649378001066, -63.23167811125037),
            Vec3::new(
                -0.7162087782973774,
                -0.20166514577843014,
                0.6681138786673603,
            ),
            3.9076293627251255,
            5.1615810951224175e-05,
        ),
        9.998_206_897_059_19,
    );
    let zero = (
        torus(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(
                -0.9185120950160602,
                0.31719021986577944,
                -0.23606332991531453,
            ),
            Vec3::new(-0.3562244582208425, -0.40476912135045273, 0.842179371491875),
            9.03860810011108,
            0.09560609108300522,
        ),
        about(
            Point3::new(-39.186131781370804, -1.838706274328361, 8.023911479514684),
            Vec3::new(
                0.028675998333133543,
                0.6448151996407393,
                -0.7638003963286952,
            ),
            35.90237231812872,
            0.0951713881110233,
        ),
        1.015_550_131_269_525,
    );
    for (torus, partner, want) in [outer, zero] {
        let gap = Truth::of(&torus, &partner).gap();
        let lost = rounding(&torus, &partner);
        let pose = Pose {
            torus,
            partner,
            what: format!("{want} ε from tangency"),
        };
        assert!((gap - want * 1e-12).abs() < lost, "{}: {gap:e}", pose.what);
        match read(&pose, band).expect("a sweep's to read") {
            Some(true) => assert!(gap <= band.zero() + lost, "{}", pose.what),
            Some(false) => assert!(gap >= band.escalate() - lost, "{}", pose.what),
            None => {}
        }
    }
}

/// **The reference finds two critical points half a hundredth of a radian
/// apart**: a cone whose axis the core passes near, where the slope turns
/// twice within `0.003` rad. One of the two stands `10⁻¹²` from tangency and
/// the next nearest value `3.5·10⁻⁶`; the reference that misses the pair
/// reads the second. The true gap is that read at 60 digits.
#[test]
fn the_reference_finds_a_critical_value_beside_another() {
    let tol = Tol::witness();
    let axis = Vec3::new(
        0.6380286439283074,
        -0.17122222084730718,
        -0.7507345740107626,
    );
    let torus = Surface::Torus {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(
                -0.2627494568256293,
                0.15623049212825696,
                -0.9521316906117553,
            ),
            Vec3::new(-0.8896641922231481, -0.42116404227657805, 0.176404292944322),
        ),
        ring: geom::RingTorus::fixture(2.138432417468996, 0.7627856009559921, tol),
    };
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(-0.3108530493752435, 2.289840117478417, 1.2613337522794095),
            axis,
            axis.orthonormal_basis().0,
        ),
        geom::ConeSlope::fixture_half_angle(0.548326578657956),
    ));
    let gap = Truth::of(&torus, &cone).gap();
    assert!(
        (gap - 1.00012e-12).abs() < rounding(&torus, &cone),
        "{gap:e}"
    );
}

/// **A gap of twenty zeros of the band is decided, whatever the partner.**
/// Each partner is laid twenty ε from tangency, on both sides of it, as the
/// search lays its own, and a pose whose true gap comes out twice the
/// band's outer edge or more reads transverse.
#[test]
fn a_gap_of_twenty_zeros_reads_transverse_for_each_partner() {
    let mut g = fuzz::start("torus_gap_near_tangent::twenty_zeros");
    let mut read_clear = [0usize; 3];
    for k in 0..fuzz::scaled(54) {
        let (kind, eps) = (k % 3, [1e-6, 1e-9, 1e-12][(k / 3) % 3]);
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        let far = if g.unit() < 0.5 { 0.0 } else { 100.0 };
        let off = if g.unit() < 0.5 { 20.0 } else { -20.0 } * eps;
        // Past twice the edge by more than the laying rounds.
        let Some(pose) = pose(&mut g, kind, far, 1.02 * off) else {
            continue;
        };
        let gap = Truth::of(&pose.torus, &pose.partner).gap();
        if gap < 20.0 * eps {
            continue;
        }
        let Some(got) = read(&pose, band) else {
            continue;
        };
        assert_eq!(
            got,
            Some(false),
            "pose {k} at ε {eps:e}, its true gap {gap:e}: {}; {}",
            pose.what,
            fuzz::replay()
        );
        read_clear[kind] += 1;
    }
    println!("[twenty zeros] read transverse, by kind: {read_clear:?}");
    assert!(
        read_clear.iter().all(|&n| n > 0),
        "a partner kind was never read: {read_clear:?}"
    );
}

/// `(R, r, e, z₀, r_c)`: a cylinder of radius `r_c` along the tangent of a
/// torus's core `(R, r)`, its axis `e` out along the radius square to it
/// and `z₀` up the torus's axis. The square-wall search's own draws at ε
/// 1e-12, of nearly equal tubes, whose true gaps are 164 ε to 5,464 ε.
const PIPES: [[f64; 5]; 21] = [
    [
        2.211058760076054,
        1.9096486023116124,
        -2.2110587600731093,
        -2.500294092654153e-14,
        1.9096486029702835,
    ],
    [
        10.539039827718321,
        1.9271933537075072,
        10.539039827794731,
        8.459142150685245e-11,
        1.9271933504182446,
    ],
    [
        21.801762271944813,
        20.2102234795306,
        -21.801762271946707,
        -7.43513550679599e-12,
        20.210223477764085,
    ],
    [
        10.031627717976722,
        8.203039922198604,
        -10.03162771797068,
        5.984821959434118e-12,
        8.203039925144983,
    ],
    [
        35.89413996606456,
        18.87873063463546,
        35.89413996593998,
        -9.80420559677639e-11,
        18.878730634133785,
    ],
    [
        4.637347047154025,
        2.3596463425345844,
        4.637347046918878,
        2.458877987512386e-10,
        2.3596463413519726,
    ],
    [
        14.237962941370878,
        12.199786972106002,
        14.237962941393686,
        -2.6465469594680245e-11,
        12.199786967790583,
    ],
    [
        0.80151473419597,
        0.4693978056222822,
        0.8015147341967298,
        1.0793528230993529e-12,
        0.4693978053098008,
    ],
    [
        91.5636001440689,
        64.08456894788551,
        91.56360014284311,
        -1.9045913330291952e-09,
        64.08456895561393,
    ],
    [
        9.712721697270515,
        2.7136143402741104,
        -9.712721697265803,
        4.040694616770613e-12,
        2.7136143380901543,
    ],
    [
        19.899228738770972,
        10.752229994316007,
        -19.899228738769793,
        -2.314948716289485e-11,
        10.752229993721778,
    ],
    [
        27.42098148315183,
        24.992587413651663,
        27.420981483171257,
        -5.2765497704467314e-12,
        24.992587413892537,
    ],
    [
        1.2084940877945323,
        0.3367604594362222,
        -1.2084940875004524,
        -1.8533552823980592e-10,
        0.33676045891995565,
    ],
    [
        96.90126598991414,
        50.27217225808024,
        96.90126599013563,
        2.793133001509167e-10,
        50.27217225808024,
    ],
    [
        0.7641822379364772,
        0.724511195355914,
        -0.7641822379689366,
        4.359819325840974e-12,
        0.724511195017665,
    ],
    [
        17.567435450155273,
        14.967113873219432,
        17.56743544964788,
        9.433927781709485e-10,
        14.967113871098723,
    ],
    [
        35.274281813905176,
        32.49553272973495,
        35.27428181429764,
        9.323501265900507e-10,
        32.49553272341134,
    ],
    [
        24.519847318207702,
        7.955398559437205,
        -24.519847334237415,
        2.0712776472060352e-08,
        7.9553985872538915,
    ],
    [
        12.90189472949562,
        11.65334436881214,
        -12.901894730495744,
        -1.792610384721183e-09,
        11.653344362963372,
    ],
    [
        1.2614369537875167,
        0.7476113439424368,
        1.2614369538210537,
        -7.472213449010576e-11,
        0.7476113441882664,
    ],
    [
        4.582556450142988,
        4.199711301298093,
        4.582556450143356,
        5.764823703114694e-13,
        4.199711301837694,
    ],
];

/// **Every recorded pipe laid along the core's tangent reads transverse at
/// ε 1e-12**, in three placements of the torus's seam and axis and as far
/// as 100 m from the world origin.
#[test]
fn the_recorded_pipes_along_the_tangent_read_transverse() {
    let eps = 1e-12;
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    let mut wrong = Vec::new();
    for shift in [0.0, 100.0] {
        for (seat, axis, u_ref, along) in [
            (0, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], None),
            (1, [0.0, 0.0, 1.0], [0.51, 0.86, 0.0], Some([0.0, 1.0, 0.0])),
            (2, [0.3, -0.5, 0.7], [0.2, 0.9, 0.1], None),
        ] {
            let [axis, u_ref] = [axis, u_ref].map(|x: [f64; 3]| Vec3::new(x[0], x[1], x[2]));
            let axis = axis.normalize();
            let seam = (u_ref - axis * u_ref.dot(axis)).normalize();
            let along = along.map_or(axis.cross(seam), |x: [f64; 3]| Vec3::new(x[0], x[1], x[2]));
            let out = along.cross(axis);
            let o = Point3::new(shift, -shift, shift);
            for (i, &[big, r, e, z, rc]) in PIPES.iter().enumerate() {
                let torus = Surface::Torus {
                    frame: geom::Frame::new(o, axis, seam),
                    ring: geom::RingTorus::fixture(big, r, Tol::witness()),
                };
                let partner = Surface::Cylinder {
                    frame: geom::Frame::new(o + out * e + axis * z, along, out),
                    radius: geom::Radius::fixture(rc, Tol::witness()),
                };
                let gap = Truth::of(&torus, &partner).gap();
                assert!(gap > 100.0 * eps, "pipe {i}: its true gap {gap:e}");
                let pose = Pose {
                    torus,
                    partner,
                    what: String::new(),
                };
                let got = read(&pose, band);
                if got != Some(Some(false)) {
                    wrong.push(format!(
                        "pipe {i}, seat {seat}, {shift} m out, gap {gap:e}: {got:?}"
                    ));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} of 126 not read transverse:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A pose whose core passes `k` from the partner's axis** at its angle
/// `near`, a circle's or a cone's, and whose level stands `off` from the
/// spine distance there: beside the axis the foot turns about it, by half a
/// turn in some `k/R` of the core. Whether the distance has a critical
/// value there depends on how the core leans on the axis, and the draw
/// leaves that open.
fn pose_by_the_axis(g: &mut fuzz::Rng, cone: bool, k: f64, off: f64) -> Option<Pose> {
    let tol = Tol::witness();
    let big = g.log_uniform(0.1, 30.0);
    let axis = unit_vector(g);
    let u_ref = square_to(g, axis);
    let center = Point3::new(0.0, 0.0, 0.0);
    let near = g.range(0.0, TAU);
    let v = axis.cross(u_ref);
    let radial = u_ref * near.cos() + v * near.sin();
    let tangent = v * near.cos() - u_ref * near.sin();
    let partner_axis = unit_vector(g);
    let across = partner_axis.cross(tangent);
    if across.norm() < 0.1 {
        return None;
    }
    let up = big * g.range(0.2, 1.5) * if g.unit() < 0.5 { 1.0 } else { -1.0 };
    let o = center + radial * big + across.normalize() * (k * big) - partner_axis * up;
    let frame = geom::Frame::new(o, partner_axis, square_to(g, partner_axis));
    let ring = |big: f64, r: f64| geom::RingTorus::fixture(big, r, tol);
    let (minor, partner) = if cone {
        let half_angle = g.range(0.15, 1.4);
        let half_angle_of = geom::ConeSlope::fixture_half_angle(half_angle);
        (
            up.abs() * half_angle.sin() + off,
            Surface::Cone(geom::Cone::at_apex(frame, half_angle_of)),
        )
    } else {
        let big2 = big * g.log_uniform(0.3, 3.0);
        let r = big * g.log_uniform(0.02, 0.9);
        let level = big2.hypot(up) + off;
        let rc = if level > r { level - r } else { r - level };
        if rc < 1e-3 * big || rc > 0.9 * big2 {
            return None;
        }
        (
            r,
            Surface::Torus {
                frame,
                ring: ring(big2, rc),
            },
        )
    };
    if minor < 1e-3 * big || minor > 0.95 * big {
        return None;
    }
    let torus = Surface::Torus {
        frame: geom::Frame::new(center, axis, u_ref),
        ring: ring(big, minor),
    };
    let what = format!("{k:e} from the axis: {torus:?}, {partner:?}");
    Some(Pose {
        torus,
        partner,
        what,
    })
}

/// How far past the band's outer edge a pose beside the axis is decided:
/// within a few ε of the axis the foot has turned by a finite angle, which
/// the bound on the lean takes at its most. The most seen undecided is
/// `1.15`, over some 12,500 poses (2026-12-23).
const BY_THE_AXIS: f64 = 1.5;

/// **A core that passes by the partner's axis reads no side its gap
/// contradicts, and is decided clear of the band.** Half the poses are set
/// back on a level of a true critical value, and half are left at the
/// distance the core passes at, critical or not.
///
/// Mutants: the bound that holds whatever the foot's azimuth
/// (`Round::free`) dropped from a cell's lean, and `ρ` read past the band
/// where the slope's bound only divides by it, each of which leaves a pose
/// clear of tangency undecided.
#[test]
fn a_core_by_the_partners_axis_reads_no_side_its_gap_contradicts() {
    let mut g = fuzz::start("torus_gap_near_tangent::by_the_axis");
    let mut tally = [[0usize; 3]; 2];
    for k in 0..fuzz::scaled(80) {
        let cone = k % 2 == 1;
        let eps = [1e-6, 1e-9, 1e-12][(k / 2) % 3];
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        let off = g.log_uniform(1e-2 * band.zero(), 30.0 * band.escalate())
            * if g.unit() < 0.5 { 1.0 } else { -1.0 };
        let by = g.log_uniform(1e-10, 1e-2);
        let Some(mut pose) = pose_by_the_axis(&mut g, cone, by, off) else {
            continue;
        };
        let gap_of = |p: &Pose| Truth::of(&p.torus, &p.partner).gap();
        if g.unit() < 0.5 {
            let slipped = gap_of(&pose);
            let Some(back) = [slipped, -slipped]
                .into_iter()
                .filter_map(|by| relevelled(&pose, by))
                .min_by(|a, b| gap_of(a).total_cmp(&gap_of(b)))
                .and_then(|p| relevelled(&p, off))
            else {
                continue;
            };
            pose = back;
        }
        let Some(got) = read(&pose, band) else {
            continue;
        };
        let (gap, lost) = (gap_of(&pose), rounding(&pose.torus, &pose.partner));
        let said = || {
            format!(
                "pose {k} at ε {eps:e}, {by:e} from the axis, its true gap {gap:e}, read \
                 {got:?}: {}; {}",
                pose.what,
                fuzz::replay()
            )
        };
        match got {
            Some(true) => assert!(gap <= band.zero() + lost, "{}", said()),
            Some(false) => assert!(gap >= band.escalate() - lost, "{}", said()),
            None => assert!(gap < BY_THE_AXIS * band.escalate(), "{}", said()),
        }
        tally[usize::from(cone)][match got {
            Some(true) => 0,
            Some(false) => 1,
            None => 2,
        }] += 1;
    }
    println!("[by the partner's axis] tangent, transverse, undecided, by kind: {tally:?}");
}

// ---------------------------------------------------------------------
// Far from the world origin
// ---------------------------------------------------------------------

/// `s` with its origin at `to(origin)`.
fn reseated(s: &Surface<f64>, to: impl Fn(Point3<f64>) -> Point3<f64>) -> Surface<f64> {
    let mut s = s.clone();
    match &mut s {
        Surface::Torus { frame, .. } | Surface::Cylinder { frame, .. } => {
            *frame = frame.with_origin(to(frame.origin()));
        }
        Surface::Cone(cone) => {
            let frame = cone.held_frame_mut();
            *frame = frame.with_origin(to(frame.origin()));
        }
        _ => unreachable!("a torus, a cylinder or a cone"),
    }
    s
}

/// The pose with one offset longer by `by`: the partner's own, or the
/// torus's against a cone. `None` where that leaves no ring torus.
fn relevelled(pose: &Pose, by: f64) -> Option<Pose> {
    let tol = Tol::witness();
    let (mut torus, mut partner) = (pose.torus.clone(), pose.partner.clone());
    let grow = |s: &mut Surface<f64>| match s {
        Surface::Cylinder { radius, .. } => {
            let r = radius.get() + by;
            (r > 1e-3).then(|| *radius = geom::Radius::fixture(r, tol))
        }
        Surface::Torus { ring, .. } => {
            let (big, r) = (ring.major_radius(), ring.minor_radius() + by);
            (r > 1e-3 && r < 0.95 * big).then(|| *ring = geom::RingTorus::fixture(big, r, tol))
        }
        _ => unreachable!("a cylinder or a torus"),
    };
    if matches!(partner, Surface::Cone(_)) {
        grow(&mut torus)?;
    } else {
        grow(&mut partner)?;
    }
    let what = format!("{torus:?}, {partner:?}");
    Some(Pose {
        torus,
        partner,
        what,
    })
}

/// **A pose reads alike a thousand kilometres from the world origin.** At ε
/// 1e-12, where a coordinate there holds `2.3e-10` m: each pose's origins
/// are laid on that grid, so the move changes no difference between them
/// and the two poses are one shape. Its offset is then set a drawn number
/// of ε from tangent. The two readings are the same, and neither
/// contradicts the true gap. Mutant: the pose read where it stands
/// (`about_the_anchor` dropped), which reads the moved pose apart.
#[test]
fn a_pose_reads_alike_a_thousand_kilometres_out() {
    let mut g = fuzz::start("torus_gap_near_tangent::far_out");
    let eps = 1e-12;
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    let grid = 2f64.powi(32);
    let snap = |p: Point3<f64>| {
        let on = |x: f64| (x * grid).round() / grid;
        Point3::new(on(p.x), on(p.y), on(p.z))
    };
    let out = Vec3::new(1_048_576.0, -524_288.0, 262_144.0);
    let mut tally = [[0usize; 3]; 3];
    for k in 0..fuzz::scaled(90) {
        let kind = k % 3;
        let Some(mut laid) = pose(&mut g, kind, 0.0, 0.0) else {
            continue;
        };
        laid.torus = reseated(&laid.torus, snap);
        laid.partner = reseated(&laid.partner, snap);
        // The snap moved the pose off its level: back to it, by whichever
        // sign returns it, and then the drawn distance off.
        let gap_of = |p: &Pose| Truth::of(&p.torus, &p.partner).gap();
        let slipped = gap_of(&laid);
        let Some(near) = [slipped, -slipped]
            .into_iter()
            .filter_map(|by| relevelled(&laid, by))
            .min_by(|a, b| gap_of(a).total_cmp(&gap_of(b)))
        else {
            continue;
        };
        let off = [0.0, 0.5, 5.0, 20.0, 1000.0][(k / 3) % 5] * eps;
        let Some(near) = relevelled(&near, off) else {
            continue;
        };
        let away = Pose {
            torus: reseated(&near.torus, |p| p + out),
            partner: reseated(&near.partner, |p| p + out),
            what: String::new(),
        };
        let (Some(here), Some(there)) = (read(&near, band), read(&away, band)) else {
            continue;
        };
        let (gap, lost) = (gap_of(&near), rounding(&near.torus, &near.partner));
        let said = || {
            format!(
                "pose {k}, its true gap {gap:e}: {}; {}",
                near.what,
                fuzz::replay()
            )
        };
        assert_eq!(here, there, "read apart: {}", said());
        match here {
            Some(true) => assert!(gap <= band.zero() + lost, "{}", said()),
            Some(false) => assert!(gap >= band.escalate() - lost, "{}", said()),
            None => assert!(gap < DECIDED_PAST * band.escalate(), "{}", said()),
        }
        tally[kind][match here {
            Some(true) => 0,
            Some(false) => 1,
            None => 2,
        }] += 1;
    }
    println!("[a thousand kilometres out] tangent, transverse, undecided, by kind: {tally:?}");
    assert!(
        tally.iter().all(|row| row[0] > 0 && row[1] > 0),
        "a partner kind was never read on each side: {tally:?}"
    );
}

// ---------------------------------------------------------------------
// The other scalars
// ---------------------------------------------------------------------

/// `s` at the scalar `T`, each number through `lift`.
fn at<T: geom_brep::ScalarLanes>(s: &Surface<f64>, lift: &impl Fn(f64) -> T) -> Surface<T> {
    let tol = Tol::witness();
    let seat = |f: &geom::Frame<f64>| {
        let v = |x: Vec3<f64>| Vec3::new(lift(x.x), lift(x.y), lift(x.z));
        let o = f.origin();
        geom::Frame::new(
            Point3::new(lift(o.x), lift(o.y), lift(o.z)),
            v(f.axis()),
            v(f.u_ref()),
        )
    };
    match s {
        Surface::Torus { frame, ring } => Surface::Torus {
            frame: seat(frame),
            ring: geom::RingTorus::fixture(
                lift(ring.major_radius()),
                lift(ring.minor_radius()),
                tol,
            ),
        },
        Surface::Cylinder { frame, radius } => Surface::Cylinder {
            frame: seat(frame),
            radius: geom::Radius::fixture(lift(radius.get()), tol),
        },
        Surface::Cone(cone) => Surface::Cone(geom::Cone::at_apex(
            seat(&cone.apex_frame()),
            geom::ConeSlope::fixture(lift(cone.slope().get())),
        )),
        _ => unreachable!("a torus, a cylinder or a cone"),
    }
}

/// `Some(true)` tangent, `Some(false)` transverse, `None` for any refusal.
fn read_at<T: geom_brep::ScalarLanes>(
    pose: &Pose,
    band: Band,
    lift: impl Fn(f64) -> T,
) -> Option<bool> {
    let (t, p) = (at(&pose.torus, &lift), at(&pose.partner, &lift));
    let of = |gap: TorusGap<T>| matches!(gap, TorusGap::Tangent { .. });
    match p {
        Surface::Cylinder { .. } => CylinderTorusPose::decide(&p, &t, band)?
            .ok()
            .map(|x| of(x.gap())),
        Surface::Torus { .. } => TorusTorusPose::decide(&t, &p, band)?
            .ok()
            .map(|x| of(x.gap())),
        _ => match ConeTorusPose::decide(&p, &t, band)?.ok()?.stance() {
            KtStance::Apart(gap) => Some(of(gap)),
            _ => None,
        },
    }
}

/// **No other scalar reads the opposite side.** Each pose beside a
/// tangency, read over its own point (a dual, a box of no width, a symbol,
/// a dual over the box, and a probe where that feature is on) and over a box about every number it stores: a
/// definite answer is never the other side from the pose's true gap, and
/// `f64`'s own is the dual's.
#[test]
fn no_other_scalar_reads_the_side_the_gap_contradicts() {
    use geom_core::{Dual, Interval, Sym};
    let mut g = fuzz::start("torus_gap_near_tangent::scalars");
    let mut definite = std::collections::BTreeMap::<&str, [usize; 2]>::new();
    for k in 0..fuzz::scaled(36) {
        let kind = k % 3;
        let eps = [1e-6, 1e-9, 1e-12][(k / 3) % 3];
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        let off = [0.0, 0.5, 5.0, 15.0, 100.0, 1e4][g.below(6)] * eps;
        let Some(pose) = pose(&mut g, kind, 0.0, off) else {
            continue;
        };
        let gap = Truth::of(&pose.torus, &pose.partner).gap();
        let lost = rounding(&pose.torus, &pose.partner);
        let point = |x: f64| Interval::from_bounds(x, x);
        let wide = |x: f64| Interval::from_bounds(x - 0.1 * eps, x + 0.1 * eps);
        let float = read_at(&pose, band, |x| x);
        let dual = read_at::<Dual<f64>>(&pose, band, Dual::variable);
        assert_eq!(float, dual, "a dual reads its value: {}", pose.what);
        for (name, got) in [
            ("f64", float),
            ("a dual", dual),
            ("a box of no width", read_at(&pose, band, point)),
            ("a symbol", read_at(&pose, band, |x| Sym::opaque(point(x)))),
            (
                "a dual over a box",
                read_at(&pose, band, |x| Dual::variable(point(x))),
            ),
            ("a box of 0.1 ε", read_at(&pose, band, wide)),
            #[cfg(feature = "probe")]
            ("a probe", read_at(&pose, band, geom_core::Probe)),
        ] {
            let counts = definite.entry(name).or_default();
            let Some(tangent) = got else { continue };
            counts[usize::from(tangent)] += 1;
            assert!(
                if tangent {
                    gap <= band.zero() + lost
                } else {
                    gap >= band.escalate() - lost
                },
                "pose {k} at ε {eps:e}, its true gap {gap:e}, over {name} reads tangent \
                 {tangent}: {}; {}",
                pose.what,
                fuzz::replay()
            );
        }
    }
    println!("[the other scalars] transverse, tangent: {definite:?}");
}
