//! **Every op of a spline operand ends in a typed refusal or a checked
//! body.** One face-kind roster serves every op
//! (`boolean::reduce::boolean_arm_exists`), so a loft or sweep body
//! reaches ∖ and ∩ wherever it reaches ∪. The doors are not the same
//! under each op: ∖ and ∩ classify the operands unreverted through
//! op-dependent tables (an on-sector's Eq. 15.3 lump,
//! `boolean::tables::eq15_3_lump`; the kept side of a coincident pair;
//! the subtrahend's flipped normals in the join's `stands_on`), and ∖
//! reverts its kept subtrahend pieces only after classification, so a
//! placement can stop at another door under ∖ or ∩ than under ∪ (a cap
//! shared with or stacked on the partner reaches the crossings path
//! under one op and the containment fallback under another). This census holds
//! what every op does owe, over the spline operands against a partner
//! of every kind, in both operand orders, so the day a lane starts
//! building a spline body its ∖ and ∩ are checked rather than carried
//! along unseen. Each run:
//!
//! - **refuses** typed, at whatever door, never a kernel invariant;
//! - **or builds**, and its body is held to the volume oracle — the
//!   closed form where the placement has one, and inclusion–exclusion
//!   always, every op that builds implying one shared `V(O ∩ B)` inside
//!   `[0, min(V(O), V(B))]` ([`crate::common::op_census`]) — and to a
//!   point sample against both operands, at every point `point_in_solid`
//!   decides in all three bodies.
//!
//! **What it cannot see.** A volume reads the same whatever `sense` a
//! closed spline shell's faces carry; a wrong `sense` on a built spline
//! face is the void row's below
//! (`a_subtracted_spline_void_carries_its_walls_reverted`) and the
//! at-rest gate's, whose sense check reads each spline wall's bit
//! against its loops' traversal in its chart
//! (`a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`).
//!
//! The operands: the loft prism (`V = 9`), the lofted cylinder
//! (`V = 2π`), the wavy loft (2 × 2 squares at `z = 0, 1, 2, 3` offset
//! `∓0.3` in x, `V = 12`: every section is a unit-area translate), and the
//! saddle block against its tangent half-space (`V = 8`,
//! `V(O ∩ B) = 1/2`). The partners: a brick, a cylinder rod, a ball, a
//! cone frustum and a ring torus, each wholly inside the operand and
//! across its wall; a lofted cylinder across the wall; a peg through the
//! top cap; a slab through every wall; and the reviewers' placements
//! (PR 6476) against the prism and the lofted cylinder — stacked on a
//! cap, around it sharing a cap plane, face to face with a wall, inside
//! on a cap or a wall, touching a wall along a ruling.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::cell::LazyCell;
use core::f64::consts::PI;
use geom_core::{Band, Interval, Point2, Point3, RigidMotion, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{
    ball_poled_z, cylinder_of_arcs_at, finished, loft_prism, lofted_cylinder, revolved_about_y,
    stacked_at,
};
use topo::{AtRestBody, BooleanResult, SolidContainment};

use crate::common::op_census::{
    COARSE, PARTS, Rows, Run, Stops, Unmeasured, assert_one_meet, at_1e_12, band, kernel_invariant,
    result_volume, runs, six_runs,
};

fn tol() -> Tol {
    Tol::witness()
}

fn moved(b: topo::Body<f64>, d: [f64; 3]) -> topo::Body<f64> {
    topo::transform_rigid(
        &b,
        &RigidMotion::translation(Vec3::new(d[0], d[1], d[2])).unwrap(),
    )
    .unwrap()
}

/// The wavy loft (module docs).
fn wavy() -> topo::Body<f64> {
    let a = 0.3;
    let sections: Vec<Vec<ProfileLoop<f64>>> = [-a, a, -a, a]
        .into_iter()
        .map(|dx| {
            vec![ProfileLoop::polygon(
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .into_iter()
                    .map(|(x, y)| Point2::new(dx + x, y)),
            )]
        })
        .collect();
    sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0, 3.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the wavy loft skins")
    .body
    .into_body()
}

/// The block `x, z ∈ [−1, 1]`, `−2 ≤ y ≤ x·z`, lofted along `z`.
fn saddle() -> topo::Body<f64> {
    let section = |s: f64| {
        let p = |x: f64, y: f64| (Point2::new(x, y), 0.0);
        vec![bulge_loop(vec![
            p(-1.0, -2.0),
            p(1.0, -2.0),
            p(1.0, s),
            p(-1.0, -s),
        ])]
    };
    sweep::loft_body(
        &[section(-1.0), section(1.0)],
        &stacked_at(&[-1.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the saddle block lofts")
    .body
    .into_body()
}

/// A frustum about `y`, radius `r0` at `y0` and `r1` at `y1`, and its
/// volume.
fn frustum(r0: f64, r1: f64, y0: f64, y1: f64) -> (topo::Body<f64>, f64) {
    let b = revolved_about_y(
        vec![
            (Point2::new(0.0, y0), 0.0),
            (Point2::new(r0, y0), 0.0),
            (Point2::new(r1, y1), 0.0),
            (Point2::new(0.0, y1), 0.0),
        ],
        sweep::Revolution::Full,
        tol(),
    );
    (b, PI * (y1 - y0) / 3.0 * (r0 * r0 + r0 * r1 + r1 * r1))
}

/// A ring torus about `y`, major radius `big`, minor `r`, and its volume.
fn torus(big: f64, r: f64) -> (topo::Body<f64>, f64) {
    let b = revolved_about_y(
        vec![
            (Point2::new(big - r, 0.0), 1.0),
            (Point2::new(big + r, 0.0), 1.0),
        ],
        sweep::Revolution::Full,
        tol(),
    );
    (b, 2.0 * PI * PI * big * r * r)
}

fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> (topo::Body<f64>, f64) {
    (
        topo::test_support::brick_with_fresh_keys::<f64>(x, y, z, tol()),
        (x.1 - x.0) * (y.1 - y.0) * (z.1 - z.0),
    )
}

/// 400 points of the box `lo..hi`, a fixed xorshift sequence.
fn samples(lo: Point3<f64>, hi: Point3<f64>) -> Vec<Point3<f64>> {
    let mut s = 0x2545_f491_4f6c_dd1d_u64;
    let mut r = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f64 / (1_u64 << 53) as f64
    };
    (0..400)
        .map(|_| {
            Point3::new(
                lo.x + (hi.x - lo.x) * r(),
                lo.y + (hi.y - lo.y) * r(),
                lo.z + (hi.z - lo.z) * r(),
            )
        })
        .collect()
}

/// `q` strictly in (`Some(true)`) or out of `b`; `None` on the boundary
/// or where the door does not decide.
fn inside(b: &topo::Body<f64>, q: Point3<f64>) -> Option<bool> {
    let band = Band::linear(tol()).unwrap();
    match topo::point_in_solid(b, q, band, tol()) {
        Ok(SolidContainment::In) => Some(true),
        Ok(SolidContainment::Out) => Some(false),
        _ => None,
    }
}

/// The two operands' vertex box, padded.
fn sample_box(bodies: [&topo::Body<f64>; 2]) -> (Point3<f64>, Point3<f64>) {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for b in bodies {
        for (_, v) in b.vertices() {
            let p = b.get_point(v.point).unwrap();
            for (k, c) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[k] = lo[k].min(c);
                hi[k] = hi[k].max(c);
            }
        }
    }
    let pad = 0.3;
    (
        Point3::new(lo[0] - pad, lo[1] - pad, lo[2] - pad),
        Point3::new(hi[0] + pad, hi[1] + pad, hi[2] + pad),
    )
}

/// One case: spline operand `o` of closed-form volume `vo`, partner `b`
/// of `vb`, `meet` the closed-form `V(O ∩ B)` where there is one, run
/// through the ops `rows` runs of it ([`Rows::ops_of`]; none, where the
/// case is another row's). Returns the census lines.
#[allow(clippy::too_many_arguments)]
fn case(
    pins: &Unmeasured,
    rows: &Rows,
    name: &str,
    o: &AtRestBody<f64>,
    vo: f64,
    b: &AtRestBody<f64>,
    vb: f64,
    meet: Option<f64>,
) -> Vec<String> {
    let ops = rows.ops_of(name);
    if ops.is_empty() {
        return Vec::new();
    }
    pins.ran(name);
    let (lo, hi) = sample_box([o, b]);
    let pts = samples(lo, hi);
    let mut lines = Vec::new();
    let mut implied: Vec<(&str, f64, f64)> = Vec::new();
    for Run { op, keep, got, .. } in runs(name, o, b, ops) {
        let line = format!("{name} / {op}: ");
        match got {
            Err(e) => {
                assert!(
                    !kernel_invariant(&e),
                    "{line}a kernel invariant, not a refusal: {e:?}"
                );
                lines.push(format!("{line}refuses {e:?}"));
            }
            Ok(r) => {
                // `None` where the result is pinned as not measured to
                // its band at this row; its points are read all the same.
                let measured = result_volume(&format!("{line}the result"), &r, pins);
                if let Some((v, pad)) = measured {
                    let m = keep.meet(vo, vb, v);
                    if let Some(want) = meet {
                        topo::test_support::assert_volume_near(
                            &format!("{line}V(O ∩ B) against the closed form"),
                            m,
                            pad,
                            want,
                            band(want),
                        );
                    }
                    implied.push((op, m, pad));
                }
                let body = match &r {
                    BooleanResult::Empty => None,
                    BooleanResult::Body(bb) => Some(&bb.body),
                };
                let mut decided = 0;
                for &q in &pts {
                    let (Some(in_o), Some(in_b)) = (inside(o, q), inside(b, q)) else {
                        continue;
                    };
                    let have = match body {
                        None => Some(false),
                        Some(bb) => inside(bb, q),
                    };
                    if let Some(have) = have {
                        decided += 1;
                        assert_eq!(
                            have,
                            keep.holds(in_o, in_b),
                            "{line}the result at {q:?} against the operands"
                        );
                    }
                }
                lines.push(match measured {
                    Some((v, pad)) => {
                        format!("{line}builds V = {v} ± {pad:e}, {decided} points decided")
                    }
                    None => format!(
                        "{line}builds, not measured to its band at this ε, {decided} points decided"
                    ),
                });
            }
        }
    }
    assert_one_meet(name, &implied, vo, 0.0, vb);
    lines
}

type Box3 = ((f64, f64), (f64, f64), (f64, f64));

/// A spline operand: its name, the body, its volume, a point inside it
/// and a point on its wall.
type Operand<'a, 'b> = (
    &'a str,
    &'a Lazy<'b, AtRestBody<f64>>,
    f64,
    [f64; 3],
    [f64; 3],
);

/// A body built the first time a case this row runs reads it, so a row
/// of one case builds and checks that case's bodies alone.
type Lazy<'a, B> = LazyCell<B, Box<dyn FnOnce() -> B + 'a>>;

/// [`Lazy`] of `make`.
fn lazy<'a, B>(make: impl FnOnce() -> B + 'a) -> Lazy<'a, B> {
    LazyCell::new(Box::new(make))
}

