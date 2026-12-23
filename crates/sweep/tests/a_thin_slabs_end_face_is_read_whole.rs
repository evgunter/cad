//! **A thin slab's end face is read whole.** The body pin of
//! `present_plane`'s whole-face reading: the tight rim's slab
//! (`review_fillet_h6_r1_probes`), the rectangle `2 × f·Kε` extruded by
//! `(0.9ε, 0, h·Kε)`. Its two end faces are `f·Kε × h·Kε` parallelograms.
//! Every cell walked about one holds all four of its edges at every
//! depth (no edge is cleared from its reach past the band), so no
//! presentation of one, two or three edges reads it, and the embedding
//! question then halves it against a neighbour until the pair budget runs
//! out. Read whole, the slab is embedded wherever the question asks no
//! more of it.
//!
//! **What more it asks at `f64`: the rest of each edge** (`docs/DESIGN.md`
//! `[topology.tiers]`). An edge that leaves a face it does not bound is
//! read as a head, within `Kε + ε` of that face, and a rest past the band;
//! an edge with no rest refuses. A wall's edge along the height ends
//! `h·Kε` from the cap it leaves, and a cap's short edge `f·Kε` from the
//! long wall it leaves, each its farthest. So a slab with `h` or `f` at or
//! under `1.1` ([`LEVEL`]) refuses naming such an edge, wherever no part
//! refuses first, and one with both past it is embedded. No slab stands at
//! the level itself, where the rounding would decide. At `Interval` the
//! rests stand down (`topo`'s `part_distance::RestAsk`), and a slab past
//! the band is embedded.
//!
//! Every slab is asked in five placements ([`Pose`]) at `f64` and at
//! `Interval`, and every one is a finished body that reaches the question:
//! the lean is `0.9ε`, under the extrude door's obliquity band whatever
//! the rounding.
//!
//! **What "turned" is, slab by slab** ([`Pose::ExtrudedTurned`],
//! [`Pose::Turned`]). Past the band at `f64` the slab is extruded in the
//! turned frame, at every `ε` row. The others are the finished as-built
//! slab turned, because a door refuses the turned extrusion at some row:
//! - at the band's edge, the extrude door: the height in the turned frame
//!   rounds to `9.999999999999998e-12` at `ε = 1e-12` and `f64`, under the
//!   band, and its enclosure straddles the band at `Interval` at every
//!   `ε`. Where the door does build it, at `f64` and the two other `ε`
//!   rows, [`a_slab_extruded_turned_at_the_bands_edge_refuses_as_the_turned_one`]
//!   asks it;
//! - past the band at `Interval`, the finish, which does not decide the
//!   sign of its volume (the row
//!   `a-turned-extrusion-one-band-thin-is-refused-orientation-undecided-at-interval`).
//!
//! **At the band's edge (`h = 1`)** the caps stand exactly `Kε` apart, and
//! so does a long wall's far edge from a cap: it runs at height `Kε` over
//! `x` in `[0.9ε, 2 + 0.9ε]`, with its feet for `x ≤ 2` on the cap's own
//! edge. A distance decided at the band is read clear (`sign_within`'s
//! `>=`), so no part of the as-built slab, whose stored distance is the
//! band to the bit, refuses: at `Interval` it is embedded, and at `f64` it
//! refuses at an edge with no rest. A placement whose rounding leaves that
//! distance under the band, or undecided, refuses the pair at the part, and
//! rightly ([`may_read`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{ExtrudeError, Extrusion, extrude};
use topo::clearance::{Budgets, CellBudget, Embedding, EngineRefusal, StrangerPart, embedded};
use topo::{AtRestBody, FaceKey, FinishedBody as _, Isometry, Reflection, VertexKey};

/// The pair budget the embedding question is asked at: the cavity door's
/// and the document door's (`editor_core::clearance::DEFAULT_MAX_CELL_PAIRS`).
const MAX_CELL_PAIRS: usize = 65_536;

