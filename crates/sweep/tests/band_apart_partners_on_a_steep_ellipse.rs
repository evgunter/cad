//! **Two partners a dozen bands apart on a steep ellipse's flank, through
//! the public booleans.** A unit cylinder whose axis leans to `cos θ = 1/k` off
//! `z` meets the plane `z = 0` in an ellipse of aspect `k` (semi-axes
//! `k` along `x`, `1` along `y`). A block `Q × [−2, 0]` has that plane
//! for its top face, and `Q` is the rectangle `[0, k + 2] × [−2, 2]`
//! with two notches cut up from its bottom edge to `y = −0.3`, leaving a
//! finger between them. Both the notch nearer the ellipse's major vertex
//! and the finger are `g` = [`gap_bands`] bands wide, and they cross the
//! ellipse's lower arc where it is flattest against its radius (`x = k/√2`).
//!
//! The germ where the arc enters `Q` at `(0, 1)` faces two partners
//! `2g` apart along the arc: the wall the arc meets first, its true
//! neighbour, and the finger's far wall beyond it. Seen from the plane
//! through the ellipse's axis and either of them, the other lies only
//! `2g · sin ψ` off it, where `ψ` is the angle between the radius and
//! the tangent: `2k/(k² + 1)` there, 0.198 at `k = 10` and 0.033 at
//! `k = 60`. A travel margin that read that plane distance would leave
//! the `k = 10` pose (`g` 24 bands) in the escalation band, at 9.5, and
//! tie the `k = 60` pose (`g` 12 bands) `Zero`, at 0.8, and a tie would
//! fall back to the chord from the germ, which on the lower arc shrinks
//! toward the far wall and picks the wrong one.
//! The section table carries the plane × cylinder ellipse, so the join
//! orders the partners by their feet's travel along it
//! (`topo::GermJoinRead::FootTravel`), metered at the carrier's speed floor over
//! the window between the two feet: `2g` of arc, 48 bands at `k = 10`
//! and 24 at `k = 60`, clear of the band at both. A foot is orthogonal,
//! so a site moved across the conic keeps its foot and the order reads
//! no along-section slack. Both poses take the true neighbour and run on
//! to the finish, where the merge's pcurve span check meters the
//! finger's arc at the ellipse's speed over the arc itself, about `k/√2`
//! there (`geom::carrier_speed::speed_between`), so the `24ε` arc at
//! `k = 10` and the `12ε` arc at `k = 60` read forward and every op
//! builds at its closed form. The tier-3′ census reads the arc's length
//! at the same speed (`topo::CensusSpeedRead::Floor`), so at `k = 10`
//! every result is `SOUND`. At `k = 60` the census escalates one more
//! door, `geom::CarrierRead::Gap` at about `6ε`
//! (`work/hone/a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap.md`),
//! so there every result that finishes passes every other check at its
//! closed form and tier 3′ escalates there and nowhere else. Three of the six
//! do not finish: the at-rest gate refuses them beside the finger's `12ε` arc
//! (`work/embedgate/a-finger-under-sixteen-bands-wide-is-refused-at-rest-at-any-depth.md`).
//!
//! The volume each op must have is the block's share of the cylinder,
//! `∫∫_Q max(0, h(y) − x cot θ) dx dy` with `h = √(1 − y²)/sin θ`: the
//! cylinder's span on a vertical line, clipped to `z ≤ 0` (it never
//! reaches the block's floor, and its end caps lie past `Q`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI};

use crate::common::differential::{VOLUME_CLAIM, Verdict, every_op_both_orders, judged_within};
use crate::common::germ_pair;
use geom_core::{Tol, Vec3};
use sweep::test_support::finished;
use topo::{AtRestBody, BooleanResult};

/// The notch and finger widths, in bands of the run's ε: at `k = 10`
/// wide enough that the finger's two sites clear the slack, at `k = 60`
/// narrow enough that the plane distance would tie.
fn gap_bands(k: f64) -> f64 {
    if k == 10.0 { 24.0 } else { 12.0 }
}

/// How low the block reaches, and how high its notches are cut.
const FLOOR: f64 = -2.0;
const NOTCH_TOP: f64 = -0.3;

/// The cylinder's half-length: its caps lie past `Q` on either side.
fn half_length(k: f64) -> f64 {
    k + 10.0
}

/// `Q`'s notch walls, left to right: the wide notch `(x1, x2)`, the
/// finger `(x2, x3)`, the narrow notch `(x3, x4)`.
fn walls(k: f64, g: f64) -> [f64; 4] {
    let x3 = k * FRAC_1_SQRT_2;
    [x3 - g - 1.0, x3 - g, x3, x3 + g]
}

fn profile(k: f64, g: f64) -> Vec<(f64, f64)> {
    let [x1, x2, x3, x4] = walls(k, g);
    let x_end = k + 2.0;
    vec![
        (0.0, -2.0),
        (x1, -2.0),
        (x1, NOTCH_TOP),
        (x2, NOTCH_TOP),
        (x2, -2.0),
        (x3, -2.0),
        (x3, NOTCH_TOP),
        (x4, NOTCH_TOP),
        (x4, -2.0),
        (x_end, -2.0),
        (x_end, 2.0),
        (0.0, 2.0),
    ]
}

