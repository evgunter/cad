//! **The NURBS × NURBS section** (`geom_brep::ssi::Section`): one complete
//! operation read at a seed (`branch_at`) or whole (`all`), certified by
//! the two-chart tube.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface};
use geom_brep::offset_fit::approx_offset_surface_at;
use geom_brep::ssi::BranchEnd;
use geom_brep::{BoundaryChart, Section, SsiDomain, SsiError, SsiTube};
use geom_core::Point3;
use geom_core::spline::KnotVector;

use crate::shared::tol::{band, eps};

/// A bilinear patch through four corners, `(u, v) ∈ [u0, u1] × [v0, v1]`.
fn bilinear(corners: [[f64; 3]; 4], u: (f64, f64), v: (f64, f64)) -> NurbsSurface<f64> {
    let k = |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, b, b], 1).unwrap();
    let [p00, p10, p01, p11] = corners.map(|c| Point3::new(c[0], c[1], c[2]));
    NurbsSurface::new(k(u), k(v), vec![p00, p01, p10, p11], vec![1.0; 4]).unwrap()
}

/// `z = c·x·y` over the unit square: `S₁(u, v) = (u, v, c·u·v)`.
const C: f64 = 0.4;
/// `x = ½ + e·y·z`: `S₂(u, v) = (½ + e·u·v, u, v)`.
const E: f64 = 0.3;

fn saddle() -> NurbsSurface<f64> {
    bilinear(
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, C],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
    )
}

/// The second patch over `y ∈ [−0.2, 1.2]`, `z ∈ [−0.5, 1.5]`.
fn upright() -> NurbsSurface<f64> {
    let x = |y: f64, z: f64| 0.5 + E * y * z;
    let (y0, y1, z0, z1) = (-0.2, 1.2, -0.5, 1.5);
    bilinear(
        [
            [x(y0, z0), y0, z0],
            [x(y1, z0), y1, z0],
            [x(y0, z1), y0, z1],
            [x(y1, z1), y1, z1],
        ],
        (y0, y1),
        (z0, z1),
    )
}

/// The crease in closed form: on `y`, `x = ½ / (1 − c·e·y²)` and
/// `z = c·x·y`.
fn crease(y: f64) -> Point3<f64> {
    let x = 0.5 / (1.0 - C * E * y * y);
    Point3::new(x, y, C * x * y)
}

fn domain() -> SsiDomain {
    SsiDomain {
        center: Point3::new(0.5, 0.5, 0.5),
        half_extent: 2.0,
        extent: 1.0,
        floor_scale: 1.0,
    }
}

/// The largest distance of a carrier's dense samples from the closed
/// form at the same `y`.
fn off_crease(c: &Curve3<f64>, (t0, t1): (f64, f64)) -> f64 {
    (0..=400)
        .map(|i| {
            let p = c.eval(t0 + (t1 - t0) * f64::from(i) / 400.0);
            p.distance(crease(p.y))
        })
        .fold(0.0, f64::max)
}

/// **Two bilinear patches crossing at a crease: built and certified, and
/// the carrier is the closed form.** `all` finds one branch, from the
/// saddle's `v = 0` side to its `v = 1` side, certified by the two-chart
/// tube, within ε of the closed form everywhere; `branch_at` the crease's
/// middle returns it.
#[test]
fn two_bilinear_patches_cross_at_their_closed_form() {
    let (s1, s2) = (saddle(), upright());
    let mut section = Section::of(&s1, &s2, domain(), band()).expect("the section");
    let at = section
        .branch_at(crease(0.5))
        .expect("the branch through the crease's middle")
        .clone();
    assert!(
        matches!(at.certificate().tube, SsiTube::TwoChart { .. }),
        "limb 3 is the two-chart tube: {:?}",
        at.certificate().tube
    );
    let off = off_crease(at.carrier(), at.params());
    assert!(
        off <= 2.0 * eps(),
        "the carrier is {off:e} m off the closed form"
    );
    let BranchEnd::Rim { from, to } = at.end else {
        panic!("an open branch between crossings, got {:?}", at.end);
    };
    for p in [from, to] {
        assert_eq!(
            p.chart,
            BoundaryChart::First,
            "it ends on the saddle's sides: {p:?}"
        );
    }
    let v1 = section
        .crossings()
        .expect("the boundary pass")
        .into_iter()
        .find(|p| p.side.end == geom_brep::ChartEnd::High)
        .expect("the crossing on the saddle's v = 1 side");
    let want = crease(1.0).x;
    assert!(
        (v1.t - want).abs() <= eps(),
        "the v = 1 crossing is at u = {:e}, the closed form's {want:e}",
        v1.t
    );
    let whole = section.all().expect("every branch");
    assert_eq!(whole.branches.len(), 1, "one crease");
    assert_eq!(
        whole.branches[0].params(),
        at.params(),
        "`all` keeps the branch `branch_at` certified"
    );
    assert!(
        whole.exhaustiveness.accounted > 0,
        "{}",
        whole.exhaustiveness
    );
}