/// A slab's height: its caps' distance.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Height {
    /// `Kε`: the band's edge.
    AtTheBand,
    /// This many `Kε`, past it.
    Past(f64),
}

impl Height {
    /// The height in `Kε`.
    fn in_bands(self) -> f64 {
        match self {
            Self::AtTheBand => 1.0,
            Self::Past(h) => h,
        }
    }
}

/// A slab: the end face's width in `Kε`, and the height.
type Dims = (f64, Height);

/// The slabs at `Interval`: the witness's three widths at the band's edge,
/// and two slabs past it.
const SLABS: [Dims; 5] = [
    (1.002, Height::AtTheBand),
    (1.1, Height::AtTheBand),
    (1.5, Height::AtTheBand),
    (1.002, Height::Past(1.01)),
    (1.5, Height::Past(1.1)),
];

/// The slabs at `f64`: two at the band's edge, a width either side of the
/// level ([`LEVEL`]); one whose height is past the band and under the
/// level; and two past
/// both.
const SLABS_AT_F64: [Dims; 5] = [
    (1.002, Height::AtTheBand),
    (1.5, Height::AtTheBand),
    (1.5, Height::Past(1.01)),
    (1.2, Height::Past(1.2)),
    (1.5, Height::Past(1.2)),
];

/// The level a head is within, `Kε + ε`, in `Kε`: an edge whose farthest
/// point stands no farther than this from a face it leaves has no rest.
const LEVEL: f64 = 1.1;

/// Each slab's lean along its length, in `ε`: past none of the extrude
/// door's bands in any placement.
const LEAN: f64 = 0.9;

/// A slab's placement.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pose {
    AsBuilt,
    /// Extruded in a frame turned about a generic axis.
    ExtrudedTurned,
    /// The finished as-built slab, turned by the same motion.
    Turned,
    /// Extruded a hundred units out.
    Far,
    /// Extruded at non-dyadic coordinates.
    OffGrid,
    /// The finished as-built slab, mirrored across a generic plane.
    Mirrored,
}

/// How the whole slab reads.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reads {
    Embedded,
    /// The front wall's far edge found within the band of the top cap.
    Sliver,
    /// That edge's distance bracketed across the band's edge.
    BandGap,
    /// An edge of the top cap or the front wall with no rest beside the
    /// other.
    NoRest,
}

/// What one scalar's row asks and reads.
struct Row {
    /// The slabs asked.
    slabs: [Dims; 5],
    /// Whether an edge with no rest refuses here.
    rests: bool,
    /// A slab at the band's edge whose short edges have rests, or where
    /// none is asked: its placements, each with its verdict at
    /// the default `ε`, as measured. A part's refusal stands at `Kε` itself,
    /// on the side of it the rounding left it: at `f64`, `6.3e-7·Kε` inside
    /// a hundred units out, within `1e-8·Kε` of it turned or mirrored.
    at_the_band: [(Pose, Reads); 5],
    /// A slab past the band: its placements. Each is embedded.
    past_it: [Pose; 5],
    /// The loose pairs that stop on their cuts, showing no bracket
    /// ([`Slab::loose`]), as measured: `(ε, width, which pair)`.
    spent: &'static [(f64, f64, usize)],
}

const AT_F64: Row = Row {
    slabs: SLABS_AT_F64,
    rests: true,
    at_the_band: [
        (Pose::AsBuilt, Reads::NoRest),
        (Pose::Turned, Reads::BandGap),
        (Pose::Far, Reads::Sliver),
        (Pose::OffGrid, Reads::NoRest),
        (Pose::Mirrored, Reads::BandGap),
    ],
    past_it: [
        Pose::AsBuilt,
        Pose::ExtrudedTurned,
        Pose::Far,
        Pose::OffGrid,
        Pose::Mirrored,
    ],
    spent: &[],
};

