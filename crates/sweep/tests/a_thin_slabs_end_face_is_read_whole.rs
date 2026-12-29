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
//! under the bar ([`BAR`]) refuses naming such an edge, wherever no part
//! refuses first, and one with both past it is embedded. A slab stands on
//! either side of it, and none at it, where the rounding would decide. At `Interval` the
//! rests stand down (`topo`'s `part_distance::RestAsk`), and a slab past
//! the band is embedded.
//!
//! Every slab is asked in five placements ([`Pose`]) at `f64` and at
//! `Interval`, and every one reaches the question. The lean is `0.9ε`. Every
//! slab past the band is a finished body. At the band's edge the long edges
//! of each long wall stand `Kε` apart, and where rounding leaves that under
//! the band, or its enclosure straddles it, the slab may refuse at its
//! finish, on those two walls or one of them and undecided
//! ([`Slab::may_refuse`]). At `f64` it finishes as built, so do its
//! turned and mirrored copies, and one refused elsewhere is not asked, no
//! door handing on its body. At `Interval` one that is moved once built is
//! asked all the same, through `ConstructionFacts::geometric_but_self_near`,
//! but at the least `ε`, and one extruded elsewhere refuses at the extrude
//! door.
//!
//! **What "turned" is, slab by slab** ([`Pose::ExtrudedTurned`],
//! [`Pose::Turned`]). Past the band at `f64` the slab is extruded in the
//! turned frame, at every `ε` row. The others are the finished as-built
//! slab turned, because a door refuses the turned extrusion at some row:
//! - at the band's edge, the extrude door: the height in the turned frame
//!   is the band to a rounding, which at `f64` lands under it at some `ε`
//!   (at `1e-12`, `9.999999999999998e-12`), and its enclosure straddles
//!   the band at `Interval` at every `ε`. Where the door does take it, at
//!   `f64`, its finish refuses it
//!   ([`a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish`]);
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
use std::sync::Arc;

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{ExtrudeError, Extrusion, extrude};
use topo::clearance::{Budgets, CellBudget, Embedding, EngineRefusal, StrangerPart, embedded};
use topo::validate::ConstructionFacts;
use topo::{
    AtRestBody, Body, FaceKey, Geometric, Isometry, LeafBody, NotFinished, Reflection,
    ValidationError, VertexKey,
};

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
/// level ([`BAR`]); one whose height is past the band and just under the
/// bar; and two past both, one of them just.
const SLABS_AT_F64: [Dims; 5] = [
    (1.002, Height::AtTheBand),
    (1.5, Height::AtTheBand),
    (1.5, Height::Past(1.09)),
    (1.2, Height::Past(1.105)),
    (1.5, Height::Past(1.2)),
];

/// How far an edge has to get from a face it leaves to have a rest, in `Kε`:
/// a head is within `Kε + ε`, and ends short of that by the room its rest is
/// shown clear with, a thirty-second of `ε` at the most as the reading
/// guesses it today.
const BAR: f64 = 1.1 - 0.1 / 32.0;

/// Each slab's lean along its length, in `ε`: past none of the extrude
/// door's bands in any placement.
const LEAN: f64 = 0.9;

/// How far a distance between two of a placed slab's faces may lie from the
/// closed form, in metres: some ulps of a coordinate a hundred units out.
const ROUNDING: f64 = 1e-13;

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
    /// Not at all: its finish refuses, and hands on no body
    /// to ask ([`Placed::Refused`]).
    Unfinished,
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
}