/// **A traced spline-pair branch's certificate is rest's, bit for bit**
/// (C2): the crease of the saddle and the upright patch, traced and then
/// read again from the carrier alone. On a pair the two charts' images
/// share one list of knots, the union of what each asks, so the image
/// the trace certified on each chart is the pair's (`nurbs_pair_limbs`
/// derives both again), and the single-wall mint's image of the same
/// carrier is the same curve in the chart on its own knots. Rest reads
/// the trace's three limbs to the bit.
///
/// Red against: a trace that keeps pcurves fitted through its own
/// marched chart points, and a pair lane at rest that images each chart
/// alone (its limb 3 then pairs other spans than the trace's).
#[test]
fn a_traced_pair_branchs_certificate_is_rests_bit_for_bit() {
    let (s1, s2) = (saddle(), upright());
    let mut section = Section::of(&s1, &s2, domain(), band()).expect("the section");
    let at = section.branch_at(crease(0.5)).expect("the branch").clone();
    let rest = geom_brep::nurbs_pair_limbs(
        at.carrier(),
        at.params(),
        &s1,
        &s2,
        geom_core::test_support::fixture_lever(domain().extent),
        band(),
    )
    .unwrap_or_else(|e| panic!("the branch certifies at rest: {e:?}"));
    let cert = &at.certificate();
    assert_eq!(
        (
            cert.on_locus_max.to_bits(),
            cert.hull_sup.to_bits(),
            cert.tube_transversality.to_bits(),
            cert.tube_boxes,
            format!("{:?}", cert.tube),
        ),
        (
            rest.on_locus_max.to_bits(),
            rest.hull_sup.to_bits(),
            rest.tube_transversality.to_bits(),
            rest.tube_boxes,
            format!("{:?}", rest.tube),
        ),
        "rest reads the trace's certificate"
    );
    // The single-wall image of each chart is the pair's curve there.
    for (name, wall, traced) in [
        ("the saddle", &s1, at.pcurve_a.as_ref().expect("its image")),
        ("the upright", &s2, at.pcurve_b.as_ref().expect("its image")),
    ] {
        let minted = geom_brep::FittedLane::<f64>::certified()
            .general_image(
                at.carrier(),
                at.params(),
                &geom::Surface::Nurbs(std::sync::Arc::new(wall.clone())),
                band(),
            )
            .unwrap_or_else(|e| panic!("{name}: the mint images the carrier: {e:?}"));
        // The mint admits its fit (`Pcurve::Fitted`); the bits are the held net's.
        let minted = match minted.pcurve() {
            fit @ geom_brep::Pcurve::Fitted(_) => fit.net().expect("a fit holds its net"),
            _ => panic!("{name}: the mint's row is an admitted fit"),
        };
        let (t0, t1) = at.params();
        let apart = (0..=64)
            .map(|i| {
                let t = t0 + (t1 - t0) * f64::from(i) / 64.0;
                traced.eval(t).distance(minted.eval(t))
            })
            .fold(0.0, f64::max);
        assert!(
            apart <= 1e-12,
            "{name}: the single-wall image is the pair's curve in the chart: {apart:e} apart"
        );
    }
}

