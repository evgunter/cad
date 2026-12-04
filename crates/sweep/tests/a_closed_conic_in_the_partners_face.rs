//! **A closed conic lying in the partner's face.** A one-segment circle
//! is one edge with one vertex, both its ends. Where such an edge of one
//! operand lies in a face of the other, the section loop is that edge,
//! and its one site is the edge's vertex: one pair record carries both
//! of the loop's germs, one each way round it. The join takes it as one
//! segment (`boolean::join`'s `one_site_segments`): the edge's own side
//! copies it whole, and the partner's face is pierced at the site and
//! joined there as a ring of its own, or, where that face's boundary
//! runs through the site (two rims tangent at their vertices), walled
//! off in the face from its boundary vertex. Where the partner holds the circle
//! along a closed edge of its own through the same vertex (two coaxial
//! one-segment circles phased alike), both sides copy their edges.
//!
//! The rows, each a one-segment circle built through the raw loop door:
//!
//! - a boss standing on a plate's top face, its vertex at four azimuths,
//!   and one hanging under its bottom face off the axis, with the
//!   census; the same boss at `Interval`;
//! - a second boss on a plate whose top face already holds a boss's
//!   ring, and a boss over a hole whose ring lies inside its rim;
//! - a boss over a hole or a pocket, by pose: tangent to its rim inside
//!   or outside, apart, concentric, each read alike in the two-arc form,
//!   and the tangent poses turned; and tangent inside with short arcs
//!   either side of the tip, whose union is one shell pinched along them,
//!   and the rims swapped, a boss inside a hole touching it along them,
//!   whose union is two solids;
//! - the boss and the hole tilted, their rims ellipses tangent outside,
//!   in both forms;
//! - a plug in the bore of an annulus standing on a plate;
//! - rods tangent inside one another along a ruling, a rim lying flush
//!   in the partner's top or floor, at rest and turned;
//! - a triangle revolved straddling a cylinder's or a cone's wall, each
//!   two half-turn faces, its vertex on the azimuth-0 seam (the loop has
//!   two sites);
//! - the same triangle straddling a torus's tube at five parallels, and
//!   a revolved tube, an extruded cylinder and a frustum clear of the
//!   axis, each wall one face wrapping the axis: the vertex on the wall's
//!   wrap edge, and turned off it; a puck resting on a torus's parallel,
//!   alike; and a boss whose rim touches a bead's wrap edge without
//!   winding round it, which escalates before the join;
//! - two equal coaxial cylinders stacked end to end;
//! - a tube whose rim lies inside one face of a ball, and a tube through
//!   a ball across its wrap edge;
//! - a puck and the quarter-disc ring revolved round it.
//!
//! Every row runs ∪, ∩ and both differences in both operand orders, and
//! each run is read through `differential::outcome` (tiers 2 and 3′, the
//! certificate, the legal operand, the closed-form volume) and meshed;
//! a mesh along the short arcs' pinch holds four triangles at an edge.
//! The ∩ of two solids meeting only in a face is empty. The puck runs
//! its unions alone: its ∩ and differences refuse
//! `FallbackExtentUnsupported` on the ring's torus, tangent to the puck's
//! top along its rim
//! (`work/reachhold/a-puck-and-its-rounding-ring-refuse-intersect-and-difference-on-the-tangent-top.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, SQRT_2, TAU};

use geom_core::{Affine3, Arc2, Bounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::{ball_poled_z, brick, revolved_about_y};
use sweep::{ExtrudeSide, Extrusion, Revolution, extrude};
use topo::{
    AtRestBody, AtRestPolicy, Body, BooleanError, BooleanResult, CensusContact, ContactKind,
    JoinError, ValidationError,
};

use crate::common::differential::{
    VOLUME_CLAIM, VOLUME_PAD_BUDGET, Verdict, every_op_both_orders, judged, judged_within, outcome,
};
use crate::common::oracles::{ball_volume, cap_volume};
use crate::common::poses::torax_pose;

fn tol() -> Tol {
    Tol::witness()
}

/// A one-segment circle of radius `r` about `(cx, cy)`, its one vertex
/// at azimuth `az`.
fn circle<T: Real>(cx: f64, cy: f64, r: f64, az: f64) -> ProfileLoop<T> {
    let f = T::from_f64;
    RawLoop::new([(
        Point2::new(f(cx + r * az.cos()), f(cy + r * az.sin())),
        Segment::Arc(Arc2 {
            centre: Point2::new(f(cx), f(cy)),
            radius: f(r),
            sweep: f(TAU),
        }),
    )])
}

/// `loops` extruded from `z = z0` up by `h`.
fn extruded<T: Decide + AtRestPolicy<Finished = topo::AtRestBody<T>>>(
    loops: Vec<ProfileLoop<T>>,
    z0: f64,
    h: f64,
) -> Body<T> {
    let f = T::from_f64;
    let profile = Profile::new(SketchPlane::<T>::xy(), loops)
        .validate(tol())
        .unwrap();
    let depth = Extrusion::Distance {
        depth: f(h),
        side: ExtrudeSide::Along,
    };
    let body = extrude(&profile, depth, tol()).unwrap().body;
    let up = Affine3::translation(Vec3::new(f(0.0), f(0.0), f(z0)));
    moved(&body, &up)
}

fn fin<T: AtRestPolicy<Finished = topo::AtRestBody<T>>>(
    what: &str,
    body: Body<T>,
) -> AtRestBody<T> {
    topo::test_support::finished(what, body, tol())
}

/// The plate `[−1, 1]² × [−0.5, 0]`: 2.
fn plate<T: Decide + AtRestPolicy<Finished = topo::AtRestBody<T>>>() -> AtRestBody<T> {
    fin(
        "the plate",
        brick((-1.0, 1.0), (-1.0, 1.0), (-0.5, 0.0), tol()),
    )
}

/// A body's shells, faces, rings, edges and vertices.
fn census<T: Real>(body: &Body<T>) -> [usize; 5] {
    [
        body.shells().count(),
        body.faces().count(),
        body.faces().map(|(_, f)| f.rings.len()).sum(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

/// One run's verdict: `SOUND` at its closed form, or an empty result
/// where the closed form is empty; a body is meshed, a window in a
/// curved face included. The body's [`census`], if there is one.
///
/// `pad` is the widest volume enclosure accepted
/// (`differential::judged_within`).
fn holds(
    row: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    pad: f64,
) -> Option<[usize; 5]> {
    let counted = match &r {
        Ok(BooleanResult::Body(b)) => {
            let m =
                mesh::tessellate(&b.body, 5e-3, tol()).unwrap_or_else(|e| panic!("{row}: {e:?}"));
            mesh::validate::check_mesh(&m).unwrap_or_else(|e| panic!("{row}: mesh {e:?}"));
            Some(census(&b.body))
        }
        _ => None,
    };
    let j = judged_within(r, Some(want), tol(), pad);
    let ok = if want == 0.0 {
        j.line.starts_with("EMPTY ok")
    } else {
        j.line.starts_with("OK SOUND")
    };
    assert!(ok, "{row}: {}", j.line);
    counted
}

/// Every op in both orders between `a` and `b` (volumes `va`, `vb`,
/// overlapping in `vab`), each held to its closed form ([`holds`]);
/// their censuses, by op.
fn every_op(
    what: &str,
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    v: (f64, f64, f64),
) -> Vec<(&'static str, Option<[usize; 5]>)> {
    every_op_both_orders(a, b, v, tol())
        .into_iter()
        .map(|(op, r, want)| {
            let row = format!("{what}: {op}");
            (op, holds(&row, r, want, VOLUME_PAD_BUDGET))
        })
        .collect()
}

/// A boss on the plate's census, by op, counted by hand: the union is
/// the plate's six faces, the boss's wall and top, and its rim a ring
/// of the plate's top (one shell, 8 faces, 1 ring, 15 edges, 10
/// vertices); the boss less the plate is the boss (3, 3, 2); the plate
/// less the boss is the plate (6, 12, 8).
const BOSS_ON_PLATE: [(&str, Option<[usize; 5]>); 6] = [
    ("A ∪ B", Some([1, 8, 1, 15, 10])),
    ("B ∪ A", Some([1, 8, 1, 15, 10])),
    ("A ∩ B", None),
    ("B ∩ A", None),
    ("A ∖ B", Some([1, 3, 0, 3, 2])),
    ("B ∖ A", Some([1, 6, 0, 12, 8])),
];

/// Both unions of `a` and `b`, which meet in no volume, held to `want`.
fn both_unions(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, want: f64) {
    for (op, r) in [
        ("A ∪ B", topo::union(a, b, tol())),
        ("B ∪ A", topo::union(b, a, tol())),
    ] {
        holds(&format!("{what}: {op}"), r, want, VOLUME_PAD_BUDGET);
    }
}

/// The union of `a` and `b`, which must build.
fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    topo::union(a, b, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone()
}

/// **A boss on a plate**: the cylinder `r = 0.3`, `z ∈ [0, 1]`, standing
/// on the top face, its rim's vertex at four azimuths; and the same
/// cylinder hung under the bottom face about `(0.2, 0.1)`. Boss `0.09π`,
/// plate 2, overlap 0.
#[test]
fn a_boss_on_a_plate() {
    let plate = plate();
    for az in [0.0, 1.0, PI, -2.0] {
        let boss = fin(
            "the boss",
            extruded(vec![circle(0.0, 0.0, 0.3, az)], 0.0, 1.0),
        );
        let what = format!("a boss, vertex at {az}");
        let counted = every_op(&what, &boss, &plate, (0.09 * PI, 2.0, 0.0));
        assert_eq!(counted, BOSS_ON_PLATE, "{what}: census");
    }
    let under = fin(
        "the boss",
        extruded(vec![circle(0.2, 0.1, 0.3, 0.5)], -1.5, 1.0),
    );
    let counted = every_op("a boss under", &under, &plate, (0.09 * PI, 2.0, 0.0));
    assert_eq!(counted, BOSS_ON_PLATE, "a boss under: census");
}

/// **The boss on the plate at `Interval`**, its vertex at two
/// azimuths: every op builds at tier 3 with the f64 run's census (∩
/// empty), and its volume enclosure brackets the closed form.
#[test]
fn a_boss_on_a_plate_at_interval() {
    let plate = plate::<Interval>();
    for az in [0.0, 1.0] {
        let boss = fin(
            "the boss",
            extruded::<Interval>(vec![circle(0.0, 0.0, 0.3, az)], 0.0, 1.0),
        );
        let (vb, vp) = (0.09 * PI, 2.0);
        for ((op, r), (_, counted)) in [
            ("A ∪ B", topo::union(&boss, &plate, tol())),
            ("B ∪ A", topo::union(&plate, &boss, tol())),
            ("A ∩ B", topo::intersect(&boss, &plate, tol())),
            ("B ∩ A", topo::intersect(&plate, &boss, tol())),
            ("A ∖ B", topo::subtract(&boss, &plate, tol())),
            ("B ∖ A", topo::subtract(&plate, &boss, tol())),
        ]
        .into_iter()
        .zip(BOSS_ON_PLATE)
        {
            let what = format!("vertex at {az}, {op}");
            let want = match op {
                "A ∪ B" | "B ∪ A" => vb + vp,
                "A ∖ B" => vb,
                "B ∖ A" => vp,
                _ => 0.0,
            };
            let r = r.unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let Some(b) = r.body() else {
                assert_eq!(want, 0.0, "{what}: empty");
                assert_eq!(counted, None, "{what}: empty");
                continue;
            };
            topo::validate_geometric(&b.body, tol())
                .unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
            assert_eq!(Some(census(&b.body)), counted, "{what}: census");
            let v =
                topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol()))
                    .expect("the measured body")
                    .met()
                    .expect("the measured body")
                    .volume;
            assert!(
                v.lo() <= want && want <= v.hi() && v.hi() - v.lo() < 1e-9,
                "{what}: [{}, {}] against {want}",
                v.lo(),
                v.hi()
            );
        }
    }
}

/// **The pierced face's other rings**: a second boss on a plate whose
/// top face holds the first boss's ring, outside the new rim; and a boss
/// over a hole `r = 0.1`, whose ring lies inside the rim and goes to the
/// disc the rim cuts out.
#[test]
fn a_boss_beside_a_ring_and_over_a_hole() {
    let first = fin(
        "the first boss",
        extruded(vec![circle(-0.5, 0.0, 0.3, 0.0)], 0.0, 1.0),
    );
    let second = fin(
        "the second boss",
        extruded(vec![circle(0.5, 0.0, 0.3, 1.0)], 0.0, 1.0),
    );
    let one = topo::union(&plate::<f64>(), &first, tol())
        .unwrap()
        .body()
        .unwrap()
        .body
        .clone();
    every_op(
        "the second boss",
        &second,
        &one,
        (0.09 * PI, 2.0 + 0.09 * PI, 0.0),
    );
    let square = RawLoop::polygon([
        Point2::new(-1.0, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ]);
    let holed = fin(
        "the holed plate",
        extruded(vec![square, circle(0.0, 0.0, 0.1, 0.0)], -0.5, 0.5),
    );
    let boss = fin(
        "the boss",
        extruded(vec![circle(0.0, 0.0, 0.3, 0.0)], 0.0, 1.0),
    );
    every_op(
        "a boss over a hole",
        &boss,
        &holed,
        (0.09 * PI, 2.0 - 0.005 * PI, 0.0),
    );
}

/// **The containment fallback cuts a closed rim, beside a ring too.** The
/// boss `r = 0.3` less the plate is the boss, by the fallback, which
/// divides the plate's top along the boss's rim, one closed edge whose
/// vertex touches the top with no surgery, with a circular edge from a
/// lone vertex: the disc is held by the boss's floor, and the rest of the
/// top is a discard.
///
/// Over the hole `r = 0.1` the cut is the same: the rim's vertex reads in
/// the corner of the top it leaves into, beside the hole's ring, because
/// the corner's lever is each bound's extent from above
/// (`geom_brep::edge_extent_sup`), the closed ring's diameter, where its
/// collapsed chord read every side Zero and the vertex in no corner
/// (`work/honejoin/a-fallback-cut-refuses-beside-a-ring-a-seam-or-a-pinch.md`,
/// its ring pose). With a lid standing on the boss as well, the lid's
/// bottom is cut along the boss's top rim and held there too: each face
/// is cut on its own. The body is the boss throughout. Red before the
/// fallback cut: the plain top was one whole row; at the chord lever the
/// holed top was uncut, "lies in no corner".
#[test]
fn the_fallback_cuts_a_closed_rim_beside_a_ring() {
    let boss = fin(
        "the boss",
        extruded(vec![circle(0.0, 0.0, 0.3, 0.0)], 0.0, 1.0),
    );
    let square = || {
        RawLoop::polygon([
            Point2::new(-1.0, -1.0),
            Point2::new(1.0, -1.0),
            Point2::new(1.0, 1.0),
            Point2::new(-1.0, 1.0),
        ])
    };
    let holed = || {
        fin(
            "the holed plate",
            extruded(vec![square(), circle(0.0, 0.0, 0.1, 0.0)], -0.5, 0.5),
        )
    };
    let lid = fin("the lid", extruded(vec![square()], 1.0, 0.5));
    let lidded = united(&holed(), &lid);
    // Each case, and whether a lid's bottom is cut beside the top.
    let cases = [
        ("the plate", plate(), false),
        ("the holed plate", holed(), false),
        ("the holed plate and a lid", lidded, true),
    ];
    for (label, other, lid_held) in cases {
        let Ok(BooleanResult::Body(out)) = topo::subtract(&boss, &other, tol()) else {
            panic!("{label}: the boss less it builds");
        };
        assert_eq!(
            out.kind,
            topo::BooleanResultKind::OperandA,
            "{label}: the fallback"
        );
        let n = &out.naming;
        let root = |f| n.face_fragments_b.root(f);
        // The rows by the plane of the B face they name: the top at z 0,
        // the lid's bottom at z 1.
        let level = |f: topo::FaceKey| match topo::face_normal::face_carrier_desc(&other, root(f)) {
            Some(geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { origin, .. })) => {
                (origin.z * 2.0).round() as i8
            }
            c => panic!("{label}: a plane face, {c:?}"),
        };
        let held: Vec<i8> = n.substituted.iter().map(|s| level(s.face)).collect();
        let uncut: Vec<(i8, &str)> = n
            .uncut
            .iter()
            .map(|u| (level(u.face), u.what.as_str()))
            .collect();
        let want: Vec<i8> = if lid_held { vec![0, 2] } else { vec![0] };
        assert_eq!(held, want, "{label}: the faces held in part, by level");
        for s in &n.substituted {
            assert!(
                n.discards.iter().any(|r| r.operand == s.operand
                    && r.face != s.face
                    && root(r.face) == root(s.face)),
                "{label}: the rest of a cut face is a discard"
            );
        }
        assert_eq!(uncut, vec![], "{label}: nothing left uncut");
    }
}

/// **A plug in an annulus's bore**: the plate united with the tube
/// `r ∈ [0.3, 0.5]`, `z ∈ [0, 1]`, and the cylinder `r = 0.3` of the
/// same height filling its bore, every vertex at one azimuth, at two.
/// The plug's floor rim lies in the plate's top along the bore's floor
/// rim, a closed edge of each through one site, in a ring of the
/// plate's top: its join is a lone ring holding the null edge and the
/// closed edge (`chord_join`'s `LoneRing::Closed`), whose chord runs
/// against the edge's half beside it (`closed_chord_runs_forward`) and
/// is stated in a chart. Plug `0.09π`, the plate and tube `2 + 0.16π`,
/// overlap 0.
#[test]
fn a_plug_in_an_annulus_bore() {
    for az in [0.0, 1.0] {
        let tube = fin(
            "the tube",
            extruded(
                vec![circle(0.0, 0.0, 0.5, az), circle(0.0, 0.0, 0.3, az)],
                0.0,
                1.0,
            ),
        );
        let annulus = united(&plate(), &tube);
        let plug = fin(
            "the plug",
            extruded(vec![circle(0.0, 0.0, 0.3, az)], 0.0, 1.0),
        );
        every_op(
            &format!("a plug, vertices at {az}"),
            &plug,
            &annulus,
            (0.09 * PI, 2.0 + 0.16 * PI, 0.0),
        );
    }
}

/// What one op of [`a_boss_over_a_hole_by_pose`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reads {
    /// Empty, as its closed form is.
    Empty,
    /// `SOUND` at its closed form, in this many shells.
    Sound(usize),
    /// Two shells at the closed form, the boss and the plate touching
    /// along the rim circle, whose tier 3′ finds that edge–edge overlap
    /// unrecorded, and nothing else but curved pairs it cannot decide.
    Unrecorded,
    /// Two shells at the closed form, the boss and the plate touching at
    /// a point, whose tier 3′ fails only on curved pairs it cannot
    /// decide
    /// (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
    Undecided,
    /// `Join(SectionLoopUndecided)`.
    LoopsUndecided,
    /// `Join(UnpairedLooseEnds { count })`.
    Loose(usize),
}

/// A pose's unions, over the through hole and over the pocket; its
/// intersections are empty and its differences `SOUND` in one shell.
type Cells = [Reads; 2];

/// One op's run held to what it `reads` ([`Reads`]), its closed form
/// `want`.
fn reads_as(row: &str, r: Result<BooleanResult<f64>, BooleanError>, want: f64, reads: Reads) {
    let refused = |r: &Result<BooleanResult<f64>, BooleanError>| match r {
        Err(BooleanError::Join(j)) => match j.error() {
            JoinError::SectionLoopUndecided { .. } => Some(Reads::LoopsUndecided),
            JoinError::UnpairedLooseEnds { count } => Some(Reads::Loose(*count)),
            _ => None,
        },
        _ => None,
    };
    match reads {
        Reads::Empty => {
            assert_eq!(want, 0.0, "{row}: the closed form");
            holds(row, r, want, VOLUME_PAD_BUDGET);
        }
        Reads::Sound(shells) => {
            let counted = holds(row, r, want, VOLUME_PAD_BUDGET);
            assert_eq!(counted.map(|c| c[0]), Some(shells), "{row}: shells");
        }
        Reads::Unrecorded | Reads::Undecided => {
            let r = r.unwrap_or_else(|e| panic!("{row}: {e:?}"));
            let b = r.body().unwrap_or_else(|| panic!("{row}: empty"));
            assert_eq!(census(&b.body)[0], 2, "{row}: shells");
            let t3p = topo::validate_pseudomanifold(&b.body, b.contacts(), tol());
            let rim = |e: &ValidationError| {
                matches!(
                    e,
                    ValidationError::UnrecordedContact {
                        contact: CensusContact::EdgeEdgeOverlap { .. },
                        ..
                    }
                )
            };
            let curved =
                |e: &ValidationError| matches!(e, ValidationError::CensusUndecidable { .. });
            assert!(
                t3p.as_ref()
                    .is_err_and(|es| es.iter().any(rim) == (reads == Reads::Unrecorded)
                        && es.iter().all(|e| rim(e) || curved(e))),
                "{row}: tier 3′ {t3p:?}"
            );
            let v =
                topo::mass_properties(&b.body, tol(), topo::test_support::pinned_resolution(tol()))
                    .expect("the measured body")
                    .met()
                    .expect("the measured body")
                    .volume;
            assert!((v - want).abs() < 1e-7, "{row}: volume {v} against {want}");
            let line = outcome(Ok(r), want, tol());
            assert!(
                line.starts_with("OK BAD t2=true t3p=false cert=true operand=true"),
                "{row}: {line}"
            );
        }
        refusal => assert_eq!(
            refused(&r),
            Some(refusal),
            "{row}: {:?}",
            r.map(|_| "a body")
        ),
    }
}

/// A rim of radius `r` about `(cx, 0)`: a one-segment circle with its
/// vertex at azimuth `az` (`one`), or two arcs with vertices there and
/// opposite.
fn rim(one: bool, cx: f64, r: f64, az: f64) -> ProfileLoop<f64> {
    if one {
        return circle(cx, 0.0, r, az);
    }
    let arc = |a: f64| {
        (
            Point2::new(cx + r * a.cos(), r * a.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(cx, 0.0),
                radius: r,
                sweep: PI,
            }),
        )
    };
    RawLoop::new([arc(az), arc(az + PI)])
}