const AT_F64: Row = Row {
    slabs: SLABS_AT_F64,
    rests: true,
    at_the_band: [
        (Pose::AsBuilt, Reads::NoRest),
        (Pose::Turned, Reads::BandGap),
        (Pose::Far, Reads::Unfinished),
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
};

/// At `Interval` the enclosures straddle the band's edge in every
/// placement but as built, and a slab extruded away from the origin refuses
/// at the extrude door, which does not read its rims for creases.
const AT_INTERVAL: Row = Row {
    slabs: SLABS,
    rests: false,
    at_the_band: [
        (Pose::AsBuilt, Reads::Embedded),
        (Pose::Turned, Reads::BandGap),
        (Pose::Far, Reads::Unfinished),
        (Pose::OffGrid, Reads::Unfinished),
        (Pose::Mirrored, Reads::BandGap),
    ],
    past_it: [
        Pose::AsBuilt,
        Pose::Turned,
        Pose::Far,
        Pose::OffGrid,
        Pose::Mirrored,
    ],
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
        self.rests && width < BAR
    }

    /// Whether some edge of the slab has no rest.
    fn without_rest(&self, (width, height): Dims) -> bool {
        self.rests && width.min(height.in_bands()) < BAR
    }

    /// How the whole slab reads at `pose` where it is asked, if that is the
    /// same at every `ε` row.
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
        if slab.1 != Height::AtTheBand {
            return self.at_every_eps(slab, pose);
        }
        let measured = self.at_the_band.iter().find(|(at, _)| *at == pose)?.1;
        if self.cap_edges_without_rest(slab) && measured != Reads::Unfinished {
            return Some(Reads::NoRest);
        }
        Some(measured)
    }
}

/// A slab as its doors leave it.
enum Placed<T: topo::AtRestPolicy> {
    Finished(AtRestBody<T>),
    /// Its finish refuses, with these findings: the body, where the extrude
    /// door hands one on that its taker finishes (`Interval`) and it can be
    /// asked, and none where the door finishes it itself (`f64`).
    Refused(Option<Body<T>>, Vec<ValidationError>),
}

impl<T: topo::AtRestPolicy> Placed<T> {
    fn body(&self) -> Option<&Body<T>> {
        match self {
            Self::Finished(body) => Some(body),
            Self::Refused(body, _) => body.as_ref(),
        }
    }

    /// The finish's findings, none where it finished.
    fn found(&self) -> &[ValidationError] {
        match self {
            Self::Finished(_) => &[],
            Self::Refused(_, found) => found,
        }
    }
}

/// **A finish's findings, one or more, say each time that one of `faces`
/// stands undecided against itself**, or that an edge's faces are not read to
/// part ([`no_crease`]).
fn refused_on(faces: &[FaceKey], found: &[ValidationError]) -> bool {
    let of = |finding: &ValidationError| {
        matches!(
            finding,
            ValidationError::LoopSelfMeetingUndecided { face, .. } if faces.contains(face)
        ) || no_crease(finding)
    };
    !found.is_empty() && found.iter().all(of)
}

/// Whether a finding is that an edge's two faces are not read to part. At a
/// square edge they part by the shorter one's width, which is the band's edge
/// at the band's edge, on the side of it that the placement's rounding left.
fn no_crease(finding: &ValidationError) -> bool {
    matches!(
        finding,
        ValidationError::SliverDihedral { check, .. } if *check == topo::WedgeCheck::Dihedral
    )
}