/// A biquadratic graph `z = g(x) + k(y)` over `xs × ys`, `(u, v) = (x,
/// y)`, `g` and `k` quadratics given by their coefficients.
fn graph(xs: (f64, f64), ys: (f64, f64), g: [f64; 3], k: [f64; 3]) -> NurbsSurface<f64> {
    let knots = |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, a, b, b, b], 2).unwrap();
    let q = |c: [f64; 3], x: f64| c[0] + c[1] * x + c[2] * x * x;
    let dq = |c: [f64; 3], x: f64| c[1] + 2.0 * c[2] * x;
    // A quadratic's Bernstein coefficients on [a, b].
    let bern =
        |c: [f64; 3], (a, b): (f64, f64)| [q(c, a), q(c, a) + 0.5 * (b - a) * dq(c, a), q(c, b)];
    let (gb, kb) = (bern(g, xs), bern(k, ys));
    let at = |(a, b): (f64, f64), i: usize| a + 0.5 * (b - a) * i as f64;
    let control = (0..9)
        .map(|n| {
            let (i, j) = (n / 3, n % 3);
            Point3::new(at(xs, i), at(ys, j), gb[i] + kb[j])
        })
        .collect();
    NurbsSurface::new(knots(xs), knots(ys), control, vec![1.0; 9]).unwrap()
}

/// `z = A·(x − ½)²` over the unit square.
const A: f64 = 1.0;

fn trough() -> NurbsSurface<f64> {
    graph((0.0, 1.0), (0.0, 1.0), [0.25 * A, -A, A], [0.0; 3])
}

/// The tilted plane `z = H + G·y` over `[−0.2, 1.2]²`, which cuts the
/// trough in two branches, `x = ½ ± √((H + G·y)/A)`.
const H: f64 = 0.04;
const G: f64 = 0.05;

fn tilted() -> NurbsSurface<f64> {
    graph((-0.2, 1.2), (-0.2, 1.2), [0.0; 3], [H, G, 0.0])
}

/// The trough's two branches at `y`, low `x` first.
fn branches_at(y: f64) -> [Point3<f64>; 2] {
    let r = ((H + G * y) / A).sqrt();
    let z = H + G * y;
    [Point3::new(0.5 - r, y, z), Point3::new(0.5 + r, y, z)]
}

/// **`all` finds every branch of a pair with two.** The trough and the
/// tilted plane cross in two branches, each from the trough's `v = 0`
/// side to its `v = 1` side: both are found, certified, and within ε of
/// their closed forms, and the accounting closes over the product of the
/// two rectangles.
#[test]
fn all_finds_both_branches_of_a_trough_cut_twice() {
    let (s1, s2) = (trough(), tilted());
    let whole = Section::of(&s1, &s2, domain(), band())
        .expect("the section")
        .all()
        .expect("every branch");
    assert_eq!(whole.branches.len(), 2, "two branches");
    for (k, b) in whole.branches.iter().enumerate() {
        let off = (0..=200)
            .map(|i| {
                let p = b
                    .carrier()
                    .eval(b.params().0 + (b.params().1 - b.params().0) * f64::from(i) / 200.0);
                let [lo, hi] = branches_at(p.y);
                p.distance(lo).min(p.distance(hi))
            })
            .fold(0.0, f64::max);
        assert!(
            off <= 2.0 * eps(),
            "branch {k} is {off:e} m off its closed form"
        );
    }
    let sides: Vec<f64> = whole
        .branches
        .iter()
        .map(|b| b.carrier().eval(b.params().0).x)
        .collect();
    assert!(
        (sides[0] - 0.5) * (sides[1] - 0.5) < 0.0,
        "one branch on each side of the trough's floor: {sides:?}"
    );
    assert!(
        whole.exhaustiveness.accounted > 0,
        "{}",
        whole.exhaustiveness
    );
}