/// A partner's body, built only for a case this row runs.
type Later<'a, B> = Box<dyn FnOnce() -> B + 'a>;

/// A partner: its name, its body, its volume, and `V(O ∩ B)` where it
/// lies inside the operand.
type Partner<'a> = (String, Later<'a, topo::Body<f64>>, f64, Option<f64>);

/// [`Later`] of `make`.
fn later<'a, B>(make: impl FnOnce() -> B + 'a) -> Later<'a, B> {
    Box::new(make)
}

/// **The results this census builds and cannot measure to its band**
/// ([`Unmeasured`]). At the 1e-6 row ε is the finest resolution the row
/// measures to, and a trimmed spline wall's bracket there is wider than
/// the band on these; each reads within its own bracket of its oracle.
/// The wavy loft's meet stops at its floor short of the resolution. The
/// lofted cylinder less the slab ends on a round that is within its band, and
/// is held to it ([`Stops::InBand`]).
const UNMEASURED: &[(&str, &[f64], Stops)] = &[
    (
        "lofted cylinder × a brick across the wall / B∪O",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a cylinder rod across the wall / O∪B",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a cylinder rod across the wall / B∪O",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a cylinder rod across the wall / O∖B",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a slab through every wall / O∪B",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a slab through every wall / B∪O",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a slab through every wall / O∖B",
        COARSE,
        Stops::InBand,
    ),
    (
        "lofted cylinder × a slab through every wall / O∩B",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a slab through every wall / B∩O",
        COARSE,
        Stops::Wide,
    ),
    (
        "lofted cylinder × a slab through every wall / B∖O",
        COARSE,
        Stops::Wide,
    ),
    // A pad left near ε by the cut edges' images
    // (`work/sect/a-long-spans-image-envelope-is-left-near-eps-so-a-volumes-pad-stands-there.md`).
    (
        "wavy loft × a cone frustum across the wall / O∩B",
        COARSE,
        Stops::Panics(AT_ITS_FLOOR),
    ),
    (
        "wavy loft × a cone frustum across the wall / B∩O",
        COARSE,
        Stops::Panics(AT_ITS_FLOOR),
    ),
    (
        "wavy loft × a cone frustum across the wall / B∖O",
        COARSE,
        Stops::Panics(AT_ITS_FLOOR),
    ),
    (
        "wavy loft × a slab through every wall / O∩B",
        COARSE,
        Stops::Panics(AT_ITS_FLOOR),
    ),
    (
        "wavy loft × a slab through every wall / B∩O",
        COARSE,
        Stops::Panics(AT_ITS_FLOOR),
    ),
    (
        "wavy loft × a slab through every wall / B∖O",
        COARSE,
        Stops::Wide,
    ),
];

/// What `topo::test_support::volume_at` says of a measure that stopped
/// at its floor short of the resolution.
const AT_ITS_FLOOR: &str = "the measurement did not meet its resolution: it stopped at `floor`";

/// The census's three dearest cases, each run as [`PARTS`] in rows of
/// their own: the lofted cylinder's results that keep its trimmed spline
/// wall, measured to the resolution, cost minutes each.
const DEAREST: [&str; 3] = [
    "lofted cylinder × a brick across the wall",
    "lofted cylinder × a cylinder rod across the wall",
    "lofted cylinder × a slab through every wall",
];

