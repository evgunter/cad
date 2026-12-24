//! **What refuses a face narrower than the band.** The certificate reads
//! a plane corner's sides by their signs alone (`injective`'s
//! `InjectiveRead::Corner`). It refuses a narrow strip's end itself
//! by a distance, its cap within the band of its base
//! (`an_end_narrower_than_the_band_is_not_read`). These rows pin, by kind
//! and at both scalars, what refuses the faces that end does not reach:
//! tier 3, the door's distance between pieces that do not meet, or a
//! part of a face's boundary found within the band of a face it meets
//! (`clearance::part_distance`). Red if that reading stops refusing it.
#![allow(clippy::expect_used)]

use crate::FaceKey;
use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom_core::{Band, Point3, Real, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the witness band")
}

/// Half of ε: inside the band's zero.
fn half_eps() -> f64 {
    0.5 * tol().eps()
}

/// A spike `1e-2` long, its far ends `w` apart and joined by no edge:
/// past them the profile opens into a box.
fn spike_into_a_box(w: f64) -> Vec<(f64, f64)> {
    let l = 1e-2;
    vec![
        (0.0, 0.0),
        (l, 0.0),
        (l, -1e-2),
        (l + 2e-2, -1e-2),
        (l + 2e-2, 1e-2),
        (l, 1e-2),
        (l, w),
    ]
}

/// A top edge dipping to a vertex `w` over the base, no edge shorter
/// than a centimetre.
fn dip_to_the_base(w: f64) -> Vec<(f64, f64)> {
    vec![
        (0.0, 0.0),
        (2e-2, 0.0),
        (2e-2, 1e-2),
        (1e-2, w),
        (0.0, 1e-2),
    ]
}

/// How a prism is placed: as built, turned `0.7` rad about `(1, 2, 3)`,
/// or mirrored across `y = 0`.
#[derive(Clone, Copy, Debug)]
enum Pose {
    Built,
    Turned,
    Mirrored,
}

impl Pose {
    const ALL: [Self; 3] = [Self::Built, Self::Turned, Self::Mirrored];

    /// The profile as this pose builds it: mirrored across `y = 0` and run
    /// the other way, so it stays counter-clockwise.
    fn profile(self, p: &[(f64, f64)]) -> Vec<(f64, f64)> {
        match self {
            Self::Mirrored => p.iter().rev().map(|&(x, y)| (x, -y)).collect(),
            Self::Built | Self::Turned => p.to_vec(),
        }
    }

    fn place(self, p: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Turned => {
                let q = crate::test_support_meeting::Pose::turn(
                    "turned",
                    [1.0, 2.0, 3.0],
                    0.7,
                    [0.0, 0.0, 0.0],
                )
                .at(p);
                [q.x, q.y, q.z]
            }
            Self::Built | Self::Mirrored => p,
        }
    }
}

/// The door's budgets, with `pairs` cell pairs: the in-band dips spend
/// whatever they are given, so they are asked with fewer.
fn budgets(pairs: usize) -> Budgets {
    Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: pairs,
        max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
    }
}

