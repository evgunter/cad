//! **Two faces that share nothing, at the band's width apart.** Their
//! least distance is one bracket, refined against the band
//! (`clearance`'s `least_distance`): past the band it parts them, in the
//! band, or holding its edge where refinement no longer narrows it, it
//! refuses them typed, [`EngineRefusal::BandGap`], carrying the bracket.
//! These rows pin each reading on slabs whose two caps share nothing,
//! as built and turned, at both scalars, and that no reading parts a
//! pair that is not apart.
#![allow(clippy::expect_used, clippy::panic)]

use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, EngineRefusal, embedded};
use crate::entity::FaceKey;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom_core::{Band, Point3, Real, Tol};

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("the witness band")
}

/// The gate's pair budget.
const PAIRS: usize = 65_536;

/// How a slab is placed: as built, or turned `0.7` rad about `(1, 2, 3)`.
#[derive(Clone, Copy, Debug)]
enum Pose {
    Built,
    Turned,
}

impl Pose {
    const ALL: [Self; 2] = [Self::Built, Self::Turned];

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
            Self::Built => p,
        }
    }
}

/// What the verdict door reads of a prism over `profile`, `h` tall, in
/// `pose`, at the scalar `$t`: the verdict and how many cell pairs the
/// walk split, with the prism's bottom and top faces.
macro_rules! asked {
    ($t:ty, $profile:expr, $h:expr, $pose:expr) => {{
        let pose: Pose = $pose;
        let mut body = crate::Body::<$t>::new();
        let ops = prism_ops(
            &mut body,
            &$profile,
            (0.0, $h),
            |x, y, z| {
                let [px, py, pz] = pose.place([x, y, z]);
                Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
            },
            FaceGeometry::Certified,
            tol(),
        );
        describe_as_intersections(&mut body, tol());
        let caps = [ops.bottom.face, ops.seed.face];
        let g = crate::geometric(&body, tol())
            .unwrap_or_else(|e| panic!("{pose:?}: the slab is geometric: {e:?}"));
        let report = embedded(
            &g,
            body.faces().map(|(k, _)| k).collect(),
            band(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: PAIRS,
            },
        );
        (report.verdict, report.receipt.splits, caps)
    }};
}

/// A rectangle `2 × 1` cm.
fn rect() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (2e-2, 0.0), (2e-2, 1e-2), (0.0, 1e-2)]
}

/// Whether `refusal` is the band's finding on the two caps, its bracket
/// read by `holds`.
fn caps_at_band(
    got: &Embedding,
    caps: [FaceKey; 2],
    holds: impl Fn((f64, f64)) -> bool,
) -> bool {
    matches!(
        got,
        Embedding::Refused(EngineRefusal::BandGap { a, b, separation, .. })
            if ([*a, *b] == caps || [*b, *a] == caps) && holds(*separation)
    )
}

macro_rules! slabs_at {
    ($t:ty, $name:literal) => {{
        let (zero, k) = (band().zero(), band().escalate());
        for pose in Pose::ALL {
            let what = format!("{}, {pose:?}", $name);
            // Exactly the band's width thick: every enclosure of the caps'
            // gap straddles K·ε, and the bracket holds the edge.
            let (got, splits, caps) = asked!($t, rect(), k, pose);
            assert!(
                caps_at_band(&got, caps, |(lo, hi)| lo <= k && k <= hi && zero < lo),
                "{what}: a slab K·ε thick refuses at its caps by a bracket across the band's \
                 edge: {got:?}"
            );
            assert!(
                splits < PAIRS / 16,
                "{what}: the caps' bracket spends none of the pair budget: {splits} splits"
            );
            // Half the band thick: the bracket sits wholly in the band.
            let (got, _, caps) = asked!($t, rect(), 0.5 * k, pose);
            assert!(
                caps_at_band(&got, caps, |(lo, hi)| zero < lo && hi < k),
                "{what}: a slab K·ε/2 thick refuses at its caps by a bracket in the band: {got:?}"
            );
            // Twice the band thick: the caps part.
            let (got, _, _) = asked!($t, rect(), 2.0 * k, pose);
            assert_eq!(
                got,
                Embedding::Embedded,
                "{what}: a slab 2K·ε thick is embedded"
            );
        }
    }};
}

/// **A slab's two caps, which share nothing, read the band by one
/// bracket**: at `K·ε` thick it holds the band's edge and refuses
/// [`EngineRefusal::BandGap`] with a bracket across `K·ε`, short of the
/// pair budget; at `K·ε/2` the bracket sits in the band and refuses the
/// same way; at `2K·ε` the caps part and the slab is embedded. As built
/// and turned, at both scalars. Red where a bracket that straddles the
/// band's edge parts the pair, where the pair runs on to the pair budget,
/// or where a bracket in the band is not refused.
#[test]
fn a_slabs_caps_read_the_band_by_one_bracket() {
    slabs_at!(f64, "f64");
    slabs_at!(geom_core::interval::Interval, "Interval");
}