/// The plate's outline, `[−1, 1]²`.
fn square() -> ProfileLoop<f64> {
    RawLoop::polygon([
        Point2::new(-1.0, -1.0),
        Point2::new(1.0, -1.0),
        Point2::new(1.0, 1.0),
        Point2::new(-1.0, 1.0),
    ])
}

/// A pose of [`a_boss_over_a_hole_by_pose`]: its name, the hole's
/// centre `x`, radius and vertex azimuth, the boss's vertex azimuth, and
/// what its ops read, with one-segment rims and with two-arc rims alike.
type Pose = (&'static str, f64, f64, f64, f64, Cells);

/// The poses of [`a_boss_over_a_hole_by_pose`], the tangent ones first.
fn poses() -> [Pose; 16] {
    use Reads::{Sound, Undecided, Unrecorded};
    let crescent = [Sound(1), Sound(2)];
    let built = [Sound(1); 2];
    [
        (
            "tangent inside, vertices there",
            0.2,
            0.1,
            0.0,
            0.0,
            crescent,
        ),
        (
            "tangent inside, the boss's at 1",
            0.2,
            0.1,
            0.0,
            1.0,
            crescent,
        ),
        (
            "tangent inside, the boss's at π",
            0.2,
            0.1,
            0.0,
            PI,
            crescent,
        ),
        (
            "tangent inside, the hole's at 1",
            0.2,
            0.1,
            1.0,
            0.0,
            crescent,
        ),
        (
            "tangent inside, the hole's at π",
            0.2,
            0.1,
            PI,
            0.0,
            crescent,
        ),
        (
            "tangent inside, neither there",
            0.2,
            0.1,
            2.0,
            1.0,
            crescent,
        ),
        (
            "the boss inside the hole, tangent",
            -0.1,
            0.4,
            0.0,
            0.0,
            [Undecided; 2],
        ),
        ("tangent outside, vertices there", 0.4, 0.1, PI, 0.0, built),
        (
            "tangent outside, the boss's there",
            0.4,
            0.1,
            0.0,
            0.0,
            built,
        ),
        (
            "tangent outside, the hole's there",
            0.4,
            0.1,
            PI,
            1.0,
            built,
        ),
        (
            "tangent outside, the boss's at 1",
            0.4,
            0.1,
            0.0,
            1.0,
            built,
        ),
        ("tangent outside, neither there", 0.4, 0.1, 2.0, 1.0, built),
        ("inside, apart", 0.1, 0.1, 0.0, 0.0, [Sound(1), Sound(2)]),
        ("concentric, equal", 0.0, 0.3, 0.0, 0.0, [Unrecorded; 2]),
        (
            "concentric, equal, the hole's at 1",
            0.0,
            0.3,
            1.0,
            0.0,
            [Unrecorded; 2],
        ),
        ("concentric, larger", 0.0, 0.4, 0.0, 0.0, [Sound(2); 2]),
    ]
}

/// One pose's ops in both forms, through and pocketed, every op in both
/// orders, both operands turned by `turn` where one is given.
fn by_pose((pose, hx, hr, hole_az, boss_az, cells): Pose, turn: Option<&Affine3<f64>>) {
    let placed = |what: &str, body: Body<f64>| match turn {
        None => fin(what, body),
        Some(turn) => fin(what, moved(&body, turn)),
    };
    let vb = 0.09 * PI;
    for form in [true, false] {
        for (pocket, depth) in [(false, 0.5), (true, 0.25)] {
            let what = format!(
                "{pose}, {}, {}{}",
                if form { "one segment" } else { "two arcs" },
                if pocket { "pocket" } else { "through" },
                if turn.is_some() { ", turned" } else { "" }
            );
            let boss = placed(
                "the boss",
                extruded(vec![rim(form, 0.0, 0.3, boss_az)], 0.0, 1.0),
            );
            let holed = if pocket {
                let cutter = fin(
                    "the cutter",
                    extruded(vec![rim(form, hx, hr, hole_az)], -0.25, 0.5),
                );
                let cut = topo::subtract(&plate(), &cutter, tol()).unwrap();
                placed(
                    "the pocketed plate",
                    cut.body().unwrap().body.clone().into_body(),
                )
            } else {
                placed(
                    "the holed plate",
                    extruded(vec![square(), rim(form, hx, hr, hole_az)], -0.5, 0.5),
                )
            };
            let vh = 2.0 - PI * hr * hr * depth;
            for (op, r, want) in every_op_both_orders(&boss, &holed, (vb, vh, 0.0), tol()) {
                let reads = match op {
                    "A ∪ B" | "B ∪ A" => cells[usize::from(pocket)],
                    "A ∩ B" | "B ∩ A" => Reads::Empty,
                    _ => Reads::Sound(1),
                };
                reads_as(&format!("{what}: {op}"), r, want, reads);
            }
        }
    }
}

/// **A boss over a hole, by pose**: the boss `r = 0.3`, `z ∈ [0, 1]`,
/// over the plate holed through (`z ∈ [−0.5, 0]`) or pocketed (cut by
/// `subtract` to `z = −0.25`) by a circle about `(x, 0)`, each rim a
/// one-segment circle with its vertex at the azimuth given, or two arcs
/// with vertices there and opposite ([`poses`]). Every op in both
/// orders.
///
/// Where the hole lies inside the boss's rim, tangent to it at
/// `(0.3, 0, 0)`, the boss's floor and the plate's top face overlap in
/// a crescent that narrows to the tangent point. A vertex of either rim
/// there puts a vertex pair at the point (the other rim is split
/// there), and so does a touch with no vertex there, where the sweep
/// splits both rims. The two faces' sectors there touch at first order
/// and overlap one order down (`boolean::sectors` `sector_overlap`),
/// and the union glues them over the crescent: one shell through, and
/// pocketed two, the cavity touching the outer shell at the point. The
/// intersection is empty and the differences keep the operands.
///
/// The boss inside a hole tangent to its rim (`r = 0.4` about
/// `(−0.1, 0)`) curves the other way: the floor and the top only touch,
/// and the union is two solids. Outside the rim, tangent, the faces'
/// sectors coincide at first order and the union builds in one shell,
/// in both forms, wherever the vertices lie: a one-segment rim's
/// midpoint is read where its two-arc form's far vertex would be
/// (`boolean::sectors::closed_reach`), and the boss's rim walled off in
/// the plate's top at the shared vertex (`boolean::join`'s
/// `closes_at_its_site`). The pose `tangent outside, the boss's there`
/// has both rims at `circle()`'s phase, each vertex at azimuth 0. A
/// concentric hole of the
/// boss's radius leaves two solids touching along the rim, and the
/// union's records name only the vertex pair
/// (`work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`);
/// a larger one leaves them apart.
///
/// The same crescent between faces aligned (a holed plate standing on
/// `z = 0` beside the boss, its hole tangent inside the boss's rim)
/// overlaps the operands. In the one-segment form the plate's top cuts
/// the boss's wall at the hole's vertex, and the piece of wall between
/// the two floors has every edge on the plate's boundary: its rims in
/// the plate's top and floor, its wrap edge along the hole's wall. No
/// witness reads that curved face's interior, and the boss's floor is
/// flush with the plate's, so the join reads the floor rim's section
/// loops at their seam (`boolean::join`'s `seam_germ_side`), its closed
/// rim chords levered by their length. The unions build at their closed
/// form, `SOUND`. The intersections refuse `MixedSeam` and the
/// differences `EdgeUndescribed`, typed, past the join. The two-arc
/// form refuses at the join, `UnpairedLooseEnds`.
#[test]
fn a_boss_over_a_hole_by_pose() {
    use Reads::{Loose, Sound};
    for pose in poses() {
        by_pose(pose, None);
    }
    // The one segment form reads its section loops at the seam; the two
    // arc form refuses at the join.
    let aligned = |form: bool| {
        let boss = fin(
            "the boss",
            extruded(vec![rim(form, 0.0, 0.3, 0.0)], 0.0, 1.0),
        );
        let beside = fin(
            "the plate beside",
            extruded(vec![square(), rim(form, 0.2, 0.1, 0.0)], 0.0, 0.5),
        );
        let v = (PI * 0.09, (4.0 - PI * 0.01) * 0.5, PI * 0.04);
        every_op_both_orders(&boss, &beside, v, tol())
    };
    for (op, r, want) in aligned(true) {
        let row = format!("aligned, one segment: {op}");
        match op {
            "A ∪ B" | "B ∪ A" => reads_as(&row, r, want, Sound(1)),
            "A ∩ B" | "B ∩ A" => assert!(
                matches!(r, Err(BooleanError::MixedSeam { .. })),
                "{row}: {r:?}"
            ),
            _ => assert!(
                matches!(r, Err(BooleanError::EdgeUndescribed { .. })),
                "{row}: {r:?}"
            ),
        }
    }
    for (op, r, _) in aligned(false) {
        reads_as(&format!("aligned, two arcs: {op}"), r, 0.0, Loose(4));
    }
}

/// **The tangent poses turned**: each tangent pose of
/// [`a_boss_over_a_hole_by_pose`], both operands turned rigidly off the
/// axes ([`torax_pose`]), reads the cells it reads at rest.
#[test]
fn a_boss_over_a_hole_tangent_to_it_turned() {
    let turn = torax_pose();
    for pose in poses().into_iter().filter(|p| p.0.contains("tangent")) {
        by_pose(pose, Some(&turn));
    }
}

/// **A crescent's bodies read right point by point**: each
/// tangent-inside pose of [`a_boss_over_a_hole_by_pose`] (the hole
/// `r = 0.1` about `(0.2, 0)`, the vertices at the azimuths given), both
/// forms, through and pocketed, every op in both orders. Each body is
/// read by `point_in_solid` against the operands' membership on a grid
/// and in and beside the crescent near its tip: none reads wrong or
/// undecided. On `z = 0` inside the boss's rim and outside the hole the
/// union is interior, the two faces glued. A union holds one shell
/// through and two pocketed, two vertices at the tangent point, and one
/// vertex–vertex record between them: the pinch.
#[test]
fn a_crescents_bodies_read_right_and_pinch_at_one_vertex_pair() {
    let band = geom_core::Band::linear(tol()).expect("the band");
    let m = 2e-4;
    let near = |v: f64, a: f64| (v - a).abs() < m;
    let touch = Point3::new(0.3, 0.0, 0.0);
    let n = 9;
    let at = |t: usize, lo: f64, hi: f64| lo + (hi - lo) * (t as f64 + 0.37) / (n as f64 + 1.0);
    let mut samples: Vec<Point3<f64>> = (0..=n)
        .flat_map(|i| (0..=n).flat_map(move |j| (0..=n).map(move |k| (i, j, k))))
        .map(|(i, j, k)| Point3::new(at(i, -0.4, 0.45), at(j, -0.4, 0.4), at(k, -0.6, 1.1)))
        .collect();
    for phi in [-0.6, -0.3, -0.15, -0.08, -0.04, 0.03, 0.06, 0.12, 0.25, 0.5] {
        // Along azimuth `phi` about the boss's axis, from the hole's rim
        // (`t² − 0.4·cos φ·t + 0.03 = 0`, where the ray meets it) to the
        // boss's at `0.3`.
        let (s, c) = f64::sin_cos(phi);
        let disc = 0.16 * c * c - 0.12;
        let t_hole = if disc > 0.0 {
            (0.4 * c + disc.sqrt()) / 2.0
        } else {
            0.0
        };
        for f in [0.25, 0.5, 0.75] {
            let t = t_hole + (0.3 - t_hole) * f;
            for z in [-1e-3, 0.0, 1e-3, 2e-2, -2e-2] {
                samples.push(Point3::new(t * c, t * s, z));
            }
        }
        for t in [0.305, 0.32, t_hole * 0.98] {
            for z in [-1e-3, 0.0, 1e-3] {
                samples.push(Point3::new(t * c, t * s, z));
            }
        }
    }
    for dz in [-5e-3, 5e-3, -5e-4, 5e-4] {
        for dx in [-2e-3, 2e-3] {
            samples.push(Point3::new(0.3 + dx, 0.0, dz));
        }
    }
    let poses = poses();
    for (pose, hx, hr, hole_az, boss_az, _) in poses
        .into_iter()
        .filter(|p| p.0.starts_with("tangent inside"))
    {
        assert_eq!((hx, hr), (0.2, 0.1), "{pose}: the crescent's hole");
        for form in [true, false] {
            for (pocket, floor) in [(false, -0.5), (true, -0.25)] {
                let what = format!(
                    "{pose}, {}, {}",
                    if form { "one segment" } else { "two arcs" },
                    if pocket { "pocket" } else { "through" }
                );
                let boss = fin(
                    "the boss",
                    extruded(vec![rim(form, 0.0, 0.3, boss_az)], 0.0, 1.0),
                );
                let holed = if pocket {
                    let cutter = fin(
                        "the cutter",
                        extruded(vec![rim(form, 0.2, 0.1, hole_az)], -0.25, 0.5),
                    );
                    let cut = topo::subtract(&plate(), &cutter, tol()).unwrap();
                    fin(
                        "the pocketed plate",
                        cut.body().unwrap().body.clone().into_body(),
                    )
                } else {
                    fin(
                        "the holed plate",
                        extruded(vec![square(), rim(form, 0.2, 0.1, hole_az)], -0.5, 0.5),
                    )
                };
                let in_boss = |p: Point3<f64>| {
                    let r = p.x.hypot(p.y);
                    (!(near(r, 0.3) || near(p.z, 0.0) || near(p.z, 1.0)))
                        .then_some(r < 0.3 && p.z > 0.0 && p.z < 1.0)
                };
                let in_holed = |p: Point3<f64>| {
                    let r = (p.x - 0.2).hypot(p.y);
                    let on = near(r, 0.1)
                        || [p.x, p.y].iter().any(|&c| near(c.abs(), 1.0))
                        || near(p.z, -0.5)
                        || near(p.z, 0.0)
                        || near(p.z, floor);
                    let inside = p.x.abs() < 1.0 && p.y.abs() < 1.0 && p.z > -0.5 && p.z < 0.0;
                    (!on).then_some(inside && !(r < 0.1 && p.z > floor))
                };
                // On `z = 0`, where both operands are material on either
                // side: the union's interior.
                let glued = |p: Point3<f64>| {
                    (p.z == 0.0 && p.x.hypot(p.y) < 0.3 - m && (p.x - 0.2).hypot(p.y) > 0.1 + m)
                        .then_some(true)
                };
                let vh = 2.0 - PI * 0.01 * (-floor);
                for (op, r, want) in
                    every_op_both_orders(&boss, &holed, (0.09 * PI, vh, 0.0), tol())
                {
                    let row = format!("{what}: {op}");
                    let union = op.contains('∪');
                    if let Ok(BooleanResult::Body(res)) = &r {
                        let body = &res.body;
                        let truth = |p: Point3<f64>| {
                            if union && let Some(t) = glued(p) {
                                return Some(t);
                            }
                            let (x, y) = (in_boss(p)?, in_holed(p)?);
                            Some(match op {
                                _ if union => x || y,
                                "A ∖ B" => x && !y,
                                "B ∖ A" => y && !x,
                                _ => x && y,
                            })
                        };
                        let (mut read, mut wrong) = (0, Vec::new());
                        for &p in &samples {
                            let Some(inside) = truth(p) else { continue };
                            read += 1;
                            let got = topo::point_in_solid(body, p, band, tol());
                            if !matches!(
                                (&got, inside),
                                (Ok(topo::SolidContainment::In), true)
                                    | (Ok(topo::SolidContainment::Out), false)
                            ) {
                                wrong.push((p, got));
                            }
                        }
                        assert!(
                            read > 1000 && wrong.is_empty(),
                            "{row}: of {read} points, read wrong or undecided at {wrong:?}"
                        );
                        if union {
                            let at_touch: Vec<_> = body
                                .vertices()
                                .filter(|(_, v)| {
                                    (*body.get_point(v.point).unwrap() - touch).norm() < 1e-6
                                })
                                .map(|(k, _)| k)
                                .collect();
                            let pinch = res
                                .contacts()
                                .kinds()
                                .filter(|k| {
                                    matches!(k, ContactKind::VertexVertex(a, b)
                                        if at_touch.contains(a) && at_touch.contains(b))
                                })
                                .count();
                            assert_eq!(
                                (body.shells().count(), at_touch.len(), pinch),
                                (if pocket { 2 } else { 1 }, 2, 1),
                                "{row}: shells, vertices at the touch, vertex pairs there"
                            );
                        }
                    }
                    holds(&row, r, want, VOLUME_PAD_BUDGET);
                }
            }
        }
    }
}

/// **A boss over two holes, each tangent outside its rim, no vertex at
/// either touch**: the boss `r = 0.3` with its vertex at azimuth 1, the
/// plate holed through by `r = 0.1` about `(±0.4, 0)` with their vertices
/// at azimuth 2. The sweep splits the boss's rim at both touches, so one
/// fragment of it runs from touch to touch with no vertex of its own in
/// the plate's top: the vertex pairs there read it running into the top
/// one order down (`boolean::sectors::runs_into`), and the difference
/// cuts the top along the whole rim. Every op in both orders, both
/// forms, at rest and turned, at the closed form.
#[test]
fn a_boss_over_two_holes_tangent_outside_with_no_vertex_at_either_touch() {
    let vb = 0.09 * PI;
    let vh = 2.0 - 2.0 * PI * 0.01 * 0.5;
    for (turn, placed) in [("at rest", None), ("turned", Some(torax_pose()))] {
        for one in [true, false] {
            let place = |what: &str, body: Body<f64>| match &placed {
                None => fin(what, body),
                Some(m) => fin(what, moved(&body, m)),
            };
            let boss = place(
                "the boss",
                extruded(vec![rim(one, 0.0, 0.3, 1.0)], 0.0, 1.0),
            );
            let holed = place(
                "the plate holed twice",
                extruded(
                    vec![square(), rim(one, 0.4, 0.1, 2.0), rim(one, -0.4, 0.1, 2.0)],
                    -0.5,
                    0.5,
                ),
            );
            let what = format!(
                "two holes, {}, {turn}",
                if one { "one segment" } else { "two arcs" }
            );
            every_op(&what, &boss, &holed, (vb, vh, 0.0));
        }
    }
}

/// **A rim flush in the partner's top, tangent inside its rim**: `A` the
/// one-segment cylinder `r = 0.3`, `z ∈ [0, 1]`, inside the one-segment
/// cylinder `B`, `r = 0.5` about `(−0.2, 0)`, `z ∈ [−0.5, 1]`; the walls
/// are tangent along the ruling through `(0.3, 0)` and the tops
/// coplanar, `A`'s rim tangent inside `B`'s at `(0.3, 0, 1)`. `A`'s
/// vertex lies at azimuth 0, 1 or π, `B`'s at 0 or 1; every op in both
/// orders, at rest and turned. Each cell builds its closed form in one
/// shell (read through `differential::outcome`, unmeshed: the mesher's
/// certificate on `B`'s wall is its own question), or meets one of
/// two pinned limits:
///
/// - With `A`'s vertex at the touch, where the op reads the two tops
///   facing one way and keeps `A`'s, the join does not take a rim lying
///   flush in a face at its one vertex (`boolean::join`'s `stands_on`),
///   and `A ∪ B` and `B ∩ A` refuse `SingleSiteSectionLoop`
///   (`work/tang/a-flush-closed-rim-at-its-vertex-is-joined-reversed.md`).
/// - Where a seam ruling lies on the tangent line, `A`'s with its
///   vertex at the touch (any other op) or `B`'s with its vertex there
///   (`B ∖ A`), the op may refuse `EdgeInFaceGap::CurvedFace` rather
///   than carry the ruling as one edge lying in the partner's wall where
///   the crescent's two cusps owe two ([`one_shell_or_gap_at`]).
/// - With both vertices at the touch, `B ∖ A` joins `B`'s seam whole
///   through `A`'s floor rim vertex, which rests inside it, and tier 3′
///   reads that self-touch undecided
///   (`work/atrest/a-vertex-inside-an-edge-its-face-is-tangent-along-reads-unreadable.md`,
///   [`sound_or_unread_self_touch`]).
///
/// With `A`'s vertex elsewhere the sweep splits its rim at `B`'s
/// vertex, and the cut along it in `B`'s dropped top ends at that
/// vertex, a corner of `B`'s closed rim, read at the rim's reach
/// (`boolean::fate`'s `leaving`).
#[test]
fn a_rim_flush_in_its_partners_top_tangent_inside_builds_or_meets_a_pinned_limit() {
    let va = 0.09 * PI;
    let vb = 0.25 * PI * 1.5;
    for (turn, placed) in [("at rest", None), ("turned", Some(torax_pose()))] {
        for (a_az, b_az) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (PI, 0.0)] {
            let place = |what: &str, body: Body<f64>| match &placed {
                None => fin(what, body),
                Some(m) => fin(what, moved(&body, m)),
            };
            let a = place(
                "the inner rod",
                extruded(vec![circle(0.0, 0.0, 0.3, a_az)], 0.0, 1.0),
            );
            let b = place(
                "the outer rod",
                extruded(vec![circle(-0.2, 0.0, 0.5, b_az)], -0.5, 1.5),
            );
            for (op, r, want) in every_op_both_orders(&a, &b, (va, vb, va), tol()) {
                let row = format!("A's vertex at {a_az}, B's at {b_az}, {turn}: {op}");
                if a_az == 0.0 && matches!(op, "A ∪ B" | "B ∩ A") {
                    assert!(
                        matches!(&r, Err(BooleanError::Join(j))
                            if matches!(j.error(), JoinError::SingleSiteSectionLoop { count: 1 })),
                        "{row}: {:?}",
                        r.map(|_| ())
                    );
                } else if a_az == 0.0 && b_az == 0.0 && op == "B ∖ A" {
                    sound_or_unread_self_touch(&row, r, want);
                } else {
                    let seam = a_az == 0.0 || (b_az == 0.0 && op == "B ∖ A");
                    one_shell_or_gap_at(&row, r, want, seam);
                }
            }
        }
    }
}

