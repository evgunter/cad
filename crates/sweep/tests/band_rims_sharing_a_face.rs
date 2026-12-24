//! **Closed rims of one request that share a face**, an annulus among
//! them: beside a ladder rim (a round boss's top and base on its wall, a
//! counterbore's two rims on its step) and beside a mixed one (a disc's
//! rim and the rounded outline's through it on a cap, a boss's top above
//! a foot that runs on round a lug, on the wall). One call builds the
//! body that two calls build in either order, at Pappus's closed form,
//! under both verbs and at both scalars; and two bands that meet on the
//! shared face refuse at a clearance meter. Two annuli that share a face
//! are `blend_tworims`'s and `band_chamfer_frustum`'s.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Tol};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::blend::{BlendDecision, BlendError, BlendRefusal, Blended, chamfer_edges, fillet_edges};
use sweep::test_support::{assert_naming_totality, at_rest, extruded, finished};
use test_utils::vacuity::stood_down;
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{Body, EdgeKey, FinishedBody as _, validate_geometric};

use crate::band_closed_mixed_chain_shapes::{
    Outline, every_edge, rect, rim_where, tightest_interval, volume,
};

fn tol() -> Tol {
    Tol::witness()
}

type P = (f64, f64);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Verb {
    Fillet,
    Chamfer,
}
use Verb::{Chamfer, Fillet};

impl Verb {
    fn run<T: Decide + Bounds + topo::AtRestPolicy>(
        self,
        body: &Body<T>,
        edges: &[EdgeKey],
        size: f64,
    ) -> Result<Blended<T>, BlendRefusal> {
        let (at, size) = (at_rest(body, tol()), T::from_f64(size));
        match self {
            Fillet => fillet_edges(&at, edges, size, tol()),
            Chamfer => chamfer_edges(&at, edges, size, tol()),
        }
    }

    /// The area of the band's section between it and the rim's two
    /// faces, and how far its centroid is from each face.
    fn section(self, size: f64) -> (f64, f64) {
        match self {
            Fillet => (
                size * size * (1.0 - PI / 4.0),
                size * (10.0 - 3.0 * PI) / (3.0 * (4.0 - PI)),
            ),
            Chamfer => (0.5 * size * size, size / 3.0),
        }
    }

    /// The volume between the band and the faces of a whole circular rim
    /// of radius `rho`, the section on the axis's side of the rim or not.
    fn circle(self, rho: f64, toward_axis: bool, size: f64) -> f64 {
        let (area, d) = self.section(size);
        2.0 * PI * area * if toward_axis { rho - d } else { rho + d }
    }

    /// [`Self::circle`] for an outline's rim, the section inside the
    /// outline or not.
    fn outline(self, o: &Outline, inside: bool, size: f64) -> f64 {
        match self {
            Fillet => o.pappus(size, inside),
            Chamfer => o.chamfer_pappus(size, inside),
        }
    }
}

type Loop = Vec<(P, f64)>;

/// The prism of `loops` over `z ∈ [z0, z0 + h]`.
fn solid<T: Decide + topo::AtRestPolicy>(loops: &[Loop], z0: f64, h: f64) -> Body<T> {
    let at =
        |&((x, y), b): &(P, f64)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b));
    extruded(
        SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z0))),
        loops
            .iter()
            .map(|l| bulge_loop(l.iter().map(at).collect()))
            .collect(),
        T::from_f64(h),
        tol(),
    )
}

/// The circle about `c` of radius `r` as `n` arcs, the first from the
/// angle `phase`.
fn circle((x, y): P, r: f64, n: u32, phase: f64) -> Loop {
    let step = 2.0 * PI / f64::from(n);
    (0..n)
        .map(|i| {
            let (s, c) = (phase + f64::from(i) * step).sin_cos();
            ((x + r * c, y + r * s), (step / 4.0).tan())
        })
        .collect()
}

/// `l` run the other way, as a hole's loop.
fn reversed(l: &[(P, f64)]) -> Loop {
    let n = l.len();
    (0..n)
        .map(|i| (l[(n - i) % n].0, -l[(2 * n - i - 1) % n].1))
        .collect()
}

