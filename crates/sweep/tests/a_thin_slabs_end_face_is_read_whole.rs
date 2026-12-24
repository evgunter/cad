//! **A thin slab's end face is read whole.** The body pin of
//! `present_plane`'s whole-face reading: the tight rim's slab
//! (`review_fillet_h6_r1_probes`), the rectangle `2 × f·Kε` extruded by
//! `(0.9ε, 0, h·Kε)`. Its two end faces are `f·Kε × h·Kε` parallelograms.
//! Every cell walked about one holds all four of its edges at every
//! depth (no edge is cleared from its reach past the band), so no
//! presentation of one, two or three edges reads it, and the embedding
//! question then halves it against a neighbour until the pair budget runs
//! out. Read whole, the slab is embedded wherever its caps stand past the
//! band.
//!
//! Every slab is asked in five placements ([`Pose`]) at `f64` and at
//! `Interval`, and every one reaches the question: the lean is `0.9ε`,
//! under the extrude door's obliquity band whatever the rounding. Every
//! slab past the band is a finished body. At the band's edge the long edges
//! of each long wall stand `Kε` apart, and where rounding leaves that under
//! the band, or its enclosure straddles it, the slab may refuse at its
//! finish, on those two walls or one of them and undecided
//! ([`Slab::may_refuse`]). At `f64` it finishes as built, so do its
//! turned and mirrored copies, and one refused elsewhere is not asked, no
//! door handing on its body. At `Interval` it is asked all the same,
//! through `ConstructionFacts::geometric_but_self_near`, but where it is
//! placed at the least `ε`.
//!
//! **A slab at the band's edge is placed after it is built.** The extrude
//! door reads each cap rim's crease by how far the cap and the wall part,
//! which here is the wall's height, `Kε`. Extruded anywhere but as built,
//! the height rounds to either side of the band's edge, and the door
//! refuses it. As built it is taller than `Kε` by a length
//! ([`Row::edge`]) past what the reading loses: `2⁻²⁸` of itself at
//! `ε = 1e-9` at `f64`, past the rounding of a point `0.1` out, and at
//! `Interval` twice that, past the enclosure's width.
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
//! **At the band's edge (`h = 1`)** the caps stand `Kε` apart, and
//! so does a long wall's far edge from a cap: it runs at height `Kε` over
//! `x` in `[0.9ε, 2 + 0.9ε]`, with its feet for `x ≤ 2` on the cap's own
//! edge. A distance decided at the band is read clear (`sign_within`'s
//! `>=`), so the as-built slab, no lower than the band, is embedded. A
//! placement whose rounding leaves that distance under the band, or
//! undecided, refuses the pair, and rightly ([`may_read`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{ExtrudeError, Extrusion, extrude};
use topo::clearance::{Budgets, CellBudget, Embedding, EngineRefusal, embedded};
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
    /// The height in `Kε`, the band's edge at `edge`.
    fn in_bands(self, edge: f64) -> f64 {
        match self {
            Self::AtTheBand => edge,
            Self::Past(h) => h,
        }
    }
}

/// The slabs: the end face's width in `Kε`, and the height. The witness's
/// three widths at the band's edge, and two slabs past it.
const SLABS: [(f64, Height); 5] = [
    (1.002, Height::AtTheBand),
    (1.1, Height::AtTheBand),
    (1.5, Height::AtTheBand),
    (1.002, Height::Past(1.01)),
    (1.5, Height::Past(1.1)),
];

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
    /// The finished as-built slab, moved a hundred units out.
    MovedFar,
    /// Extruded at non-dyadic coordinates.
    OffGrid,
    /// The finished as-built slab, moved to non-dyadic coordinates.
    MovedOffGrid,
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
    /// Not at all: its finish refuses, and hands on no body
    /// to ask ([`Placed::Refused`]).
    Unfinished,
}

/// What one scalar's row asks and reads.
struct Row {
    /// How far past the band's edge a slab at it is built, of itself, at
    /// `ε = 1e-9` ([`Self::edge`]).
    past: f64,
    /// A slab at the band's edge: its placements, each with its verdict at
    /// the default `ε`, as measured. A refusal stands at `Kε` itself, on
    /// the side of it the rounding left it: at `f64`, `6.3e-7·Kε` inside a
    /// hundred units out, within `1e-8·Kε` of it turned or mirrored.
    at_the_band: [(Pose, Reads); 5],
    /// A slab past the band: its placements. Each is embedded.
    past_it: [Pose; 5],
}

/// What the band's own rounding takes off a height at its edge, of itself.
const ROUNDED: f64 = 1.0 / (1_u64 << 39) as f64;