/// `r` holds its closed form `want` in one shell, sound
/// ([`judged`]), or meets the self-touch limit: tier 3′'s one finding is
/// the self-touch at a vertex resting inside an edge read `Unreadable`
/// (`work/atrest/a-vertex-inside-an-edge-its-face-is-tangent-along-reads-unreadable.md`),
/// and every other check passes: tier 2, the geometric certificate, the
/// body as an operand, and a certified volume enclosure that holds the
/// closed form within the sound line's claim and budget.
fn sound_or_unread_self_touch(row: &str, r: Result<BooleanResult<f64>, BooleanError>, want: f64) {
    let Ok(BooleanResult::Body(b)) = &r else {
        panic!("{row}: a body, got {:?}", r.as_ref().map(|_| ()));
    };
    assert_eq!(b.body.shells().count(), 1, "{row}: shells");
    let findings = topo::validate_pseudomanifold(&b.body, b.contacts(), tol()).err();
    let t2 = topo::validate_closed(&b.body);
    let cert = topo::validate_geometric_certificate(&b.body, tol()).map(|_| ());
    let far = fin(
        "the far brick",
        brick((50.0, 51.0), (50.0, 51.0), (50.0, 51.0), tol()),
    );
    let operand = topo::union(&b.body, &far, tol()).map(|_| ());
    let judgement = judged(r, Some(want), tol());
    if findings.is_none() {
        assert_eq!(
            judgement.verdict,
            Verdict::Sound,
            "{row}: {}",
            judgement.line
        );
        return;
    }
    assert!(
        matches!(
            findings.as_deref(),
            Some([ValidationError::BoundaryCrossesItselfUndecided {
                why: topo::TouchUnread::Curved(topo::CurvedUnread::Unreadable),
                ..
            }])
        ),
        "{row}: the self-touch alone, got {findings:?}"
    );
    assert!(t2.is_ok(), "{row}: tier 2: {t2:?}");
    assert!(cert.is_ok(), "{row}: the certificate: {cert:?}");
    assert!(operand.is_ok(), "{row}: an operand: {operand:?}");
    let (Some(v), Some(pad)) = (judgement.volume, judgement.pad) else {
        panic!("{row}: the volume measures: {}", judgement.line);
    };
    assert!(
        pad <= VOLUME_PAD_BUDGET && (v - want).abs() <= VOLUME_CLAIM,
        "{row}: the certified enclosure {v} ± {pad} holds the closed form {want}"
    );
}