/// **`branch_at` returns the branch whose certified tube holds the
/// seed.** A seed on each branch returns that branch, the one `all`
/// certifies there; a seed on the plane between them settles
/// onto one of the two, and the answer is that one.
#[test]
fn branch_at_answers_the_branch_its_seed_settles_on() {
    let (s1, s2) = (trough(), tilted());
    let whole = Section::of(&s1, &s2, domain(), band())
        .expect("the section")
        .all()
        .expect("every branch");
    let mut section = Section::of(&s1, &s2, domain(), band()).expect("the section");
    for (k, seed) in branches_at(0.4).into_iter().enumerate() {
        let b = section
            .branch_at(seed)
            .expect("the branch through the seed");
        let p = b.carrier().eval(0.5 * (b.params().0 + b.params().1));
        let [lo, hi] = branches_at(p.y);
        let near = if k == 0 { lo } else { hi };
        assert!(
            p.distance(near) <= 2.0 * eps(),
            "seed {k} answered the other branch: its middle is at {p:?}"
        );
    }
    let between = Point3::new(0.6, 0.5, H + G * 0.5);
    let b = section.branch_at(between).expect("a branch").clone();
    let q = b.carrier().eval(0.5 * (b.params().0 + b.params().1));
    let one = whole.branches.iter().any(|w| {
        let p = w.carrier().eval(0.5 * (w.params().0 + w.params().1));
        (p.x - 0.5).signum() == (q.x - 0.5).signum()
    });
    assert!(one, "the seed between them answered no branch `all` found");
    // Measured: the seed at x = 0.6 settles onto the high branch, the
    // nearer (x ≈ 0.755 at y = ½), its middle on the closed form.
    let [_, hi] = branches_at(q.y);
    assert!(
        q.distance(hi) <= 2.0 * eps(),
        "the seed between them answered the high branch: its middle is at {q:?}"
    );
    assert!(
        matches!(b.certificate().tube, SsiTube::TwoChart { .. }),
        "the answer is certified by the two-chart tube"
    );
}

/// **A far seed is answered by the branch Newton reaches.** No distance
/// gate: a seed half a metre above the trough, nearer neither branch
/// than the section's own size, settles onto one of the two, and that
/// branch is the answer (the ruling's one unproven step; the caller's
/// seed proximity is the backstop, not this door).
#[test]
fn a_far_seed_returns_the_branch_newton_reaches() {
    let (s1, s2) = (trough(), tilted());
    let mut section = Section::of(&s1, &s2, domain(), band()).expect("the section");
    let far = Point3::new(0.9, 0.5, 0.5);
    let b = section
        .branch_at(far)
        .expect("a branch, however far the seed");
    let q = b.carrier().eval(0.5 * (b.params().0 + b.params().1));
    // Measured: Newton reaches the high branch, its middle on the
    // closed form, about 0.44 m from the seed.
    let [_, hi] = branches_at(q.y);
    assert!(
        q.distance(hi) <= 2.0 * eps(),
        "the far seed answered the high branch: its middle is at {q:?}"
    );
    assert!(
        q.distance(far) > 0.4,
        "the seed was far: {}",
        q.distance(far)
    );
}

/// **A near-tangent pair refuses at the seed.** `z = (x − ½)²` and
/// `z = h + (y − ½)²` with `h` far inside the band cross in two
/// branches that all but touch where both surfaces are level, at the
/// patches' centre: the section is built, its crossings far from there
/// transversal, and a seed at the centre settles where the two normals
/// agree within the band, which the section's own transversality
/// decision refuses.
#[test]
fn a_near_tangent_pair_refuses_at_the_seed() {
    let h = 1e-6 * eps() * eps();
    let s1 = graph((0.0, 1.0), (0.0, 1.0), [0.25, -1.0, 1.0], [0.0; 3]);
    let s2 = graph((0.1, 0.9), (-0.2, 1.2), [0.0; 3], [h + 0.25, -1.0, 1.0]);
    let mut section = Section::of(&s1, &s2, domain(), band()).expect("the section");
    let e = section
        .branch_at(Point3::new(0.5, 0.5, 0.0))
        .expect_err("a seed where the two surfaces are tangent");
    assert!(
        matches!(
            e,
            SsiError::TransversalityBand { .. }
                | SsiError::ArmCollapsed { .. }
                | SsiError::Escalated {
                    decision: geom_brep::TraceDecision::Transversality
                        | geom_brep::TraceDecision::TransversalityArm,
                    ..
                }
        ),
        "the seed's transversality refuses: {e:?}"
    );
}

/// The offset fit of `base` at `d`, certified to the run's ε: the
/// approximating surface the offset door mints, as its spline chart.
fn fit(base: NurbsSurface<f64>, d: f64) -> NurbsSurface<f64> {
    let s = approx_offset_surface_at(std::sync::Arc::new(base), d, eps(), band())
        .expect("the offset fit certifies");
    s.fit().clone()
}