const AT_F64: Row = Row {
    past: 1.0 / (1_u64 << 28) as f64,
    at_the_band: [
        (Pose::AsBuilt, Reads::Embedded),
        (Pose::Turned, Reads::BandGap),
        (Pose::MovedFar, Reads::Sliver),
        (Pose::MovedOffGrid, Reads::Embedded),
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
/// placement but as built.
const AT_INTERVAL: Row = Row {
    past: 1.0 / (1_u64 << 27) as f64,
    at_the_band: [
        (Pose::AsBuilt, Reads::Embedded),
        (Pose::Turned, Reads::BandGap),
        (Pose::MovedFar, Reads::BandGap),
        (Pose::MovedOffGrid, Reads::BandGap),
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
    /// The height of a slab at the band's edge, in `Kε`: one length past it
    /// at every `ε`, so a turned slab's rounding still holds the
    /// edge, and no less than [`ROUNDED`].
    fn edge(&self) -> f64 {
        1.0 + (self.past * (1e-9 / Tol::witness().eps())).max(ROUNDED)
    }

    /// The placements a slab of `height` is asked in.
    fn poses(&self, height: Height) -> [Pose; 5] {
        match height {
            Height::AtTheBand => self.at_the_band.map(|(pose, _)| pose),
            Height::Past(_) => self.past_it,
        }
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
/// stands undecided against itself.**
fn refused_on(faces: &[FaceKey], found: &[ValidationError]) -> bool {
    let of = |finding: &ValidationError| {
        matches!(
            finding,
            ValidationError::LoopSelfMeetingUndecided { face, .. } if faces.contains(face)
        )
    };
    !found.is_empty() && found.iter().all(of)
}

/// **A slab in a placement**, at `$t`, an `f64` read into `$t` by `$c`.
/// `Err` is the extrude door's refusal, and a slab at the band's edge
/// extruded away from the origin may be [`Placed::Refused`]; any other
/// door's refusal panics.
macro_rules! placed {
    ($t:ty, $c:expr, ($f:expr, $height:expr, $edge:expr), $pose:expr) => {{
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
        let far = shift(v3(100.0, -100.0, 100.0));
        let off_grid = shift(v3(1.0 / 3.0, 0.13, -0.7));
        let pose: Pose = $pose;
        let frame = match pose {
            Pose::AsBuilt | Pose::Turned | Pose::MovedFar | Pose::MovedOffGrid | Pose::Mirrored => {
                RigidMotion::identity()
            }
            Pose::ExtrudedTurned => turn,
            Pose::Far => far,
            Pose::OffGrid => off_grid,
        };
        let edge = tol.k() * tol.eps();
        let height: Height = $height;
        let (w, h) = ($f * edge, height.in_bands($edge) * edge);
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
            Pose::MovedFar => Some(Isometry::Proper(far)),
            Pose::MovedOffGrid => Some(Isometry::Proper(off_grid)),
            Pose::Mirrored => Some(Isometry::Improper(mirror)),
            Pose::AsBuilt | Pose::ExtrudedTurned | Pose::Far | Pose::OffGrid => None,
        };
        let refused = |body, found: NotFinished| -> Placed<$t> {
            assert_eq!(height, Height::AtTheBand, "{pose:?} finishes: {found:?}");
            Placed::Refused(body, found.as_slice().to_vec())
        };
        match extrude(&profile, Extrusion::Vector(along), tol) {
            Err(ExtrudeError::NotFinished { findings }) => Ok(refused(None, findings)),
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
    /// box is as thick as it is long.
    slant: [[FaceKey; 2]; 2],
    links: Links,
}

impl Slab {
    fn of(slab: (f64, Height)) -> Self {
        let body = placed!(
            f64,
            |x: f64| x,
            (slab.0, slab.1, AT_F64.edge()),
            Pose::AsBuilt
        )
        .expect("it extrudes");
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
            apart: slab.1.in_bands(AT_F64.edge()) * edge,
            slant,
            links,
        }
    }

    /// The faces a slab at the band's edge may refuse its finish on: the
    /// long walls. A hundred units out at the least `ε`, where a position's
    /// rounding is a thousandth of the band, the caps too, `1.002·Kε` wide.
    fn may_refuse(&self, pose: Pose) -> Vec<FaceKey> {
        let coarse = matches!(pose, Pose::Far | Pose::MovedFar)
            && Tol::witness().eps() == test_utils::least_eps();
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
        Embedding::Refused(EngineRefusal::Sliver { a, b, near, .. }) if near.is_some() => {
            (*a, *b, Reads::Sliver)
        }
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
/// cap. The walk's budget spent is no such reading, and off the edge nothing is.
fn may_read(slab: &Slab, height: Height, verdict: &Embedding) -> bool {
    match verdict {
        Embedding::Embedded => true,
        Embedding::Crosses(_) => false,
        Embedding::Refused(
            EngineRefusal::Sliver { a, b, .. }
            | EngineRefusal::BandGap { a, b, .. }
            | EngineRefusal::BracketBudget { a, b, .. },
        ) => {
            height == Height::AtTheBand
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
    assert_eq!(got.len(), 5 * SLABS.len(), "each slab in each placement");
    let default_eps = Tol::witness().eps() == geom_core::tolerance::DEFAULT_EPS;
    for Reading {
        faces,
        slab,
        pose,
        verdict,
    } in got
    {
        let what = format!("{slab:?} {pose:?}: {verdict:?}");
        let read = match verdict {
            None => Some(Reads::Unfinished),
            Some(verdict) => {
                assert!(may_read(faces, slab.1, verdict), "it may not read {what}");
                reads(faces, verdict)
            }
        };
        if *pose == Pose::AsBuilt {
            assert_eq!(read, Some(Reads::Embedded), "as built it is whole: {what}");
        }
        if slab.1 == Height::AtTheBand {
            // Turned generically, a bracket a few ulps wide holds the band's
            // edge at every `ε`, and the reading that brackets it is the
            // part's: the walk alone reads the caps, or nothing. At
            // the least `ε` its finish may refuse it unasked.
            if [Pose::Turned, Pose::Mirrored].contains(pose) {
                assert!(
                    read == Some(Reads::BandGap)
                        || (Tol::witness().eps() == test_utils::least_eps()
                            && read == Some(Reads::Unfinished)),
                    "the part is asked: {what}"
                );
            }
            if default_eps {
                let measured = row.at_the_band.iter().find(|(at, _)| at == pose);
                assert_eq!(read, measured.map(|m| m.1), "at the default eps: {what}");
            }
        }
    }
}

/// **The slant pairs of each slab at the band's edge, moved in a generic
/// pose ([`Pose::Turned`], [`Pose::Mirrored`]) and asked alone, are
/// embedded** ([`Slab::slant`]): `(width, pose, which pair, its verdict)`.
/// Red where a straight edge is read as its box: the pair then stalls with
/// its low end at the edge's height, or spends its cuts.
///
/// At the least `ε` a slab whose finish refuses is not asked.
fn the_slant_pairs(got: &[(f64, Pose, usize, Option<Embedding>)]) {
    assert_eq!(
        got.len(),
        12,
        "two pairs of each slab at the band's edge, in two poses"
    );
    for (width, pose, which, verdict) in got {
        let unasked = Tol::witness().eps() == test_utils::least_eps();
        assert!(
            matches!(verdict, Some(Embedding::Embedded)) || (unasked && verdict.is_none()),
            "slant pair {which} of the slab {width} wide, {pose:?}, reads {verdict:?}"
        );
    }
}

/// Each slab in each of `$row`'s placements at `$t`, held; and the slant
/// pairs.
macro_rules! every_pose {
    ($t:ty, $c:expr, $row:expr) => {{
        let row: &Row = $row;
        let slabs = SLABS.map(|slab| (slab, Slab::of(slab)));
        let mut got = Vec::new();
        let mut slant = Vec::new();
        for (slab, faces) in &slabs {
            for pose in row.poses(slab.1) {
                let body = placed!($t, $c, (slab.0, slab.1, row.edge()), pose)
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
                    for (which, pair) in faces.slant.into_iter().enumerate() {
                        slant.push((slab.0, pose, which, asked!(body, pair)));
                    }
                }
            }
        }
        hold(&got, row);
        the_slant_pairs(&slant);
    }};
}

/// **A thin slab whose end faces are no wider than twice the band reads
/// them whole**, at `f64`: at every `ε` row the as-built slab is embedded
/// and every other verdict is one [`may_read`] admits; at the default row
/// every verdict is the measured one. Red where a cell holding a convex
/// face whole is read by no presentation, where only a face no wider than
/// the band is read whole (the as-built slab `1.002·Kε` wide, its end a
/// hair wider): the lower guard of `present_plane`'s factor 2; and where a
/// wall's far edge is read nearer the cap than it stands, or not at all.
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
    let slab = SLABS[0];
    let faces = Slab::of(slab);
    let built = placed!(f64, |x: f64| x, (slab.0, slab.1, 1.0), Pose::ExtrudedTurned);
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
    for slab in SLABS {
        let faces = Slab::of(slab);
        for pair in [faces.caps, faces.front_and_top()] {
            assert_eq!(
                may_read(&faces, slab.1, &gap(pair)),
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
            assert!(!may_read(&faces, slab.1, &spent), "{slab:?}, a budget");
        }
        for pair in faces.slant {
            assert!(!may_read(&faces, slab.1, &gap(pair)), "{slab:?}, an end");
        }
    }
}