/// At `Interval` the enclosures straddle the band's edge in every
/// placement but as built.
const AT_INTERVAL: Row = Row {
    slabs: SLABS,
    rests: false,
    at_the_band: [
        (Pose::AsBuilt, Reads::Embedded),
        (Pose::Turned, Reads::BandGap),
        (Pose::Far, Reads::BandGap),
        (Pose::OffGrid, Reads::BandGap),
        (Pose::Mirrored, Reads::BandGap),
    ],
    past_it: [
        Pose::AsBuilt,
        Pose::Turned,
        Pose::Far,
        Pose::OffGrid,
        Pose::Mirrored,
    ],
    spent: &[(1e-9, 1.1, 0), (1e-6, 1.002, 0), (1e-6, 1.1, 1)],
};

impl Row {
    /// The placements a slab of `height` is asked in.
    fn poses(&self, height: Height) -> [Pose; 5] {
        match height {
            Height::AtTheBand => self.at_the_band.map(|(pose, _)| pose),
            Height::Past(_) => self.past_it,
        }
    }

    /// Whether the top cap's short edges have no rest beside the front
    /// wall, which the question asks before any part of the wall.
    fn cap_edges_without_rest(&self, (width, _): Dims) -> bool {
        self.rests && width < LEVEL
    }

    /// Whether some edge of the slab has no rest.
    fn without_rest(&self, (width, height): Dims) -> bool {
        self.rests && width.min(height.in_bands()) < LEVEL
    }

    /// How the whole slab reads at `pose`, where that is the same at every
    /// `ε` row.
    ///
    /// At the band's edge, turned generically, a bracket a few ulps wide
    /// holds the band's edge at every `ε`, and the reading that brackets it
    /// is the part's: the walk alone reads the caps, or nothing.
    fn at_every_eps(&self, slab: Dims, pose: Pose) -> Option<Reads> {
        if self.cap_edges_without_rest(slab) {
            return Some(Reads::NoRest);
        }
        match slab.1 {
            Height::AtTheBand => match pose {
                Pose::Turned | Pose::Mirrored => Some(Reads::BandGap),
                Pose::AsBuilt => self.at_the_default(slab, pose),
                _ => None,
            },
            Height::Past(_) => Some(if self.without_rest(slab) {
                Reads::NoRest
            } else {
                Reads::Embedded
            }),
        }
    }

    /// How the whole slab reads at `pose` at the default `ε`.
    fn at_the_default(&self, slab: Dims, pose: Pose) -> Option<Reads> {
        if self.cap_edges_without_rest(slab) || slab.1 != Height::AtTheBand {
            return self.at_every_eps(slab, pose);
        }
        let measured = self.at_the_band.iter().find(|(at, _)| *at == pose);
        measured.map(|m| m.1)
    }
}

/// **A slab in a placement**, at `$t`, an `f64` read into `$t` by `$c`.
/// `Err` is the extrude door's refusal; any other door's panics.
macro_rules! placed {
    ($t:ty, $c:expr, ($f:expr, $height:expr), $pose:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let c = $c;
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let axis = UnitVec3::new(v3(1.0, 2.0, 3.0), "a slab's placement", band).expect("an axis");
        let turn = RigidMotion::<$t>::rotation(axis, c(0.7)).expect("a turn");
        let shift = |v| RigidMotion::<$t>::translation(v).expect("a shift");
        let pose: Pose = $pose;
        let frame = match pose {
            Pose::AsBuilt | Pose::Turned | Pose::Mirrored => RigidMotion::identity(),
            Pose::ExtrudedTurned => turn,
            Pose::Far => shift(v3(100.0, -100.0, 100.0)),
            Pose::OffGrid => shift(v3(1.0 / 3.0, 0.13, -0.7)),
        };
        let edge = tol.k() * tol.eps();
        let height: Height = $height;
        let (w, h) = ($f * edge, height.in_bands() * edge);
        let profile = Profile::new(
            SketchPlane::from_frame(frame),
            vec![ProfileLoop::polygon([
                Point2::new(c(0.0), c(0.0)),
                Point2::new(c(2.0), c(0.0)),
                Point2::new(c(2.0), c(w)),
                Point2::new(c(0.0), c(w)),
            ])],
        )
        .validate(tol)
        .expect("the rectangle validates");
        let along = frame.transform_vec(v3(LEAN * tol.eps(), 0.0, h));
        extrude(&profile, Extrusion::Vector(along), tol).map(|built| -> AtRestBody<$t> {
            let body = topo::test_support::finished("the slab", built.body, tol);
            match pose {
                Pose::Turned => body
                    .moved_by(&Isometry::Proper(turn), tol)
                    .expect("a turn keeps it finished"),
                Pose::Mirrored => {
                    let through = Point3::new(c(0.1), c(-0.2), c(0.3));
                    let mirror = Reflection::across(through, v3(1.0, 2.0, 3.0), tol);
                    body.mirrored(&mirror.expect("a mirror"), tol)
                        .expect("a mirror keeps it finished")
                }
                Pose::AsBuilt | Pose::ExtrudedTurned | Pose::Far | Pose::OffGrid => body,
            }
        })
    }};
}