/// The unit cylinder about the origin, its axis leaned off `z` toward
/// `x` to `cos θ = 1/k`. Its seam lies in `y = 0`, where the ellipse
/// meets it at the major vertices, off `Q`'s notches.
fn cylinder(k: f64) -> AtRestBody<f64> {
    let c = germ_pair::cyl(1.0, half_length(k));
    let leaned = germ_pair::spin(&c, Vec3::unit_y(), (1.0 / k).acos());
    finished("the cylinder", leaned, Tol::witness())
}

fn block(k: f64, g: f64) -> AtRestBody<f64> {
    let b = topo::test_support::prism_z::<f64>(&profile(k, g), FLOOR, 0.0, Tol::witness()).body;
    finished("the block", b, Tol::witness())
}

/// `∫_p^q max(0, h − κ x) dx`.
fn under(p: f64, q: f64, h: f64, kappa: f64) -> f64 {
    let q = q.min(h / kappa);
    if q <= p {
        return 0.0;
    }
    let f = |x: f64| h * x - 0.5 * kappa * x * x;
    f(q) - f(p)
}

/// The block's share of the cylinder: over `y = sin φ`, Simpson's rule
/// on each piece between the kinks (the notch tops, and where the
/// ellipse `x = k cos φ` crosses a notch wall), where the integrand is
/// smooth. The integrand jumps at the notch tops, so each piece reads
/// its spans on its own side of them (at its midpoint), its end nodes
/// included: a node on the jump read from the far side would cost the
/// sum `h/3` of the jump, about `2e-5` at `n = 2000`.
fn shared(k: f64, g: f64) -> f64 {
    let (s, c) = ((1.0 - 1.0 / (k * k)).sqrt(), 1.0 / k);
    let kappa = c / s;
    let w = walls(k, g);
    let x_end = k + 2.0;
    let row = |phi: f64, notched: bool| {
        let h = phi.cos() / s;
        let spans: Vec<(f64, f64)> = if notched {
            vec![(0.0, w[0]), (w[1], w[2]), (w[3], x_end)]
        } else {
            vec![(0.0, x_end)]
        };
        phi.cos()
            * spans
                .iter()
                .map(|&(p, q)| under(p, q, h, kappa))
                .sum::<f64>()
    };
    let mut kinks = vec![-PI / 2.0, NOTCH_TOP.asin(), PI / 2.0];
    kinks.extend(w.iter().map(|x| -(x / k).acos()));
    kinks.sort_by(f64::total_cmp);
    kinks
        .windows(2)
        .map(|ab| {
            let (a, b) = (ab[0], ab[1]);
            let notched = (0.5 * (a + b)).sin() < NOTCH_TOP;
            let n = 2000;
            let h = (b - a) / f64::from(n);
            let inner: f64 = (1..n)
                .map(|i| {
                    let wgt = if i % 2 == 1 { 4.0 } else { 2.0 };
                    wgt * row(a + f64::from(i) * h, notched)
                })
                .sum();
            h / 3.0 * (row(a, notched) + row(b, notched) + inner)
        })
        .sum()
}

/// The widest certified volume half-width a result is judged against:
/// the union's enclosure, the widest, is `1.4e-7` m³ at ε = 1e-9, over
/// `differential`'s budget, and `7.3e-5` at 1e-6 (the gate's reads on PR
/// 8886).
fn pad_ceiling(tol: Tol) -> f64 {
    if tol.eps() >= 1e-6 { 1e-4 } else { 1e-6 }
}

/// **Every op on two partners `2g` apart along a steep ellipse's flank
/// builds at the closed form**, in both operand orders, at both `k`: past
/// the foot order and past the merge's pcurve span check. At `k = 10`
/// each result is `SOUND`; at `k = 60` the unions and `B ∖ A` pass every check
/// but tier 3′, whose census escalates only at `geom::CarrierRead::Gap`, and
/// the other three are refused at rest
/// ([`a_twelve_band_finger_is_refused_at_rest_beside_its_short_arc`]).
#[test]
fn band_apart_partners_on_a_steep_ellipse_build_at_the_closed_form() {
    // Pinned red at ε 1e-6 and 1e-12, where the `k = 60` union stops
    // differently at each
    // (`work/hone/a-steep-ellipses-twelve-band-finger-escalates-the-census-carrier-gap.md`).
    let eps = Tol::witness().eps();
    test_utils::pinned_red::row(
        eps,
        &[1e-6],
        "the steep ellipse at ε 1e-6",
        // The census passes there, and the union is judged BAD on its pad
        // alone, past the 1e-4 ceiling. The pad's last digits differ
        // between builds, so it is kept to two.
        &[
            "k = 60, A ∪ B: OK BAD t2=true t3p=true cert=true operand=true",
            "v=892.480211543",
            "pad=5.7e-4",
            "want=892.480215737",
        ],
        || {
            test_utils::pinned_red::row(
                eps,
                &[1e-12],
                "the steep ellipse at ε 1e-12",
                // The census escalates at the pierce span's straddle alone.
                &[
                    "k = 60, A ∪ B: tier 3′ escalates at the carrier gap alone",
                    "hi: 1.099209804842071e-11",
                    "predicate: Some(\"topo::CensusRead::PierceSpanStraddle\")",
                ],
                build_at_the_closed_form,
            );
        },
    );
}