/// `r` holds its closed form `want` (`differential::outcome`) in one
/// shell (an empty result where it is empty), or with `gap` refuses
/// `EdgeInFaceGap::CurvedFace`, the parting declining to build a
/// crescent's two cusps on a curved face until
/// `work/splitdoor/the-boolean-builds-the-slit-on-a-curved-face-once-it-is-meshed-and-measured.md`
/// builds them.
fn one_shell_or_gap_at(
    row: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    gap: bool,
) {
    let shells = match &r {
        Ok(BooleanResult::Body(b)) => b.body.shells().count(),
        _ => 0,
    };
    let line = outcome(r, want, tol());
    if gap && line.contains("gap: CurvedFace") {
        return;
    }
    if want == 0.0 {
        assert!(line.starts_with("EMPTY ok"), "{row}: {line}");
    } else {
        assert!(line.starts_with("OK SOUND"), "{row}: {line}");
        assert_eq!(shells, 1, "{row}: shells");
    }
}

/// **A fate cut whose kept rim leaves along the dropped face's boundary
/// and bends into it**: the kept copy's rim, tangent inside the dropped
/// copy's, leaves their touch along the dropped face's boundary edge at
/// first order, and the cut places it in the corner it bends into one
/// order down (`boolean::fate`'s `corner_holds`). `A ∩ B` of the
/// two-arc rods of
/// [`a_rim_flush_in_its_partners_top_tangent_inside_builds_or_meets_a_pinned_limit`],
/// `B` over `z ∈ [0, 0.5]`, keeps `A`'s floor and cuts `B`'s along `A`'s
/// rim; and the hole's rod `r = 0.1` about `(0.2, 0)` inside the boss's,
/// both one-segment over `z ∈ [0, 1]`, tangent at `(0.3, 0)` where the
/// boss's vertex lies. Every op in both orders, at its closed form in
/// one shell, at rest and turned, but that a difference of the second
/// pose may refuse `EdgeInFaceGap::CurvedFace`, the boss's seam ruling
/// lying in the hole's wall on the tangent line, until
/// `work/splitdoor/the-boolean-builds-the-slit-on-a-curved-face-once-it-is-meshed-and-measured.md`
/// builds it ([`one_shell_or_gap_at`]).
///
/// The first pose's `A ∩ B` is the one that turns on the bend. The
/// second is the one-segment form of the same contact, the cut's end
/// the boss's one vertex: it reaches the reading at both of a corner's
/// bounds, and its cells are read at their closed forms or the
/// `CurvedFace` limit.
#[test]
fn a_kept_rim_leaving_along_the_dropped_faces_boundary_cuts_where_it_bends() {
    for (turn, placed) in [("at rest", None), ("turned", Some(torax_pose()))] {
        let place = |what: &str, body: Body<f64>| match &placed {
            None => fin(what, body),
            Some(m) => fin(what, moved(&body, m)),
        };
        let poses = [
            (
                "the two-arc rods, their floors flush",
                place(
                    "the inner rod",
                    extruded(vec![rim(false, 0.0, 0.3, 0.0)], 0.0, 1.0),
                ),
                place(
                    "the outer rod",
                    extruded(vec![rim(false, -0.2, 0.5, 0.0)], 0.0, 0.5),
                ),
                (0.09 * PI, 0.125 * PI, 0.045 * PI),
            ),
            (
                "the hole's rod inside the boss's",
                place(
                    "the boss's rod",
                    extruded(vec![rim(true, 0.0, 0.3, 0.0)], 0.0, 1.0),
                ),
                place(
                    "the hole's rod",
                    extruded(vec![rim(true, 0.2, 0.1, PI)], 0.0, 1.0),
                ),
                (0.09 * PI, 0.01 * PI, 0.01 * PI),
            ),
        ];
        for (k, (pose, a, b, v)) in poses.into_iter().enumerate() {
            for (op, r, want) in every_op_both_orders(&a, &b, v, tol()) {
                let gap = k == 1 && op.contains('∖');
                one_shell_or_gap_at(&format!("{pose}, {turn}: {op}"), r, want, gap);
            }
        }
    }
}

/// The widest certified volume enclosure (`volume_pad`, m³) the ellipse
/// rims' bodies are judged through (`differential::judged_within`), in
/// place of `differential::VOLUME_PAD_BUDGET`, which the tilted boss
/// alone does not meet above ε = 1e-12. Measured 2026-11-01, the widest
/// result's pad is `3.0e-5` at ε = 1e-6, `5.8e-7` at 1e-9 and `1.0e-9`
/// at 1e-12; each row's ceiling is under twice that, and at 1e-12 the
/// budget itself.
fn ellipse_pad_ceiling() -> f64 {
    match tol().eps() {
        eps if eps <= 1e-12 => VOLUME_PAD_BUDGET,
        eps if eps <= 1e-9 => 1e-6,
        _ => 5e-5,
    }
}

/// **Ellipse rims tangent outside**: both cylinders of
/// [`a_boss_over_a_hole_by_pose`]'s tangent-outside pose tilted `0.3`
/// rad about `x` and cut by `z = 0` (the boss by a slab, the plate's hole
/// through it), so both rims are ellipses tangent at `(0.3, 0, 0)`. One
/// segment with both vertices at the touch, the boss's there alone, the
/// hole's there alone, or neither there (each opposite it), and two arcs
/// with a vertex of each there. In
/// the one-segment form a closed rim is copied whole on its own carrier
/// (`chord_join`'s `closed_edge_spec`) and the loop closes at its site
/// (`boolean::join`'s `closes_at_its_site`), as for a circle.
///
/// Every op in both orders, at rest and turned, is held by [`holds`]
/// within [`ellipse_pad_ceiling`]: its closed form, tiers 1–3, the
/// certificate, tier 3′, the operand gate and the mesh. Tier 3′ on a
/// union reads the two rims, coplanar and tangent, through the
/// curve-pair touch.
///
/// Each body is also read against the operands' analytic membership by
/// `point_in_solid` on a grid and beside the touch, off the plane: no
/// point reads wrong or undecided. A union holds one vertex at the
/// touch, on one point.
#[test]
fn ellipse_rims_tangent_outside_build_every_op() {
    ellipse_rims(
        0.4,
        &[
            ("vertices there", true, PI, 0.0),
            ("the boss's there", true, 0.0, 0.0),
            ("the hole's there", true, PI, PI),
            ("neither there", true, 0.0, PI),
            ("two arcs", false, PI, 0.0),
        ],
        Some(1),
    );
}

/// **Ellipse rims tangent inside**: [`ellipse_rims_tangent_outside_build_every_op`]
/// with the hole about `(0.2, 0)`, inside the boss's rim and tangent to
/// it at `(0.3, 0, 0)`, so the boss's floor and the plate's top overlap
/// in a crescent between two ellipses narrowing to the touch
/// (`boolean::sectors` `sector_overlap`). The same five vertex
/// placements, every op in both orders, at rest and turned, held by
/// [`holds`] within [`ellipse_pad_ceiling`] and read by `point_in_solid`
/// against the operands' membership.
#[test]
fn ellipse_rims_tangent_inside_build_every_op() {
    ellipse_rims(
        0.2,
        &[
            ("vertices there", true, 0.0, 0.0),
            ("the boss's there", true, PI, 0.0),
            ("the hole's there", true, 0.0, PI),
            ("neither there", true, PI, PI),
            ("two arcs", false, 0.0, 0.0),
        ],
        None,
    );
}

/// The tilted boss over the plate holed about `(hole_cx, 0)` by `r =
/// 0.1`, each pose `(name, one segment, the hole's vertex azimuth, the
/// boss's)`, every op in both orders at rest and turned
/// ([`ellipse_rims_tangent_outside_build_every_op`]); a union holds
/// `at_touch` vertices at the touch, where given.
fn ellipse_rims(hole_cx: f64, poses: &[(&str, bool, f64, f64)], at_touch: Option<usize>) {
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 0.3);
    let tilted = |body: Body<f64>| moved(&body, &tilt);
    let slab = fin(
        "the slab",
        brick((-2.0, 2.0), (-2.0, 2.0), (0.0, 1.0), tol()),
    );
    // A section by `z = const` is the rim's ellipse: its circle's area
    // over the tilt's cosine.
    let stretch = 1.0 / 0.3f64.cos();
    let (va, vb) = (PI * 0.09 * stretch, 2.0 - PI * 0.01 * 0.5 * stretch);
    // The operands' membership at rest, `None` within `m` of a boundary.
    let m = 2e-3;
    let untilt = tilt.inverse();
    let rho = |p: Point3<f64>, cx: f64| {
        let q = untilt.transform_point(p);
        (q.x - cx).hypot(q.y)
    };
    let near = |v: f64, a: f64| (v - a).abs() < m;
    let in_boss = |p: Point3<f64>| {
        let r = rho(p, 0.0);
        (!(near(r, 0.3) || near(p.z, 0.0) || near(p.z, 1.0)))
            .then_some(r < 0.3 && p.z > 0.0 && p.z < 1.0)
    };
    let in_holed = |p: Point3<f64>| {
        let r = rho(p, hole_cx);
        let on = near(r, 0.1)
            || [p.x, p.y].iter().any(|&c| near(c.abs(), 1.0))
            || near(p.z, -0.5)
            || near(p.z, 0.0);
        let inside = p.x.abs() < 1.0 && p.y.abs() < 1.0 && p.z > -0.5 && p.z < 0.0;
        (!on).then_some(inside && r > 0.1)
    };
    let n = 12;
    let at = |t: usize, lo: f64, hi: f64| lo + (hi - lo) * (t as f64 + 0.37) / (n as f64 + 1.0);
    let samples: Vec<Point3<f64>> = (0..=n)
        .flat_map(|i| (0..=n).flat_map(move |j| (0..=n).map(move |k| (i, j, k))))
        .map(|(i, j, k)| Point3::new(at(i, -0.45, 0.75), at(j, -0.55, 0.55), at(k, -0.6, 1.1)))
        .chain(
            [(-0.02, 0.01), (0.02, -0.01), (-0.02, -0.01), (0.02, 0.01)]
                .map(|(dx, dz)| Point3::new(0.3 + dx, 0.0, dz)),
        )
        .collect();
    let band = geom_core::Band::linear(tol()).expect("the band");
    let touch = Point3::new(0.3, 0.0, 0.0);
    for &(pose, one, hole_az, boss_az) in poses {
        let tall = fin(
            "the tall boss",
            tilted(extruded(vec![rim(one, 0.0, 0.3, boss_az)], -3.0, 6.0)),
        );
        let boss = topo::intersect(&tall, &slab, tol())
            .unwrap()
            .body()
            .unwrap()
            .body
            .clone();
        let bore = fin(
            "the tilted bore",
            tilted(extruded(vec![rim(one, hole_cx, 0.1, hole_az)], -3.0, 6.0)),
        );
        let holed = topo::subtract(&plate(), &bore, tol())
            .unwrap()
            .body()
            .unwrap()
            .body
            .clone();
        for (turn, pose_m) in [("at rest", None), ("turned", Some(torax_pose()))] {
            let place = |what: &str, b: &AtRestBody<f64>| match &pose_m {
                None => b.clone(),
                Some(m) => fin(what, moved(b, m)),
            };
            let moved = |p: Point3<f64>| pose_m.as_ref().map_or(p, |m| m.transform_point(p));
            let (a, b) = (place("the boss", &boss), place("the plate", &holed));
            for (op, r, want) in every_op_both_orders(&a, &b, (va, vb, 0.0), tol()) {
                let row = format!("{pose}, {turn}: {op}");
                let union = op.contains('∪');
                if let Ok(BooleanResult::Body(res)) = &r {
                    let body = &res.body;
                    let truth = |p: Point3<f64>| {
                        let (x, y) = (in_boss(p)?, in_holed(p)?);
                        Some(match op {
                            _ if union => x || y,
                            "A ∖ B" => x && !y,
                            "B ∖ A" => y && !x,
                            _ => x && y,
                        })
                    };
                    let (mut read, mut wrong, mut undecided) = (0, Vec::new(), 0);
                    for &p in &samples {
                        let Some(inside) = truth(p) else { continue };
                        read += 1;
                        match topo::point_in_solid(body, moved(p), band, tol()) {
                            Ok(topo::SolidContainment::In) if inside => {}
                            Ok(topo::SolidContainment::Out) if !inside => {}
                            Ok(topo::SolidContainment::In | topo::SolidContainment::Out) => {
                                wrong.push(p);
                            }
                            _ => undecided += 1,
                        }
                    }
                    assert!(
                        read > 2000 && wrong.is_empty() && undecided == 0,
                        "{row}: of {read} points, wrong at {wrong:?}, {undecided} undecided"
                    );
                    if union && let Some(want_at_touch) = at_touch {
                        let at: Vec<_> = body
                            .vertices()
                            .map(|(_, v)| v.point)
                            .filter(|&k| (*body.get_point(k).unwrap() - moved(touch)).norm() < 1e-4)
                            .collect();
                        assert!(
                            at.len() == want_at_touch,
                            "{row}: vertices at the touch, on points {at:?}"
                        );
                    }
                }
                holds(&row, r, want, ellipse_pad_ceiling());
            }
        }
    }
}