/// The question asked of `$faces` of a finished body, at the doors' budget.
macro_rules! asked {
    ($body:expr, $faces:expr) => {{
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budgets = Budgets {
            max_cell_pairs: MAX_CELL_PAIRS,
            ..Budgets::MIN_SEPARATION
        };
        embedded(
            &$body.geometric(),
            $faces.into_iter().collect(),
            band,
            budgets,
        )
        .verdict
    }};
}

/// Each vertex of a body with the faces at it, by key.
type Links = BTreeMap<VertexKey, BTreeSet<FaceKey>>;

macro_rules! links {
    ($body:expr) => {
        $body
            .vertex_points()
            .map(|(v, _)| {
                let faces = $body.faces_of_vertex(v).expect("a live vertex");
                (v, faces.into_iter().collect())
            })
            .collect::<Links>()
    };
}

/// **A slab's faces, by where they stand as built.** A face has one key in
/// every placement and at both scalars: the doors build in one order, and
/// a motion keeps the keys. [`Self::links`] checks it on each body.
struct Slab {
    /// The caps, the top one first.
    caps: [FaceKey; 2],
    /// The long wall at `y = 0`.
    front: FaceKey,
    /// **The two pairs the part ask refuses on a loose bound**: a cap and
    /// the end wall whose far edge has its feet outside it. The lean puts
    /// them `0.9ε` out, so the edge stands `√(K² + 0.81)·ε` from the cap
    /// ([`loose_distance`]). That is too near the trim for the feet to be
    /// placed off the cap, and in a generic orientation the cells do not
    /// read the slant gap either, whether the body was moved or not (the row
    /// `a-part-past-the-band-beside-a-plane-faces-trim-by-less-than-eps-refuses-when-turned`).
    loose: [[FaceKey; 2]; 2],
    links: Links,
}

impl Slab {
    fn of(slab: (f64, Height)) -> Self {
        let body = placed!(f64, |x: f64| x, (slab.0, slab.1), Pose::AsBuilt).expect("it extrudes");
        let links = links!(body);
        let corners = |face: FaceKey| -> Vec<Point3<f64>> {
            body.vertex_points()
                .filter(|(v, _)| links[v].contains(&face))
                .map(|(_, p)| p)
                .collect()
        };
        let edge = Tol::witness().k() * Tol::witness().eps();
        let all = |at: &dyn Fn(&Point3<f64>) -> bool| -> FaceKey {
            let mut found = body.faces().map(|(key, _)| key).filter(|&key| {
                let corners = corners(key);
                assert_eq!(corners.len(), 4, "a slab's face has four corners");
                corners.iter().all(at)
            });
            let face = found.next().expect("a face stands there");
            assert!(found.next().is_none(), "one face stands there");
            face
        };
        let caps = [all(&|p| p.z > 0.5 * edge), all(&|p| p.z < 0.5 * edge)];
        let front = all(&|p| p.y < 0.5 * edge);
        let ends = [all(&|p| p.x < 1.0), all(&|p| p.x > 1.0)];
        let feet_outside = |cap: FaceKey, wall: FaceKey| {
            let (cap, wall) = (corners(cap), corners(wall));
            let far = wall.iter().filter(|p| cap.iter().all(|q| q.z != p.z));
            let (least, most) = cap
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                    (a.min(q.x), b.max(q.x))
                });
            far.clone().count() == 2 && far.into_iter().all(|p| p.x < least || p.x > most)
        };
        let loose = caps.map(|cap| {
            let mut out = ends.into_iter().filter(|&end| feet_outside(cap, end));
            let end = out.next().expect("an end wall leans out past each cap");
            assert!(out.next().is_none(), "and one alone");
            [cap, end]
        });
        Self {
            caps,
            front,
            loose,
            links,
        }
    }

    /// The front wall and the top cap: the first pair the question asks of
    /// those that stand `h·Kε` apart, so the one a slab refused there names.
    fn front_and_top(&self) -> [FaceKey; 2] {
        [self.caps[0], self.front]
    }
}

