//! **What refuses a face narrower than the band.** The certificate reads
//! a plane corner's sides by their signs alone (`injective`'s
//! `SELF_INTERSECTION_CORNER`). It refuses a narrow strip's end itself
//! by a distance, its cap within the band of its base
//! (`an_end_narrower_than_the_band_is_not_read`). These rows pin, by kind
//! and at both scalars, what refuses the faces that end does not reach:
//! tier 3, the door's distance between pieces that do not meet, or the
//! bracket of two faces that share nothing. Red if that reading stops
//! refusing it.
#![allow(clippy::expect_used)]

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

/// The rows at one scalar `$t`, named `$name` in their messages.
macro_rules! narrow_faces_at {
    ($t:ty, $name:literal) => {{
        let k = band().escalate();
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
            // A dip to `3ε` and to `0.7Kε`, in the band: the base's wall
            // and the dip's, which share nothing, refuse by their
            // bracket, its lower end in the band: turned, undecided at
            // the bracket's own budget; as built and mirrored, at the band.
            for w in [3.0 * tol().eps(), 0.7 * k] {
                let got = asked!($t, dip_to_the_base(w), pose, 4_096);
                let in_band = |lo: f64| band().zero() < lo && lo <= k;
                let read = match &got {
                    Ok(Embedding::Refused(EngineRefusal::BandGap { separation: (lo, _), .. }))
                        if in_band(*lo) => Some(false),
                    Ok(Embedding::Refused(EngineRefusal::BracketBudget {
                        separation: (lo, _),
                        ..
                    })) if in_band(*lo) => Some(true),
                    _ => None,
                };
                assert_eq!(
                    read,
                    Some(matches!(pose, Pose::Turned)),
                    "{what}: a dip {w:e} over its base refuses by a bracket in the band, \
                     at its budget where turned: {got:?}"
                );
            }
        }
    }};
}

/// **A face narrower than the band is refused by tier 3, by a distance,
/// or by its bracket**, at both scalars, as built, turned and
/// mirrored:
/// - a spike whose far ends are `ε/2` apart, joined by no edge, opening
///   into a box ([`spike_into_a_box`]): tier 3 reads a lamina wedge;
/// - a face whose cap dips to `ε/2` over its base ([`dip_to_the_base`]):
///   the door reads the base's wall and the dip's within the band, and
///   says they cross;
/// - the same dip to `3ε` and to `0.7Kε`, in the band: the base's wall
///   and the dip's share nothing, and their least distance is one
///   bracket (`crate::clearance`'s `least_distance`), whose lower end
///   reads in the band, so the door refuses them typed and spends none
///   of the pair budget: as built and mirrored the bracket stalls with
///   its lower end in the band, [`EngineRefusal::BandGap`]; turned, its
///   upper end still narrows from above at its own budget,
///   [`EngineRefusal::BracketBudget`], at every ε the rows run at.
///
/// A spike `3ε` or `0.7Kε` wide is not built at all: the prism builder
/// refuses its dihedral wedge (`WedgeEscalation`).
#[test]
fn a_face_narrower_than_the_band_is_refused_by_tier_3_a_distance_or_its_bracket() {
    narrow_faces_at!(f64, "f64");
    narrow_faces_at!(geom_core::interval::Interval, "Interval");
}