/// The cases that run one op per row at ε 1e-12 ([`at_1e_12`]), so
/// that the light row stays inside the nightly cap: [`DEAREST`], whose
/// ops at 1e-12 take one to two minutes each, two more of the lofted
/// cylinder's and the loft prism's that take twenty to thirty seconds
/// each, and the wavy loft's slab and brick, whose ops take about three
/// minutes and a minute and a half each, and which took 1400 s of the
/// light row's 1660 s between them
/// (`work/sectarms/the-lofted-cylinders-cut-booleans-take-minutes-each-at-eps-1e-12.md`).
const DEAR_AT_1E_12: [&str; 7] = [
    DEAREST[0],
    DEAREST[1],
    DEAREST[2],
    "loft prism × a slab through every wall",
    "lofted cylinder × a lofted cylinder across the wall",
    "wavy loft × a slab through every wall",
    "wavy loft × a brick across the wall",
];

/// Every op of every case of the loft prism, the wavy loft and the
/// saddle, and of the lofted cylinder's cases but [`DEAREST`] (at ε
/// 1e-12, but [`DEAR_AT_1E_12`]).
#[test]
fn every_op_of_a_spline_operand_refuses_typed_or_builds_right() {
    let except: &'static [&'static str] = if at_1e_12() { &DEAR_AT_1E_12 } else { &DEAREST };
    census(&Rows::Cases { whole: &[], except });
}

/// One row per part ([`PARTS`]) of each of [`DEAREST`], but at ε 1e-12,
/// where [`one_op_rows`] runs them.
macro_rules! dearest_rows {
    ($($module:ident => $case:expr;)*) => {$(
        mod $module {
            use super::{PARTS, Rows, at_1e_12, census};
            fn part(ops: &'static [&'static str]) {
                if !at_1e_12() {
                    census(&Rows::Part { case: $case, ops });
                }
            }
            #[test]
            fn o_union_b() {
                part(PARTS[0]);
            }
            #[test]
            fn b_union_o() {
                part(PARTS[1]);
            }
            #[test]
            fn o_less_b() {
                part(PARTS[2]);
            }
            #[test]
            fn b_meet_o_and_b_less_o() {
                part(PARTS[3]);
            }
        }
    )*};
}

crate::common::op_census::one_op_rows! {
    census;
    a_brick_across_the_lofted_cylinders_wall_at_1e_12 => super::DEAR_AT_1E_12[0];
    a_rod_across_the_lofted_cylinders_wall_at_1e_12 => super::DEAR_AT_1E_12[1];
    a_slab_through_the_lofted_cylinders_wall_at_1e_12 => super::DEAR_AT_1E_12[2];
    a_slab_through_the_loft_prisms_walls_at_1e_12 => super::DEAR_AT_1E_12[3];
    a_lofted_cylinder_across_the_lofted_cylinders_wall_at_1e_12 => super::DEAR_AT_1E_12[4];
    a_slab_through_the_wavy_lofts_walls_at_1e_12 => super::DEAR_AT_1E_12[5];
    a_brick_across_the_wavy_lofts_wall_at_1e_12 => super::DEAR_AT_1E_12[6];
}

dearest_rows! {
    a_brick_across_the_lofted_cylinders_wall => super::DEAREST[0];
    a_rod_across_the_lofted_cylinders_wall => super::DEAREST[1];
    a_slab_through_the_lofted_cylinders_wall => super::DEAREST[2];
}