/// **A hole sharing the boss's rim along an arc, then leaving it
/// tangent.** The one-segment boss `r = 0.3`, `z ∈ [0, 1]`, its vertex
/// at azimuth 0, `θ` or `π`, over the plate holed through by a loop that
/// runs along the boss's rim from azimuth `−θ` to `θ`, leaves it tangent
/// there on an arc of radius `ρ` turning a quarter, and closes with a
/// line. Past the vertex at azimuth `θ` the boss's floor and the plate's
/// top overlap in a crescent (`boolean::sectors` `sector_overlap`).
///
/// ∩ is empty and both differences are `SOUND`. Each union builds one
/// shell at the closed form, tier 2 and the certificate passing, and its
/// point set reads right at the crescent and on either side of the
/// shared arc. Tier 3′ fails `UnrecordedContact { EdgeEdgeOverlap }`
/// alone: the rims lie on each other along the shared arc, and the
/// records hold no edge–edge row for it
/// (`work/heldrecords/a-union-touching-along-a-coincident-rim-records-only-its-vertex-pair.md`).
#[test]
fn a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent() {
    let band = geom_core::Band::linear(tol()).expect("the band");
    let boss_volume = PI * 0.09;
    for (theta, rho) in [(0.5f64, 0.1f64), (0.3, 0.2), (0.8, 0.15)] {
        let p = |a: f64| Point2::new(0.3 * a.cos(), 0.3 * a.sin());
        let c2 = Point2::new((0.3 - rho) * theta.cos(), (0.3 - rho) * theta.sin());
        let sigma = FRAC_PI_2;
        let q = Point2::new(
            c2.x + rho * (theta + sigma).cos(),
            c2.y + rho * (theta + sigma).sin(),
        );
        let hole: ProfileLoop<f64> = RawLoop::new([
            (
                p(-theta),
                Segment::Arc(Arc2 {
                    centre: Point2::new(0.0, 0.0),
                    radius: 0.3,
                    sweep: 2.0 * theta,
                }),
            ),
            (
                p(theta),
                Segment::Arc(Arc2 {
                    centre: c2,
                    radius: rho,
                    sweep: sigma,
                }),
            ),
            (q, Segment::Line),
        ]);
        // The hole's area by Green's theorem: an arc about `c` of radius
        // `r` from azimuth `a0` to `a1` adds
        // `(r²(a1 − a0) + r·cx·(sin a1 − sin a0) − r·cy·(cos a1 − cos a0))/2`,
        // a chord from `u` to `v` adds `(u × v)/2`.
        let arc = |c: Point2<f64>, r: f64, a0: f64, a1: f64| {
            (r * r * (a1 - a0) + r * c.x * (a1.sin() - a0.sin()) - r * c.y * (a1.cos() - a0.cos()))
                / 2.0
        };
        let start = p(-theta);
        let hole_area = arc(Point2::new(0.0, 0.0), 0.3, -theta, theta)
            + arc(c2, rho, theta, theta + sigma)
            + (q.x * start.y - q.y * start.x) / 2.0;
        let plate_volume = 2.0 - 0.5 * hole_area;
        // A point of the crescent at `z = 0`, midway between the tighter
        // arc and the boss's rim along azimuth `θ + 0.1`.
        let (s, c) = (theta + 0.1).sin_cos();
        let along = c * c2.x + s * c2.y;
        let t_arc = along + (along * along - (c2.x * c2.x + c2.y * c2.y - rho * rho)).sqrt();
        let t = 0.5 * (t_arc + 0.3);
        let crescent = Point3::new(t * c, t * s, 0.0);
        let points = [
            ("in the crescent", crescent, true),
            (
                "over the crescent",
                crescent + Vec3::new(0.0, 0.0, 1e-3),
                true,
            ),
            (
                "under the crescent",
                crescent - Vec3::new(0.0, 0.0, 1e-3),
                true,
            ),
            (
                "in the hole under the shared arc",
                Point3::new(0.295, 0.0, -1e-3),
                false,
            ),
            (
                "in the boss over the shared arc",
                Point3::new(0.295, 0.0, 1e-3),
                true,
            ),
            (
                "in the plate past the shared arc",
                Point3::new(0.305, 0.0, -1e-3),
                true,
            ),
            (
                "over the plate past the shared arc",
                Point3::new(0.305, 0.0, 1e-3),
                false,
            ),
        ];
        let holed = fin("the holed plate", extruded(vec![square(), hole], -0.5, 0.5));
        for boss_az in [0.0, theta, PI] {
            let boss = fin(
                "the boss",
                extruded(vec![circle(0.0, 0.0, 0.3, boss_az)], 0.0, 1.0),
            );
            let what = format!("θ = {theta}, ρ = {rho}, the boss's vertex at {boss_az}");
            for (op, r, want) in
                every_op_both_orders(&boss, &holed, (boss_volume, plate_volume, 0.0), tol())
            {
                let row = format!("{what}: {op}");
                if !op.contains('∪') {
                    holds(&row, r, want, VOLUME_PAD_BUDGET);
                    continue;
                }
                let r = r.unwrap_or_else(|e| panic!("{row}: {e:?}"));
                let b = r.body().unwrap_or_else(|| panic!("{row}: empty"));
                assert_eq!(census(&b.body)[0], 1, "{row}: shells");
                let t3p = topo::validate_pseudomanifold(&b.body, b.contacts(), tol());
                assert!(
                    t3p.as_ref().is_err_and(|es| !es.is_empty()
                        && es.iter().all(|e| matches!(
                            e,
                            ValidationError::UnrecordedContact {
                                contact: CensusContact::EdgeEdgeOverlap { .. },
                                ..
                            }
                        ))),
                    "{row}: tier 3′ {t3p:?}"
                );
                for (at, point, inside) in points {
                    let got = topo::point_in_solid(&b.body, point, band, tol());
                    assert!(
                        matches!(
                            (&got, inside),
                            (Ok(topo::SolidContainment::In), true)
                                | (Ok(topo::SolidContainment::Out), false)
                        ),
                        "{row}: {at} reads {got:?}"
                    );
                }
                let v = topo::mass_properties(
                    &b.body,
                    tol(),
                    topo::test_support::pinned_resolution(tol()),
                )
                .expect("the measured body")
                .met()
                .expect("the measured body")
                .volume;
                assert!((v - want).abs() < 1e-7, "{row}: volume {v} against {want}");
                let line = outcome(Ok(r), want, tol());
                assert!(
                    line.starts_with("OK BAD t2=true t3p=false cert=true operand=true"),
                    "{row}: {line}"
                );
            }
        }
    }
}

/// A rim of radius `r` about `(cx, 0)` with vertices at the azimuths
/// `az`, ascending within one turn, its arcs running between them.
fn arc_loop(cx: f64, r: f64, az: &[f64]) -> ProfileLoop<f64> {
    rim_about((cx, 0.0), r, az)
}

/// How a short-arc pose's union reads ([`short_arcs_at_a_crescents_tip`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tip {
    /// `SOUND` in one shell at the closed form; ∩ empty and both
    /// differences `SOUND` alike.
    Built,
    /// The profile escalates on its short arcs.
    Unprofiled,
    /// `Escalated { decision: Crossing(OnEdge) }`.
    OnEdge,
    /// `CurvedPierceEscalated { decision: BoundaryMeeting }`: the rim's
    /// meeting with the other rim, read in band, off the other's wall.
    Meeting,
    /// `Escalated { decision: Coincidence(Sectors, _) }`.
    Sectors,
    /// `CurvedPierceUnsupported`.
    Pierce,
}

/// What `r` reads as a [`Tip`] other than [`Tip::Built`].
fn refused_as(r: &Result<BooleanResult<f64>, BooleanError>) -> Option<Tip> {
    use topo::BooleanDecision::{Coincidence, Crossing};
    Some(match r.as_ref().err()? {
        BooleanError::Escalated {
            decision: Crossing(topo::CrossingDecision::OnEdge),
            ..
        } => Tip::OnEdge,
        BooleanError::CurvedPierceEscalated {
            decision: topo::BooleanDecision::BoundaryMeeting,
            ..
        } => Tip::Meeting,
        BooleanError::Escalated {
            decision: Coincidence(topo::Coincide::Sectors, _),
            ..
        } => Tip::Sectors,
        BooleanError::CurvedPierceUnsupported { .. } => Tip::Pierce,
        _ => return None,
    })
}

/// A short-arc pose's union held to its closed form `want`: `SOUND`
/// (tiers 2 and 3′, the certificate, the closed-form volume) in one
/// shell, the pinned volume at the closed form. The boss's wall and the
/// hole's meet along the run of short arcs, as do the floor over the
/// hole and the plate's top, so its mesh holds four triangles at an
/// edge only there: within `run.1` of `run.0`, the tip, on the plane
/// `z = 0`. Every other edge is used twice, in opposite directions.
fn united_at_the_run(
    row: &str,
    r: Result<BooleanResult<f64>, BooleanError>,
    want: f64,
    run: (Point3<f64>, f64),
) {
    let b = r
        .as_ref()
        .ok()
        .and_then(BooleanResult::body)
        .unwrap_or_else(|| panic!("{row}: {:?}", r.as_ref().map(|_| "empty")));
    assert_eq!(census(&b.body)[0], 1, "{row}: shells");
    let v = topo::test_support::pinned_volume(row, &b.body, tol()).volume;
    assert!((v - want).abs() < 1e-7, "{row}: volume {v} against {want}");
    let m = mesh::tessellate(&b.body, 5e-3, tol()).unwrap_or_else(|e| panic!("{row}: {e:?}"));
    match mesh::validate::check_mesh(&m) {
        Ok(()) | Err(mesh::validate::MeshError::NonManifoldEdge { .. }) => {}
        Err(e) => panic!("{row}: mesh {e:?}"),
    }
    let mut uses = std::collections::BTreeMap::<(u32, u32), (u32, i64)>::new();
    for t in m.patches.iter().flat_map(|p| &p.triangles) {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let e = uses.entry((a.min(b), a.max(b))).or_default();
            e.0 += 1;
            e.1 += if a < b { 1 } else { -1 };
        }
    }
    let on_run = |i: u32| {
        let p = m.positions[i as usize];
        (p - run.0).norm() <= run.1
    };
    let mut pinched = 0;
    for ((a, b), (count, balance)) in uses {
        assert_eq!(balance, 0, "{row}: mesh edge ({a}, {b}) winds one way");
        match count {
            2 => {}
            4 if on_run(a) && on_run(b) => pinched += 1,
            _ => panic!(
                "{row}: mesh edge {:?}–{:?} used {count} times",
                m.positions[a as usize], m.positions[b as usize]
            ),
        }
    }
    assert!(pinched > 0, "{row}: no mesh edge along the run");
    let line = outcome(r, want, tol());
    assert!(line.starts_with("OK SOUND"), "{row}: {line}");
}