fn rectangle(x: f64, y: f64) -> Loop {
    [(-x, -y), (x, -y), (x, y), (-x, y)]
        .map(|p| (p, 0.0))
        .to_vec()
}

fn boolean<T: Decide + Bounds + topo::AtRestPolicy>(
    op: BooleanOp,
    a: Body<T>,
    b: Body<T>,
) -> Body<T> {
    boolean_op_with(
        op,
        &finished("the first operand", a, tol()),
        &finished("the second operand", b, tol()),
        SweepStrategy::Realized,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the boolean builds: {e:?}"))
    .body()
    .expect("the result is a body")
    .body
    .clone()
    .into_body()
}

/// The edges at height `z` whose ends lie `r` from the `z` axis.
fn circle_rim<T: Decide + Bounds>(body: &Body<T>, z: f64, r: f64) -> Vec<EdgeKey> {
    rim_where(body, z, |p| (p.x.hypot(p.y) - r).abs() < 1e-9)
}

/// `edges` less those between two faces of one surface, which a blend
/// leaves as they are.
fn creases<T: Decide>(body: &Body<T>, edges: &[EdgeKey]) -> Vec<EdgeKey> {
    let crease = |&e: &EdgeKey| {
        let (a, b) = topo::readback::edge_sides(body, e).unwrap().surfaces();
        a != b
    };
    edges.iter().copied().filter(crease).collect()
}

/// `out` is tier 3, its naming total over `edges` of `body`, and its
/// volume, which is returned, `body`'s moved by `dv`.
fn check<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    body: &Body<T>,
    edges: &[EdgeKey],
    out: &Blended<T>,
    dv: f64,
) -> (f64, f64) {
    validate_geometric(&out.body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3, got {e:?}"));
    assert_naming_totality(body, out, &creases(body, edges), what);
    let ((v0, w0), (v1, w1)) = (volume(body), volume(&out.body));
    assert!(w0 + w1 < 1e-7, "{what}: the volumes enclose to {}", w0 + w1);
    assert!(
        ((v1 - v0) - dv).abs() <= w0 + w1 + 1e-12,
        "{what}: ΔV {} is the closed form {dv}",
        v1 - v0
    );
    (v1, w1)
}

/// Every vertex of `a` is at one of `b` and the reverse, and the two
/// have as many faces, edges and vertices.
fn same_cells<T: Decide + Bounds>(what: &str, a: &Body<T>, b: &Body<T>) {
    let points = |x: &Body<T>| -> Vec<Point3<f64>> {
        let mid = |t: T| 0.5 * (t.lo() + t.hi());
        x.vertices()
            .map(|(_, v)| x.get_point(v.point).unwrap())
            .map(|p| Point3::new(mid(p.x), mid(p.y), mid(p.z)))
            .collect()
    };
    let (pa, pb) = (points(a), points(b));
    assert_eq!(
        (a.faces().count(), a.edges().count(), pa.len()),
        (b.faces().count(), b.edges().count(), pb.len()),
        "{what}: the faces, edges and vertices"
    );
    for (from, to) in [(&pa, &pb), (&pb, &pa)] {
        for p in from {
            assert!(
                to.iter().any(|q| (*p - *q).norm() < 1e-9),
                "{what}: a vertex at {p:?} in one body alone"
            );
        }
    }
}

/// Whether the pair is left out at `Interval` at ε = 1e-12, because one
/// of its rims refuses there blended by itself
/// (`work/band/some-closed-rims-refuse-at-interval-at-eps-1e-12.md`,
/// `work/embedsmooth/a-contact-edges-touch-encloses-microns-at-interval-at-eps-1e-12.md`).
/// What is still held is that the pair does not build either.
fn left_out<T: Decide + Bounds + topo::AtRestPolicy>(
    what: &str,
    verb: Verb,
    body: &Body<T>,
    rims: [&[EdgeKey]; 2],
    size: f64,
) -> bool {
    if !tightest_interval::<T>() || rims.iter().all(|rim| verb.run(body, rim, size).is_ok()) {
        return false;
    }
    assert!(
        verb.run(body, &rims.concat(), size).is_err(),
        "{what}: built, though one of its rims refuses alone"
    );
    stood_down(
        what,
        "that the two rims blend in one call: one of them refuses alone",
    );
    true
}

/// **The two rims `a` and `b` blend in one call**, requested in either
/// order, as in two calls in either order, each at `dv`, or the pair is
/// [`left_out`].
fn composes<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
    what: &str,
    verb: Verb,
    body: &Body<T>,
    [a, b]: [&[EdgeKey]; 2],
    (size, dv): (f64, f64),
) {
    let what = format!("{what}, {verb:?} at {}", core::any::type_name::<T>());
    if left_out(&what, verb, body, [a, b], size) {
        return;
    }
    let edges = [a, b].concat();
    let one = verb
        .run(body, &edges, size)
        .unwrap_or_else(|e| panic!("{what}: one call builds, got {:?}", e.error));
    let (v1, w1) = check(&what, body, &edges, &one, dv);
    let turned = verb
        .run(body, &[b, a].concat(), size)
        .unwrap_or_else(|e| panic!("{what}, b before a: builds, got {:?}", e.error));
    same_cells(&what, &one.body, &turned.body);
    for (order, [first, second]) in [("a then b", [a, b]), ("b then a", [b, a])] {
        let what = format!("{what}, {order}");
        let mid = verb
            .run(body, first, size)
            .unwrap_or_else(|e| panic!("{what}: the first call builds, got {:?}", e.error));
        let mid = Body::clone(&mid.body);
        // The second rim keeps its keys: the first carve does not reach it.
        let two = verb
            .run(&mid, second, size)
            .unwrap_or_else(|e| panic!("{what}: the second call builds, got {:?}", e.error));
        same_cells(&what, &one.body, &two.body);
        let (v2, w2) = volume(&two.body);
        assert!(
            (v1 - v2).abs() <= w1 + w2 + 1e-12,
            "{what}: one call's volume {v1} is the two calls' {v2}"
        );
    }
}