/// Whether a refusal's two faces are `pair`, in either order.
fn names(a: FaceKey, b: FaceKey, pair: [FaceKey; 2]) -> bool {
    [a, b] == pair || [b, a] == pair
}

/// How the verdict reads, where it is one a whole slab is measured at.
fn reads(slab: &Slab, verdict: &Embedding) -> Option<Reads> {
    let (a, b, how) = match verdict {
        Embedding::Embedded => return Some(Reads::Embedded),
        Embedding::Refused(EngineRefusal::Sliver {
            a,
            b,
            near: Some(near),
            ..
        }) => match near.stranger {
            StrangerPart::WholeEdge(_) => (*a, *b, Reads::NoRest),
            _ => (*a, *b, Reads::Sliver),
        },
        Embedding::Refused(EngineRefusal::BandGap { a, b, near, .. }) if near.is_some() => {
            (*a, *b, Reads::BandGap)
        }
        _ => return None,
    };
    names(a, b, slab.front_and_top()).then_some(how)
}

/// **A verdict a slab may read in any placement at any `ε` row**:
/// embedded, or, at the band's edge, a distance read at the band between
/// two faces that stand `Kε` apart: the caps, or the front wall and the top
/// cap; and never embedded where an edge of it has no rest, nor refused at
/// such an edge where none has. A budget spent is no such reading, and off
/// the edge no distance is.
fn may_read(slab: &Slab, row: &Row, dims: Dims, verdict: &Embedding) -> bool {
    match verdict {
        Embedding::Embedded => !row.without_rest(dims),
        Embedding::Crosses(_) => false,
        Embedding::Refused(_) if reads(slab, verdict) == Some(Reads::NoRest) => {
            row.without_rest(dims)
        }
        Embedding::Refused(
            EngineRefusal::Sliver { a, b, .. }
            | EngineRefusal::BandGap { a, b, .. }
            | EngineRefusal::BracketBudget { a, b, .. },
        ) => {
            dims.1 == Height::AtTheBand
                && (names(*a, *b, slab.caps) || names(*a, *b, slab.front_and_top()))
        }
        Embedding::Refused(_) => false,
    }
}

/// One slab in one placement, and the whole body's verdict.
struct Reading<'a> {
    faces: &'a Slab,
    slab: (f64, Height),
    pose: Pose,
    verdict: Embedding,
}

