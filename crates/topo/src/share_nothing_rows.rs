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
    ($t:ty, $profile:expr, $h:expr, $pose:expr, $only_caps:expr) => {{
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
            if $only_caps {
                caps.to_vec()
            } else {
                body.faces().map(|(k, _)| k).collect()
            },
            band(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: PAIRS,
            },
        );
        (report.verdict, report.receipt, caps)
    }};
}

/// A rectangle `2 × 1` cm.
fn rect() -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (2e-2, 0.0), (2e-2, 1e-2), (0.0, 1e-2)]
}

/// A square ring 1 cm across, its wall 2 mm thick, cut through at one
/// side by a slit `w` wide: the slit's two faces are parallel planes `w`
/// apart that share nothing, and no edge is shorter than the slit's.
fn slit_ring(w: f64) -> Vec<(f64, f64)> {
    let mm = 1e-3;
    [
        (10.0, 5.0),
        (8.0, 5.0),
        (8.0, 2.0),
        (2.0, 2.0),
        (2.0, 8.0),
        (8.0, 8.0),
    ]
    .into_iter()
    .map(|(x, y)| (x * mm, y * mm))
    .chain([(8.0 * mm, 5.0 * mm + w), (10.0 * mm, 5.0 * mm + w)])
    .chain([(10.0, 10.0), (0.0, 10.0), (0.0, 0.0), (10.0, 0.0)].map(|(x, y)| (x * mm, y * mm)))
    .collect()
}

/// Whether `refusal` is the band's finding on the two caps, its bracket
/// read by `holds`.
fn caps_at_band(got: &Embedding, caps: [FaceKey; 2], holds: impl Fn((f64, f64)) -> bool) -> bool {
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
            let (got, receipt, caps) = asked!($t, rect(), k, pose, false);
            assert!(
                caps_at_band(&got, caps, |(lo, hi)| lo <= k && k <= hi && zero < lo),
                "{what}: a slab K·ε thick refuses at its caps by a bracket across the band's \
                 edge: {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 16,
                "{what}: the caps' bracket spends none of the pair budget: {} splits",
                receipt.splits
            );
            // Half the band thick: the bracket sits wholly in the band.
            let (got, _, caps) = asked!($t, rect(), 0.5 * k, pose, false);
            assert!(
                caps_at_band(&got, caps, |(lo, hi)| zero < lo && hi < k),
                "{what}: a slab K·ε/2 thick refuses at its caps by a bracket in the band: {got:?}"
            );
            // Twice the band thick: the caps part.
            let (got, _, _) = asked!($t, rect(), 2.0 * k, pose, false);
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

/// Measurement only: every slab's verdict, scoped to its caps and whole.
#[test]
fn slab_table() {
    let mut out = String::new();
    macro_rules! table {
        ($t:ty, $name:literal) => {{
            let k = band().escalate();
            for pose in Pose::ALL {
                for f in [0.5, 1.0, 2.0] {
                    let got = std::panic::catch_unwind(|| {
                        let (got, r, _) = asked!($t, slit_ring(f * k), 1e-2, pose, false);
                        format!("splits={} cand={} -> {got:?}", r.splits, r.candidates)
                    });
                    out += &format!("SLIT {} {pose:?} f={f} {got:?}\n", $name);
                }
                for f in [1.0, 1.0 + 1e-9, 1.01, 2.0] {
                    for only in [true, false] {
                        let got = std::panic::catch_unwind(|| {
                            let (got, r, caps) = asked!($t, rect(), f * k, pose, only);
                            format!(
                                "caps={caps:?} splits={} cand={} -> {got:?}",
                                r.splits, r.candidates
                            )
                        });
                        out += &format!("SLAB {} {pose:?} f={f} caps_only={only} {got:?}\n", $name);
                    }
                }
            }
        }};
    }
    table!(f64, "f64");
    table!(geom_core::interval::Interval, "Interval");
    panic!("{out}");
}
