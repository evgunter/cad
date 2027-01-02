//! **A blend over `p ⊔ q` is what `blend(p) ⊔ blend(q)` is** (DESIGN
//! `[topology.records]`, `[topology.tiers]`), scene by scene: the same body,
//! the same records at the same places, and the same findings, though the one
//! carries the records of `p ⊔ q` through the blend and the other reads every
//! touch afresh.
//!
//! A chamfer's two sides are the same whole, at f64, and the blend's answer at
//! Interval is its answer at f64. Of a round's, the assembly's own census reads
//! no touch of a cell on a round face yet, and says each undecided, where the
//! blend's carry places it by the record it had. Nor does the assembly find
//! every overlap with a fill round a curved foot. So a round is held to the
//! body, to every overlap that the assembly says, and to leaving no more pairs
//! unread than the assembly does. Where the two pieces overlap the assembly's finding
//! of that answers for every touch beside it, and the blend, which finds the
//! overlap elsewhere, still says each that it does not read
//! (`work/bypiece/a-blend-says-each-unread-touch-beside-an-overlap-it-found.md`).
//!
//! Two solids that a request makes overlap in two places are one finding to a
//! blend and two to an assembly, so no scene has that.
//!
//! Every scene also says what is right of it: how many overlaps, what the blend
//! may leave undecided that the assembly reads, and the kinds of the records. Each row reads all its scenes before it fails.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::block;
use crate::fixture::{self, insert};
use crate::ops_over_an_overlapping_assemble::{
    blended, boolean, framed, piece_on, refusal, rod_on, stand,
};
use editor_core::{
    Bodies, BodyRead, Evaluation, Node, ProfileDoc, RecipeNodeId, StableName, names::EntityKey,
    names::Entry,
};
use geom_core::{Interval, Point3, Tol};
use topo::Cell;

type V3 = [f64; 3];

/// A piece of a scene.
#[derive(Clone)]
enum Piece {
    /// A prism over a ring, between two heights.
    Prism(Vec<(f64, f64)>, (f64, f64)),
    /// A rod: its axis, radius and heights.
    Rod((f64, f64), f64, (f64, f64)),
    /// Two united.
    Both(Box<Piece>, Box<Piece>),
    /// The first less the second.
    Less(Box<Piece>, Box<Piece>),
}

/// What to blend: an edge by its ends, or the rim round an axis, at a height,
/// of a radius.
#[derive(Clone, Copy)]
enum Pick {
    Edge(V3, V3),
    Rim((f64, f64), f64, f64),
}

/// Some pieces, what to blend of them at which size, how many overlaps that
/// makes, and the kinds of the records it leaves: `FF` for a rest of two faces,
/// `EV` for a corner on an edge.
struct Scene {
    what: &'static str,
    pieces: Vec<Piece>,
    blend: (Vec<Pick>, f64),
    overlaps: usize,
    left: &'static [&'static str],
    /// The records that a round leaves, where they are others than a chamfer's,
    /// and how many touches it says are unread: those on the round, which the
    /// census does not read yet.
    by_a_round: Option<(&'static [&'static str], usize)>,
    /// Whether the assembly leaves a touch of the pieces unread as they are,
    /// round as each is, so that a chamfer too is held as a round is.
    round_already: bool,
    /// Whether only the blend is asked, at f64: where the pieces overlap beside
    /// a round, the assembly takes half a minute to say where, and Interval as
    /// long again.
    blend_alone: bool,
    /// How many pieces the blend says it could not read its material against,
    /// which the assembly reads.
    undecided: usize,
}

/// What a body is and what is said of it.
#[derive(Clone, PartialEq, Debug)]
struct Said {
    solids: usize,
    volume: String,
    records: Vec<String>,
    overlaps: usize,
    /// Pieces that added material was not read against.
    added: usize,
    /// Touches that were not read, or read and not recorded.
    unread: usize,
}

fn made(doc: ProfileDoc, on: RecipeNodeId, piece: &Piece) -> (ProfileDoc, RecipeNodeId) {
    match piece {
        Piece::Prism(ring, z) => piece_on(doc, on, vec![ring.clone()], *z),
        Piece::Rod(at, r, z) => rod_on(doc, on, *at, *r, *z),
        Piece::Both(a, b) | Piece::Less(a, b) => {
            let op = if matches!(piece, Piece::Both(..)) {
                '∪'
            } else {
                '−'
            };
            let (doc, a) = made(doc, on, a);
            let (doc, b) = made(doc, on, b);
            boolean(doc, op, a.into(), b)
        }
    }
}

/// The names of `node`'s edges that `of` picks.
fn picked(doc: &ProfileDoc, node: RecipeNodeId, of: &[Pick]) -> Vec<StableName> {
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let same = |a: V3, b: V3| (0..3).all(|k| near(a[k], b[k]));
    let holds = |pick: &Pick, a: V3, b: V3| match *pick {
        Pick::Edge(p, q) => (same(a, p) && same(b, q)) || (same(a, q) && same(b, p)),
        Pick::Rim(c, z, r) => {
            let on = |p: V3| near(p[2], z) && near((p[0] - c.0).hypot(p[1] - c.1), r);
            on(a) && on(b)
        }
    };
    let ev = crate::blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node, 0));
    let point = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x, p.y, p.z]
    };
    let table = fixture::table(&ev, node);
    let named = table.iter().filter_map(|(name, entry)| match entry {
        Entry::Unique(row) => match row.key {
            EntityKey::Edge(e) => Some((name, e)),
            _ => None,
        },
        Entry::Tied(_) => None,
    });
    let of_it = named.filter(|&(_, e)| {
        let (a, b) = body.edge_vertices(e).unwrap();
        of.iter().any(|pick| holds(pick, point(a), point(b)))
    });
    of_it.map(|(name, _)| name.clone()).collect()
}