/// A prism `1e-2` tall over `profile` in `pose`, at the scalar `$t`, and
/// what the door reads of it: tier 3's findings, or the verdict.
macro_rules! asked {
    ($t:ty, $profile:expr, $pose:expr, $pairs:expr) => {{
        let pose: Pose = $pose;
        let mut body = crate::Body::<$t>::new();
        let _ = prism_ops(
            &mut body,
            &pose.profile(&$profile),
            (0.0, 1e-2),
            |x, y, z| {
                let [px, py, pz] = pose.place([x, y, z]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            },
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        match crate::geometric(&body, tol()) {
            Err(findings) => Err(findings),
            Ok(g) => Ok(embedded(
                &g,
                body.faces().map(|(k, _)| k).collect(),
                band(),
                budgets($pairs),
            )
            .verdict),
        }
    }};
}

/// The dip `w` over the base in `pose`, at the scalar `$t` (tier 3
/// passes it): the door's verdict over every face, the verdict over the
/// base's wall and the dip's right wall alone (which share nothing), the
/// base's wall and the dip's two walls, and the two faces of each edge.
macro_rules! dip_asked {
    ($t:ty, $w:expr, $pose:expr) => {{
        let pose: Pose = $pose;
        let mut body = crate::Body::<$t>::new();
        let ops = prism_ops(
            &mut body,
            &pose.profile(&dip_to_the_base($w)),
            (0.0, 1e-2),
            |x, y, z| {
                let [px, py, pz] = pose.place([x, y, z]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            },
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        // A cap whose dip comes within the band of its base stands so over
        // its own edge, which tier 3's self-meeting arm refuses first.
        let (g, near) = crate::validate::ConstructionFacts::geometric_but_self_near(&body, tol())
            .expect("tier 3 passes the dip, or finds it near itself");
        // The base `(0, 0) → (2e-2, 0)` is side 0 and the dip's right wall
        // `(2e-2, 1e-2) → (1e-2, w)` side 2; mirrored, the profile runs the
        // other way and they are sides 3 and 1.
        let (base, wall, left) = match pose {
            Pose::Mirrored => (ops.sides[3].face, ops.sides[1].face, ops.sides[0].face),
            Pose::Built | Pose::Turned => (ops.sides[0].face, ops.sides[2].face, ops.sides[3].face),
        };
        let whole = embedded(
            &g,
            body.faces().map(|(k, _)| k).collect(),
            band(),
            budgets(4_096),
        )
        .verdict;
        assert!(
            near.is_empty() || whole != Embedding::Embedded,
            "embedded, and tier 3 refuses it: {near:?}"
        );
        let alone = embedded(&g, vec![base, wall], band(), budgets(4_096)).verdict;
        let edge_faces: std::collections::BTreeMap<_, _> = body
            .edges()
            .map(|(e, _)| (e, crate::wedge_reach::edge_faces(&body, e)))
            .collect();
        (whole, alone, [base, wall, left], edge_faces)
    }};
}

/// The rows at one scalar `$t`, named `$name` in their messages.
macro_rules! narrow_faces_at {
    ($t:ty, $name:literal) => {{
        let (zero, k) = (band().zero(), band().escalate());
        for pose in Pose::ALL {
            let what = format!("{}, {pose:?}", $name);
            // A spike `ε/2` wide, its far ends joined by no edge.
            let got = asked!($t, spike_into_a_box(half_eps()), pose, 65_536);
            assert!(
                matches!(&got, Err(f) if f.iter().any(|f| matches!(f, crate::ValidationError::LaminaWedge { .. }))),
                "{what}: a spike ε/2 wide is a lamina wedge to tier 3: {got:?}"
            );
            // A dip to `ε/2` over the base: the base's wall and the dip's
            // walls, which do not meet, read within the band.
            let got = asked!($t, dip_to_the_base(half_eps()), pose, 65_536);
            assert!(
                matches!(
                    &got,
                    Ok(Embedding::Crosses(crate::clearance::Crossing::Coincidence { distance, .. }))
                        if *distance <= band().zero()
                ),
                "{what}: a dip ε/2 over its base crosses it by their distance: {got:?}"
            );
            // A dip to `3ε` and to `0.7Kε`, in the band. Whole, the part
            // ask beside an edge a cap shares with a wall names the cap's
            // edge along the wall across the gap, within the band of that
            // wall, before the walk. The base's wall and the dip's, which
            // share nothing, asked alone, refuse by their bracket, its
            // lower end at their distance, in the band: as built and
            // mirrored, at the band; turned, there or at the bracket's own
            // budget.
            for w in [3.0 * tol().eps(), 0.7 * k] {
                let (whole, alone, [base, wall, left], edge_faces) = dip_asked!($t, w, pose);
                // A cap's edge along one side of the gap, named within the
                // band of the wall on the other side: along a dip's wall
                // and in the band of the base, or along the base and in
                // the band of a dip's wall.
                let across = |b: FaceKey, e: crate::EdgeKey| {
                    let on = |f: FaceKey| edge_faces.get(&e).is_some_and(|fs| fs.contains(&f));
                    (b == base && (on(wall) || on(left)))
                        || ((b == wall || b == left) && on(base))
                };
                let names_the_dip = match &whole {
                    Embedding::Refused(EngineRefusal::Sliver {
                        b,
                        near: Some(part),
                        ..
                    }) => {
                        matches!(part.of, crate::clearance::Which::First)
                            && matches!(part.stranger, crate::clearance::StrangerPart::Edge(e)
                                if across(*b, e))
                            && zero < part.length.0
                            && part.length.1 < k
                    }
                    _ => false,
                };
                assert!(
                    names_the_dip,
                    "{what}: a dip {w:e} over its base refuses naming a cap's edge along one \
                     side of the gap, in the band of the wall on the other: {whole:?}"
                );
                // The dip's vertex stands `w` over the base's wall, to the
                // rounding of a coordinate a centimetre out: the bracket
                // holds it, and its lower end is it to a hundredth.
                let at_w = |(lo, hi): (f64, f64)| {
                    zero < lo
                        && lo <= k
                        && 0.99 * w <= lo
                        && lo <= w + 1e-17
                        && w - 1e-17 <= hi
                };
                let refused = match &alone {
                    Embedding::Refused(EngineRefusal::BandGap { separation, .. }) => {
                        at_w(*separation)
                    }
                    Embedding::Refused(EngineRefusal::BracketBudget {
                        separation, ..
                    }) => at_w(*separation) && matches!(pose, Pose::Turned),
                    _ => false,
                };
                assert!(
                    refused,
                    "{what}: the base's wall and the dip's, alone, refuse in the band by a \
                     bracket from their distance: {alone:?}"
                );
            }
        }
    }};
}

/// **A face narrower than the band is refused by tier 3 or by a
/// distance**, at both scalars, as built, turned and mirrored:
/// - a spike whose far ends are `ε/2` apart, joined by no edge, opening
///   into a box ([`spike_into_a_box`]): tier 3 reads a lamina wedge;
/// - a face whose cap dips to `ε/2` over its base ([`dip_to_the_base`]):
///   the door reads the base's wall and the dip's within the band, and
///   says they cross;
/// - the same dip to `3ε` and to `0.7Kε`, in the band: whole, the part
///   ask beside an edge a cap shares with a wall
///   (`clearance::part_distance`) names the cap's edge along the wall
///   across the gap (along the dip's wall, in the band of the base, or,
///   mirrored, along the base in the band of the dip's wall), found
///   before the walk; a refusal
///   the asks hold outranks every refusal of the walk's. The base's wall
///   and the dip's share nothing, and asked alone they refuse by their
///   bracket (`crate::clearance`'s `least_distance`), whose lower end
///   is their distance, in the band. So no work raises it, and the pair is
///   in band and not told, whichever of two refusals says so:
///   [`EngineRefusal::BandGap`] where the bracket's upper end stops
///   narrowing, or [`EngineRefusal::BracketBudget`] where it still narrows
///   when the bracket's own budget ends. As built and mirrored it is the
///   first. **Turned, either is taken**: which one it is hangs on the last
///   bit of the walls' planes and of the cuts between two equal axes. It was
///   the second at both scalars until PR 9759 read a thin face's plane
///   tighter, and at `f64` the first since. A certificate, a crossing, a
///   bracket that does not hold their distance or a lower end short of it by
///   a hundredth is red in every pose.
///
/// A spike `3ε` or `0.7Kε` wide is not built at all: the prism builder
/// refuses its dihedral wedge (`WedgeEscalation`).
#[test]
fn a_face_narrower_than_the_band_is_refused_by_tier_3_or_a_distance() {
    narrow_faces_at!(f64, "f64");
    narrow_faces_at!(geom_core::interval::Interval, "Interval");
}