/// **Short arcs at a crescent's tip**: the boss `r = 0.3` over the
/// through hole `r = 0.1` about `(0.2, 0)` of
/// [`a_boss_over_a_hole_by_pose`], tangent inside at `(0.3, 0)`, each
/// rim cut by vertices at azimuth `±s` on the boss and `±3s` on the hole
/// (or one side of the tip only, or with no vertex at the tip), and at
/// π. The cuts either side of the tip are one point within the band, so
/// the arcs between them lie on each other: the section runs along
/// them, and the long arcs leave their far ends at an angle of about
/// `2s` that the short arcs' length cannot resolve but the long arcs'
/// can. The union is one shell (`boolean::sectors` `coincident_run`).
/// Where only one side of the tip is cut, the other side is a true
/// crescent at the tip, which the union glues over, one shell; where
/// only one rim is cut, the cut rim
/// meets the other rim in band, off that rim's wall, and the crossing
/// layer escalates that meeting at the cut rim and the wall
/// (`BoundaryMeeting`, [`Tip::Meeting`]).
///
/// Each rim cut at `±s` alone has a reflex long arc between its two
/// cuts; its profile escalates at every ε, so a reflex arc never reaches
/// the reading as a run here (`coincident_run` admits arcs of at most a
/// half-turn).
///
/// The unions by ε (default, 1e-6, 1e-12), `A ∪ B` then `B ∪ A`.
#[test]
fn short_arcs_at_a_crescents_tip() {
    use Tip::{Built, Meeting, Pierce, Sectors, Unprofiled};
    let p = PI;
    type Row = (&'static str, [f64; 4], [f64; 4], [[Tip; 2]; 3]);
    let tip = |s: f64| [-s, 0.0, s, PI];
    let span = |s: f64| [-s, s, PI, f64::NAN];
    let rows: [Row; 11] = [
        (
            "both, s = 1e-5",
            tip(1e-5),
            tip(3e-5),
            [[Built; 2], [Unprofiled; 2], [Unprofiled; 2]],
        ),
        (
            "both, s = 1e-6",
            tip(1e-6),
            tip(3e-6),
            [[Built; 2], [Unprofiled; 2], [Sectors; 2]],
        ),
        (
            "both, s = 1e-4",
            tip(1e-4),
            tip(3e-4),
            [[Unprofiled; 2], [Built; 2], [Pierce; 2]],
        ),
        (
            "no vertex at the tip",
            span(1e-5),
            span(3e-5),
            [[Built; 2], [Unprofiled; 2], [Pierce; 2]],
        ),
        (
            "no vertex at the tip, s = 1e-4",
            span(1e-4),
            span(3e-4),
            [[Unprofiled; 2], [Built; 2], [Pierce; 2]],
        ),
        (
            "the boss's spans the tip",
            span(1e-5),
            tip(3e-5),
            [[Built; 2], [Unprofiled; 2], [Pierce; 2]],
        ),
        (
            "the hole's spans the tip",
            tip(1e-5),
            span(3e-5),
            [[Built; 2], [Unprofiled; 2], [Unprofiled; 2]],
        ),
        (
            "two cuts, each rim's long arc reflex",
            [-1e-5, 1e-5, f64::NAN, f64::NAN],
            [-3e-5, 3e-5, f64::NAN, f64::NAN],
            [[Unprofiled; 2], [Unprofiled; 2], [Unprofiled; 2]],
        ),
        (
            "one side",
            [0.0, 1e-5, p, f64::NAN],
            [0.0, 3e-5, p, f64::NAN],
            [[Built; 2], [Unprofiled; 2], [Unprofiled; 2]],
        ),
        (
            "the boss's only",
            tip(1e-5),
            [0.0, p, f64::NAN, f64::NAN],
            [[Meeting; 2], [Unprofiled; 2], [Unprofiled; 2]],
        ),
        (
            "the hole's only",
            [0.0, p, f64::NAN, f64::NAN],
            tip(3e-5),
            [[Meeting; 2], [Unprofiled; 2], [Pierce; 2]],
        ),
    ];
    let row_at = match tol().eps() {
        1e-6 => 1,
        1e-12 => 2,
        _ => 0,
    };
    let (vb, vh) = (0.09 * PI, 2.0 - 0.005 * PI);
    for (pose, boss_az, hole_az, by_eps) in rows {
        let [want_ab, want_ba] = by_eps[row_at];
        let cut = |az: [f64; 4]| az.into_iter().filter(|a| !a.is_nan()).collect::<Vec<_>>();
        let (boss_rim, hole_rim) = (
            arc_loop(0.0, 0.3, &cut(boss_az)),
            arc_loop(0.2, 0.1, &cut(hole_az)),
        );
        let profiles = [vec![boss_rim.clone()], vec![square(), hole_rim.clone()]];
        if profiles.into_iter().any(|loops| {
            Profile::new(SketchPlane::<f64>::xy(), loops)
                .validate(tol())
                .is_err()
        }) {
            assert_eq!(
                [want_ab, want_ba],
                [Unprofiled; 2],
                "{pose}: the profile escalates"
            );
            continue;
        }
        assert_ne!(want_ab, Unprofiled, "{pose}: the profile validates");
        let cut = boss_az
            .iter()
            .filter(|a| a.abs() < 1.0)
            .fold(0.0, |m: f64, a| m.max(a.abs()));
        let run = (Point3::new(0.3, 0.0, 0.0), 2.0 * 0.3 * cut);
        let boss = fin("the boss", extruded(vec![boss_rim], 0.0, 1.0));
        let holed = fin(
            "the holed plate",
            extruded(vec![square(), hole_rim], -0.5, 0.5),
        );
        for (op, r, want) in every_op_both_orders(&boss, &holed, (vb, vh, 0.0), tol()) {
            let row = format!("{pose}: {op}");
            let reads = match op {
                "A ∪ B" => want_ab,
                "B ∪ A" => want_ba,
                _ if [want_ab, want_ba].contains(&Built) => Built,
                _ => continue,
            };
            if reads != Built {
                assert_eq!(
                    refused_as(&r),
                    Some(reads),
                    "{row}: {:?}",
                    r.map(|_| "a body")
                );
                continue;
            }
            match op {
                "A ∩ B" | "B ∩ A" => reads_as(&row, r, want, Reads::Empty),
                "A ∖ B" | "B ∖ A" => reads_as(&row, r, want, Reads::Sound(1)),
                _ => united_at_the_run(&row, r, want, run),
            }
        }
    }
}

/// **A closed edge lying in a cylinder or a cone face**: a triangle
/// revolved about the axis straddling the wall, its vertex on the wall
/// sweeping a circle in the wall's face. Both walls are revolved from a
/// profile touching the axis, so each is two half-turn faces: the
/// straddle's circle has its vertex on the azimuth-0 seam and crosses
/// the π seam inside its span, two sites. The carrier ladder decides the
/// straddle's cones distinct from the wall, so the crossing layer reads
/// the circle as an edge lying on the wall's carrier, and every op holds
/// its closed form. The straddle is `π/2`; the cylinder (`r = 1` over
/// `y ∈ [−1, 1]`) is `2π` and holds `5π/24` of it, the cone frustum
/// (radius `1.5` to `0.5` over the same height) `13π/6` and holds
/// `3π/32`.
#[test]
fn a_closed_edge_in_a_cylinder_or_cone_face_holds_every_op() {
    let straddle = revolved("the straddle", &STRADDLE);
    let cylinder = revolved(
        "the cylinder",
        &[
            (0.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
    );
    let cone = revolved(
        "the cone",
        &[
            (0.0, -1.0, 0.0),
            (1.5, -1.0, 0.0),
            (0.5, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
    );
    for (what, wall, v_wall, v_in) in [
        ("cylinder", &cylinder, 2.0 * PI, 5.0 * PI / 24.0),
        ("cone", &cone, 13.0 * PI / 6.0, 3.0 * PI / 32.0),
    ] {
        every_op(what, wall, &straddle, (v_wall, PI / 2.0, v_in));
    }
}

/// The straddle of the cylinder and cone rows: the triangle
/// `(1, 0), (1.5, 0.5), (0.5, 0.5)`, its vertex at `(1, 0)`.
const STRADDLE: [(f64, f64, f64); 3] = [(1.0, 0.0, 0.0), (1.5, 0.5, 0.0), (0.5, 0.5, 0.0)];

/// **A closed edge on a torus's parallel**: the torus `R = 2, r = 1`
/// revolved about `y` from two semicircles, so its two faces each wrap
/// the axis once and meet along the outer and the inner equator, and a
/// triangle revolved about the same axis straddling the tube, its vertex
/// `p` sweeping a parallel: one edge runs into the tube to `q_in`, one
/// out to `q_out`, and the third, a plane at `y1 = cos 15°` (or the
/// equators' `0.5`), leaves the tube at `x`. At the equators the
/// straddle's circle is the torus's own edge; at the other parallels it
/// lies in a face, its vertex on that face's wrap edge (checked,
/// [`on_a_wrap_edge`]), or turned 1 rad off it. Every op holds its closed
/// form by Pappus: the torus `4π²`, the straddle its triangle's, the
/// overlap the triangle `p, q_in, x` and the circular segment between
/// `x`, `p` and the tube.
#[test]
fn a_closed_edge_on_a_torus_parallel_holds_every_op() {
    use sweep::test_support::pappus::{pappus_volume, segment, triangle};
    let torus = revolved("the torus", &[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)]);
    let h = |y: f64| (1.0 - y * y).sqrt();
    let s3 = 3f64.sqrt() / 2.0;
    let y1 = (PI / 12.0).cos();
    let poses = [
        (
            "outer equator",
            (3.0, 0.0),
            (2.5, 0.5),
            (3.5, 0.5),
            (2.0 + h(0.5), 0.5),
        ),
        (
            "inner equator",
            (1.0, 0.0),
            (1.5, 0.5),
            (0.5, 0.5),
            (2.0 - h(0.5), 0.5),
        ),
        ("π/3", (2.5, s3), (2.2, y1), (2.8, y1), (2.0 + h(y1), y1)),
        ("2π/3", (1.5, s3), (1.8, y1), (1.2, y1), (2.0 - h(y1), y1)),
        (
            "−π/3",
            (2.5, -s3),
            (2.2, -y1),
            (2.8, -y1),
            (2.0 + h(y1), -y1),
        ),
    ];
    for turn in [0.0, 1.0] {
        for (what, p, q_in, q_out, x) in poses {
            let v_straddle = pappus_volume(&[(1.0, triangle(p, q_in, q_out))]);
            let v_in = pappus_volume(&[
                (1.0, triangle(p, q_in, x)),
                (1.0, segment((2.0, 0.0), 1.0, x, p)),
            ]);
            let profile = [p, q_in, q_out].map(|(x, y)| (x, y, 0.0));
            let straddle = turned_about_y(&revolved("the straddle", &profile), turn);
            if !what.contains("equator") {
                let vertex = turned_point(p, turn);
                assert_eq!(
                    on_a_wrap_edge(&torus, vertex),
                    turn == 0.0,
                    "{what}, turned {turn}: the vertex on the torus face's wrap edge"
                );
            }
            every_op(
                &format!("{what}, turned {turn}"),
                &torus,
                &straddle,
                (4.0 * PI * PI, v_straddle, v_in),
            );
        }
    }
}

/// **A closed edge on a one-face wall's wrap edge**, the straddle of the
/// cylinder row ([`STRADDLE`]) against three walls, each one face
/// wrapping the axis once: the tube `ρ ∈ [0.25, 1]` revolved off the
/// axis (`15π/8`); the cylinder `r = 1` extruded from a one-segment
/// circle, the kernel's commonest cylinder (`2π`); and the frustum
/// `ρ ∈ [0.25, 1.5 → 0.5]` revolved off the axis (`49π/24`). Each wall
/// spans `y ∈ [−1, 1]`; the straddle (`π/2`) has its vertex on the wall's
/// wrap edge (checked, [`on_a_wrap_edge`]), or turned off it. Every wall
/// holds the straddle's part inside `ρ = 1` (`5π/24`), or inside the
/// frustum's wall (`3π/32`).
#[test]
fn a_closed_edge_on_a_walls_wrap_edge_holds_every_op() {
    let straddle = revolved("the straddle", &STRADDLE);
    let up_y = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), -FRAC_PI_2);
    let extruded_cylinder = fin(
        "the extruded cylinder",
        moved(
            &extruded(vec![circle(0.0, 0.0, 1.0, 0.0)], -1.0, 2.0),
            &up_y,
        ),
    );
    let walls = [
        (
            "the tube",
            revolved(
                "the tube",
                &[
                    (0.25, -1.0, 0.0),
                    (1.0, -1.0, 0.0),
                    (1.0, 1.0, 0.0),
                    (0.25, 1.0, 0.0),
                ],
            ),
            15.0 * PI / 8.0,
            5.0 * PI / 24.0,
            &[0.0, 1.0][..],
        ),
        (
            "the extruded cylinder",
            extruded_cylinder,
            2.0 * PI,
            5.0 * PI / 24.0,
            &[0.0, 1.0, PI][..],
        ),
        (
            "the frustum",
            revolved(
                "the frustum",
                &[
                    (0.25, -1.0, 0.0),
                    (1.5, -1.0, 0.0),
                    (0.5, 1.0, 0.0),
                    (0.25, 1.0, 0.0),
                ],
            ),
            49.0 * PI / 24.0,
            3.0 * PI / 32.0,
            &[0.0, 1.0][..],
        ),
    ];
    for (what, wall, v_wall, v_in, turns) in &walls {
        for &turn in *turns {
            assert_eq!(
                on_a_wrap_edge(wall, turned_point((1.0, 0.0), turn)),
                turn == 0.0,
                "{what}, turned {turn}: the vertex on the wall's wrap edge"
            );
            every_op(
                &format!("{what}, turned {turn}"),
                wall,
                &turned_about_y(&straddle, turn),
                (*v_wall, PI / 2.0, *v_in),
            );
        }
    }
}

/// **A puck resting on a torus's parallel**: the torus of
/// [`a_closed_edge_on_a_torus_parallel_holds_every_op`] and the cylinder
/// `r = 2.5` extruded from a one-segment circle over
/// `y ∈ [√3/2, √3/2 + 1]`, whose bottom rim is the torus's parallel at
/// tube angle `π/3`, its vertex on the torus face's wrap edge, or turned
/// 1 rad off it. The puck `6.25π` holds the tube's segment above the rim's
/// plane, `2π(π/3 − √3/2)`.
#[test]
fn a_puck_on_a_torus_parallel_holds_every_op() {
    use sweep::test_support::pappus::{pappus_volume, segment};
    let torus = revolved("the torus", &[(1.0, 0.0, 1.0), (3.0, 0.0, 1.0)]);
    let s3 = 3f64.sqrt() / 2.0;
    let up_y = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), -FRAC_PI_2);
    let puck = moved(&extruded(vec![circle(0.0, 0.0, 2.5, 0.0)], s3, 1.0), &up_y);
    let v_in = pappus_volume(&[(1.0, segment((2.0, 0.0), 1.0, (1.5, s3), (2.5, s3)))]);
    for turn in [0.0, 1.0] {
        assert_eq!(
            on_a_wrap_edge(&torus, turned_point((2.5, s3), turn)),
            turn == 0.0,
            "turned {turn}: the rim's vertex on the torus face's wrap edge"
        );
        let puck = turned_about_y(&fin("the puck", puck.clone()), turn);
        every_op(
            &format!("the puck, turned {turn}"),
            &torus,
            &puck,
            (4.0 * PI * PI, 6.25 * PI, v_in),
        );
    }
}