/// `node` as it evaluated, or its refusal. `at` is a point as three numbers.
fn said<T>(
    doc: &ProfileDoc,
    ev: &Evaluation<T>,
    node: RecipeNodeId,
    at: &dyn Fn(&Point3<T>) -> V3,
    volume: &dyn Fn(&topo::AtRestBody<T>) -> String,
) -> Result<Said, String>
where
    T: topo::CertifiedPolicy<Finished = topo::AtRestBody<T>>
        + editor_core::checks::at_rest::LocalizeLane
        + geom_core::CertifiedBounds,
{
    if let Some(why) = refusal(ev, node) {
        return Err(why);
    }
    if ev.value(node).is_none() {
        return Err("a piece of it refused".to_owned());
    }
    let value = framed(ev, node, 0);
    let body = value.body();
    let corner = |v| at(body.get_point(body.get_vertex(v).unwrap().point).unwrap());
    let place = |cell: Cell| {
        let (kind, corners) = match cell {
            Cell::Vertex(v) => ('V', vec![corner(v)]),
            Cell::Edge(e) => {
                let (a, b) = body.edge_vertices(e).unwrap();
                ('E', vec![corner(a), corner(b)])
            }
            Cell::Face(f) => {
                let loops = body.face(f).unwrap();
                let loops = loops.loops().filter_map(|(_, l, _)| match l.boundary {
                    topo::LoopBoundary::Cycle { first } => body.loop_cycle(first),
                    topo::LoopBoundary::Empty { .. } => None,
                });
                let start = |he| corner(body.get_half_edge(he).unwrap().start);
                ('F', loops.flatten().map(start).collect())
            }
        };
        let of = f64::from(u32::try_from(corners.len()).unwrap());
        let mean = |k| corners.iter().map(|p: &V3| p[k]).sum::<f64>() / of;
        // Rounded as an integer, so that no zero has a sign.
        let [x, y, z] = [0, 1, 2].map(|k| (mean(k) * 1e6).round() as i64);
        format!("{kind}({x},{y},{z})")
    };
    let finished = value.holding().finished(Tol::witness());
    let finished = finished.map_err(|e| format!("unfinished: {e:?}"))?;
    let rows = topo::FinishedBody::records(&*finished).rows();
    let pair = |row: &topo::Cited<topo::Contact>| {
        let mut pair = row.record.cells().map(place);
        pair.sort_unstable();
        pair.join(" ")
    };
    let mut records: Vec<String> = rows.iter().map(pair).collect();
    records.sort_unstable();
    let mut out = Said {
        solids: body.solids().count(),
        volume: volume(&finished),
        records,
        overlaps: 0,
        added: 0,
        unread: 0,
    };
    let own = editor_core::FindingSubject::Census {
        read: doc.output(node, 0).expect("the node's output"),
    };
    let checks = fixture::at_rest(doc, ev).unwrap_or_else(|e| panic!("the checks run: {e}"));
    for check in checks.iter().filter(|check| check.subject == own) {
        match &check.evidence {
            editor_core::CheckEvidence::Interference { .. } => out.overlaps += 1,
            editor_core::CheckEvidence::AtRest {
                evidence: editor_core::AtRestEvidence::AddedUndecided { .. },
            } => out.added += 1,
            _ => out.unread += 1,
        }
    }
    Ok(out)
}

fn at_f64(doc: &ProfileDoc, node: RecipeNodeId) -> Result<Said, String> {
    let volume = |body: &topo::AtRestBody<f64>| {
        let volume = topo::test_support::pinned_volume("the blend", body, Tol::witness()).volume;
        format!("{volume:.9}")
    };
    said(
        doc,
        &crate::blocks::run(doc),
        node,
        &|p| [p.x, p.y, p.z],
        &volume,
    )
}

fn at_interval(doc: &ProfileDoc, node: RecipeNodeId) -> Result<Said, String> {
    use geom_core::test_support::RawEnds as _;
    let mid = |x: Interval| f64::midpoint(x.lo(), x.hi());
    said(
        doc,
        &crate::corpus::eval::<Interval>(doc),
        node,
        &|p| [mid(p.x), mid(p.y), mid(p.z)],
        &|_| String::new(),
    )
}

impl Scene {
    /// Pieces in a document, and the assembly of `of` them.
    fn assembled(doc: ProfileDoc, of: &[RecipeNodeId]) -> (ProfileDoc, RecipeNodeId) {
        let members = of.iter().map(|&piece| BodyRead::plain(piece)).collect();
        insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(members),
            },
        )
    }

    /// What is wrong of the scene, by a round or by a chamfer.
    fn wrong(&self, round: bool) -> Vec<String> {
        // A block off to the side, whose space every piece is in.
        let doc = ProfileDoc::empty_derived("each-pieces-blend", Tol::witness());
        let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
        let (mut doc, datum) = stand(doc, datum);
        let mut pieces = Vec::new();
        for piece in &self.pieces {
            let (more, node) = made(doc, datum, piece);
            doc = more;
            pieces.push(node);
        }
        let (edges, size) = &self.blend;
        let (whole, asm) = Self::assembled(doc.clone(), &pieces);
        let names = picked(&whole, asm, edges);
        assert!(names.len() >= edges.len(), "{}: each pick names", self.what);
        let (whole, f) = blended(whole, asm, names, *size, round);
        for piece in &mut pieces {
            let names = picked(&doc, *piece, edges);
            if !names.is_empty() {
                (doc, *piece) = blended(doc, *piece, names, *size, round);
            }
        }
        let (apart, direct) = Self::assembled(doc, &pieces);

        let verb = if round { "round" } else { "chamfer" };
        let mut wrong = Vec::new();
        let mut differs = |what: &str, got: String, want: String| {
            if got != want {
                wrong.push(format!(
                    "{} [{verb}], {what}:\n  {got}\n  {want}",
                    self.what
                ));
            }
        };
        let got = at_f64(&whole, f);
        let want = if self.blend_alone {
            got.clone()
        } else {
            at_f64(&apart, direct)
        };
        let (got, want) = match (got, want) {
            (Ok(got), Ok(want)) => (got, want),
            (got, want) => {
                differs(
                    "a refusal",
                    format!("{got:?}"),
                    "neither refuses".to_owned(),
                );
                differs(
                    "a refusal",
                    format!("{want:?}"),
                    "neither refuses".to_owned(),
                );
                return wrong;
            }
        };
        let kinds = |said: &Said| {
            let kind = |row: &String| row.split(' ').map(|cell| &cell[..1]).collect::<String>();
            let mut kinds: Vec<String> = said.records.iter().map(kind).collect();
            kinds.sort_unstable();
            format!("{kinds:?}")
        };
        let left = match self.by_a_round.filter(|_| round) {
            Some((left, unread)) => {
                differs("unread", got.unread.to_string(), unread.to_string());
                left
            }
            None => self.left,
        };
        differs(
            "its overlaps",
            got.overlaps.to_string(),
            self.overlaps.to_string(),
        );
        differs("its records", kinds(&got), format!("{left:?}"));
        differs(
            "undecided",
            got.added.to_string(),
            self.undecided.to_string(),
        );
        if self.blend_alone {
            return wrong;
        }
        // At Interval, all but the volume.
        let boxed = at_interval(&whole, f);
        let same = got.clone();
        let same = Ok::<_, String>(Said {
            volume: String::new(),
            ..same
        });
        differs("at Interval", format!("{boxed:?}"), format!("{same:?}"));
        if round || self.round_already {
            let body = |said: &Said| format!("{} {}", said.solids, said.volume);
            differs("the body", body(&got), body(&want));
            if got.overlaps < want.overlaps {
                differs(
                    "overlaps",
                    got.overlaps.to_string(),
                    want.overlaps.to_string(),
                );
            }
            if got.overlaps == 0 && got.unread > want.unread {
                differs("unread", got.unread.to_string(), want.unread.to_string());
            }
        } else {
            // Beside an overlap the blend says more unread, as above.
            let unread = if got.overlaps > 0 {
                want.unread
            } else {
                got.unread
            };
            // What the scene lets the blend leave undecided, held above.
            let got = Said {
                added: got.added.saturating_sub(self.undecided),
                unread,
                ..got
            };
            differs(
                "each piece blended alone",
                format!("{got:?}"),
                format!("{want:?}"),
            );
        }
        wrong
    }
}