/// The operations at `k = 60` the at-rest gate refuses, each with the two
/// faces it names: the cylinder's wall and the block's flat top, which holds
/// the section ellipse.
const REFUSED_AT_REST: [(&str, [&str; 2]); 3] = [
    ("A ∩ B", ["FaceKey(3v1)", "FaceKey(10v1)"]),
    ("B ∩ A", ["FaceKey(1v1)", "FaceKey(22v5)"]),
    ("A ∖ B", ["FaceKey(4v1)", "FaceKey(12v1)"]),
];

/// **A finger `12ε` wide is refused at rest, by the embedding question, at
/// every ε**: the cylinder's wall and the block's top share the finger's arc
/// of the ellipse, `12ε` long between edges of half a metre, and no cell pair
/// there is certified (`Departure`). The finger's body is valid, and its other
/// two results build. No depth of split frees it: the reading needs about
/// `16ε` at best
/// (`work/embedgate/a-finger-under-sixteen-bands-wide-is-refused-at-rest-at-any-depth.md`).
#[test]
fn a_twelve_band_finger_is_refused_at_rest_beside_its_short_arc() {
    use topo::clearance::{CertificateArm, EngineRefusal, SharedCell};
    let tol = Tol::witness();
    let k = 60.0;
    let (a, b) = (cylinder(k), block(k, gap_bands(k) * tol.eps()));
    for (op, faces) in REFUSED_AT_REST {
        let r = match op {
            "A ∩ B" => topo::intersect(&a, &b, tol),
            "B ∩ A" => topo::intersect(&b, &a, tol),
            _ => topo::subtract(&a, &b, tol),
        };
        let Err(topo::BooleanError::ResultInvalid { findings }) = &r else {
            panic!("{op}: refused at the finish: {:?}", r.map(|_| ()));
        };
        let said = format!("{findings:?}");
        let [topo::ValidationError::EmbeddingUncertified { refusal, .. }] = findings.as_slice()
        else {
            panic!("{op}: by the embedding question alone: {said}");
        };
        let EngineRefusal::Uncertified {
            a,
            b,
            shared: SharedCell::Edge(_),
            arm: CertificateArm::Departure,
        } = refusal
        else {
            panic!("{op}: uncertified on an edge the two share: {said}");
        };
        assert_eq!([format!("{a:?}"), format!("{b:?}")], faces, "{op}: {said}");
    }
}

fn build_at_the_closed_form() {
    let tol = Tol::witness();
    for k in [10.0, 60.0] {
        let g = gap_bands(k) * tol.eps();
        let (a, b) = (cylinder(k), block(k, g));
        let va = PI * 2.0 * half_length(k);
        let vb = (4.0 * (k + 2.0) - (g + 1.0) * (NOTCH_TOP - FLOOR)) * -FLOOR;
        for (op, r, want) in every_op_both_orders(&a, &b, (va, vb, shared(k, g)), tol) {
            // Refused at rest beside the finger's 12 ε arc, and held by
            // [`a_twelve_band_finger_is_refused_at_rest_beside_its_short_arc`].
            if k == 60.0 && REFUSED_AT_REST.iter().any(|(refused, _)| *refused == op) {
                assert!(r.is_err(), "k = {k}, {op}: refused at rest");
                continue;
            }
            let Ok(BooleanResult::Body(bb)) = &r else {
                panic!("k = {k}, {op}: builds a body: {:?}", r.map(|_| ()));
            };
            let census = topo::validate_pseudomanifold(&bb.body, bb.contacts(), tol);
            let j = judged_within(r, Some(want), tol, pad_ceiling(tol));
            if k == 10.0 || census.is_ok() {
                assert_eq!(j.verdict, Verdict::Sound, "k = {k}, {op}: {}", j.line);
                continue;
            }
            let escalated = census.unwrap_err();
            assert!(
                escalated.iter().all(|e| {
                    matches!(e, topo::ValidationError::CensusEscalated { .. })
                        && format!("{e:?}").contains(geom::CarrierRead::Gap.key())
                }),
                "k = {k}, {op}: tier 3′ escalates at the carrier gap alone: {escalated:?}"
            );
            assert!(
                j.line.contains("t2=true t3p=false cert=true operand=true"),
                "k = {k}, {op}: {}",
                j.line
            );
            let (v, pad) = (j.volume.unwrap(), j.pad.unwrap());
            assert!(
                (v - want).abs() <= pad + VOLUME_CLAIM && pad <= pad_ceiling(tol),
                "k = {k}, {op}: {v} ± {pad} holds {want}"
            );
        }
    }
}