/// The census's cases and ops that `rows` runs ([`Rows`]): each op of
/// each case refuses typed or builds a body that holds its oracle, and
/// the pins of those cases are all read.
fn census(rows: &Rows) {
    let pins = &Unmeasured::new(UNMEASURED);
    let t = tol();
    // Built on first read ([`Lazy`]): a row runs some of the cases.
    let prism = lazy(|| finished("the loft prism", loft_prism(t), t));
    let lcyl = lazy(|| finished("the lofted cylinder", lofted_cylinder(2.0, t), t));
    let wavy = lazy(|| finished("the wavy loft", wavy(), t));
    let saddle = lazy(|| finished("the saddle block", saddle(), t));
    let mut lines = Vec::new();
    // Each operand, its volume, a point inside it and a point on its wall.
    let operands: [Operand<'_, '_>; 3] = [
        ("loft prism", &prism, 9.0, [0.0, 0.0, 1.0], [0.0, 1.0, 1.0]),
        (
            "lofted cylinder",
            &lcyl,
            2.0 * PI,
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
        ),
        ("wavy loft", &wavy, 12.0, [0.0, 0.0, 1.5], [0.0, 1.0, 1.5]),
    ];
    for (on, o, vo, c, w) in operands {
        let top = 2.0 * c[2];
        // Each partner, its volume, and `V(O ∩ B)` where it lies inside.
        let mut partners: Vec<Partner<'_>> = Vec::new();
        for (at, p, contained) in [("inside", c, true), ("across the wall", w, false)] {
            let within = |v: f64| contained.then_some(v);
            let (bk, vb) = brick(
                (p[0] - 0.25, p[0] + 0.25),
                (p[1] - 0.25, p[1] + 0.25),
                (p[2] - 0.25, p[2] + 0.25),
            );
            partners.push((format!("a brick {at}"), later(|| bk), vb, within(vb)));
            let rod = later(move || {
                cylinder_of_arcs_at(4, 0.2, Point2::new(p[0], p[1]), p[2] - 0.3, 0.6, t)
            });
            let vr = PI * 0.04 * 0.6;
            partners.push((format!("a cylinder rod {at}"), rod, vr, within(vr)));
            let ball = later(move || ball_poled_z(0.25, Vec3::new(p[0], p[1], p[2]), t));
            let vball = 4.0 / 3.0 * PI * 0.25_f64.powi(3);
            partners.push((format!("a ball {at}"), ball, vball, within(vball)));
            let (fr, vf) = frustum(0.2, 0.1, -0.25, 0.25);
            let fr = later(move || moved(fr, p));
            partners.push((format!("a cone frustum {at}"), fr, vf, within(vf)));
            let (to, vt) = torus(0.15, 0.06);
            let to = later(move || moved(to, p));
            partners.push((format!("a torus {at}"), to, vt, within(vt)));
        }
        let lc = later(move || moved(lofted_cylinder(0.5, t), [w[0], w[1], w[2] - 0.25]));
        partners.push((
            "a lofted cylinder across the wall".into(),
            lc,
            PI * 0.5,
            None,
        ));
        let (peg, vpeg) = brick((-0.25, 0.25), (-0.25, 0.25), (top - 0.25, top + 0.5));
        partners.push((
            "a peg through the top cap".into(),
            later(|| peg),
            vpeg,
            None,
        ));
        let (slab, vs) = brick((-3.0, 3.0), (-0.25, 0.25), (c[2] - 0.25, c[2] + 0.25));
        partners.push(("a slab through every wall".into(), later(|| slab), vs, None));
        for (pn, pb, vb, meet) in partners {
            let name = format!("{on} × {pn}");
            if rows.ops_of(&name).is_empty() {
                continue;
            }
            let pb = finished(&pn, pb(), t);
            lines.extend(case(pins, rows, &name, o, vo, &pb, vb, meet));
        }
    }
    // The reviewers' placements (PR 6476): the prism's box is
    // `[−1.375, 1.375] × [−1, 1] × [0, 2]`, its caps at `z = 0, 2`, its
    // `±y` walls flat at `y = ±1`.
    let prism_placements: [(&str, Box3, f64); 15] = [
        (
            "stacked under, wide",
            ((-3.0, 3.0), (-3.0, 3.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "stacked over, wide (a flush slab on the cap)",
            ((-3.0, 3.0), (-3.0, 3.0), (2.0, 3.0)),
            0.0,
        ),
        (
            "stacked under, the footprint",
            ((-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "stacked under, small",
            ((-0.5, 0.5), (-0.5, 0.5), (-1.0, 0.0)),
            0.0,
        ),
        (
            "around, sharing the bottom",
            ((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0)),
            9.0,
        ),
        (
            "around, sharing the top",
            ((-3.0, 3.0), (-3.0, 3.0), (-1.0, 2.0)),
            9.0,
        ),
        (
            "around, sharing both caps",
            ((-3.0, 3.0), (-3.0, 3.0), (0.0, 2.0)),
            9.0,
        ),
        (
            "face to face on the −y wall, small",
            ((-0.2, 0.2), (-2.0, -1.0), (0.8, 1.2)),
            0.0,
        ),
        (
            "face to face on the −y wall, wide",
            ((-3.0, 3.0), (-2.0, -1.0), (-1.0, 3.0)),
            0.0,
        ),
        (
            "a bar under the cap's corner strip",
            ((0.5, 3.0), (-3.0, 3.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "stacked under, off one edge",
            ((-0.5, 0.5), (-0.5, 3.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "inside, on the bottom cap",
            ((-0.5, 0.5), (-0.5, 0.5), (0.0, 0.5)),
            0.5,
        ),
        (
            "inside, on the −y wall",
            ((-0.2, 0.2), (-1.0, -0.5), (0.8, 1.2)),
            0.08,
        ),
        (
            "inside, in the bottom −y corner",
            ((-0.2, 0.2), (-1.0, -0.5), (0.0, 0.4)),
            0.08,
        ),
        (
            "inside, a hair off the −y wall",
            ((-0.2, 0.2), (-0.99, -0.5), (0.8, 1.2)),
            0.4 * 0.49 * 0.4,
        ),
    ];
    for (pn, (x, y, z), meet) in prism_placements {
        let name = format!("loft prism × {pn}");
        if rows.ops_of(&name).is_empty() {
            continue;
        }
        let (bk, vb) = brick(x, y, z);
        let bk = finished(pn, bk, t);
        lines.extend(case(pins, rows, &name, &prism, 9.0, &bk, vb, Some(meet)));
    }
    let vc = 2.0 * PI;
    let mut cylinder_placements: Vec<(String, Later<'_, topo::Body<f64>>, f64, f64)> = Vec::new();
    for (pn, (x, y, z), meet) in [
        (
            "stacked under, wide",
            ((-2.0, 2.0), (-2.0, 2.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "around, sharing the bottom",
            ((-2.0, 2.0), (-2.0, 2.0), (0.0, 3.0)),
            vc,
        ),
        (
            "around, sharing both caps",
            ((-2.0, 2.0), (-2.0, 2.0), (0.0, 2.0)),
            vc,
        ),
        (
            "a brick touching the wall along a ruling",
            ((1.0, 2.0), (-0.5, 0.5), (0.5, 1.5)),
            0.0,
        ),
    ] {
        let (bk, vb) = brick(x, y, z);
        cylinder_placements.push((pn.to_string(), later(|| bk), vb, meet));
    }
    cylinder_placements.push((
        "a lofted cylinder stacked on its cap".into(),
        later(move || moved(lofted_cylinder(1.0, t), [0.0, 0.0, 2.0])),
        PI,
        0.0,
    ));
    cylinder_placements.push((
        "a lofted cylinder beside it, boxes overlapping".into(),
        later(move || moved(lofted_cylinder(2.0, t), [1.5, 1.5, 0.0])),
        vc,
        0.0,
    ));
    for (pn, pb, vb, meet) in cylinder_placements {
        let name = format!("lofted cylinder × {pn}");
        if rows.ops_of(&name).is_empty() {
            continue;
        }
        let pb = finished(&pn, pb(), t);
        lines.extend(case(pins, rows, &name, &lcyl, vc, &pb, vb, Some(meet)));
    }
    let tangent = "saddle × its tangent half-space";
    if !rows.ops_of(tangent).is_empty() {
        let (h, vh) = brick((-4.0, 4.0), (0.0, 4.0), (-4.0, 4.0));
        let h = finished("the half-space", h, t);
        lines.extend(case(pins, rows, tangent, &saddle, 8.0, &h, vh, Some(0.5)));
    }
    pins.all_read_of(rows);
    for line in &lines {
        println!("{line}");
    }
}

/// The brick `[−3, 3]² × [−1, 3]` around the loft prism, and the
/// prism, all four of its walls held as nets (the loft stores the two flat
/// ones as planes), so that each is a spline wall the rows below read.
fn prism_in_a_brick() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let t = tol();
    let prism = sweep::test_support::loft_body_on_nets::<f64>(
        &sweep::test_support::loft_prism_sections(),
        &stacked_at(&sweep::test_support::PRISM_Z),
        &sweep::LoftMatch::InOrder,
        sweep::test_support::PRISM_V_DEGREE,
        t,
    )
    .expect("the prism's sections skin")
    .body;
    let (b, _) = brick((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0));
    (finished("the brick around", b, t), prism)
}

/// The NURBS faces of `body`, each with its `sense`.
fn spline_walls(body: &topo::Body<f64>) -> Vec<(topo::FaceKey, bool)> {
    body.faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(geom::Surface::Nurbs(_))))
        .map(|(k, f)| (k, f.sense.same_sense()))
        .collect()
}

/// **The void a ∖ leaves of a spline operand carries its NURBS walls
/// reverted** (adopted from PR 6476's review). `brick ∖ prism`, the brick
/// around the prism, builds: the brick with the prism as a void, whose
/// four NURBS walls the void door hands through `Body::revert`
/// (`boolean::voids`). Each must read `sense = false`. Nothing else at
/// the op level reads it: with `Body::revert` skipping the flip on NURBS
/// faces, the census and `spline_spiric_operands` stay green and the
/// volume still reads 135 m³ (the finding below).
#[test]
fn a_subtracted_spline_void_carries_its_walls_reverted() {
    let (around, prism) = prism_in_a_brick();
    let BooleanResult::Body(out) =
        topo::subtract(&around, &prism, tol()).expect("brick ∖ prism builds")
    else {
        panic!("brick ∖ prism is a body");
    };
    let walls = spline_walls(&out.body);
    assert_eq!(walls.len(), 4, "the void's four NURBS walls: {walls:?}");
    assert!(
        walls.iter().all(|&(_, sense)| !sense),
        "every wall of the void is reverted: {walls:?}"
    );
}

/// The faces `refused` names in check 6's sense finding
/// (`CurvedSenseInverted`), sorted; panics on any other finding, so a
/// row reading it holds that the refusal is check 6's alone.
fn sense_refused(refused: &topo::NotFinished) -> Vec<topo::FaceKey> {
    let mut faces: Vec<topo::FaceKey> = refused
        .as_slice()
        .iter()
        .map(|e| match e {
            topo::ValidationError::CurvedSenseInverted { face } => *face,
            other => panic!("only check 6's sense finding refuses here; got {other:?}"),
        })
        .collect();
    faces.sort();
    faces
}

/// `cavity` with the walls `mask` picks out of `walls` flipped back
/// through the sense door, and those walls, sorted.
fn flipped<T: topo::AtRestPolicy>(
    cavity: &topo::Body<T>,
    walls: &[topo::FaceKey],
    mask: u32,
) -> (topo::Body<T>, Vec<topo::FaceKey>) {
    let mut wrong = cavity.clone();
    let mut picked = Vec::new();
    for (i, &k) in walls.iter().enumerate() {
        if mask & (1 << i) != 0 {
            wrong = wrong
                .flipped_face_sense_for_tests(k, geom_core::Tol::witness())
                .unwrap();
            picked.push(k);
        }
    }
    picked.sort();
    (wrong, picked)
}

/// **A cavity whose spline walls carry the wrong `sense` is refused at
/// the at-rest gate, by each wall** (adopted from PR 6476's review;
/// `work/boxfinish/a-spline-faces-material-side-is-read-by-no-sense-gate.md`).
/// `brick ∖ prism` builds a cavity with sense-false NURBS walls; flipping
/// each back — what a reversal that ignored `sense` on spline faces would
/// build — leaves every wall's bit disagreeing with its loops' traversal
/// in its chart, and the gate's sense check refuses each wall by name
/// (`CurvedSenseInverted`) before any shell's role is read.
#[test]
fn a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate() {
    let t = tol();
    let (around, prism) = prism_in_a_brick();
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds");
    };
    let v_right = topo::test_support::volume_at("the cavity", &cavity.body, t, 1e-6).volume;
    assert!((v_right - 135.0).abs() < 1e-6, "the cavity: {v_right}");
    let cavity: topo::Body<f64> = (*cavity.body).clone();
    let walls = spline_walls(&cavity);
    assert_eq!(walls.len(), 4, "the cavity's four NURBS walls");
    assert!(
        walls.iter().all(|&(_, sense)| !sense),
        "the cavity's walls are sense-false"
    );
    let keys: Vec<topo::FaceKey> = walls.iter().map(|&(k, _)| k).collect();
    let (wrong, picked) = flipped(&cavity, &keys, 0b1111);
    let refused = topo::finish(topo::Built::of(wrong), t)
        .expect_err("the gate refuses the wrong-sense cavity");
    assert_eq!(
        sense_refused(&refused),
        picked,
        "the gate refuses each flipped wall by its sense: {refused:?}"
    );
}

/// The cavity [`a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`]
/// builds, with the walls `mask` picks out of [`spline_walls`]' order
/// flipped back, held to a refusal by exactly those walls.
fn walls_flipped_are_refused(mask: u32) {
    let t = tol();
    let (around, prism) = prism_in_a_brick();
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds");
    };
    let cavity: topo::Body<f64> = (*cavity.body).clone();
    let keys: Vec<topo::FaceKey> = spline_walls(&cavity).iter().map(|&(k, _)| k).collect();
    assert_eq!(keys.len(), 4, "the cavity's four NURBS walls");
    let (wrong, picked) = flipped(&cavity, &keys, mask);
    let refused = topo::finish(topo::Built::of(wrong), t)
        .expect_err("the gate refuses the cavity with these walls flipped");
    assert_eq!(
        sense_refused(&refused),
        picked,
        "walls {mask:04b} flipped: refused by those walls' sense: {refused:?}"
    );
}

/// **The cavity with wall 1 alone flipped back is refused by that wall**
/// (walls counted from 0 in [`spline_walls`]' order). Of the fifteen
/// subsets this one, wall 3 alone and walls 1 and 3 are the three whose
/// shells' roles read as an honest cavity's (the side reader's deciding
/// ray crosses a wall whose `sense` is right), so without the gate's
/// sense check the gate accepts them.
#[test]
fn the_cavity_with_wall_1_alone_flipped_is_refused() {
    walls_flipped_are_refused(0b0010);
}

/// **The cavity with wall 3 alone flipped back is refused by that wall**,
/// as [`the_cavity_with_wall_1_alone_flipped_is_refused`] says.
#[test]
fn the_cavity_with_wall_3_alone_flipped_is_refused() {
    walls_flipped_are_refused(0b1000);
}

/// **The cavity with walls 1 and 3 flipped back is refused by both**, as
/// [`the_cavity_with_wall_1_alone_flipped_is_refused`] says.
#[test]
fn the_cavity_with_walls_1_and_3_flipped_is_refused() {
    walls_flipped_are_refused(0b1010);
}

/// **Every subset of the cavity's walls flipped back is refused by those
/// walls, and by no other face, at both scalars.** The cavity above, at
/// `f64` and at `Interval`: each of the fifteen non-empty subsets of its
/// four NURBS walls flipped through the sense door is refused at the
/// gate's sense check naming exactly the flipped walls, whichever face a
/// ray would cross first; the honest cavity passes.
#[test]
fn every_subset_of_the_cavitys_walls_flipped_is_refused_by_those_walls() {
    fn every_subset<T: topo::AtRestPolicy>(scalar: &str, cavity: &topo::Body<T>) {
        let t = tol();
        let walls: Vec<topo::FaceKey> = cavity
            .faces()
            .filter(|(k, _)| matches!(cavity.face_surface(*k), Ok(geom::Surface::Nurbs(_))))
            .map(|(k, _)| k)
            .collect();
        assert_eq!(walls.len(), 4, "{scalar}: the cavity's four NURBS walls");
        for mask in 1..16 {
            let (wrong, picked) = flipped(cavity, &walls, mask);
            let refused = topo::finish(topo::Built::of(wrong), t)
                .expect_err("the gate refuses a wrong-sense wall");
            assert_eq!(
                sense_refused(&refused),
                picked,
                "{scalar}, walls {mask:04b} flipped: refused by those walls: {refused:?}"
            );
        }
        assert!(
            topo::finish(topo::Built::of(cavity.clone()), t).is_ok(),
            "{scalar}: the honest cavity passes"
        );
    }
    let t = tol();
    let (around, prism) = prism_in_a_brick();
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds at f64");
    };
    every_subset("f64", &cavity.body);
    let prism =
        sweep::test_support::loft_body_on_nets::<Interval>(
            &sweep::test_support::lift_sections::<Interval>(
                &sweep::test_support::loft_prism_sections(),
            ),
            &sweep::test_support::lift_places::<Interval>(
                &stacked_at(&sweep::test_support::PRISM_Z),
                t,
            ),
            &sweep::LoftMatch::InOrder,
            sweep::test_support::PRISM_V_DEGREE,
            t,
        )
        .expect("the prism skins at Interval");
    let prism = topo::test_support::finished("the Interval prism", prism.body.into_body(), t);
    let around = topo::test_support::finished(
        "the Interval brick around",
        sweep::test_support::brick::<Interval>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0), t),
        t,
    );
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds at Interval");
    };
    every_subset("Interval", &cavity.body);
}

/// The loft prism's sections scaled to `h` (the square `2h` across, the
/// trapezoid's bottom corners flared to `±1.375h`), lofted over
/// `z ∈ [0, 2]` at the prism's v-degree: a needle `2h` across.
fn needle(h: f64) -> topo::Body<f64> {
    let section = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-s, -h), (s, -h), (h, h), (-h, h)]
                .into_iter()
                .map(|(x, y)| Point2::new(x, y)),
        )]
    };
    sweep::test_support::loft_body_on_nets::<f64>(
        &[section(h), section(1.375 * h), section(h)],
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the needle lofts")
    .body
    .into_body()
}