const SIZE: f64 = 0.1;

const BOSS_R: f64 = 0.8;

/// A round boss of `n` arcs standing `h` out of a plate's top at
/// `z = 0.5`, with its base rim and its top rim.
fn boss<T: Decide + Bounds + topo::AtRestPolicy>(
    n: u32,
    h: f64,
) -> (Body<T>, Vec<EdgeKey>, Vec<EdgeKey>) {
    let body = boolean(
        BooleanOp::Union,
        solid::<T>(&[rectangle(2.0, 1.5)], 0.0, 0.5),
        solid::<T>(&[circle((0.0, 0.0), BOSS_R, n, 0.0)], 0.2, 0.3 + h),
    );
    let (base, top) = (
        circle_rim(&body, 0.5, BOSS_R),
        circle_rim(&body, 0.5 + h, BOSS_R),
    );
    assert_eq!([base.len(), top.len()], [n as usize; 2], "the boss's rims");
    (body, base, top)
}

/// What a boss's two rims move: the base is filled, the top cut.
fn boss_dv(verb: Verb) -> f64 {
    verb.circle(BOSS_R, false, SIZE) - verb.circle(BOSS_R, true, SIZE)
}

/// **A round boss's top and base blend in one call**: the base a ladder
/// rim, the top an annulus, on the wall between them, whose seams run
/// from the one to the other and are cut by both.
#[test]
fn a_bosss_top_and_base_blend_in_one_call() {
    fn row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(n: u32) {
        let (body, base, top) = boss::<T>(n, 1.0);
        for verb in [Fillet, Chamfer] {
            let what = format!("a boss of {n} arcs");
            composes(&what, verb, &body, [&base, &top], (SIZE, boss_dv(verb)));
        }
    }
    row::<f64>(3);
    row::<Interval>(2);
}

/// **The boss's fillet alone, at `f64`**, quick enough for every run.
#[test]
fn a_bosss_top_and_base_fillet_in_one_call_at_f64() {
    let (body, base, top) = boss::<f64>(2, 1.0);
    let edges = [base, top].concat();
    let out = Fillet
        .run(&body, &edges, SIZE)
        .unwrap_or_else(|e| panic!("one call builds, got {:?}", e.error));
    check("a boss", &body, &edges, &out, boss_dv(Fillet));
}