/// **Two fits crossing at a crease.** Two planar walls meeting at a right
/// angle, `x = 0` and `y = 0`, each offset by `d` into the corner as the
/// offset door mints it, a fit; the section of the two fits is the line
/// `x = y = d`, and `branch_at` the old crease's middle certifies it
/// there, from the first fit's `v = 0` side to its `v = 1` side.
#[test]
fn two_fits_cross_at_their_offset_crease() {
    let d = 0.05;
    let a = bilinear(
        [
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
    );
    // `S_u × S_v` is `−y` on the second wall, so `−d` moves it into the
    // corner; it runs past the first in height, so the section's ends
    // are the first fit's sides alone.
    let b = bilinear(
        [
            [0.0, 0.0, -0.2],
            [1.0, 0.0, -0.2],
            [0.0, 0.0, 1.2],
            [1.0, 0.0, 1.2],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
    );
    let (fa, fb) = (fit(a, d), fit(b, -d));
    let mut section = Section::of(&fa, &fb, domain(), band()).expect("the section");
    let branch = section
        .branch_at(Point3::new(0.0, 0.0, 0.5))
        .expect("the branch through the old crease's middle");
    let (t0, t1) = branch.params();
    let off = (0..=100)
        .map(|i| {
            let p = branch.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 100.0);
            (p.x - d).abs().max((p.y - d).abs())
        })
        .fold(0.0, f64::max);
    assert!(off <= 2.0 * eps(), "the carrier is {off:e} m off x = y = d");
    let (z0, z1) = (branch.carrier().eval(t0).z, branch.carrier().eval(t1).z);
    assert!(
        z0.min(z1).abs() <= eps() && (z0.max(z1) - 1.0).abs() <= eps(),
        "it spans the first fit's height: z from {z0} to {z1}"
    );
}

/// **Two fits sharing a smooth seam refuse at the seed, by the section's
/// own transversality decision** — the case
/// `work/shell/two-fits-sharing-a-smooth-seam-disagree-by-their-certificates.md`
/// owns, in its plainest form: two coplanar walls, `z = 0` over
/// `x ≤ 0` and over `x ≥ 0`, offset alike. Planar walls fit exactly, so
/// the two fits meet along their shared offset row tangent to each
/// other, and the seam's seed settles where the section's
/// transversality is zero.
#[test]
fn two_fits_sharing_a_smooth_seam_refuse_at_the_seed() {
    let d = 0.05;
    let left = bilinear(
        [
            [-1.0, 0.0, 0.0],
            [0.0, 0.0, 0.0],
            [-1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
    );
    let right = bilinear(
        [
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [1.0, 1.0, 0.0],
        ],
        (0.0, 1.0),
        (0.0, 1.0),
    );
    let (fl, fr) = (fit(left, d), fit(right, d));
    let mut section = Section::of(&fl, &fr, domain(), band()).expect("the section");
    let e = section
        .branch_at(Point3::new(0.0, 0.5, d))
        .expect_err("two fits tangent along their seam");
    assert!(
        matches!(
            e,
            SsiError::TransversalityBand { .. }
                | SsiError::ArmCollapsed { .. }
                | SsiError::Escalated {
                    decision: geom_brep::TraceDecision::Transversality
                        | geom_brep::TraceDecision::TransversalityArm,
                    ..
                }
        ),
        "the seed's transversality refuses: {e:?}"
    );
}

/// The cells `all` may examine reading the small loop below; it reads
/// it in about 2 000 at every run's ε (1 959 to 2 007).
const SMALL_LOOP_CELLS: u32 = 4_000;

/// **A loop a millimetre across is read whole within a few thousand
/// cells.** The bowl `z = (x − ½)² + (y − ½)²` and the level sheet
/// `z = r²` over a wider square, `r = 10⁻³`, meet on one closed loop of
/// radius `r` about the bowl's bottom. The accounting's residual reads each cell over the wall's
/// first-order box met with its restricted net, which closes on the
/// bottom as fast as the cells shrink, so the cells about the loop clear
/// within [`SMALL_LOOP_CELLS`]. Red against the residual read over the
/// first-order box alone, which spends the whole cell budget
/// (`SsiError::CellBudget`) at `r = 10⁻²` already.
#[test]
fn a_millimetre_loop_is_read_within_a_few_thousand_cells() {
    let r: f64 = 1.0e-3;
    let bowl = graph((0.0, 1.0), (0.0, 1.0), [0.25, -1.0, 1.0], [0.25, -1.0, 1.0]);
    let sheet = graph((-0.2, 1.2), (-0.2, 1.2), [0.0; 3], [r * r, 0.0, 0.0]);
    let whole = Section::of(&bowl, &sheet, domain(), band())
        .expect("the section")
        .all()
        .expect("the loop is read whole");
    assert!(
        matches!(whole.branches.as_slice(), [b] if matches!(b.end, BranchEnd::Closed)),
        "one closed loop: {:?}",
        whole.branches.iter().map(|b| &b.end).collect::<Vec<_>>()
    );
    assert!(
        whole.exhaustiveness.examined <= SMALL_LOOP_CELLS,
        "the loop's reading examined {} cells",
        whole.exhaustiveness.examined
    );
}

/// **The seven rows read through the spline pair's doors certify where
/// the pair is.** The two patches moved by `d` along `y` and `z`, at the
/// far rows' ε and distances (`crate::shared::tol::FAR_ROWS`).
/// [`Section::branch_about`] and `pair_section`'s spline-pair arm
/// each read the pair about its own point and write back exactly: the
/// branch through the crease's middle lies on the moved closed form, and
/// the section's one arc has a witness there within its pad. Read in
/// world coordinates `branch_about` refuses from 520 m at the least ε (the
/// one-arc ladder, undecided). Red under
/// `SSI_MARCH_MUTANT=world-coordinates`.
#[test]
fn the_seven_rows_read_through_the_spline_pair_doors_certify_where_the_pair_is() {
    use geom::Surface;
    use geom_brep::{ChartedNurbs, Components, SectionRead, SsiLane};
    use geom_core::Vec3;
    use std::sync::Arc;
    let moved = |s: &NurbsSurface<f64>, d: f64| s.map_points(|p| p + Vec3::new(0.0, d, d));
    for (e, d) in crate::shared::tol::FAR_ROWS {
        let band = geom_core::Band::linear_at(geom_core::Tol::witness(), e).unwrap();
        let shift = Vec3::new(0.0, d, d);
        let off = |p: Point3<f64>| p.distance(crease(p.y - d) + shift);
        let (s1, s2) = (moved(&saddle(), d), moved(&upright(), d));
        let dom = SsiDomain {
            center: Point3::new(0.5, 0.5 + d, 0.5 + d),
            ..domain()
        };
        let branch = Section::branch_about(
            (&s1, ChartedNurbs::mint),
            (&s2, ChartedNurbs::mint),
            dom,
            band,
            crease(0.5) + shift,
        )
        .unwrap_or_else(|err| panic!("ε {e:e} at {d} m: the section, got {err:?}"))
        .unwrap_or_else(|err| panic!("ε {e:e} at {d} m: the branch, got {err:?}"));
        let at = branch
            .carrier()
            .eval(0.5 * (branch.params().0 + branch.params().1));
        assert!(
            off(at) <= 2.0 * e,
            "ε {e:e} at {d} m: the branch is {:e} m off the moved crease",
            off(at)
        );
        let (a, b) = (Surface::Nurbs(Arc::new(s1)), Surface::Nurbs(Arc::new(s2)));
        let Ok(SectionRead::Built(section)) =
            geom_brep::pair_section(&a, &b, None, Some(SsiLane::marched()), band)
        else {
            panic!("ε {e:e} at {d} m: the spline-pair arm builds the section")
        };
        let Components::Counted(listed) = section.components() else {
            panic!("ε {e:e} at {d} m: the spline pair lists its components")
        };
        assert_eq!(listed.len(), 1, "ε {e:e} at {d} m: one arc");
        let witness = listed[0].witness.expect("the arc has a witness");
        assert!(
            off(witness) <= listed[0].pad + 2.0 * e,
            "ε {e:e} at {d} m: the witness is {:e} m off the moved crease, its pad {:e}",
            off(witness),
            listed[0].pad
        );
    }
}