/// **A wrong-sense cavity whose every aimed ray is set aside is refused
/// at the gate** (the closed row `boxfinish/a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10`).
/// `brick ∖ needle`, the needle [`needle`] `60ε` across, builds a cavity
/// with sense-false NURBS walls; flipping each back leaves the cavity's
/// shell wound the wrong way, as in
/// [`a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`].
/// Here no aimed ray at any of the shell's six faces reads its side:
/// each passes in band of the needle's edges and is set aside, so the
/// side reader would take the shell's role off its own volume, which a
/// spline face's winding-derived flux signs the same whatever its
/// `sense`. The gate's sense check reads each wall's bit against its
/// loops' traversal in its chart instead, and refuses each flipped wall
/// by name whatever the rays read.
#[test]
fn a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate() {
    // Pinned red since NEWVERBS's PR 10374: an aimed ray at the turned cavity
    // reads a side, so none is set aside, at the default ε and at 1e-6
    // (`work/newverbs/a-wrong-sense-cavity-reads-no-ray-set-aside-since-pr-10374.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[geom_core::tolerance::DEFAULT_EPS, 1e-6],
        "a wrong sense cavity whose rays are all set aside is refused at the gate",
        &[
            "every aimed ray at the cavity's six faces is set aside",
            "left: 0",
        ],
        a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate_row,
    );
}