/// **Every edge of a plate with a boss fillets in one call.** The
/// plate's box, rounded, is Steiner's: its inner box grown by the ball.
#[test]
fn every_edge_of_a_bossed_plate_fillets_in_one_call() {
    let (body, _, _) = boss::<f64>(2, 1.0);
    let edges = every_edge(&body);
    let out = Fillet
        .run(&body, &edges, SIZE)
        .unwrap_or_else(|e| panic!("every edge builds, got {:?}", e.error));
    let (r, [a, b, c]) = (SIZE, [4.0, 3.0, 0.5].map(|l: f64| l - 2.0 * SIZE));
    let rounded = a * b * c
        + 2.0 * r * (a * b + b * c + c * a)
        + PI * r * r * (a + b + c)
        + 4.0 / 3.0 * PI * r * r * r;
    let dv = rounded - 4.0 * 3.0 * 0.5 + boss_dv(Fillet);
    check("a bossed plate's every edge", &body, &edges, &out, dv);
}

/// **A counterbore's step blends at both of its rims in one call**: one
/// plane whose outer cycle is the wide wall's foot, a concave annulus,
/// and whose ring is the narrow bore's mouth, a convex ladder. The bore
/// is off the wide wall's centre, so the two rims share no azimuth.
#[test]
fn a_counterbores_step_blends_at_both_rims_in_one_call() {
    fn row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(n: u32) {
        let at = (0.1, 0.05);
        let block = solid::<T>(&[rectangle(1.0, 1.0)], 0.0, 2.0);
        let wide = solid::<T>(&[circle((0.0, 0.0), 0.7, n, 0.3)], 1.5, 1.0);
        let narrow = solid::<T>(&[circle(at, 0.3, n, 1.0)], -0.5, 3.0);
        let cut = BooleanOp::Subtract;
        let body = boolean(cut, boolean(cut, block, wide), narrow);
        let foot = circle_rim(&body, 1.5, 0.7);
        let mouth = rim_where(&body, 1.5, |p| {
            ((p.x - at.0).hypot(p.y - at.1) - 0.3).abs() < 1e-9
        });
        assert_eq!(
            [foot.len(), mouth.len()],
            [n as usize; 2],
            "the step's rims"
        );
        for verb in [Fillet, Chamfer] {
            let dv = verb.circle(0.7, true, SIZE) - verb.circle(0.3, false, SIZE);
            let what = format!("a counterbore of {n} arcs");
            composes(&what, verb, &body, [&foot, &mouth], (SIZE, dv));
        }
    }
    row::<f64>(3);
    row::<Interval>(2);
}

/// The rounded rectangle through the discs.
fn window() -> Outline {
    rect(1.0, 0.6, [0.3; 4])
}

/// How far from the centre [`window`] reaches: a corner arc's far point,
/// inside the arc.
fn window_reach() -> f64 {
    0.7_f64.hypot(0.3) + 0.3
}

/// A disc of radius `rho` as `n` arcs, `z ∈ [0, 0.5]`, the window
/// through it, with the disc's two rims and the window's two.
fn disc<T: Decide + Bounds + topo::AtRestPolicy>(
    rho: f64,
    n: u32,
) -> (Body<T>, Vec<EdgeKey>, Vec<EdgeKey>) {
    let o = window();
    let rim = circle((0.0, 0.0), rho, n, 0.0);
    let body = solid::<T>(&[rim, reversed(&o.chain)], 0.0, 0.5);
    let both = |keep: &dyn Fn(Point3<f64>) -> bool| -> Vec<EdgeKey> {
        [0.0, 0.5]
            .into_iter()
            .flat_map(|z| rim_where(&body, z, keep))
            .collect()
    };
    let outer = both(&|p| (p.x.hypot(p.y) - rho).abs() < 1e-9);
    let inner = both(&|p| o.sd((p.x, p.y)).abs() < 1e-9);
    assert_eq!(
        [outer.len(), inner.len()],
        [2 * n as usize, 16],
        "the disc's rims and the window's"
    );
    (body, outer, inner)
}

