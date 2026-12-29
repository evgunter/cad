//! **Two faces that share nothing, at the band's width apart.** Their
//! least distance is one bracket, refined against the band
//! (`clearance`'s `least_distance`): past the band it parts them, and
//! wholly in the band, or with its lower end in the band when its
//! refinement stalls, it refuses them typed, [`EngineRefusal::BandGap`],
//! carrying the bracket.
//! These rows pin each reading on a turned slab's two caps and on the
//! faces across a ring's slit, and that no reading parts a pair that is
//! not apart: the slab's caps alone and whole, the slit's two faces
//! alone. Asked whole, a body may be refused first by a reading held before the walk:
//! the part ask beside what two faces share (`clearance::part_distance`)
//! refuses the whole slit ring by the cap's edge across the slit, and a
//! row of its own says so.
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

/// Which faces of a prism the door is asked over.
#[derive(Clone, Copy, Debug)]
enum Asked {
    /// Its two caps alone.
    Caps,
    /// The side faces over the profile's segments `i` and `j` alone.
    Sides(usize, usize),
    /// Every face.
    Whole,
}

/// What the verdict door reads of a prism over `profile`, `h` tall, in
/// `pose`, at the scalar `$t`, over the faces `$which` names ([`Asked`]):
/// the verdict and the walk's receipt, with the prism's bottom and top
/// faces. `$door`, where it is given, is asked in [`embedded`]'s place, its
/// cells to the depth `$depth`.
macro_rules! asked {
    ($t:ty, $profile:expr, $h:expr, $pose:expr, $which:expr) => {
        asked!(
            $t,
            $profile,
            $h,
            $pose,
            $which,
            embedded,
            DEFAULT_MAX_CELL_DEPTH
        )
    };
    ($t:ty, $profile:expr, $h:expr, $pose:expr, $which:expr, $door:path, $depth:expr) => {{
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
        // A cap's two edges along a slit in the band are within the band of
        // each other, which tier 3 refuses first.
        let (g, near) = crate::validate::ConstructionFacts::geometric_but_self_near(&body, tol())
            .unwrap_or_else(|e| panic!("{pose:?}: the slab is geometric: {e:?}"));
        let report = $door(
            &g,
            match $which {
                Asked::Caps => caps.to_vec(),
                Asked::Sides(i, j) => vec![ops.sides[i].face, ops.sides[j].face],
                Asked::Whole => body.faces().map(|(k, _)| k).collect(),
            },
            band(),
            Budgets {
                max_cell_depth: $depth,
                max_cell_pairs: PAIRS,
                max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        assert!(
            near.is_empty() || report.verdict != Embedding::Embedded,
            "{pose:?}: embedded, and tier 3 refuses it: {near:?}"
        );
        // The struts: the edges with one end on each cap.
        let struts: Vec<crate::EdgeKey> = body
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (u, v) = crate::query::edge_ends(&body, e);
                let on = |v, cap: &FaceKey| body.faces_of_vertex(v).unwrap().contains(cap);
                on(u, &caps[0]) != on(v, &caps[0])
            })
            .collect();
        (report.verdict, report.receipt, caps, struts)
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

/// Whether [`slit_ring`]'s slit, built at `f64` for the width `w`, stands
/// wider than `w`: `5 mm + w` rounds to a hair under it or over it, by
/// the run's `ε`.
fn built_wider(w: f64) -> bool {
    let near = 5.0 * 1e-3;
    (near + w) - near > w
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
/// band's edge, and whole at a strut with no rest.** `2 × 1` cm at the
/// default band ([`rect`]), `K·ε·(1 + 10⁻⁹)` thick, turned `0.7` rad:
/// - **The caps alone.** The turn rounds the caps' gap to either side of
///   `K·ε`, so no enclosure of it parts them, and the bracket holds the
///   edge and stops narrowing. The question refuses
///   [`EngineRefusal::BandGap`] naming the caps, with a bracket across
///   `K·ε` and above `ε`, at its first level: the walk splits nothing.
/// - **The whole slab.** A strut meets the edge a cap shares with a side
///   wall at one end and stands `K·ε·(1 + 10⁻⁹)` off that cap at the
///   other, its farthest: under the head's level `K·ε + ε`, so the head
///   holds the whole strut, and the pair of the cap and that wall refuses
///   naming it (`docs/DESIGN.md` `[topology.tiers]`: an edge with no rest
///   refuses), before the caps' bracket is read.
///
/// At `f64` (the turned slab is not built at `Interval`: its struts round
/// into the band). Red where the bracket parts the caps, where they are
/// split on toward the pair budget, or where an edge with no rest is read
/// as clear.
#[test]
fn a_turned_slab_a_hair_over_the_band_refuses_at_its_caps_across_the_edge() {
    let (zero, k) = (band().zero(), band().escalate());
    let h = k * (1.0 + 1e-9);
    let (got, receipt, caps, _) = asked!(f64, rect(), h, Pose::Turned, Asked::Caps);
    assert!(
        caps_at_band(&got, caps, |(lo, hi)| zero < lo && lo <= k && k <= hi),
        "the caps refuse by a bracket across the band's edge: {got:?}"
    );
    assert_eq!(
        receipt.splits, 0,
        "the caps' bracket spends none of the pair budget: {receipt:?}"
    );
    let (got, _, _, struts) = asked!(f64, rect(), h, Pose::Turned, Asked::Whole);
    assert_eq!(struts.len(), 4, "a strut per corner");
    assert!(
        matches!(
            &got,
            Embedding::Refused(EngineRefusal::Sliver { near: Some(n), .. })
                if matches!(n.stranger, crate::clearance::StrangerPart::WholeEdge(e)
                    if struts.contains(&e)) && h <= n.length.1
        ),
        "the whole slab refuses at a strut with no rest: {got:?}"
    );
}

/// **A cavity's question walks on where [`embedded`] refuses, and ends in the
/// same refusal** (`embedded_cavity`): the caps of the turned slab above, asked
/// through each door to a depth of three. Red if the cavity's door refuses at
/// the stall, which splits nothing, or if it names the depth it ran out at.
#[test]
fn a_cavitys_question_walks_on_and_names_the_caps_as_the_verdict_door_does() {
    let k = band().escalate();
    let h = k * (1.0 + 1e-9);
    let (at_once, _, _, _) = asked!(f64, rect(), h, Pose::Turned, Asked::Caps);
    let (cavity, receipt, _, _) = asked!(
        f64,
        rect(),
        h,
        Pose::Turned,
        Asked::Caps,
        crate::clearance::embedded_cavity,
        3
    );
    assert!(receipt.splits > 0, "it walks on: {receipt:?}");
    assert_eq!(cavity, at_once);
}

/// Whether the bracket `(lo, hi)` holds a distance `d` stated in closed
/// form, to the rounding of a coordinate a centimetre out.
fn holds_distance((lo, hi): (f64, f64), d: f64) -> bool {
    lo <= d + 1e-17 && d - 1e-17 <= hi
}

/// Whether `got` is the band's finding with a bracket `holds` reads.
fn at_band(got: &Embedding, holds: impl Fn((f64, f64)) -> bool) -> bool {
    matches!(
        got,
        Embedding::Refused(EngineRefusal::BandGap { separation, .. }) if holds(*separation)
    )
}

/// The profile segments of [`slit_ring`] whose side faces are the slit's
/// two faces: `(10, 5) → (8, 5)` and `(8, 5 + w) → (10, 5 + w)`.
const SLIT: Asked = Asked::Sides(0, 6);

macro_rules! slit_rows_at {
    ($t:ty, $name:literal) => {{
        let (zero, k) = (band().zero(), band().escalate());
        for pose in Pose::ALL {
            let what = format!("{}, {pose:?}", $name);
            let (got, receipt, ..) = asked!($t, slit_ring(0.5 * k), 1e-2, pose, SLIT);
            assert!(
                at_band(&got, |at| zero < at.0
                    && at.0 < k
                    && holds_distance(at, 0.5 * k)),
                "{what}: a slit K·ε/2 wide refuses by a bracket of its width whose lower end is \
                 in the band: {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            let (got, receipt, ..) = asked!($t, slit_ring(k), 1e-2, pose, SLIT);
            if $name == "f64" && matches!(pose, Pose::Built) && built_wider(k) {
                assert_eq!(
                    got,
                    Embedding::Embedded,
                    "{what}: a slit K·ε wide, built at f64 a hair wider, is embedded"
                );
            } else if $name == "f64" && matches!(pose, Pose::Built) {
                assert!(
                    at_band(&got, |(lo, hi)| zero < lo && hi < k),
                    "{what}: a slit K·ε wide, built at f64 a hair narrower, refuses by a \
                     bracket wholly in the band: {got:?}"
                );
            } else {
                assert!(
                    at_band(&got, |(lo, hi)| zero < lo && lo <= k && k <= hi),
                    "{what}: a slit K·ε wide refuses by a bracket across the band's edge: {got:?}"
                );
            }
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            let (got, ..) = asked!($t, slit_ring(2.0 * k), 1e-2, pose, SLIT);
            assert_eq!(
                got,
                Embedding::Embedded,
                "{what}: a slit 2K·ε wide is embedded"
            );
        }
    }};
}

/// **A ring cut through by a slit reads the slit by one bracket per pair
/// of faces across it**, which share nothing ([`slit_ring`]), asked of
/// the slit's two faces alone ([`SLIT`]): a slit `K·ε/2` wide refuses
/// [`EngineRefusal::BandGap`] with the bracket's lower end in the band;
/// one `K·ε` wide refuses with a bracket across the band's edge, or, as
/// built at `f64`, where the slit rounds a hair narrower than `K·ε`, with
/// one wholly in the band (and is embedded where it rounds a hair wider); both short of the pair budget; and one `2K·ε`
/// wide is embedded. As built
/// and turned, at both scalars. Red where a bracket in the band or
/// across its edge parts its pair, or where the slit is split on toward
/// the pair budget. (The whole ring is refused first by the cap's edge
/// across the slit:
/// [`a_slit_ring_is_refused_by_the_caps_edge_across_its_slit`].)
#[test]
fn a_slit_ring_reads_its_slit_by_one_bracket_per_pair() {
    slit_rows_at!(f64, "f64");
    slit_rows_at!(geom_core::interval::Interval, "Interval");
}

/// Whether `got` names a part within the band, its length read by
/// `holds` (`clearance::part_distance`, asked beside what two faces
/// share before the walk).
fn a_part_in_band(got: &Embedding, holds: impl Fn((f64, f64)) -> bool) -> bool {
    matches!(
        got,
        Embedding::Refused(EngineRefusal::Sliver { near: Some(part), .. }) if holds(part.length)
    )
}

macro_rules! whole_slit_rows_at {
    ($t:ty, $name:literal) => {{
        let (zero, k) = (band().zero(), band().escalate());
        for pose in Pose::ALL {
            let what = format!("{}, {pose:?}", $name);
            let (got, receipt, ..) = asked!($t, slit_ring(0.5 * k), 1e-2, pose, Asked::Whole);
            assert!(
                a_part_in_band(&got, |(lo, hi)| zero < lo && hi < k),
                "{what}: a slit K·ε/2 wide refuses by the cap's edge across it, in the band: \
                 {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            // At the band's edge the cap's edge across the slit may be read
            // in the band (named, its low end no farther than K·ε) or stall
            // there, its bracket's low end in the band (`BandGap`); which
            // one is f64's rounding, so either refuses and neither may part
            // the slit, unless f64 built it a hair wider ([`built_wider`]).
            let (got, receipt, ..) = asked!($t, slit_ring(k), 1e-2, pose, Asked::Whole);
            let wider = $name == "f64" && matches!(pose, Pose::Built) && built_wider(k);
            assert!(
                wider && got == Embedding::Embedded
                    || a_part_in_band(&got, |(lo, _)| zero < lo && lo <= k)
                    || matches!(
                        got,
                        Embedding::Refused(EngineRefusal::BandGap { separation: at, .. })
                            if zero < at.0 && at.0 <= k && holds_distance(at, k)
                    ),
                "{what}: a slit K·ε wide refuses at the band's edge, the cap's edge across it \
                 named in the band or stalled there: {got:?}"
            );
            assert!(
                receipt.splits < PAIRS / 64,
                "{what}: short of the pair budget: {receipt:?}"
            );
            let (got, ..) = asked!($t, slit_ring(2.0 * k), 1e-2, pose, Asked::Whole);
            assert_eq!(
                got,
                Embedding::Embedded,
                "{what}: a slit 2K·ε wide is embedded"
            );
        }
    }};
}

/// **A ring cut through by a slit is refused by the cap's edge across
/// the slit**, asked whole ([`slit_ring`]), before the walk reads the
/// slit faces' bracket. Each cap shares an edge with one slit face, and
/// its edge along the other stands the slit's width from that face: the
/// part ask beside the shared edge (`clearance::part_distance`) reads
/// that edge, and a refusal it holds outranks every refusal of the
/// walk's, the slit faces' [`EngineRefusal::BandGap`] among them. A slit
/// `K·ε/2` wide refuses naming the edge, its length in the band. One
/// `K·ε` wide refuses at the band's edge, by either refusal the edge
/// allows: the edge named, its low end no farther than `K·ε`, or its
/// reading stalled at the band, its low end in it ([`EngineRefusal::BandGap`],
/// `part_distance::STALL_CUTS`). Which one is the floats': as built at
/// `f64` the slit rounds a hair narrower than `K·ε` and the edge is
/// named, and at `Interval`, and turned at either scalar, the reading
/// stalls. Both
/// short of the pair budget; and one `2K·ε` wide is embedded. As built
/// and turned, at both scalars, at ε `1e-6`, `1e-9` and `1e-12` alike.
/// Red where a slit in the band is parted, or split on toward the pair
/// budget.
#[test]
fn a_slit_ring_is_refused_by_the_caps_edge_across_its_slit() {
    whole_slit_rows_at!(f64, "f64");
    whole_slit_rows_at!(geom_core::interval::Interval, "Interval");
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
                    max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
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
                    max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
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
