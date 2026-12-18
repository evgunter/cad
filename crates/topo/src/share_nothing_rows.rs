//! **Two faces that share nothing, at the band's width apart.** Their
//! least distance is one bracket, refined against the band
//! (`clearance`'s `least_distance`): past the band it parts them, and
//! wholly in the band, or with its lower end in the band when its
//! refinement stalls, it refuses them typed, [`EngineRefusal::BandGap`],
//! carrying the bracket.
//! These rows pin each reading on a turned slab's two caps and on the
//! faces across a ring's slit, and that no reading parts a pair that is
//! not apart.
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
/// `pose`, at the scalar `$t`, over its caps alone or every face: the
/// verdict and the walk's receipt, with the prism's bottom and top faces.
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

/// A rectangle `2·s × s`, `s` a million band widths (`1` cm at the
/// default band): the slab's caps and struts round alike at every band.
fn rect() -> Vec<(f64, f64)> {
    let s = 1e6 * band().escalate();
    vec![(0.0, 0.0), (2.0 * s, 0.0), (2.0 * s, s), (0.0, s)]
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

/// **A turned slab whose caps share nothing and stand a hair over the
/// band's width apart refuses at its caps by one bracket across the
/// band's edge.** `2 × 1` cm at the default band ([`rect`]), `K·ε·(1 + 10⁻⁹)` thick, turned `0.7` rad:
/// the turn rounds the caps' gap to either side of `K·ε`, so no
/// enclosure of it parts them, and the bracket holds the edge and stops
/// narrowing. The question refuses [`EngineRefusal::BandGap`] naming the
/// caps, with a bracket across `K·ε` and above `ε`, at its first level:
/// the walk splits nothing. Asked of the caps alone and of the whole
/// slab, at `f64` (the turned slab is not built at `Interval`: its
/// struts round into the band). Red where the bracket parts the caps,
/// or where they are split on toward the pair budget.
#[test]
fn a_turned_slab_a_hair_over_the_band_refuses_at_its_caps_across_the_edge() {
    let (zero, k) = (band().zero(), band().escalate());
    for only_caps in [true, false] {
        let (got, receipt, caps) = asked!(f64, rect(), k * (1.0 + 1e-9), Pose::Turned, only_caps);
        assert!(
            caps_at_band(&got, caps, |(lo, hi)| zero < lo && lo <= k && k <= hi),
            "caps only {only_caps}: the caps refuse by a bracket across the band's edge: {got:?}"
        );
        assert_eq!(
            receipt.splits, 0,
            "caps only {only_caps}: the caps' bracket spends none of the pair budget: {receipt:?}"
        );
    }
}

/// Whether `got` is the band's finding with a bracket `holds` reads.
fn at_band(got: &Embedding, holds: impl Fn((f64, f64)) -> bool) -> bool {
    matches!(
        got,
        Embedding::Refused(EngineRefusal::BandGap { separation, .. }) if holds(*separation)
    )
}

macro_rules! slit_rows_at {
    ($t:ty, $name:literal) => {{
        let (zero, k) = (band().zero(), band().escalate());
        for pose in Pose::ALL {
            let what = format!("{}, {pose:?}", $name);
            let (got, receipt, _) = asked!($t, slit_ring(0.5 * k), 1e-2, pose, false);
            assert!(
                at_band(&got, |(lo, _)| zero < lo && lo < k),
                "{what}: a slit K·ε/2 wide refuses by a bracket whose lower end is in the band: \
                 {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            let (got, receipt, _) = asked!($t, slit_ring(k), 1e-2, pose, false);
            // A slit exactly `K·ε` wide stands on the escalate edge. At
            // the least ε (1.37e-12) its separation, as built, rounds to
            // the decided side and the ring is embedded, as on main at
            // that ε (measured); at 1e-12 it rounded into the bracket.
            // Either is sound at the edge itself.
            assert!(
                at_band(&got, |(lo, hi)| zero < lo && lo <= k && k <= hi)
                    || (geom_core::Tol::witness().eps() <= test_utils::least_eps()
                        && got == Embedding::Embedded),
                "{what}: a slit K·ε wide refuses by a bracket across the band's edge: {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            let (got, _, _) = asked!($t, slit_ring(2.0 * k), 1e-2, pose, false);
            assert_eq!(
                got,
                Embedding::Embedded,
                "{what}: a slit 2K·ε wide is embedded"
            );
        }
    }};
}

/// **A ring cut through by a slit reads the slit by one bracket per pair
/// of faces across it**, which share nothing ([`slit_ring`]): a slit
/// `K·ε/2` wide refuses [`EngineRefusal::BandGap`] with the bracket's
/// lower end in the band, one `K·ε` wide refuses with a bracket across
/// the band's edge, both short of the pair budget, and one `2K·ε` wide
/// is embedded. As built and turned, at both scalars. Red where a
/// bracket in the band or across its edge parts its pair, or where the
/// slit is split on toward the pair budget.
#[test]
fn a_slit_ring_reads_its_slit_by_one_bracket_per_pair() {
    slit_rows_at!(f64, "f64");
    slit_rows_at!(geom_core::interval::Interval, "Interval");
}

macro_rules! stacked_at {
    ($t:ty, $name:literal) => {{
        for pose in Pose::ALL {
            let s = 1e6 * band().escalate();
            let mut body = crate::Body::<$t>::new();
            let at = |dz: f64| {
                move |x: f64, y: f64, z: f64| {
                    let [px, py, pz] = pose.place([x, y, z + dz]);
                    Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
                }
            };
            let below = prism_ops(
                &mut body,
                &rect(),
                (0.0, s),
                at(0.0),
                FaceGeometry::Certified,
                tol(),
            );
            let square = [(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)];
            let above = prism_ops(
                &mut body,
                &square,
                (0.0, s),
                at(s),
                FaceGeometry::Certified,
                tol(),
            );
            describe_as_intersections(&mut body, tol());
            let g = crate::geometric(&body, tol())
                .unwrap_or_else(|e| panic!("{}, {pose:?}: the boxes are geometric: {e:?}", $name));
            let report = embedded(
                &g,
                vec![below.seed.face, above.bottom.face],
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: PAIRS,
                },
            );
            assert!(
                matches!(report.verdict, Embedding::Crosses(_)),
                "{}, {pose:?}: a box's top and the bottom of a box stood on it touch: {:?}",
                $name,
                report.verdict
            );
        }
    }};
}

/// **Two faces that share nothing and touch are never parted.** A box
/// `s` tall over [`rect`] and a cube of side `s` stood on its top over
/// half of it, in one body: the lower box's top and the cube's bottom
/// share nothing and meet over the cube's whole bottom. The root's
/// verifier witnesses the coincidence before any bracket is read, so
/// this row pins that verifier, not the bracket: the bracket is never
/// asked of a pair within ε of touching that the verifier finds
/// (`clearance`'s `bracket_rows` read the bracket on such pairs). As
/// built and turned, at both scalars. Red where the pair is parted, or
/// refused, rather than found crossing.
#[test]
fn two_faces_that_share_nothing_and_touch_are_found_crossing() {
    stacked_at!(f64, "f64");
    stacked_at!(geom_core::interval::Interval, "Interval");
}

macro_rules! pierced_at {
    ($t:ty, $name:literal) => {{
        for pose in Pose::ALL {
            let s = 1e6 * band().escalate();
            let mut body = crate::Body::<$t>::new();
            let at = |dz: f64| {
                move |x: f64, y: f64, z: f64| {
                    let [px, py, pz] = pose.place([x, y, z + dz]);
                    Point3::new(<$t>::from_f64(px), <$t>::from_f64(py), <$t>::from_f64(pz))
                }
            };
            let below = prism_ops(
                &mut body,
                &rect(),
                (0.0, s),
                at(0.0),
                FaceGeometry::Certified,
                tol(),
            );
            let square = [
                (0.25 * s, 0.25 * s),
                (0.75 * s, 0.25 * s),
                (0.75 * s, 0.75 * s),
                (0.25 * s, 0.75 * s),
            ];
            let post = prism_ops(
                &mut body,
                &square,
                (0.0, s),
                at(0.6 * s),
                FaceGeometry::Certified,
                tol(),
            );
            describe_as_intersections(&mut body, tol());
            let g = crate::geometric(&body, tol())
                .unwrap_or_else(|e| panic!("{}, {pose:?}: the boxes are geometric: {e:?}", $name));
            let report = embedded(
                &g,
                vec![below.seed.face, post.sides[0].face],
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: PAIRS,
                },
            );
            assert!(
                matches!(report.verdict, Embedding::Crosses(_)),
                "{}, {pose:?}: a post's side pierces the box's top: {:?}",
                $name,
                report.verdict
            );
        }
    }};
}

/// **Two faces that share nothing and cross are never parted.** A post
/// `s/2` square in section, standing from `0.6·s` to `1.6·s` over the
/// box under [`rect`], `s` tall, in one body: the post's first side
/// pierces the box's top along a segment, and the two share nothing.
/// The root's verifier witnesses the crossing before any bracket is
/// read, so this row pins that verifier, not the bracket (`clearance`'s
/// `bracket_rows` read the bracket on crossing faces). As built and
/// turned, at both scalars. Red where the pair is parted, or refused,
/// rather than found crossing.
#[test]
fn two_faces_that_share_nothing_and_cross_are_found_crossing() {
    pierced_at!(f64, "f64");
    pierced_at!(geom_core::interval::Interval, "Interval");
}