/// The row [`a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate`] runs, under its pin.
fn a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate_row() {
    let t = tol();
    let band = Band::linear(t).expect("the run's band");
    let needle = finished("the needle", needle(30.0 * t.eps()), t);
    let (b, _) = brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 3.0));
    let around = finished("the brick around", b, t);
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &needle, t) else {
        panic!("brick ∖ needle builds");
    };
    let cavity: topo::Body<f64> = (*cavity.body).clone();
    let walls = spline_walls(&cavity);
    assert_eq!(walls.len(), 4, "the cavity's four NURBS walls");
    assert!(
        walls.iter().all(|&(_, sense)| !sense),
        "the cavity's walls are sense-false"
    );
    let keys: Vec<topo::FaceKey> = walls.iter().map(|&(k, _)| k).collect();
    let (wrong, picked) = flipped(&cavity, &keys, 0b1111);
    let shells = topo::test_support::shell_aims(&wrong, band);
    assert_eq!(
        shells
            .iter()
            .filter(|s| s.starts_with("Ok(Unread { aimed: 6,"))
            .count(),
        1,
        "every aimed ray at the cavity's six faces is set aside: {shells:?}"
    );
    let Err(refused) = topo::finish(topo::Built::of(wrong), t) else {
        panic!("the gate refuses the wrong-sense cavity, and accepted it");
    };
    assert_eq!(
        sense_refused(&refused),
        picked,
        "the gate refuses each flipped wall by its sense: {refused:?}"
    );
}

/// **A lofted cylinder flush on a brick's face builds every op, held to
/// its volume**: each spline wall's round rim lies in the brick's plane.
/// Where the op reaches the join, the germ along the rim rides the plane
/// × spline section's component at its foot, the section's `Side` region
/// carried as the branch along the wall's side row; where it reaches no
/// null pair, the containment fallback's section pass clears the wall ×
/// plane pair by that region (W1′). Stacked under it, around it sharing
/// its bottom, and around it sharing both caps, every op builds a closed
/// body at the closed-form `V(O ∩ B)`.
#[test]
fn a_lofted_cylinder_flush_on_a_brick_builds_every_op() {
    let t = tol();
    let lcyl = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let vc = 2.0 * PI;
    for (pn, (x, y, z), meet) in [
        (
            "stacked under",
            ((-2.0, 2.0), (-2.0, 2.0), (-1.0, 0.0)),
            0.0,
        ),
        (
            "around, sharing the bottom",
            ((-2.0, 2.0), (-2.0, 2.0), (0.0, 3.0)),
            vc,
        ),
        (
            "around, sharing both caps",
            ((-2.0, 2.0), (-2.0, 2.0), (0.0, 2.0)),
            vc,
        ),
    ] {
        let (bk, vb) = brick(x, y, z);
        let bk = finished(pn, bk, t);
        for Run { op, keep, got, .. } in six_runs(&lcyl, &bk) {
            let what = format!("{pn} / {op}");
            let r = got.unwrap_or_else(|e| panic!("{what}: builds, refused {e:?}"));
            if let BooleanResult::Body(b) = &r {
                topo::validate_closed(&b.body)
                    .unwrap_or_else(|e| panic!("{what}: a closed body: {e:?}"));
            }
            let (v, pad) = result_volume(&format!("{what}: the result"), &r, &Unmeasured::new(&[]))
                .expect("a result no pin names is measured");
            topo::test_support::assert_volume_near(
                &format!("{what}: V(O ∩ B) against the closed form"),
                keep.meet(vc, vb, v),
                pad,
                meet,
                band(meet),
            );
        }
    }
}

/// **A spline face pierced in a closed loop interior to both faces
/// refuses on the containment fallback; held clear of it, every op
/// builds.** The unit box under a bumped NURBS cap
/// ([`crate::common::approx::box_with_bumped_cap`], top `z = 1.1` over
/// `(1, 1)`, `V = 4 + 0.4 · 4/9`) meets no edge of its partner and no
/// partner edge meets the cap, so no null pair forms and the run takes
/// the fallback. Its section pass reads each pair with the cap: where
/// the bump pokes through a brick's bottom face at `z = 1.05`, or
/// through a ball dipping `0.01` into it (sphere × NURBS, the one pair
/// the pass newly takes), the section is a closed loop inside both faces and
/// every op refuses `FallbackExtentUnsupported`. The same brick at
/// `z = 1.2`, and the ball hovering `0.01` above the bump, build two
/// solids at `V(O) + V(B)` under ∪, nothing under ∩ and the operands
/// under ∖. A
/// fallback walk that skipped spline pairs would build the pierced
/// poses as the clear ones.
#[test]
fn a_spline_cap_pierced_inside_a_partners_face_refuses_on_the_fallback() {
    let t = tol();
    let cap = finished(
        "the bumped cap",
        crate::common::approx::box_with_bumped_cap(0.4).0,
        t,
    );
    let vo = 4.0 + 0.4 * 4.0 / 9.0;
    let ball = |dz: f64| {
        let b = sweep::test_support::ball_poled_y(0.5, Vec3::new(1.0, 1.0, 1.6 + dz), t);
        (b, PI / 6.0)
    };
    let poses = [
        (
            "a brick at z = 1.05",
            brick((-1.0, 3.0), (-1.0, 3.0), (1.05, 2.0)),
            true,
        ),
        ("a ball dipping 0.01", ball(-0.01), true),
        (
            "a brick at z = 1.2",
            brick((-1.0, 3.0), (-1.0, 3.0), (1.2, 2.0)),
            false,
        ),
        ("a ball hovering 0.01", ball(0.01), false),
    ];
    for (pn, (body, vb), pierced) in poses {
        let partner = finished(pn, body, t);
        for Run { op, keep, got, .. } in six_runs(&cap, &partner) {
            let what = format!("the bumped cap × {pn} / {op}");
            if pierced {
                match got {
                    Err(topo::BooleanError::FallbackExtentUnsupported { what: why, .. }) => {
                        assert!(
                            why.contains("closed loop interior to both faces"),
                            "{what}: refuses at the interior loop, said {why:?}"
                        );
                    }
                    other => panic!("{what}: refuses FallbackExtentUnsupported, got {other:?}"),
                }
                continue;
            }
            let r = got.unwrap_or_else(|e| panic!("{what}: builds, refused {e:?}"));
            if let BooleanResult::Body(b) = &r {
                topo::validate_closed(&b.body)
                    .unwrap_or_else(|e| panic!("{what}: a closed body: {e:?}"));
                let solids = b.body.solids().count();
                let want = if op.contains('∪') { 2 } else { 1 };
                assert_eq!(solids, want, "{what}: solids");
            }
            let (v, pad) = result_volume(&format!("{what}: the result"), &r, &Unmeasured::new(&[]))
                .expect("a result no pin names is measured");
            topo::test_support::assert_volume_near(
                &format!("{what}: V(O ∩ B) against the closed form"),
                keep.meet(vo, vb, v),
                pad,
                0.0,
                band(0.0),
            );
        }
    }
}