/// The whole-body readings against what each slab may read at every `ε`
/// row, and against the measured verdicts at the default one.
fn hold(got: &[Reading<'_>], row: &Row) {
    assert_eq!(got.len(), 25, "each slab in each placement");
    let default_eps = Tol::witness().eps() == geom_core::tolerance::DEFAULT_EPS;
    for Reading {
        faces,
        slab,
        pose,
        verdict,
    } in got
    {
        let what = format!("{slab:?} {pose:?}: {verdict:?}");
        assert!(
            may_read(faces, row, *slab, verdict),
            "it may not read {what}"
        );
        let read = reads(faces, verdict);
        if let Some(want) = row.at_every_eps(*slab, *pose) {
            assert_eq!(read, Some(want), "at every eps: {what}");
        }
        if default_eps {
            assert_eq!(
                read,
                row.at_the_default(*slab, *pose),
                "at the default eps: {what}"
            );
        }
    }
}

/// How far each loose pair stands apart, in metres ([`Slab::loose`]).
fn loose_distance() -> f64 {
    let tol = Tol::witness();
    (tol.k().powi(2) + LEAN.powi(2)).sqrt() * tol.eps()
}

/// What a pair asked alone shows of the bound that refuses it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shows {
    /// Its bracket holds a distance past the band: the low end is under the
    /// band's edge, the high end at the pair's true distance.
    Loose,
    /// It stopped on its cuts and shows no bracket.
    Spent,
}

/// What `verdict`, `pair`'s own, shows; `None` for anything else, a bracket
/// about the band's edge itself among them. The high end is a distance
/// found, so never under the true one: past half way from the band's edge
/// to [`loose_distance`], it is not a pair's at the edge.
fn shows(pair: [FaceKey; 2], verdict: &Embedding) -> Option<Shows> {
    let tol = Tol::witness();
    let edge = tol.k() * tol.eps();
    match verdict {
        Embedding::Refused(EngineRefusal::BandGap {
            a,
            b,
            separation: (low, high),
            near: Some(_),
            ..
        }) if names(*a, *b, pair) && *low < edge && *high > 0.5 * (edge + loose_distance()) => {
            Some(Shows::Loose)
        }
        Embedding::Refused(EngineRefusal::Budget {
            stop: CellBudget::RunCuts { .. },
            a,
            b,
        }) if names(*a, *b, pair) => Some(Shows::Spent),
        _ => None,
    }
}

/// **The loose pairs of each mirrored slab at the band's edge**, asked
/// alone: `(width, which pair, the pair, its verdict)`. Each is refused with
/// its bracket's high end at the distance it stands, past the band. The ones
/// that spend their cuts show no bracket and are pinned as that
/// ([`Row::spent`]): never counted as loose. **Red here with `Embedded` is
/// the bound tightened: re-pin it so.**
fn the_loose_pairs(got: &[(f64, usize, [FaceKey; 2], Embedding)], row: &Row) {
    let at_the_band = row.slabs.iter().filter(|s| s.1 == Height::AtTheBand);
    assert_eq!(
        got.len(),
        2 * at_the_band.count(),
        "two pairs of each slab at the band's edge"
    );
    let eps = Tol::witness().eps();
    for (width, which, pair, verdict) in got {
        let want = if row.spent.contains(&(eps, *width, *which)) {
            Shows::Spent
        } else {
            Shows::Loose
        };
        assert_eq!(
            shows(*pair, verdict),
            Some(want),
            "loose pair {which} of the slab {width} wide reads {verdict:?}"
        );
    }
}

/// Each slab in each of `$row`'s placements at `$t`, held; and the loose
/// pairs.
macro_rules! every_pose {
    ($t:ty, $c:expr, $row:expr) => {{
        let row: &Row = $row;
        let slabs = row.slabs.map(|slab| (slab, Slab::of(slab)));
        let mut got = Vec::new();
        let mut loose = Vec::new();
        for (slab, faces) in &slabs {
            for pose in row.poses(slab.1) {
                let body = placed!($t, $c, (slab.0, slab.1), pose)
                    .unwrap_or_else(|e| panic!("{slab:?} {pose:?} extrudes: {e:?}"));
                assert_eq!(links!(body), faces.links, "a face keeps its key");
                got.push(Reading {
                    faces,
                    slab: *slab,
                    pose,
                    verdict: asked!(body, body.faces().map(|(key, _)| key)),
                });
                if slab.1 == Height::AtTheBand && pose == Pose::Mirrored {
                    for (which, pair) in faces.loose.into_iter().enumerate() {
                        loose.push((slab.0, which, pair, asked!(body, pair)));
                    }
                }
            }
        }
        hold(&got, row);
        the_loose_pairs(&loose, row);
    }};
}