/// **A slab in a placement**, at `$t`, an `f64` read into `$t` by `$c`.
/// `Err` is the extrude door's refusal, and a slab at the band's edge
/// extruded away from the origin may be [`Placed::Refused`]; any other
/// door's refusal panics.
macro_rules! placed {
    ($t:ty, $c:expr, ($f:expr, $height:expr), $pose:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let c = $c;
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let axis = UnitVec3::new(
            v3(1.0, 2.0, 3.0),
            geom_core::test_support::StandIn::Reading,
            band,
        )
        .expect("an axis");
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
        let through = Point3::new(c(0.1), c(-0.2), c(0.3));
        let mirror = Reflection::across(through, v3(1.0, 2.0, 3.0), tol).expect("a mirror");
        let motion = match pose {
            Pose::Turned => Some(Isometry::Proper(turn)),
            Pose::Mirrored => Some(Isometry::Improper(mirror)),
            Pose::AsBuilt | Pose::ExtrudedTurned | Pose::Far | Pose::OffGrid => None,
        };
        let refused = |body, found: NotFinished| -> Placed<$t> {
            assert_eq!(height, Height::AtTheBand, "{pose:?} finishes: {found:?}");
            Placed::Refused(body, found.as_slice().to_vec())
        };
        match extrude(&profile, Extrusion::Vector(along), tol) {
            Err(ExtrudeError::NotFinished { findings }) => Ok(refused(None, findings)),
            // The door reads its rims' creases before it finishes the body.
            Err(ExtrudeError::SliverRim { escalation, .. })
                if height == Height::AtTheBand
                    && escalation.rung() == geom_brep::WedgeRung::Wedge =>
            {
                Ok(Placed::Refused(None, Vec::new()))
            }
            Err(refusal) => Err(refusal),
            Ok(built) => Ok(match topo::take::<$t>(&Arc::new(built.body.clone()), tol) {
                Ok(body) => Placed::Finished(match motion {
                    Some(to) => body.moved_by(&to, tol).expect("a move keeps it finished"),
                    None => Arc::unwrap_or_clone(body),
                }),
                Err(findings) => {
                    let leaf = match motion {
                        Some(to) => LeafBody::moved_by(&built.body, &to, tol).expect("it moves"),
                        None => built.body,
                    };
                    // At the least `ε` a placed slab's enclosures are a five-hundredth
                    // of the band wide: how near a wall stands itself is not told.
                    let told = pose == Pose::AsBuilt || tol.eps() > test_utils::least_eps();
                    refused(told.then(|| LeafBody::into_body(leaf)), findings)
                }
            }),
        }
    }};
}