/// **A boss whose rim touches a bead's wrap edge refuses before the
/// join**: the bead, the unit ball less the bore `ρ < 0.3`, its outer wall
/// one sphere-zone face wrapping the axis once, and a boss whose rim is
/// the small circle of angular radius `0.4` tangent to that wall's wrap
/// edge (its meridian at azimuth 0) at `(1, 0, 0)`, the rim's vertex
/// there. The rim does not wind round the sphere, so it must not reach
/// the join's one-site table as a loop on the wrap edge: the crossing
/// layer escalates the tangent touch first, in every op.
#[test]
fn a_boss_rim_tangent_to_a_beads_wrap_edge_escalates_before_the_join() {
    let alpha = 0.4f64;
    let rim = (1.0f64 - 0.09).sqrt();
    let sweep_angle = 2.0 * 0.3f64.acos();
    let bead = revolved(
        "the bead",
        &[(0.3, rim, 0.0), (0.3, -rim, (sweep_angle / 4.0).tan())],
    );
    let toward = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2 - alpha);
    let boss = fin(
        "the boss",
        moved(
            &extruded(vec![circle(0.0, 0.0, alpha.sin(), 0.0)], alpha.cos(), 1.0),
            &toward,
        ),
    );
    for (op, got) in [
        ("A ∪ B", topo::union(&bead, &boss, tol())),
        ("B ∪ A", topo::union(&boss, &bead, tol())),
        ("A ∩ B", topo::intersect(&bead, &boss, tol())),
        ("B ∩ A", topo::intersect(&boss, &bead, tol())),
        ("A ∖ B", topo::subtract(&bead, &boss, tol())),
        ("B ∖ A", topo::subtract(&boss, &bead, tol())),
    ] {
        assert!(
            matches!(
                got,
                Err(BooleanError::CurvedPierceEscalated {
                    decision: topo::BooleanDecision::ArcCylinderRoots,
                    ..
                })
            ),
            "{op}: {:?}",
            got.map(|_| "a body")
        );
    }
}

/// The profile `(x, y, bulge)` revolved a full turn about `y`.
fn revolved(what: &str, verts: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    fin(
        what,
        revolved_about_y(
            verts
                .iter()
                .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
                .collect(),
            Revolution::Full,
            tol(),
        ),
    )
}

/// `body` moved rigidly by `m`.
fn moved<T: Decide + AtRestPolicy>(body: &Body<T>, m: &Affine3<T>) -> Body<T> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(m, tol())).unwrap()
}

/// `body` turned `angle` about `y`.
fn turned_about_y(body: &AtRestBody<f64>, angle: f64) -> AtRestBody<f64> {
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), angle);
    fin("turned", moved(body, &turn))
}

/// The meridian half-plane's point `p` turned `angle` about `y`.
fn turned_point(p: (f64, f64), angle: f64) -> Point3<f64> {
    Point3::new(p.0 * angle.cos(), p.1, -p.0 * angle.sin())
}

/// Whether `p` lies on a wrap edge of `wall` (an edge both of whose
/// halves bound one face), within `1e-3` of a dense sampling of its
/// carrier.
fn on_a_wrap_edge(wall: &Body<f64>, p: Point3<f64>) -> bool {
    wall.edges().any(|(k, e)| {
        wall.face_of_half_edge(e.he_plus) == wall.face_of_half_edge(e.he_minus)
            && wall.stored_curve(k).is_ok_and(|c| {
                let (t0, t1) = c.params();
                (0..=4096).any(|i| {
                    let t = t0 + (t1 - t0) * f64::from(i) / 4096.0;
                    (c.carrier().eval(t) - p).norm() < 1e-3
                })
            })
    })
}

/// **Equal coaxial cylinders stacked end to end**: `r = 1` over
/// `z ∈ [0, 1]` and `[1, 2]`, both vertices at azimuth 0, so the rims
/// are one closed edge of each through one site; and with the upper
/// vertex turned 2 rad, where each vertex lies inside the other's rim
/// and the loop has two sites. `∪` is `2π`, `∩` empty, and each
/// difference its minuend, `π`.
#[test]
fn coaxial_equal_cylinders_build_every_op() {
    let lo = fin(
        "the lower",
        extruded(vec![circle(0.0, 0.0, 1.0, 0.0)], 0.0, 1.0),
    );
    for az in [0.0, 2.0] {
        let hi = fin(
            "the upper",
            extruded(vec![circle(0.0, 0.0, 1.0, az)], 1.0, 1.0),
        );
        every_op(
            &format!("the stack, upper vertex at {az}"),
            &lo,
            &hi,
            (PI, PI, 0.0),
        );
    }
}

/// **A tube's rim inside one face of a ball**: the tube `r = 1` rising
/// two from where its rim lies on the ball `√2` about the origin, tilted
/// 1.2 rad about `x` so its rim crosses neither of the ball's seam
/// meridians, and turned besides. The ball keeps of the tube the cap
/// above the rim's plane. The rim's vertex at azimuth 0, and at `±π/2`,
/// where the great circle from the ball face's pole to the rim's
/// midpoint runs through the vertex: the path from that reference reads
/// in band, and the side is read from another. Read without a mesh: a
/// sphere face bounded by a circle off its chart's latitudes has no
/// tessellation lane
/// (`work/tesslane/sphere-face-bounded-by-a-tilted-circle-has-no-tessellation-lane.md`).
#[test]
fn a_rim_inside_a_ball_face() {
    let z0 = 1.0f64;
    let ball = fin("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()));
    let o = Point3::origin();
    for (turn, az) in [(0.0, 0.0), (0.4, 0.0), (0.0, FRAC_PI_2), (0.0, -FRAC_PI_2)] {
        let place = Affine3::rotation_about_axis(o, Vec3::unit_z(), turn)
            * Affine3::rotation_about_axis(o, Vec3::unit_x(), 1.2);
        let tube = moved(&extruded(vec![circle(0.0, 0.0, 1.0, az)], z0, 2.0), &place);
        let tube = fin("the tube", tube);
        let v = (
            2.0 * PI,
            ball_volume(SQRT_2),
            cap_volume(SQRT_2, SQRT_2 - z0),
        );
        for (op, r, want) in every_op_both_orders(&tube, &ball, v, tol()) {
            let line = outcome(r, want, tol());
            assert!(
                line.starts_with("OK SOUND"),
                "turned {turn}, vertex at {az}, {op}: {line}"
            );
        }
    }
}

/// **A tube through a ball's centre across its wrap edge**: the tube
/// `r = 1` over `z ∈ [−3, 3]`, tilted 1.2 rad about `x`, its vertex at
/// azimuth 2, through the ball `√2` about the origin poled along `z`. Its
/// two sections are circles, read on the pair's frame, each inside one
/// ball face clear of its seams and crossing the tube's wrap edge once:
/// a wrap edge piercing a sphere face. The tube `6π`, holding the ball's
/// middle `2π` and the two caps beyond `|z| = 1`.
#[test]
fn a_tube_through_a_balls_centre_closes_both_sections_at_its_wrap_edge() {
    let ball = fin("the ball", ball_poled_z(SQRT_2, Vec3::zero(), tol()));
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), 1.2);
    let tube = fin(
        "the tube",
        moved(
            &extruded(vec![circle(0.0, 0.0, 1.0, 2.0)], -3.0, 6.0),
            &tilt,
        ),
    );
    let v = (
        6.0 * PI,
        ball_volume(SQRT_2),
        2.0 * PI + 2.0 * cap_volume(SQRT_2, SQRT_2 - 1.0),
    );
    for (op, r, want) in every_op_both_orders(&tube, &ball, v, tol()) {
        let line = outcome(r, want, tol());
        assert!(line.starts_with("OK SOUND"), "{op}: {line}");
    }
}