/// The union of a lofted solid of revolution standing on a brick, its
/// rim the join, as every pose of these rows builds it: one solid of 11
/// faces, 24 edges and 16 vertices. A sliver face, edge or vertex of
/// ε's scale minted at the rim moves a count.
fn one_solid_of_the_rim_join(what: &str, body: &topo::Body<f64>) {
    let counts = (
        body.solids().count(),
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    );
    assert_eq!(
        counts,
        (1, 11, 24, 16),
        "{what}: (solids, faces, edges, vertices)"
    );
}

/// **A lofted cylinder whose rim stands within ε of a brick's face
/// builds both unions, on either side of the face** (D4: within ε the
/// rim's distance is zero, whatever its sign). The brick's top `1e-16`,
/// `1e-13` and `0.9ε` below the rim, and the brick turned `3e-13` rad
/// about `x` so that half the rim stands on each side: the rim is the
/// edge between the wall and the brick's top, and `O ∪ B` and `B ∪ O`
/// each build closed at `V = 2π + 16`. Red under the rim read by its
/// sign: below the face the section held nothing along the rim and the
/// join refused `JoinDesync`, and turned it refused at the row.
#[test]
fn a_lofted_cylinder_within_eps_of_a_brick_builds_both_unions() {
    let t = tol();
    let eps = Band::linear(t).unwrap().zero();
    let lcyl = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let vc = 2.0 * PI;
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::test_support::StandIn::Reading,
        Band::linear(t).unwrap(),
    )
    .unwrap();
    let mut poses: Vec<(String, topo::Body<f64>)> = [-1e-16, -1e-13, -0.9 * eps]
        .into_iter()
        .map(|dz| {
            let (bk, _) = brick((-2.0, 2.0), (-2.0, 2.0), (-1.0, dz));
            (format!("the brick's top {dz:e} m off the rim"), bk)
        })
        .collect();
    let (bk, _) = brick((-2.0, 2.0), (-2.0, 2.0), (-1.0, 0.0));
    poses.push((
        "the brick turned 3e-13 rad about x".to_owned(),
        topo::transform_rigid(&bk, &RigidMotion::rotation(axis, 3e-13).unwrap()).unwrap(),
    ));
    for (pn, bk) in poses {
        let bk = finished(&pn, bk, t);
        for (op, got) in [
            ("O∪B", topo::union(&lcyl, &bk, t)),
            ("B∪O", topo::union(&bk, &lcyl, t)),
        ] {
            let what = format!("{pn} / {op}");
            let r = got.unwrap_or_else(|e| panic!("{what}: builds, refused {e:?}"));
            let BooleanResult::Body(body) = &r else {
                panic!("{what}: a body, not the empty result");
            };
            assert!(
                topo::validate_closed(&body.body).is_ok(),
                "{what}: the body is closed"
            );
            one_solid_of_the_rim_join(&what, &body.body);
            let (v, pad) = result_volume(&format!("{what}: the result"), &r, &Unmeasured::new(&[]))
                .expect("a result no pin names is measured");
            topo::test_support::assert_volume_near(
                &format!("{what}: V(O ∪ B) against the closed form"),
                v,
                pad,
                vc + 16.0,
                band(vc + 16.0),
            );
        }
    }
}