/// **A thin slab whose end faces are no wider than twice the band reads
/// them whole**, at `f64`: at every `ε` row a slab past the level is
/// embedded in every placement, one under it refuses at an edge with no rest
/// in every placement, and at the band's edge every verdict is one
/// [`may_read`] admits; at the default row every verdict is the measured
/// one. Red where a cell holding a convex
/// face whole is read by no presentation, where only a face no wider than
/// the band is read whole (the as-built slab `1.002·Kε` wide, its end a
/// hair wider): the lower guard of `present_plane`'s factor 2; where a
/// wall's far edge is read nearer the cap than it stands, or not at all; and
/// where an edge with no rest is read as clear.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose() {
    every_pose!(f64, |x: f64| x, &AT_F64);
}

/// The same at `Interval`.
#[test]
fn a_thin_slabs_end_faces_are_read_whole_in_every_pose_at_interval() {
    every_pose!(Interval, Interval::from_f64, &AT_INTERVAL);
}

/// **A slab at the band's edge extruded in the turned frame reads as the
/// one turned after it is finished**: the front wall and the top cap refuse
/// at the band's edge, and each loose pair refuses past it, though nothing
/// moved the body. So the loose bound follows the orientation, not the
/// motion. At `ε = 1e-12` the extrude door refuses this height, rounded
/// under the band.
#[test]
fn a_slab_extruded_turned_at_the_bands_edge_refuses_as_the_turned_one() {
    // Wide enough that the cap's short edges have a rest, so that the wall's
    // part is asked.
    let slab = SLABS_AT_F64[1];
    let faces = Slab::of(slab);
    let built = placed!(f64, |x: f64| x, (slab.0, slab.1), Pose::ExtrudedTurned);
    if Tol::witness().eps() == 1e-12 {
        assert!(
            matches!(built, Err(ExtrudeError::ExtrusionEscalated { .. })),
            "the height is refused in the band"
        );
        return;
    }
    let body = built.expect("it extrudes");
    assert_eq!(links!(body), faces.links, "a face keeps its key");
    let verdict = asked!(body, faces.front_and_top());
    assert_eq!(reads(&faces, &verdict), Some(Reads::BandGap), "{verdict:?}");
    assert_eq!(
        shows(faces.front_and_top(), &verdict),
        None,
        "a pair at the band's edge is not loose: {verdict:?}"
    );
    for pair in faces.loose {
        let verdict = asked!(body, pair);
        assert_eq!(shows(pair, &verdict), Some(Shows::Loose), "{verdict:?}");
    }
}

/// **The admission is the band's edge alone**: a refusal the slab may read
/// there is one it may not read past it, and no height admits a budget
/// spent or a refusal naming an end face.
#[test]
fn a_refusal_is_admitted_only_at_the_bands_edge() {
    let gap = |[a, b]: [FaceKey; 2]| {
        Embedding::Refused(EngineRefusal::BandGap {
            predicate: "self_intersection_gap",
            a,
            b,
            separation: (0.0, 1.0),
            near: None,
        })
    };
    let of = |row: &'static Row| row.slabs.map(|slab| (row, slab));
    for (row, slab) in of(&AT_F64).into_iter().chain(of(&AT_INTERVAL)) {
        let faces = Slab::of(slab);
        for pair in [faces.caps, faces.front_and_top()] {
            assert_eq!(
                may_read(&faces, row, slab, &gap(pair)),
                slab.1 == Height::AtTheBand,
                "{slab:?}, two faces h·Kε apart"
            );
            let spent = Embedding::Refused(EngineRefusal::Budget {
                stop: CellBudget::Pairs {
                    max_cell_pairs: MAX_CELL_PAIRS,
                },
                a: pair[0],
                b: pair[1],
            });
            assert!(!may_read(&faces, row, slab, &spent), "{slab:?}, a budget");
        }
        for pair in faces.loose {
            assert!(!may_read(&faces, row, slab, &gap(pair)), "{slab:?}, an end");
        }
    }
}