/// The question asked of `$faces` of a placed slab, at the doors' budget.
macro_rules! asked {
    ($body:expr, $faces:expr) => {{
        let band = Band::linear(Tol::witness()).expect("the witness band");
        let budgets = Budgets {
            max_cell_pairs: MAX_CELL_PAIRS,
            ..Budgets::MIN_SEPARATION
        };
        let ask = |of: &Geometric<'_, _>| {
            embedded(of, $faces.into_iter().collect(), band, budgets).verdict
        };
        match &$body {
            Placed::Finished(body) => Some(ask(&body.geometric())),
            Placed::Refused(body, _) => body.as_ref().map(|body| {
                let of = ConstructionFacts::geometric_but_self_near(body, Tol::witness());
                let (of, _) = of.expect("tier 3 passes it but where a wall is near itself");
                ask(&of)
            }),
        }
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
    /// The two long walls, whose long edges stand the slab's height apart.
    walls: [FaceKey; 2],
    /// `h·Kε`: how far the caps stand apart, and the front wall's far edge
    /// from the top cap.
    apart: f64,
    /// **The two pairs parted by their slant alone**: a cap and the end
    /// wall whose far edge has its feet outside it. The lean puts them
    /// `0.9ε` out, so the edge stands `√(K² + 0.81)·ε` from the cap, 0.4%
    /// past the band, where its height over the cap's plane is the band to
    /// rounding. The feet are too near the trim to be placed off the cap, so
    /// the cells part the pair, reading the edge as it runs: a turned edge's
    /// box is as thick as it is long. That distance is under the bar
    /// ([`BAR`]) at every width, and it is the farthest the end wall stands
    /// from the cap: where rests are asked, an edge of the wall has none.
    slant: [[FaceKey; 2]; 2],
    links: Links,
}

impl Slab {
    fn of(slab: (f64, Height)) -> Self {
        let body = placed!(f64, |x: f64| x, (slab.0, slab.1), Pose::AsBuilt).expect("it extrudes");
        let body = body.body().expect("as built it has a body");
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
        let walls = [front, all(&|p| p.y > 0.5 * edge)];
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
        let slant = caps.map(|cap| {
            let mut out = ends.into_iter().filter(|&end| feet_outside(cap, end));
            let end = out.next().expect("an end wall leans out past each cap");
            assert!(out.next().is_none(), "and one alone");
            [cap, end]
        });
        Self {
            caps,
            front,
            walls,
            apart: slab.1.in_bands() * edge,
            slant,
            links,
        }
    }

    /// The faces a slab at the band's edge may refuse its finish on: the
    /// long walls. A hundred units out at the least `ε`, where a position's
    /// rounding is a thousandth of the band, the caps too, `1.002·Kε` wide.
    fn may_refuse(&self, pose: Pose) -> Vec<FaceKey> {
        let coarse = pose == Pose::Far && Tol::witness().eps() == test_utils::least_eps();
        let caps = self.caps.into_iter().filter(|_| coarse);
        self.walls.into_iter().chain(caps).collect()
    }

    /// Every face.
    fn all(&self) -> BTreeSet<FaceKey> {
        self.links.values().flatten().copied().collect()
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

/// How the verdict reads, where it is one a whole slab is measured at. A
/// bracket is one where both its ends are the closed-form distance
/// ([`Slab::apart`]), to [`ROUNDING`]; any other reads as nothing.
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
        Embedding::Refused(
            EngineRefusal::BandGap {
                a,
                b,
                near: Some(_),
                separation: (low, high),
                ..
            }
            | EngineRefusal::BracketBudget {
                a,
                b,
                near: Some(_),
                separation: (low, high),
                ..
            },
        ) if [low, high]
            .iter()
            .all(|end| (*end - slab.apart).abs() <= ROUNDING) =>
        {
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
/// such an edge where none has. The walk's budget spent is no such reading,
/// and off the edge no distance is.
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
    /// `None` where it is not asked ([`Reads::Unfinished`]).
    verdict: Option<Embedding>,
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
        let at_the_band = slab.1 == Height::AtTheBand;
        let read = match verdict {
            None => {
                // At the least `ε` the finish may refuse a slab moved by a
                // generic motion too, and as built it never does.
                let may = match pose {
                    Pose::AsBuilt => false,
                    Pose::Turned | Pose::Mirrored => {
                        Tol::witness().eps() == test_utils::least_eps()
                    }
                    _ => true,
                };
                assert!(at_the_band && may, "its finish refuses {what}");
                Some(Reads::Unfinished)
            }
            Some(verdict) => {
                assert!(
                    may_read(faces, row, *slab, verdict),
                    "it may not read {what}"
                );
                let read = reads(faces, verdict);
                if let Some(want) = row.at_every_eps(*slab, *pose) {
                    assert_eq!(read, Some(want), "at every eps: {what}");
                }
                read
            }
        };
        if default_eps {
            assert_eq!(
                read,
                row.at_the_default(*slab, *pose),
                "at the default eps: {what}"
            );
        }
    }
}

/// Whether a slant pair asked alone reads as it stands ([`Slab::slant`]):
/// embedded, or, where rests are asked, refused at an edge with none.
fn slant_holds(pair: [FaceKey; 2], verdict: &Embedding, rests: bool) -> bool {
    match verdict {
        Embedding::Embedded => !rests,
        Embedding::Refused(EngineRefusal::Sliver {
            a,
            b,
            near: Some(near),
            ..
        }) => rests && names(*a, *b, pair) && matches!(near.stranger, StrangerPart::WholeEdge(_)),
        _ => false,
    }
}

/// One slant pair of a slab this wide, in this pose, with its verdict where
/// it is asked.
type SlantReading = (f64, Pose, [FaceKey; 2], Option<Embedding>);

/// **The slant pairs of each slab at the band's edge, moved in a generic
/// pose ([`Pose::Turned`], [`Pose::Mirrored`]) and asked alone, are
/// embedded where no rest is asked, and refuse at an edge with no rest where
/// one is** ([`slant_holds`]). Red at both scalars where a straight edge is
/// read as its box: the pair then stalls with its low end at the edge's
/// height, or spends its cuts, and its refusal is of the bracket and not of
/// an edge with no rest.
///
/// At the least `ε` a slab whose finish refuses is not asked.
fn the_slant_pairs(got: &[SlantReading], row: &Row) {
    let at_the_band = row.slabs.iter().filter(|s| s.1 == Height::AtTheBand);
    assert_eq!(
        got.len(),
        4 * at_the_band.count(),
        "two pairs of each slab at the band's edge, in two poses"
    );
    let unasked = Tol::witness().eps() == test_utils::least_eps();
    for (width, pose, pair, verdict) in got {
        assert!(
            verdict
                .as_ref()
                .map_or(unasked, |v| slant_holds(*pair, v, row.rests)),
            "slant pair {pair:?} of the slab {width} wide, {pose:?}, reads {verdict:?}"
        );
    }
}

/// Each slab in each of `$row`'s placements at `$t`, held; and the slant
/// pairs.
macro_rules! every_pose {
    ($t:ty, $c:expr, $row:expr) => {{
        let row: &Row = $row;
        let slabs = row.slabs.map(|slab| (slab, Slab::of(slab)));
        let mut got = Vec::new();
        let mut slant = Vec::new();
        for (slab, faces) in &slabs {
            for pose in row.poses(slab.1) {
                let body = placed!($t, $c, (slab.0, slab.1), pose)
                    .unwrap_or_else(|e| panic!("{slab:?} {pose:?} extrudes: {e:?}"));
                if let Some(body) = body.body() {
                    assert_eq!(links!(body), faces.links, "a face keeps its key");
                }
                let found = body.found();
                assert!(
                    found.is_empty() || refused_on(&faces.may_refuse(pose), found),
                    "{slab:?} {pose:?} finishes, or refuses on its long walls: {found:?}"
                );
                got.push(Reading {
                    faces,
                    slab: *slab,
                    pose,
                    verdict: asked!(body, faces.all()),
                });
                if slab.1 == Height::AtTheBand && [Pose::Turned, Pose::Mirrored].contains(&pose) {
                    for pair in faces.slant {
                        slant.push((slab.0, pose, pair, asked!(body, pair)));
                    }
                }
            }
        }
        hold(&got, row);
        the_slant_pairs(&slant, row);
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

/// **A slab at the band's edge extruded in the turned frame refuses at the
/// door's finish**, a long wall undecided against itself: its long edges
/// stand the band's edge apart, which the turned frame's rounding leaves
/// under it. The height is `Kε` turned, so the digits of `ε` alone
/// say on which side of the band it rounds: where it rounds under, the
/// extrude door refuses it first, and the row holds that refusal to a
/// rounding of the band.
#[test]
fn a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish() {
    // Pinned red since BOXFINISH's PR 11827: at 1e-6 the slab extrudes and its
    // finish finds no refusal on its walls
    // (`work/boxfinish/a-slab-turned-at-the-bands-edge-finds-no-refusal-at-its-finish-since-pr-11827.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[1e-6],
        "a slab extruded turned at the bands edge refuses at its finish",
        &["[]"],
        a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish_row,
    );
}

/// The row [`a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish`] runs, under its pin.
fn a_slab_extruded_turned_at_the_bands_edge_refuses_at_its_finish_row() {
    let slab = SLABS[0];
    let faces = Slab::of(slab);
    let built = placed!(f64, |x: f64| x, (slab.0, slab.1), Pose::ExtrudedTurned);
    let built = match built {
        Ok(built) => built,
        Err(ExtrudeError::ExtrusionEscalated { source }) => {
            let edge = Tol::witness().k() * Tol::witness().eps();
            let height = source.margin.diagnostic_f64_for_error_text().value();
            let height = height.expect("an f64 height is a point");
            assert!(
                height < edge && edge - height <= 4.0 * f64::EPSILON * edge,
                "the door refuses a height only a rounding under the band's edge {edge:e}: {height:e}"
            );
            return;
        }
        Err(e) => panic!("it extrudes, or its height rounds under the band: {e:?}"),
    };
    let found = built.found();
    assert!(refused_on(&faces.walls, found), "{found:?}");
}

/// **The admission is the band's edge alone**: a refusal the slab may read
/// there is one it may not read past it, and no height admits a budget
/// spent or a refusal naming an end face.
#[test]
fn a_refusal_is_admitted_only_at_the_bands_edge() {
    let gap = |[a, b]: [FaceKey; 2]| {
        Embedding::Refused(EngineRefusal::BandGap {
            predicate: topo::ClearanceRead::SelfGap.erased(),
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
        for pair in faces.slant {
            assert!(!may_read(&faces, row, slab, &gap(pair)), "{slab:?}, an end");
        }
    }
}