/// **A tube through a ball, its one wrap edge across both sections**: the
/// tube `r = 0.5` extruded from a one-segment circle, its axis along `y`
/// through `(0.3, ·, 0.2)`, through the ball `R = 1.5` about the origin
/// poled along `z`. Each of the two section loops is no plane section,
/// lies inside one face of the ball clear of its seam meridians and
/// poles, and crosses the tube's wrap edge once: a one-site loop on the
/// pair's carried section, read on its component and sided in the ball's
/// face by the island paths. The tube's vertex at azimuth 1.
///
/// Every op in both orders builds a body at its volume
/// (`cylinder_sphere_frame::at_its_volume`): tiers 2 and 3′, the
/// certificate, the volume against [`disc_through_ball`], and a legal
/// operand, its union with a far brick built. `tube ∖ ball` cuts the tube
/// in two and passes tier 3′ too: the census tells the two parts' curved
/// faces apart, the face door reading their spline chords.
#[test]
fn a_tube_through_a_ball_across_its_wrap_edge_builds_every_op() {
    use crate::cylinder_sphere_frame::{Ends, at_its_volume, pad_ceiling};
    let (big, (cx, cz), r, len) = (1.5, (0.3, 0.2), 0.5, 6.0);
    let ball = fin("the ball", ball_poled_z(big, Vec3::zero(), tol()));
    let along_y = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), -FRAC_PI_2);
    let (va, vb) = (PI * r * r * len, 4.0 / 3.0 * PI * big.powi(3));
    let vi = disc_through_ball((cx, cz), r, big);
    let ceiling = pad_ceiling(TAU * r * len + TAU * r * r + 4.0 * PI * big * big);
    let mut off = Vec::new();
    for az in [1.0] {
        let tube = topo::transform_rigid(
            &extruded(vec![circle(cx, -cz, r, az)], -len / 2.0, len),
            &geom_core::test_support::rigid(&along_y, tol()),
        )
        .unwrap();
        let tube = fin("the tube", tube);
        for (op, got, want) in every_op_both_orders(&tube, &ball, (va, vb, vi), tol()) {
            off.extend(at_its_volume(
                &format!("azimuth {az}: {op}"),
                got,
                want,
                Ends::Sound,
                ceiling,
                &[],
            ));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// The volume of the ball `R = big` about the origin inside the cylinder
/// of radius `r` about the line through `(c.0, ·, c.1)` along `y`, which
/// the ball holds across: `∫ 2√(R² − x² − z²)` over the disc, by
/// Gauss–Legendre in the radius and the trapezoid rule round the disc,
/// both exponentially convergent on this analytic integrand.
fn disc_through_ball(c: (f64, f64), r: f64, big: f64) -> f64 {
    let (nodes, weights) = gauss_legendre(48);
    let turns = 512;
    let mut sum = 0.0;
    for (x, w) in nodes.into_iter().zip(weights) {
        let rho = 0.5 * r * (x + 1.0);
        let ring: f64 = (0..turns)
            .map(|j| {
                let t = TAU * f64::from(j) / f64::from(turns);
                let (px, pz) = (c.0 + rho * t.cos(), c.1 + rho * t.sin());
                2.0 * (big * big - px * px - pz * pz).sqrt()
            })
            .sum();
        sum += 0.5 * r * w * rho * ring * TAU / f64::from(turns);
    }
    sum
}

/// The `n`-point Gauss–Legendre nodes and weights on `[−1, 1]`, each node
/// polished by Newton's method on `Pₙ`.
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    (1..=n)
        .map(|i| {
            let mut x = (PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
            let mut dp = 0.0;
            for _ in 0..100 {
                let (mut p0, mut p1) = (1.0, x);
                for k in 2..=n {
                    let k = k as f64;
                    (p0, p1) = (p1, ((2.0 * k - 1.0) * x * p1 - (k - 1.0) * p0) / k);
                }
                dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
                let step = p1 / dp;
                x -= step;
                if step.abs() < 1e-16 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * dp * dp))
        })
        .unzip()
}

/// **A puck and its rounding ring unite**: the puck `r = 1`, `z ∈ [0,
/// 0.25]`, and the quarter disc of radius 0.25 revolved round it, whose
/// torus meets the puck's top along its top rim, whose inner wall is the
/// puck's and whose floor continues the puck's. Both of the puck's rims
/// are edges of the ring through the puck's vertices: the puck's
/// volume and the ring's, by Pappus.
#[test]
fn a_puck_and_its_rounding_ring_unite() {
    let (a, r) = (1.0_f64, 0.25_f64);
    let q = (FRAC_PI_2 / 4.0).tan();
    let ring = revolved_about_y(
        vec![
            (Point2::new(a, 0.0), 0.0),
            (Point2::new(a + r, 0.0), q),
            (Point2::new(a, r), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let mut ring = moved(&ring, &turn);
    ring.merge_coplanar_faces(tol()).unwrap();
    let ring = fin("the ring", ring);
    let puck = fin("the puck", extruded(vec![circle(0.0, 0.0, a, 0.0)], 0.0, r));
    let quarter = PI * r * r / 4.0 * TAU * (a + 4.0 * r / (3.0 * PI));
    both_unions("the rounded puck", &puck, &ring, PI * a * a * r + quarter);
}

/// A rim of radius `r` about `c` with vertices at the azimuths `az`,
/// ascending within one turn, its arcs running between them.
fn rim_about(c: (f64, f64), r: f64, az: &[f64]) -> ProfileLoop<f64> {
    RawLoop::new(az.iter().enumerate().map(|(k, &a)| {
        let next = az.get(k + 1).copied().unwrap_or(az[0] + TAU);
        (
            Point2::new(c.0 + r * a.cos(), c.1 + r * a.sin()),
            Segment::Arc(Arc2 {
                centre: Point2::new(c.0, c.1),
                radius: r,
                sweep: next - a,
            }),
        )
    }))
}

/// **Short arcs at a crescent's tip, turned and at the finest band**:
/// the pose of [`short_arcs_at_a_crescents_tip`] at `s = 3e-7`, whose
/// cuts either side of the tip lie within the band at ε 1e-12 too, so
/// the skip in `boolean::sectors` `crescent` is read there (that row's
/// table builds nothing at 1e-12), with the tip turned to azimuth `φ`.
/// Every union is one shell at the closed form, `SOUND`. At ε 1e-6 the
/// profile escalates on the short arcs.
///
/// The rims swapped, the boss `r = 0.1` inside the hole `r = 0.3`,
/// tangent there, the boss and the plate only touch, along the run, and
/// their union is two solids at the closed form, passing tier 3, whose
/// tier 3′ reads as [`Reads::Undecided`]'s. At the rims' shared vertex
/// either side of the tip the long arcs part at about `2s`, which the
/// short arcs' arm leaves in band and the long arcs' reach decides: no
/// sector pair of the boss's floor and the hole's wall meets there
/// (`boolean::sectors` `pair_search`).
#[test]
fn short_arcs_at_a_turned_tip_at_the_finest_band() {
    let s = 3e-7;
    let coarse = tol().eps() == 1e-6;
    for phi in [0.0, 0.7, 2.0] {
        for (pose, rb, rh, cb, ch, kb, kh, tip) in [
            ("inside", 0.3, 0.1, 0.0, 0.2, 1.0, 3.0, true),
            (
                "inside, no vertex at the tip",
                0.3,
                0.1,
                0.0,
                0.2,
                1.0,
                3.0,
                false,
            ),
            ("swapped", 0.1, 0.3, 0.2, 0.0, 3.0, 1.0, true),
        ] {
            let az = |k: f64| {
                let mut az = vec![phi - k * s, phi + k * s, phi + PI];
                if tip {
                    az.insert(1, phi);
                }
                az
            };
            let at = |d: f64| (d * phi.cos(), d * phi.sin());
            let boss_rim = rim_about(at(cb), rb, &az(kb));
            let hole_rim = rim_about(at(ch), rh, &az(kh));
            let profiled = [vec![boss_rim.clone()], vec![square(), hole_rim.clone()]]
                .into_iter()
                .all(|loops| {
                    Profile::new(SketchPlane::<f64>::xy(), loops)
                        .validate(tol())
                        .is_ok()
                });
            assert_eq!(profiled, !coarse, "{pose}, φ = {phi}: the profile");
            if coarse {
                continue;
            }
            let (vb, vh) = (PI * rb * rb, 2.0 - 0.5 * PI * rh * rh);
            let tip = Point3::new(at(cb).0 + rb * phi.cos(), at(cb).1 + rb * phi.sin(), 0.0);
            let run = (tip, 2.0 * rb * kb * s);
            let boss = fin("the boss", extruded(vec![boss_rim], 0.0, 1.0));
            let holed = fin(
                "the holed plate",
                extruded(vec![square(), hole_rim], -0.5, 0.5),
            );
            for (op, r, want) in every_op_both_orders(&boss, &holed, (vb, vh, 0.0), tol()) {
                let row = format!("{pose}, φ = {phi}: {op}");
                match op {
                    "A ∩ B" | "B ∩ A" => reads_as(&row, r, want, Reads::Empty),
                    "A ∖ B" | "B ∖ A" => reads_as(&row, r, want, Reads::Sound(1)),
                    _ if pose == "swapped" => {
                        let b = r
                            .as_ref()
                            .ok()
                            .and_then(BooleanResult::body)
                            .unwrap_or_else(|| panic!("{row}: {:?}", r.as_ref().map(|_| "empty")));
                        let t3 = topo::validate_geometric(&b.body, tol());
                        assert!(t3.is_ok(), "{row}: tier 3 {t3:?}");
                        reads_as(&row, r, want, Reads::Undecided);
                    }
                    _ => united_at_the_run(&row, r, want, run),
                }
            }
        }
    }
}

/// **The boss inside the hole, the rims sharing a vertex beside the
/// tip, over the cut spacings and azimuths**
/// (`work/splitdoor/a-boss-inside-a-hole-touching-along-short-arcs-breaks-a-germ-invariant.md`):
/// [`short_arcs_at_a_turned_tip_at_the_finest_band`]'s `swapped` pose
/// at `s = 1e-6` and `1e-5`, with and without a vertex at the tip. No
/// union refuses `ClassificationInvariant` at any ε; at ε 1e-9 each
/// reads as [`Reads::Undecided`]. Other ratios of the two rims' cuts
/// leave no shared vertex and escalate `Crossing(OnEdge)` on either
/// head, which this row does not read.
#[test]
fn a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip() {
    let fine = tol().eps() == 1e-9;
    for s in [1e-6, 1e-5] {
        for phi in [0.0, 2.0] {
            for tip in [true, false] {
                let az = |k: f64| {
                    let mut az = vec![phi - k * s, phi + k * s, phi + PI];
                    if tip {
                        az.insert(1, phi);
                    }
                    az
                };
                let at = |d: f64| (d * phi.cos(), d * phi.sin());
                // The boss's cuts at `±3s` on `r = 0.1` and the hole's at
                // `±s` on `r = 0.3` land on one point each side.
                let boss_rim = rim_about(at(0.2), 0.1, &az(3.0));
                let hole_rim = rim_about(at(0.0), 0.3, &az(1.0));
                let profiled = [vec![boss_rim.clone()], vec![square(), hole_rim.clone()]]
                    .into_iter()
                    .all(|loops| {
                        Profile::new(SketchPlane::<f64>::xy(), loops)
                            .validate(tol())
                            .is_ok()
                    });
                assert!(profiled || !fine, "s = {s}, φ = {phi}: the profile");
                if !profiled {
                    continue;
                }
                let (vb, vh) = (PI * 0.01, 2.0 - 0.5 * PI * 0.09);
                let boss = fin("the boss", extruded(vec![boss_rim], 0.0, 1.0));
                let holed = fin("the plate", extruded(vec![square(), hole_rim], -0.5, 0.5));
                for (op, r, want) in every_op_both_orders(&boss, &holed, (vb, vh, 0.0), tol()) {
                    if !op.contains('∪') {
                        continue;
                    }
                    let row = format!("s = {s}, φ = {phi}, tip {tip}: {op}");
                    assert!(
                        !matches!(r, Err(BooleanError::ClassificationInvariant { .. })),
                        "{row}: {:?}",
                        r.map(|_| "a body")
                    );
                    if fine {
                        reads_as(&row, r, want, Reads::Undecided);
                    }
                }
            }
        }
    }
}

/// **Review 3 (PR 5993): the meeting's text does not put the edge on
/// the face's carrier when it is not.** [`short_arcs_at_a_crescents_tip`]'s
/// "the boss's only" pose at the default ε escalates
/// `CurvedPierceEscalated { CurveMeeting }` at the boss's `r = 0.3` rim
/// against the hole's `r = 0.1` wall about `(0.2, 0)`: the rim touches
/// that cylinder at one point and does not lie on it, yet the text's
/// subject reads "where an edge on a curved face's carrier meets a
/// curve of that face's boundary", and its first lever, "make the two
/// cuts of the curved face one construction", names no cut this pose has.
#[test]
fn review3_a_meeting_off_the_carrier_says_so() {
    // The pose's profile validates at the default ε only.
    if tol().eps() != 1e-9 {
        return;
    }
    let boss_rim = arc_loop(0.0, 0.3, &[-1e-5, 0.0, 1e-5, PI]);
    let hole_rim = arc_loop(0.2, 0.1, &[0.0, PI]);
    let boss = fin("the boss", extruded(vec![boss_rim], 0.0, 1.0));
    let holed = fin(
        "the holed plate",
        extruded(vec![square(), hole_rim], -0.5, 0.5),
    );
    let got = topo::union(&boss, &holed, tol());
    let Err(e @ BooleanError::CurvedPierceEscalated { .. }) = &got else {
        panic!(
            "the meeting escalates, located: {:?}",
            got.map(|_| "a body")
        );
    };
    let text = e.render(geom_brep::recourse::Reading::Build);
    assert!(
        !text.contains("an edge on a curved face's carrier"),
        "the rim is not on the hole's wall: {text}"
    );
}

/// **A peg hanging into a pocket, tangent inside its rim**: the mirror
/// of [`a_boss_over_a_hole_by_pose`]'s tangent crescent. `A` is a block
/// `[−1, 1]² × [−0.5, 1]` with a blind pocket `r = 0.3` about the
/// origin, floor at `z = 0`; `B` a slab `[−1, 1]² × [0, 0.5]` with a peg
/// `r = 0.1` about `(0.2, 0)` hanging to `z = −0.5`, tangent inside the
/// pocket's rim at `(0.3, 0, 0)`, both rims one segment or two arcs. Its
/// vertex pair crosses four times in `∩`, where the kept start pairs
/// each rim with itself (`insert::start_pairs`): the unions build
/// `SOUND`, and the intersections at their closed form in two shells,
/// the pocket's floor ring and the peg touching at the point, whose tier
/// 3′ reads curved pairs it cannot decide
/// (`work/restread/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
/// The differences build with two-arc rims and refuse at the join with
/// one-segment rims, `UnpairedLooseEnds`: the join's one-site rim lane
/// closes a one-vertex rim only where its two germs share a null edge,
/// under either start
/// (`work/honejoin/a-one-vertex-rim-in-its-partners-coplanar-face-closes-only-when-its-germs-share-a-null-edge.md`).
/// Red as `UnpairedLooseEnds` in the intersections when the pairing
/// starts on the Out side.
#[test]
fn a_peg_in_a_pocket_tangent_to_its_rim_builds_its_unions_and_intersections() {
    use Reads::{Loose, Sound, Undecided};
    for one in [true, false] {
        let cutter = fin(
            "the cutter",
            extruded(vec![rim(one, 0.0, 0.3, 0.0)], 0.0, 1.5),
        );
        let block = fin(
            "the block",
            brick((-1.0, 1.0), (-1.0, 1.0), (-0.5, 1.0), tol()),
        );
        let a = topo::subtract(&block, &cutter, tol()).expect("the pocket");
        let a = fin(
            "the pocketed block",
            a.body().expect("a body").body.clone().into_body(),
        );
        let slab = fin(
            "the slab",
            brick((-1.0, 1.0), (-1.0, 1.0), (0.0, 0.5), tol()),
        );
        let peg = fin(
            "the peg",
            extruded(vec![rim(one, 0.2, 0.1, 0.0)], -0.5, 0.75),
        );
        let b = topo::union(&slab, &peg, tol()).expect("the peg");
        let b = fin(
            "the pegged slab",
            b.body().expect("a body").body.clone().into_body(),
        );
        let (va, vb, vab) = (6.0 - 0.09 * PI, 2.0 + 0.005 * PI, 2.0 - 0.04 * PI);
        let less = if one {
            [Loose(4); 2]
        } else {
            [Sound(2), Sound(1)]
        };
        for (op, (x, y), want, reads) in [
            ("A ∪ B", (&a, &b), va + vb - vab, Sound(1)),
            ("B ∪ A", (&b, &a), va + vb - vab, Sound(1)),
            ("A ∩ B", (&a, &b), vab, Undecided),
            ("B ∩ A", (&b, &a), vab, Undecided),
            ("A ∖ B", (&a, &b), va - vab, less[0]),
            ("B ∖ A", (&b, &a), vb - vab, less[1]),
        ] {
            let r = match op {
                "A ∪ B" | "B ∪ A" => topo::union(x, y, tol()),
                "A ∩ B" | "B ∩ A" => topo::intersect(x, y, tol()),
                _ => topo::subtract(x, y, tol()),
            };
            reads_as(&format!("{op}, one segment {one}"), r, want, reads);
        }
    }
}


fn host_fin(b: &topo::Body<f64>) -> topo::AtRestBody<f64> {
    fin("the brick", b.clone())
}

/// REVIEW PROBE (not for merge): the shared-rim union reversed as a cavity,
/// its arcs overlapping each other only partly.
#[test]
fn review_shared_rim_union_reversed_as_a_cavity() {
    use topo::{Cell, ContactRecords};
    for (theta, rho) in [(0.5f64, 0.1f64), (0.8, 0.15)] {
        let p = |a: f64| Point2::new(0.3 * a.cos(), 0.3 * a.sin());
        let c2 = Point2::new((0.3 - rho) * theta.cos(), (0.3 - rho) * theta.sin());
        let sigma = FRAC_PI_2;
        let q = Point2::new(c2.x + rho * (theta + sigma).cos(), c2.y + rho * (theta + sigma).sin());
        let hole: ProfileLoop<f64> = RawLoop::new([
            (p(-theta), Segment::Arc(Arc2 { centre: Point2::new(0.0, 0.0), radius: 0.3, sweep: 2.0 * theta })),
            (p(theta), Segment::Arc(Arc2 { centre: c2, radius: rho, sweep: sigma })),
            (q, Segment::Line),
        ]);
        let holed = fin("the holed plate", extruded(vec![square(), hole], -0.5, 0.5));
        for boss_az in [0.0, theta] {
            let boss = fin("the boss", extruded(vec![circle(0.0, 0.0, 0.3, boss_az)], 0.0, 1.0));
            let what = format!("REVIEWRIM θ={theta} ρ={rho} az={boss_az}");
            let Ok(topo::BooleanResult::Body(u)) = topo::union(&boss, &holed, tol()) else {
                println!("{what}: union did not build"); continue;
            };
            let union = u.body.clone().into_body();
            {
                let held = u.contacts().clone();
                let r = topo::validate_pseudomanifold(&union, &held, tol());
                let mut all = held.clone();
                if let Err(es) = &r {
                    let pairs: Vec<_> = es.iter().filter_map(|e| match e {
                        ValidationError::UnrecordedContact { contact: CensusContact::EdgeEdgeOverlap { a, b }, .. } => Some((Cell::Edge(*a), Cell::Edge(*b))),
                        _ => None,
                    }).collect();
                    all.extend(topo::test_support::records(&union, pairs).rows().iter().cloned());
                }
                println!("{what}: RIGHT side union complete: {:?}", topo::validate_pseudomanifold(&union, &all, tol()).map_err(|es| es.iter().map(|e| format!("{e:?}").chars().take(160).collect::<String>()).collect::<Vec<_>>()));
            }
            let host = sweep::test_support::brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-2.0, 3.0), tol());
            let (solid, _) = host.solids().next().unwrap();
            let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &union);
            let t3 = topo::validate_geometric(&grafted, tol());
            let first = topo::validate_pseudomanifold(&grafted, &ContactRecords::default(), tol());
            println!("{what}: grafted tier3 {:?}", t3.as_ref().map_err(|es| es.iter().map(|e| format!("{e:?}").chars().take(140).collect::<String>()).collect::<Vec<_>>()));
            let cut = topo::subtract(&host_fin(&host), &fin("the union", union.clone()), tol());
            match cut {
                Ok(topo::BooleanResult::Body(c)) => println!("{what}: brick ∖ union BUILT; tier3 {:?}", topo::validate_geometric(&c.body.clone().into_body(), tol()).map_err(|e| e.len())),
                other => println!("{what}: brick ∖ union: {:?}", other.map(drop).err().map(|e| format!("{e:?}").chars().take(200).collect::<String>())),
            }
            let Err(es) = &first else { println!("{what}: tier3' Ok with no records"); continue; };
            let mut pairs = Vec::new();
            let mut other = Vec::new();
            for e in es {
                match e {
                    ValidationError::UnrecordedContact { contact, .. } => match *contact {
                        CensusContact::EdgeEdgeOverlap { a, b } | CensusContact::EdgeEdgeCross { a, b, .. } => pairs.push((Cell::Edge(a), Cell::Edge(b))),
                        CensusContact::VertexOnEdge { vertex, edge } => pairs.push((Cell::Vertex(vertex), Cell::Edge(edge))),
                        CensusContact::VertexVertex { a, b } => pairs.push((Cell::Vertex(a), Cell::Vertex(b))),
                        _ => other.push(format!("{e:?}")),
                    },
                    _ => other.push(format!("{e:?}").chars().take(200).collect()),
                }
            }
            println!("{what}: unrecorded {} other {:?}", pairs.len(), other);
            let rec = topo::test_support::records(&grafted, pairs);
            let again = topo::validate_pseudomanifold(&grafted, &rec, tol());
            println!("{what}: complete: {:?}", again.map_err(|es| es.iter().map(|e| format!("{e:?}").chars().take(160).collect::<String>()).collect::<Vec<_>>()));
        }
    }
}