/// Reads every one of `scenes`, by a chamfer and, for `verbs` that say so, by a
/// round, and fails with all that is wrong.
fn hold(scenes: Vec<Scene>) {
    let wrong: Vec<String> = scenes
        .iter()
        .flat_map(|scene| [false, true].map(|round| scene.wrong(round)))
        .flatten()
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The rectangle over `x` and `y`, between the heights `z`.
fn slab(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Piece {
    Piece::Prism(vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)], z)
}

fn tri(a: (f64, f64), b: (f64, f64), c: (f64, f64), z: (f64, f64)) -> Piece {
    Piece::Prism(vec![a, b, c], z)
}

/// The L of two unit legs, a unit tall, whose concave edge stands at (1, 1).
fn ell() -> Piece {
    let ring = [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    Piece::Prism(ring.to_vec(), (0.0, 1.0))
}

/// The edge that stands at `(x, y)` between the heights `z`.
fn upright(x: f64, y: f64, z: (f64, f64)) -> Pick {
    Pick::Edge([x, y, z.0], [x, y, z.1])
}

/// The L's concave edge.
fn crease() -> Pick {
    upright(1.0, 1.0, (0.0, 1.0))
}

/// `q` beside the L, whose crease is filled at 0.5, and so out to 1.5 on each
/// wall.
fn beside_the_fill(
    what: &'static str,
    q: Piece,
    overlaps: usize,
    left: &'static [&'static str],
) -> Scene {
    Scene {
        what,
        pieces: vec![ell(), q],
        blend: (vec![crease()], 0.5),
        overlaps,
        left,
        by_a_round: None,
        round_already: false,
        blend_alone: false,
        undecided: 0,
    }
}

/// Within the L's height.
const MID: (f64, f64) = (0.25, 0.75);
/// The L's height.
const TALL: (f64, f64) = (0.0, 1.0);
/// Above it.
const TOP: (f64, f64) = (1.0, 1.4);
/// The records of an edge that rests along another, which each hold: the two,
/// and a corner at each end.
const ALONG: &[&str] = &["EE", "EV", "EV"];

/// **What rests on the walls where the fill goes is in the fill**: the overlap
/// is said once and the touch goes. Red where the blend refuses, and where the
/// overlap is missed, left undecided or said twice.
#[test]
fn a_piece_under_the_fill_overlaps_it_and_rests_no_longer() {
    hold(vec![
        beside_the_fill(
            "a block on one wall",
            slab((1.0, 1.05), (1.1, 1.2), MID),
            1,
            &[],
        ),
        beside_the_fill("a block on both", slab((1.0, 1.1), (1.0, 1.1), MID), 1, &[]),
        beside_the_fill(
            "an edge on a wall",
            tri((1.0, 1.2), (1.1, 1.1), (1.1, 1.3), MID),
            1,
            &[],
        ),
        beside_the_fill(
            "an edge along the crease",
            tri((1.0, 1.0), (1.3, 1.1), (1.1, 1.3), MID),
            1,
            &[],
        ),
    ]);
}

/// **A block that is partly under the fill overlaps it, and rests on what is
/// left of the wall**, with no record of the trimline that crosses the rest.
/// Red as above, and where the trimline takes a record beside the faces'.
#[test]
fn a_piece_partly_under_the_fill_keeps_the_rest_of_its_touch() {
    hold(vec![
        beside_the_fill("half under", slab((1.0, 1.1), (1.2, 1.8), MID), 1, &["FF"]),
        beside_the_fill("end to end", slab((1.0, 1.1), (1.2, 1.8), TALL), 1, &["FF"]),
        beside_the_fill(
            "past it on both walls",
            slab((1.0, 1.8), (1.0, 1.8), MID),
            1,
            &["FF", "FF"],
        ),
    ]);
}