fn disc_dv(verb: Verb, rho: f64, size: f64) -> f64 {
    -2.0 * (verb.circle(rho, true, size) + verb.outline(&window(), false, size))
}

/// **A disc's rims and those of the rounded window through it blend in
/// one call**: on each cap the disc's rim is an annulus, the outer
/// cycle, and the window's a mixed rim, its ring.
#[test]
fn a_disc_and_the_window_through_it_blend_in_one_call() {
    fn row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(n: u32) {
        let (body, outer, inner) = disc::<T>(1.5, n);
        for verb in [Fillet, Chamfer] {
            let what = format!("a disc of {n} arcs");
            let dv = disc_dv(verb, 1.5, SIZE);
            composes(&what, verb, &body, [&outer, &inner], (SIZE, dv));
        }
    }
    row::<f64>(3);
    row::<Interval>(2);
}

/// The teardrop about a circle of radius [`BOSS_R`] at the origin and
/// one of radius `0.4` at `x = 1.6`: two tangent lines and two arcs.
fn teardrop() -> Loop {
    let (big, small, d) = (BOSS_R, 0.4, 1.6);
    let c = (big - small) / d;
    let (s, phi) = ((1.0_f64 - c * c).sqrt(), f64::acos(c));
    vec![
        ((big * c, -big * s), 0.0),
        ((d + small * c, -small * s), (phi / 2.0).tan()),
        ((d + small * c, small * s), 0.0),
        ((big * c, big * s), ((PI - phi) / 2.0).tan()),
    ]
}

/// **A boss's top and its foot blend in one call where the foot runs on
/// round a lower lug**: the foot is a teardrop, a mixed rim, and its one
/// arc on the boss's wall shares that wall with the top, an annulus.
#[test]
fn a_bosss_top_above_a_lugs_foot_blends_in_one_call() {
    fn row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>() {
        // The boss's two arcs meet where the lug's sides touch it.
        let [(p, _), _, _, (q, big)] = teardrop()[..] else {
            unreachable!("four pieces")
        };
        let round = vec![(p, 1.0 / big), (q, big)];
        let add = BooleanOp::Union;
        let lug = solid::<T>(&[teardrop()], 0.2, 0.9);
        let post = solid::<T>(&[round], 0.2, 1.5);
        let plate = solid::<T>(&[rectangle(4.0, 3.0)], 0.0, 0.5);
        let body = boolean(add, boolean(add, lug, post), plate);
        let top = circle_rim(&body, 1.7, BOSS_R);
        let foot = rim_where(&body, 0.5, |p| p.x.abs() < 3.0 && p.y.abs() < 2.0);
        assert_eq!([top.len(), foot.len()], [2, 4], "the top and the foot");
        // The teardrop's length is its lines' and its arcs', and its
        // whole turn moves the section's centroid out by `d`.
        let (small, d, phi) = (0.4, 1.6_f64, f64::acos(0.25));
        let line = (d * d - (BOSS_R - small) * (BOSS_R - small)).sqrt();
        let length = 2.0 * (line + phi * small + (PI - phi) * BOSS_R);
        for verb in [Fillet, Chamfer] {
            let (area, out) = verb.section(SIZE);
            let dv = area * (length + 2.0 * PI * out) - verb.circle(BOSS_R, true, SIZE);
            let what = "a boss over a lug";
            composes(what, verb, &body, [&foot, &top], (SIZE, dv));
        }
    }
    row::<f64>();
    row::<Interval>();
}

/// A refusal is a clearance meter's: a definite margin, not positive,
/// or an escalation of that decision.
fn met_at_a_meter(what: &str, e: &BlendError) {
    match e {
        BlendError::RingClearance { .. } | BlendError::FaceClearanceUncertified { .. } => {}
        BlendError::Escalated {
            decision: BlendDecision::RingClearance | BlendDecision::FaceClearance,
            ..
        } => {}
        e => panic!("{what}: refuses at a clearance meter, got {e:?}"),
    }
}