/// A loft of the circle of radius `r0` at `z = 0` to the one of radius
/// `r1` at `z = h`, and its volume.
fn flared(r0: f64, r1: f64, h: f64) -> (topo::Body<f64>, f64) {
    let circle = |r: f64| {
        bulge_loop(vec![
            (Point2::new(r, 0.0), 1.0),
            (Point2::new(-r, 0.0), 1.0),
        ])
    };
    let body = sweep::loft_body::<f64>(
        &[vec![circle(r0)], vec![circle(r1)]],
        &stacked_at(&[0.0, h]),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the circles loft")
    .body
    .into_body();
    (body, PI * h / 3.0 * (r0 * r0 + r0 * r1 + r1 * r1))
}

/// **A shallow wall's rim within ε of a brick's face builds where no
/// branch reads apart from it and refuses typed where one lies in band,
/// never as a broken join** (C2's structural paragraph). The loft flares
/// from radius 1 at its rim to 11 a metre up, so its wall rises a tenth
/// across the rim. Its seam ruling ends on the rim, so each pose is also
/// a vertex within ε of the face, met at a tenth's slope.
/// - The brick's top `0.05ε` below the rim stands on the side the wall
///   rises away from: no branch lies beside the rim, which is the edge,
///   and both unions build closed at the closed form.
/// - Its top `0.05ε` above the rim puts the exact curve `0.5ε` inside
///   the rim, within ε of it: one coincidence, and both unions build.
/// - Its top `0.2ε` above puts the exact curve about `2ε` inside, within
///   the band of the rim but not within ε: the rim and that curve do not
///   read apart, and both unions refuse typed as that coincidence
///   (`geom_brep::BoundaryRead::SideCoincidence`), never `JoinDesync`.
/// - Its top `0.1ε` below builds no row in band either. The seam
///   ruling's end reads ON the face, so it is the end's meeting, read by
///   the vertex's own distance (DL5.2), though the ruling continued past
///   the vertex meets the face `1.005ε` along it, in band; both unions
///   build closed at the closed form. Every ε.
#[test]
fn a_shallow_walls_rim_within_eps_of_a_brick_builds_or_refuses_typed() {
    let t = tol();
    let (flare, vf) = flared(1.0, 11.0, 1.0);
    let flare = finished("the flared loft", flare, t);
    let eps = Band::linear(t).unwrap().zero();
    for (k, refusal) in [
        (-0.05, None),
        (0.05, None),
        (0.2, Some(geom_brep::BoundaryRead::SideCoincidence.erased())),
        (-0.1, None),
    ] {
        let dz = k * eps;
        let (bk, vb) = brick((-12.0, 12.0), (-12.0, 12.0), (-1.0, dz));
        let bk = finished("the brick", bk, t);
        for (op, got) in [
            ("O∪B", topo::union(&flare, &bk, t)),
            ("B∪O", topo::union(&bk, &flare, t)),
        ] {
            let what = format!("the brick's top {k}ε off the rim / {op}");
            match (got, refusal) {
                (Ok(r), None) => {
                    let (v, pad) =
                        result_volume(&format!("{what}: the result"), &r, &Unmeasured::new(&[]))
                            .expect("a result no pin names is measured");
                    let BooleanResult::Body(body) = &r else {
                        panic!("{what}: a body, not the empty result");
                    };
                    assert!(
                        topo::validate_closed(&body.body).is_ok(),
                        "{what}: the body is closed"
                    );
                    one_solid_of_the_rim_join(&what, &body.body);
                    topo::test_support::assert_volume_near(
                        &format!("{what}: V(O ∪ B) against the closed form"),
                        v,
                        pad,
                        vf + vb,
                        band(vf + vb),
                    );
                }
                (other, want) => {
                    let read = other.as_ref().err().and_then(topo::BooleanError::escalated);
                    let (Some((_, diag)), Some(predicate)) = (read, want) else {
                        panic!(
                            "{what}: {}, read {:?}",
                            want.map_or("builds".to_string(), |p| format!("escalates at {p}")),
                            other.map(|_| ())
                        );
                    };
                    assert_eq!(diag.predicate, predicate, "{what}: {diag:?}");
                }
            }
        }
    }
}

/// **A brick turned 45° whose face stands within ε of the rim's two seam
/// corners refuses typed at the edge's end, never as a broken join.**
/// The lofted cylinder of radius 1 against the 4×4 brick turned 45°
/// about `x`, its turned top `0.9ε` from both points `(±1, 0, 0)` where
/// the rim meets the wall's seam: those corners of the wall's chart are
/// decided Zero. The wall meets the face on an arc cutting each corner's
/// cell, its ends on the rim and the seam about `1.27ε` from the
/// corner, past ε; the boundary pass answers that arc (`Through`,
/// `Pass::corner_class`), and the body's certificate of the minted edge
/// escalates at its end (`EndpointEnd`), where the corner vertex,
/// decided on the face, stands `1.27ε` from the arc's end. Both unions,
/// every ε.
#[test]
fn a_brick_turned_within_eps_of_a_rims_seam_corners_refuses_at_the_edges_end() {
    use geom_brep::{CertCheck, CertifyError};
    use topo::{BooleanError, EulerOpError, JoinError};
    let t = tol();
    let eps = Band::linear(t).unwrap().zero();
    let lcyl = finished("the lofted cylinder", lofted_cylinder(2.0, t), t);
    let axis = geom_core::UnitVec3::new(
        Vec3::new(1.0, 0.0, 0.0),
        geom_core::test_support::StandIn::Reading,
        Band::linear(t).unwrap(),
    )
    .unwrap();
    let (bk, _) = brick((-2.0, 2.0), (-2.0, 2.0), (-1.0, 0.9 * eps));
    let turn = RigidMotion::rotation(axis, std::f64::consts::FRAC_PI_4).unwrap();
    let bk = finished(
        "the brick turned 45°",
        topo::transform_rigid(&bk, &turn).unwrap(),
        t,
    );
    for (op, got) in [
        ("O∪B", topo::union(&lcyl, &bk, t)),
        ("B∪O", topo::union(&bk, &lcyl, t)),
    ] {
        let what = format!("the brick turned 45° 0.9ε off the seam corners / {op}");
        let Err(BooleanError::Join(join)) = &got else {
            panic!("{what}: refuses at the join, read {:?}", got.map(|_| ()));
        };
        assert!(
            matches!(
                join.error(),
                JoinError::Euler(EulerOpError::DescriptionUncertified {
                    error: CertifyError::Escalated {
                        check: CertCheck::EndpointEnd,
                        ..
                    },
                    ..
                })
            ),
            "{what}: the minted edge escalates at its end: {:?}",
            join.error()
        );
    }
}

/// **One wall's flipped bit turns its four creases, each a legal wedge
/// still, and no other edge's.** The measurement check 4's comment
/// rests on (`validate.rs`, the wedge arm): on the honest cavity every
/// edge of wall 1 reads a concave crease; with wall 1's bit flipped each
/// reads a convex one, both definite, and every other edge of the body
/// reads as before. So the wedge arm has nothing to refuse, and the
/// flipped wall is check 6's alone to name.
#[test]
fn one_walls_flipped_bit_turns_its_four_creases_and_no_other_edge() {
    let t = tol();
    let band = Band::linear(t).expect("the run's band");
    let (around, prism) = prism_in_a_brick();
    let Ok(BooleanResult::Body(cavity)) = topo::subtract(&around, &prism, t) else {
        panic!("brick ∖ prism builds");
    };
    let cavity = cavity.body.clone();
    let keys: Vec<topo::FaceKey> = spline_walls(&cavity).iter().map(|&(k, _)| k).collect();
    let (wrong, _) = flipped(&cavity, &keys, 0b0010);
    let convexity = |body: &topo::Body<f64>, edge| match topo::edge_wedge(body, edge, band) {
        Some(geom_brep::WedgeVerdict::Crease { convexity, .. }) => Some(convexity),
        _ => None,
    };
    let turned: Vec<_> = cavity
        .edges()
        .map(|(edge, _)| (convexity(&cavity, edge), convexity(&wrong, edge)))
        .filter(|(honest, flipped)| honest != flipped)
        .collect();
    assert_eq!(
        turned,
        vec![
            (
                Some(geom_brep::Convexity::Concave),
                Some(geom_brep::Convexity::Convex)
            );
            4
        ],
        "wall 1's four edges, concave honest and convex flipped"
    );
}

/// **A wall with a window wider than half its face reads its side off
/// the outer loop less the ring.** `prism ∖ brick`, the brick through
/// one wall of the loft prism leaving a frame of it: the wall's ring
/// bounds most of the chart area its outer loop does. The gate's sense
/// check reads the wall's side with the ring taken off once, and check 7
/// reads the volume the same way, the framed wall's trim its whole
/// rectangle but for the ring. A ring taken off twice would turn the
/// wall's side and the sense
/// check would name it.
#[test]
fn a_walls_wide_window_is_taken_off_its_side_once() {
    let t = tol();
    let prism = finished(
        "the loft prism",
        sweep::test_support::loft_prism_on_nets(t),
        t,
    );
    let (b, _) = brick((-0.9, 0.9), (0.5, 1.6), (0.1, 1.9));
    let window = finished("the brick through a wall", b, t);
    let framed = topo::subtract(&prism, &window, t).expect("the framed wall builds");
    let framed = &framed.body().expect("a body").body;
    assert_eq!(topo::validate_geometric(framed, t), Ok(()), "tier 3");
    let volume = topo::mass_properties(framed, t, topo::test_support::pinned_resolution(t))
        .expect("the body measures")
        .met()
        .expect("the measure settles")
        .volume;
    // The prism's 9 less the brick up to the wall `y = 1`.
    let owed = 9.0 - 1.8 * 0.5 * 1.8;
    assert!((volume - owed).abs() < 1e-9, "{volume} against {owed}");
}