/// **A piece that ends on the fill's edge rests on the wall or on that edge,
/// and shares no volume with the fill**; one that ends there from inside, or
/// that leans from there into the chamfer, is in it. The trimline is at
/// y = 1.5, and the chamfer runs from it at 45°. Red where a touch at the
/// trimline refuses, where a piece that leans in is a refusal or no overlap,
/// and where a piece that ends there is one.
#[test]
fn a_piece_at_the_fills_edge_touches_it_or_leans_into_it() {
    let lean = |to, up| tri((1.0, 1.5), to, up, MID);
    hold(vec![
        beside_the_fill(
            "a block from it on",
            slab((1.0, 1.2), (1.5, 1.8), MID),
            0,
            &["FF"],
        ),
        beside_the_fill(
            "a block up to it",
            slab((1.0, 1.4), (1.1, 1.5), TALL),
            1,
            &[],
        ),
        beside_the_fill(
            "an edge on it, leaning off",
            lean((1.4, 1.2), (1.4, 1.5)),
            0,
            ALONG,
        ),
    ]);
}

/// **An edge along the trimline as tall as the wall touches it at its corners
/// too**, and one that is longer crosses the wall's own edges there. Red where
/// the trimline's ends are cells that nothing names.
#[test]
fn an_edge_on_the_trimline_to_the_walls_ends_and_past_them() {
    let wedge = |z| tri((1.0, 1.5), (1.3, 1.4), (1.3, 1.7), z);
    hold(vec![
        beside_the_fill("as tall", wedge(TALL), 0, &["EE", "VV", "VV"]),
        beside_the_fill("taller", wedge((-0.5, 1.5)), 0, ALONG),
        beside_the_fill(
            "along the wall's own edge",
            slab((1.0, 1.2), (1.5, 1.8), TOP),
            0,
            &["EE", "EV", "VV"],
        ),
    ]);
}