/// **Two bands refuse at a clearance meter where they meet on the face
/// that they share**, and build where they are apart: up a boss's wall,
/// and across a disc's cap where the window's corners come nearest its
/// rim, off every vertex. Past one another entirely, they still refuse.
///
/// The disc's bands build a tenth of the blend's size apart and not
/// nearer: the reach's bound between two bands on a plane runs out of
/// cells before they touch
/// (`work/band/the-reach-refuses-two-bands-a-little-apart-on-a-plane.md`).
/// On the boss's wall they build down to the band of ε.
#[test]
fn two_bands_that_meet_on_their_shared_face_refuse_at_a_meter() {
    fn row<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(
        what: &str,
        gaps: &[f64],
        at: impl Fn(Verb, f64) -> (Body<T>, [Vec<EdgeKey>; 2], f64),
    ) {
        for verb in [Fillet, Chamfer] {
            for &gap in gaps {
                let (body, [a, b], dv) = at(verb, gap);
                let edges = [a.clone(), b.clone()].concat();
                let what = format!(
                    "{what}, {verb:?}, {gap:e} between the bands, at {}",
                    core::any::type_name::<T>()
                );
                if gap > 0.0 && left_out(&what, verb, &body, [&a, &b], SIZE) {
                    continue;
                }
                match verb.run(&body, &edges, SIZE) {
                    Ok(out) => {
                        assert!(gap > 0.0, "{what}: built");
                        check(&what, &body, &edges, &out, dv);
                    }
                    Err(e) => {
                        assert!(gap <= 0.0, "{what}: refused, {:?}", e.error);
                        met_at_a_meter(&what, &e.error);
                    }
                }
            }
        }
    }
    fn both<T: Decide + Bounds + CertifiedBounds + topo::CertifiedPolicy>(met: &[f64]) {
        let gaps = |apart: f64| [&[apart], met].concat();
        row::<T>("a boss", &gaps(1e3 * tol().eps()), |verb, gap| {
            let (body, a, b) = boss::<T>(2, 2.0 * SIZE + gap);
            (body, [a, b], boss_dv(verb))
        });
        row::<T>("a disc", &gaps(0.01), |verb, gap| {
            let rho = window_reach() + 2.0 * SIZE + gap;
            let (body, a, b) = disc::<T>(rho, 3);
            (body, [a, b], disc_dv(verb, rho, SIZE))
        });
    }
    let eps = tol().eps();
    both::<f64>(&[0.0, -5.0 * eps, -0.01, -1.5 * SIZE]);
    both::<Interval>(&[0.0, -0.01]);
}

/// **An off-centre hole is read at its rim's trim, off every station**:
/// a cylinder of radius 20 mm with a hole of radius 10 mm about
/// `x = 3 mm`, the two rims nearest where neither has a vertex. The gap
/// between them is 7 mm, so bands of 3.5 mm touch, and the screen, which
/// reads the gap at stations, reads it a little wide. The exact read of
/// each rim's strip against the other's trim refuses.
#[test]
fn an_off_centre_holes_rim_is_read_at_its_trim() {
    let (rho, r, x) = (0.020, 0.010, 0.003);
    let outer = circle((0.0, 0.0), rho, 2, 0.4);
    let hole = reversed(&circle((x, 0.0), r, 2, 0.4));
    let body = solid::<f64>(&[outer, hole], 0.0, 0.02);
    let cap = rim_where(&body, 0.02, |_| true);
    assert_eq!(cap.len(), 4, "the cap's two rims");
    for verb in [Fillet, Chamfer] {
        let Err(e) = verb.run(&body, &cap, 0.0035) else {
            panic!("{verb:?}: bands that touch built");
        };
        assert!(
            matches!(e.error, BlendError::RingClearance { bounded: false, .. }),
            "{verb:?}: refuses at the exact read of the trim, got {:?}",
            e.error
        );
        let clear = verb
            .run(&body, &cap, 0.003)
            .unwrap_or_else(|e| panic!("{verb:?}: bands 1 mm apart build, got {:?}", e.error));
        let dv = -verb.circle(rho, true, 0.003) - verb.circle(r, false, 0.003);
        check("an off-centre hole", &body, &cap, &clear, dv);
    }
}