/// **A chamfer's edge is an edge of flat faces, and a piece on it is read
/// against both.** A triangle whose edge is on the trimline leans into the
/// chamfer's material, steeply or by a little: an overlap, no touch, and no
/// refusal. One with a face on the chamfer's own plane rests on it, and the
/// edge that bounds that rest has no record of its own. A round leaves the wall
/// tangent to it, so all three stand off it at that edge and touch there; the
/// steep one dips into it farther on, and the blend says both. Red where the
/// edge's touch is kept, which the body then refuses, where it is kept beside
/// the rest, and where a round's goes with the overlap though it was not read.
#[test]
fn a_piece_on_the_chamfers_edge_is_read_against_the_chamfer() {
    let q = |to, up| tri((1.0, 1.5), to, up, MID);
    hold(vec![Scene {
        by_a_round: Some((ALONG, 5)),
        ..beside_the_fill("leaning in", q((1.02, 1.2), (1.2, 1.3)), 1, &[])
    }]);
    let wrong: Vec<String> = [
        beside_the_fill("leaning in by a little", q((1.2, 1.2), (1.4, 1.7)), 1, &[]),
        beside_the_fill("flush with it", q((1.4, 1.1), (1.4, 1.5)), 0, &["FF"]),
    ]
    .iter()
    .flat_map(|scene| scene.wrong(false))
    .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **What stands on the L's top over the fill's end rests on the top that the
/// fill made larger**, whether it touched the L before or not. Red where the
/// top passes for a face that the blend left alone.
#[test]
fn a_piece_over_the_fills_end_rests_on_the_top() {
    hold(vec![
        beside_the_fill("across it", slab((0.5, 1.3), (0.5, 1.3), TOP), 0, &["FF"]),
        beside_the_fill(
            "on it alone",
            slab((1.02, 1.08), (1.02, 1.08), TOP),
            0,
            &["FF"],
        ),
        beside_the_fill(
            "from the L's rim on",
            slab((1.0, 1.1), (1.0, 1.1), TOP),
            0,
            &["FF"],
        ),
        Scene {
            by_a_round: Some((&["EE", "EV", "FF"], 0)),
            ..beside_the_fill(
                "along the rim and past it",
                slab((1.0, 1.2), (1.0, 1.8), TOP),
                0,
                &["EE", "EV", "FF"],
            )
        },
    ]);
}

/// **The top is larger by the fill's end whatever else the request does to
/// it**: beside the crease, an outer upright, whose chamfer cuts a corner off
/// the top, or an edge of the top itself, whose chamfer runs along it. A block
/// stands over the fill's end, touching nothing before; and with a third block
/// under the L, so that the operand has a record, the same. Red where a face
/// that one band cuts and another gives more to passes for one that was only
/// cut, and where what is said of it hangs on a record elsewhere.
#[test]
fn a_top_that_one_band_cuts_and_another_fills_is_read_where_it_grew() {
    let over = || slab((1.02, 1.08), (1.02, 1.08), TOP);
    let under = || slab((0.4, 0.6), (0.4, 0.6), (-0.5, 0.0));
    let of = |what, also, pieces, left| Scene {
        what,
        pieces,
        blend: (vec![crease(), also], 0.2),
        overlaps: 0,
        left,
        by_a_round: None,
        round_already: false,
        blend_alone: false,
        undecided: 0,
    };
    let corner = upright(2.0, 1.0, TALL);
    let along = Pick::Edge([0.0, 0.0, 1.0], [2.0, 0.0, 1.0]);
    hold(vec![
        Scene {
            by_a_round: Some((&["FF"], 0)),
            ..of("a corner off it", corner, vec![ell(), over()], &["FF"])
        },
        Scene {
            by_a_round: Some((&["FF", "FF"], 0)),
            ..of(
                "one elsewhere",
                corner,
                vec![ell(), over(), under()],
                &["FF", "FF"],
            )
        },
        Scene {
            by_a_round: Some((&["FF"], 0)),
            ..of("an edge of it", along, vec![ell(), over()], &["FF"])
        },
    ]);
}

/// **An overlap is read on what every band of the request leaves**: a block
/// that rests on the wall under the fill, whose own chamfer takes it out of
/// there; and a post whose foot is filled beside a rod whose lower rim is cut
/// back past the fill, the post first and the rod first. Nothing overlaps; of
/// the block's chamfer the blend says that it did not decide
/// (`work/bypiece/a-fill-flush-with-the-cut-of-another-piece-is-said-undecided.md`). Red
/// where a rest is read as one band left it, and where the order of the pieces
/// decides.
#[test]
fn a_rest_that_the_request_itself_takes_out_of_the_fill_is_in_no_fill() {
    let own = Scene {
        undecided: 1,
        blend: (vec![crease(), upright(1.0, 1.3, (0.2, 0.8))], 0.5),
        ..beside_the_fill(
            "its own chamfer",
            slab((1.0, 1.9), (1.3, 2.0), (0.2, 0.8)),
            0,
            &["FF"],
        )
    };
    let wrong = own.wrong(false);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    let post = Piece::Both(
        Box::new(slab((-2.0, 4.0), (-2.0, 2.0), TALL)),
        Box::new(Piece::Rod((0.0, 0.0), 0.5, (0.5, 2.0))),
    );
    let rod = Piece::Rod((1.2, 0.0), 0.5, (1.0, 2.0));
    let rims = vec![
        Pick::Rim((0.0, 0.0), 1.0, 0.5),
        Pick::Rim((1.2, 0.0), 1.0, 0.5),
    ];
    let of = |what, pieces| Scene {
        what,
        pieces,
        blend: (rims.clone(), 0.3),
        overlaps: 0,
        left: &["FF"],
        by_a_round: None,
        round_already: true,
        blend_alone: false,
        undecided: 0,
    };
    let wrong: Vec<String> = [
        of("the post first", vec![post.clone(), rod.clone()]),
        of("the rod first", vec![rod, post]),
    ]
    .iter()
    .flat_map(|scene| scene.wrong(false))
    .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **Two pieces that one request cuts alike rest on each other whole**: a block
/// in the L's corner whose own edge there goes by the same size, so that its
/// chamfer lies on the L's. The corners that the blend made of each meet, and
/// the rests of the faces hold them. The block has the fill on its bound all
/// along, which the blend does not read as clear
/// (`work/bypiece/a-fill-flush-with-the-cut-of-another-piece-is-said-undecided.md`).
/// Red where two corners that the blend made refuse for having no record.
#[test]
fn two_pieces_cut_alike_rest_on_each_other() {
    let of = |what, z: (f64, f64)| Scene {
        blend: (vec![crease(), upright(1.0, 1.0, z)], 0.5),
        undecided: 1,
        ..beside_the_fill(
            what,
            slab((1.0, 2.0), (1.0, 2.0), z),
            0,
            &["FF", "FF", "FF"],
        )
    };
    let wrong: Vec<String> = [of("as tall", TALL), of("from the end", (0.5, 1.0))]
        .iter()
        .flat_map(|scene| scene.wrong(false))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The bar 4 × 1 × 1 along x with a top edge at `y = 0.5` cut at 0.2, and so
/// from `y = 0.3` on, and `q` beside it.
fn beside_the_bar(what: &'static str, q: Piece, left: &'static [&'static str]) -> Scene {
    Scene {
        what,
        pieces: vec![slab((-2.0, 2.0), (-0.5, 0.5), TALL), q],
        blend: (vec![Pick::Edge([-2.0, 0.5, 1.0], [2.0, 0.5, 1.0])], 0.2),
        overlaps: 0,
        left,
        by_a_round: None,
        round_already: false,
        blend_alone: false,
        undecided: 0,
    }
}

/// **What rests on the strip that a convex band takes off rests there no
/// longer**, whole or in part, and nothing is said of it, since nothing was
/// added. Red where the blend refuses, where the touch stays, and where a strip
/// that was taken off is said to be filled.
#[test]
fn a_piece_on_a_strip_taken_off_rests_there_no_longer() {
    let on = |y| slab((-0.5, 0.5), y, TOP);
    hold(vec![
        beside_the_bar("on the strip", on((0.35, 0.45)), &[]),
        beside_the_bar("over the edge", on((0.4, 0.8)), &[]),
        beside_the_bar("half on it", on((0.0, 0.4)), &["FF"]),
        beside_the_bar(
            "over the bar's end too",
            slab((1.8, 2.5), (0.4, 0.8), TOP),
            &[],
        ),
        Scene {
            blend: (
                vec![
                    Pick::Edge([-2.0, 0.5, 1.0], [2.0, 0.5, 1.0]),
                    Pick::Edge([-0.5, 0.35, 1.0], [0.5, 0.35, 1.0]),
                ],
                0.2,
            ),
            ..beside_the_bar("both blended", on((0.35, 0.8)), &[])
        },
    ]);
}

/// **What rests on the corner that a band's end cuts off a cap**, whole or in
/// part, by a face or by an edge that ends on the cut. Red as above.
#[test]
fn a_piece_on_the_corner_cut_off_an_end_rests_there_no_longer() {
    let end = |y, z| slab((2.0, 2.5), y, z);
    let edge = |y, z| tri((2.0, y), (2.5, 0.1), (2.5, 0.5), z);
    hold(vec![
        beside_the_bar("in the corner", end((0.45, 0.49), (0.95, 0.99)), &[]),
        beside_the_bar("half in it", end((0.2, 0.49), (0.7, 0.99)), &["FF"]),
        beside_the_bar(
            "by an edge past it",
            edge(0.4, (0.2, 1.5)),
            &["EE", "EF", "FV"],
        ),
        Scene {
            by_a_round: Some((&["EF", "FV", "FV"], 3)),
            ..beside_the_bar(
                "by an edge up to it",
                edge(0.4, (0.2, 0.9)),
                &["EF", "EV", "FV"],
            )
        },
        Scene {
            by_a_round: Some((&["EE", "EF", "FV"], 3)),
            ..beside_the_bar("by an edge in it", edge(0.45, (0.9, 1.5)), &[])
        },
    ]);
}

/// **What ends on the trimline of a strip taken off**: a block up to it rests
/// as it did, and one from it on is left with its edge along the trimline. Red
/// where the touch refuses for what it left on the kept side, which shares a
/// line with it alone.
#[test]
fn a_piece_at_the_edge_of_a_strip_taken_off_touches_that_edge() {
    let on = |x, y| slab(x, y, TOP);
    hold(vec![
        beside_the_bar("up to it", on((-1.0, 1.0), (0.0, 0.3)), &["FF"]),
        Scene {
            by_a_round: Some((&[], 7)),
            ..beside_the_bar("from it on", on((-1.0, 1.0), (0.3, 0.8)), ALONG)
        },
        Scene {
            by_a_round: Some((&[], 7)),
            ..beside_the_bar(
                "from it on, end to end",
                on((-2.0, 2.0), (0.3, 0.8)),
                &["EE", "VV", "VV"],
            )
        },
    ]);
}

/// The post of radius 0.5 on a plate, its foot filled out to 0.8 from the axis,
/// and a block over `x` and `y` on the plate.
fn round_the_foot(
    what: &'static str,
    (x, y): ((f64, f64), (f64, f64)),
    overlaps: usize,
    left: &'static [&'static str],
) -> Scene {
    let post = Piece::Both(
        Box::new(slab((-2.0, 2.0), (-2.0, 2.0), TALL)),
        Box::new(Piece::Rod((0.0, 0.0), 0.5, (0.5, 2.0))),
    );
    Scene {
        what,
        pieces: vec![post, slab(x, y, (1.0, 1.5))],
        blend: (vec![Pick::Rim((0.0, 0.0), 1.0, 0.5)], 0.3),
        overlaps,
        left,
        by_a_round: None,
        round_already: false,
        blend_alone: false,
        undecided: 0,
    }
}

/// **What rests in the fill round a post's foot is in the fill**, though the
/// fill's own reach over a curved support does not certify it. Red where the
/// ring of the plate that the fill covers does not read, so that the blend
/// refuses, and where the overlap that the touch shows is left undecided.
#[test]
fn a_block_under_the_fill_round_a_foot_overlaps_it() {
    let scene = round_the_foot("under it", ((0.55, 0.7), (-0.1, 0.1)), 1, &[]);
    let mut wrong = scene.wrong(false);
    let alone = Scene {
        blend_alone: true,
        ..scene
    };
    wrong.extend(alone.wrong(true));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The same, half under the fill, and past the post on one side.
#[test]
fn a_block_partly_under_the_fill_round_a_foot_keeps_the_rest_of_its_touch() {
    hold(vec![round_the_foot(
        "half under",
        ((0.55, 1.5), (-0.7, 1.95)),
        1,
        &["FF"],
    )]);
}

/// The same, clear of the fill.
#[test]
fn a_block_clear_of_the_fill_round_a_foot_rests_as_it_did() {
    hold(vec![round_the_foot(
        "clear",
        ((1.2, 1.5), (-1.0, 1.0)),
        0,
        &["FF"],
    )]);
}

/// **A corner where three bands meet, one unlike the others**: a square post on
/// a plate, its foot's two edges filled and the upright between them cut, and a
/// block on the plate in the pocket between the two strips, or past it. Then
/// the L, two edges of its top cut and its crease filled, and a block on the top
/// in the pocket that goes. A chamfer's band ends on a straight line there, and
/// its pocket is less. Red where the pocket is named as no part of what was cut
/// off.
#[test]
fn a_piece_in_the_pocket_of_a_mixed_corner_is_in_what_the_bands_did() {
    let post = || {
        Piece::Both(
            Box::new(slab((-1.0, 3.0), (-1.0, 3.0), TALL)),
            Box::new(slab((-1.0, 1.0), (-1.0, 1.0), (0.5, 3.0))),
        )
    };
    let foot = |what, at: (f64, f64), overlaps, left| Scene {
        what,
        pieces: vec![post(), slab(at, at, TOP)],
        blend: (
            vec![
                Pick::Edge([1.0, -1.0, 1.0], [1.0, 1.0, 1.0]),
                Pick::Edge([-1.0, 1.0, 1.0], [1.0, 1.0, 1.0]),
                upright(1.0, 1.0, (1.0, 3.0)),
            ],
            0.3,
        ),
        overlaps,
        left,
        by_a_round: None,
        round_already: false,
        blend_alone: false,
        undecided: 0,
    };
    let top = Scene {
        blend: (
            vec![
                Pick::Edge([1.0, 1.0, 1.0], [2.0, 1.0, 1.0]),
                Pick::Edge([1.0, 1.0, 1.0], [1.0, 2.0, 1.0]),
                crease(),
            ],
            0.2,
        ),
        by_a_round: Some((&[], 0)),
        ..beside_the_fill(
            "on the top's pocket",
            slab((0.93, 1.0), (0.93, 1.0), TOP),
            0,
            &["FF"],
        )
    };
    hold(vec![
        Scene {
            by_a_round: Some((&[], 4)),
            ..foot("in the foot's pocket", (1.0, 1.1), 1, &["FF"])
        },
        foot("past it", (1.4, 1.6), 0, &["FF"]),
        top,
    ]);
}

/// **A band between a flat wall and a round one, and the two ends it cuts**: a
/// rod sunk in a block's side, filled along one of the lines where it comes out,
/// with a block on the side in the fill or clear of it; then most of a rod, cut
/// along one of its edges, with a block on its end in the corner that goes, or
/// clear of it. By a round, since no chamfer is built along such an edge. Red
/// where a band beside a round wall names less than one between two flat ones.
#[test]
fn a_piece_beside_a_band_on_a_round_wall_is_read_as_beside_a_flat_one() {
    let rod = |at| Box::new(Piece::Rod(at, 0.5, (0.0, 2.0)));
    let of = |what, host, q, crease: (f64, f64), overlaps, left| Scene {
        what,
        pieces: vec![host, q],
        blend: (vec![upright(crease.0, crease.1, (0.0, 2.0))], 0.1),
        overlaps,
        left,
        by_a_round: None,
        round_already: true,
        blend_alone: false,
        undecided: 0,
    };
    // The rod's axis is 0.3 behind the flat side, which its wall leaves at
    // x = 0.4.
    let sunk = |what, x, y, overlaps, left| {
        let side = Box::new(slab((-2.0, 2.0), (-1.0, 0.0), (0.0, 2.0)));
        let host = Piece::Both(side, rod((0.0, -0.3)));
        of(
            what,
            host,
            slab(x, (0.0, y), (0.5, 1.5)),
            (0.4, 0.0),
            overlaps,
            left,
        )
    };
    // The rod is cut flat at x = 0.3, and its wall ends there at y = 0.4.
    let flat = |what, x, y, left| {
        let cut = Box::new(slab((0.3, 1.0), (-1.0, 1.0), (-1.0, 3.0)));
        let host = Piece::Less(rod((0.0, 0.0)), cut);
        of(what, host, slab(x, y, (2.0, 2.4)), (0.3, 0.4), 0, left)
    };
    let scenes = [
        sunk("in the fill", (0.41, 0.43), 0.01, 1, &[]),
        sunk("half in it", (0.42, 0.9), 0.01, 1, &["FF"]),
        sunk("clear of it", (0.6, 0.9), 0.1, 0, &["FF"]),
        flat("in the corner", (0.29, 0.298), (0.392, 0.4), &[]),
        flat("clear of the corner", (-0.3, -0.2), (-0.1, 0.1), &["FF"]),
    ];
    let wrong: Vec<String> = scenes.iter().flat_map(|scene| scene.wrong(true)).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A rod whose top rim is cut at 0.2, so that its top ends at 0.3 from the axis,
/// and `q` on the top.
fn on_a_cut_rod(what: &'static str, q: Piece, left: &'static [&'static str]) -> Scene {
    Scene {
        what,
        pieces: vec![Piece::Rod((0.0, 0.0), 0.5, TALL), q],
        blend: (vec![Pick::Rim((0.0, 0.0), 1.0, 0.5)], 0.2),
        ..beside_the_fill(what, slab((0.0, 1.0), (0.0, 1.0), TOP), 0, left)
    }
}

/// **A piece that rests clear of a band about a round rim rests as it did**: on
/// a rod's top inside the trim, and beside a post's filled foot. Red where the
/// new trim, which does not read against the piece's flat face, refuses a touch
/// that is on record by the two faces.
#[test]
fn a_piece_clear_of_a_round_band_rests_as_it_did() {
    let square = |r: f64| slab((-r, r), (-r, r), TOP);
    hold(vec![
        on_a_cut_rod("a square in the middle", square(0.1), &["FF"]),
        on_a_cut_rod("a square up to near the trim", square(0.2), &["FF"]),
        on_a_cut_rod(
            "a block to one side",
            slab((-0.05, 0.19), (0.09, 0.19), TOP),
            &["FF"],
        ),
        on_a_cut_rod(
            "a rod on the axis",
            Piece::Rod((0.0, 0.0), 0.1, TOP),
            &["FF"],
        ),
        round_the_foot("beside a foot", ((0.8, 1.2), (0.1, 0.5)), 0, &["FF"]),
    ]);
}

/// **Two pieces that share an edge alone, cut alike at its end, share what is
/// left of it**: two cubes one over the other and beside it, and two side by
/// side. Then one of the two cut, and two that rest on each other. Red where two
/// corners that the request made, one on each piece, refuse.
#[test]
fn two_pieces_on_one_edge_cut_alike_share_what_is_left() {
    let unit = || slab((0.0, 1.0), (0.0, 1.0), TALL);
    let over = |y| slab((0.0, 1.0), y, (1.0, 2.0));
    let two = |what, q: Piece, picks: Vec<Pick>, left, by_a_round| Scene {
        what,
        pieces: vec![unit(), q],
        blend: (picks, 0.2),
        by_a_round: Some(by_a_round),
        ..beside_the_fill(what, unit(), 0, left)
    };
    let low = upright(1.0, 1.0, TALL);
    let high = upright(1.0, 1.0, (1.0, 2.0));
    hold(vec![
        two(
            "both cut",
            over((1.0, 2.0)),
            vec![low, high],
            &["EE", "VV", "VV"],
            (&["EE", "VV"], 7),
        ),
        two(
            "one cut",
            over((1.0, 2.0)),
            vec![low],
            &["EE", "EV", "VV"],
            (&["EE", "EV", "VV"], 2),
        ),
        two(
            "side by side",
            slab((1.0, 2.0), (1.0, 2.0), TALL),
            vec![
                Pick::Edge([1.0, 0.0, 1.0], [1.0, 1.0, 1.0]),
                Pick::Edge([1.0, 1.0, 1.0], [1.0, 2.0, 1.0]),
            ],
            &["EE", "VV", "VV"],
            (&["EE", "VV"], 7),
        ),
        two(
            "stacked",
            over((0.0, 1.0)),
            vec![low, high],
            &["FF"],
            (&["FF"], 0),
        ),
    ]);
}

/// **A wall by a mixed corner is under the fill only where no other band went**:
/// the L, its crease filled and the two edges of its top that meet it cut, and a
/// small block on the crease's wall, low enough to be in what is left of the fill
/// or up where the cut took it away. There the blend does not decide, and the
/// assembly reads nothing to say. Red where a block in the air is said to
/// overlap, and where one in the fill is said undecided.
#[test]
fn a_piece_on_a_wall_by_a_mixed_corner_is_in_the_fill_that_is_left() {
    let block = |what, x, y, z, overlaps, undecided| Scene {
        blend: (
            vec![
                crease(),
                Pick::Edge([1.0, 1.0, 1.0], [2.0, 1.0, 1.0]),
                Pick::Edge([1.0, 1.0, 1.0], [1.0, 2.0, 1.0]),
            ],
            0.2,
        ),
        undecided,
        ..beside_the_fill(what, slab(x, y, z), overlaps, &[])
    };
    let (thin, by) = ((1.0, 1.02), (1.01, 1.02));
    let scenes = [
        block("in the air", thin, by, (0.95, 0.97), 0, 1),
        block("in the fill", thin, by, (0.88, 0.92), 1, 0),
        block("half in it", thin, (1.0, 1.1), (0.9, 1.0), 1, 0),
        block("on both walls", (1.0, 1.1), (1.0, 1.1), (0.9, 1.0), 1, 0),
    ];
    let wrong: Vec<String> = scenes.iter().flat_map(|scene| scene.wrong(false)).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A rod tangent to the wall at the trimline leans into the chamfer**, so the
/// two overlap and nothing refuses. Red where a record on the trimline stands
/// beside the curved pairs that do not read.
#[test]
fn a_rod_against_the_wall_at_a_chamfers_edge_is_in_it() {
    let rod = |what, r: f64| {
        beside_the_fill(what, Piece::Rod((1.0 + r, 1.5), r, MID), 1, &[]).wrong(false)
    };
    let wrong = [rod("a thin rod", 0.6), rod("a thick one", 0.8)].concat();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **What touches the wall or the floor that a fill ends at is in the fill where
/// the fill covers it, and rests there where it does not**: a tray's corner,
/// whose low edge ends at a wall and whose upright one stands on the floor.
/// Red where the face that a fill ends at is said to have grown, as the top that
/// it ends in has.
#[test]
fn a_piece_on_the_wall_or_floor_a_fill_ends_at() {
    let room = |z| slab((1.0, 3.0), (1.0, 3.0), z);
    let tray = Piece::Less(
        Box::new(slab((0.0, 3.0), (0.0, 3.0), (0.0, 3.0))),
        Box::new(room((1.0, 3.0))),
    );
    let low = Pick::Edge([1.0, 1.0, 1.0], [3.0, 1.0, 1.0]);
    let scene = |what, pick, q, overlaps, left| Scene {
        pieces: vec![tray.clone(), q],
        blend: (vec![pick], 0.3),
        ..beside_the_fill(what, room(TOP), overlaps, left)
    };
    let on_wall = |what, at: (f64, f64), overlaps, left| {
        scene(what, low, slab((1.0, 1.5), at, at), overlaps, left)
    };
    let on_floor = |what, at: (f64, f64), overlaps, left| {
        let pick = upright(1.0, 1.0, (1.0, 3.0));
        scene(what, pick, slab(at, at, (1.0, 1.5)), overlaps, left)
    };
    hold(vec![
        on_wall("under the fill, on the wall", (1.02, 1.06), 1, &[]),
        on_wall("half under it, on the wall", (1.05, 1.6), 1, &["FF"]),
        on_wall("clear of it, on the wall", (1.4, 1.6), 0, &["FF"]),
        on_floor("under the fill, on the floor", (1.02, 1.06), 1, &[]),
        on_floor("half under it, on the floor", (1.05, 1.6), 1, &["FF"]),
        on_floor("clear of it, on the floor", (1.4, 1.6), 0, &["FF"]),
    ]);
}

/// **A cut that ends at a wall lays some of the wall bare**, and what rests on
/// the wall beside it rests there still: a step against a wall, its ridge cut,
/// and a block on the wall below the ridge's line, before the step's face. Red
/// where the wall is said to have lost what the cut runs round.
#[test]
fn a_piece_on_the_wall_a_cut_ends_at_rests_as_it_did() {
    let step = Piece::Both(
        Box::new(slab((0.0, 1.0), (0.0, 3.0), (0.0, 3.0))),
        Box::new(slab((0.5, 2.0), (1.0, 2.0), TALL)),
    );
    let ridge = Pick::Edge([1.0, 1.0, 1.0], [2.0, 1.0, 1.0]);
    let block = |what, x, y, z, left| Scene {
        pieces: vec![step.clone(), slab(x, y, z)],
        blend: (vec![ridge], 0.3),
        ..beside_the_fill(what, slab(x, y, z), 0, left)
    };
    hold(vec![
        block(
            "on the wall alone",
            (1.0, 1.4),
            (0.5, 0.9),
            (0.5, 0.9),
            &["FF"],
        ),
        block(
            "on the wall and the step",
            (1.0, 1.4),
            (0.6, 1.0),
            (0.4, 1.3),
            &["FF", "FF"],
        ),
    ]);
}

/// **What an assembly could not record it says, in the document that blends it
/// too.** A triangle whose corners all lie on the L's walls, one of them cut. The
/// blend says nothing of the touches that were there, on cells that it did not
/// make
/// (`work/bypiece/a-blend-says-nothing-of-a-touch-that-its-assembly-could-not-record.md`).
/// Red where nothing in the document says them.
#[test]
fn what_an_assembly_could_not_record_it_says_beside_a_blend_of_it() {
    let doc = ProfileDoc::empty_derived("each-pieces-blend", Tol::witness());
    let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
    let (doc, datum) = stand(doc, datum);
    let (doc, a) = made(doc, datum, &ell());
    let corner = tri((1.3, 1.0), (1.0, 1.05), (1.0, 1.3), (0.2, 0.6));
    let (doc, b) = made(doc, datum, &corner);
    let (doc, asm) = Scene::assembled(doc, &[a, b]);
    let names = picked(&doc, asm, &[upright(1.3, 1.0, (0.2, 0.6))]);
    let (doc, blend) = blended(doc, asm, names, 0.1, false);
    at_f64(&doc, blend).expect("the blend builds");
    assert_eq!(at_f64(&doc, asm).unwrap().unread, 5);
}

/// **Two plates that rest on each other, each with a post, keep their rest**,
/// the foot of one post filled, or of both: the tops with a round edge read
/// clear of the other plate. Red where the rest goes, or is left unread.
#[test]
fn two_plates_with_posts_keep_their_rest_when_the_feet_are_filled() {
    let plate = |x: f64| {
        Piece::Both(
            Box::new(slab((x - 1.0, x + 1.0), (-1.0, 1.0), TALL)),
            Box::new(Piece::Rod((x, 0.0), 0.3, (0.5, 2.0))),
        )
    };
    let foot = |x: f64| Pick::Rim((x, 0.0), 1.0, 0.3);
    let scene = |what, picks: Vec<Pick>| Scene {
        pieces: vec![plate(0.0), plate(2.0)],
        blend: (picks, 0.3),
        by_a_round: Some((&["FF"], 0)),
        ..beside_the_fill(what, plate(2.0), 0, &["FF"])
    };
    hold(vec![
        scene("one foot", vec![foot(0.0)]),
        scene("both feet", vec![foot(0.0), foot(2.0)]),
    ]);
}
