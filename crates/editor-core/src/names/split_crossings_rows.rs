//! Rows of [`super::SplitCrossings`] over bare keys: an operand edge `r` from
//! `a` to `b`, cut at the crossing `s` into the piece `r` before it and `c`
//! after it, `t` the crossing's copy in the other half, and what each half's
//! joins make of the pieces.

#![allow(clippy::unwrap_used)]

use topo::{EdgeJoin, EdgeKey, VertexKey};

use super::{End, HalfEdges, SplitCrossings};
use crate::names::NamingError;
use crate::names::Sense::{self, Enters, Inside, Leaves, Outside};

fn e(i: u64) -> EdgeKey {
    slotmap::KeyData::from_ffi((1 << 32) | i).into()
}

fn v(i: u64) -> VertexKey {
    slotmap::KeyData::from_ffi((1 << 32) | i).into()
}

/// A half that holds each `live` edge from its start to its end, each vertex
/// by the one it stands for, after `joins`, `(vertex, gone, kept)`.
fn half(live: &[(EdgeKey, [End; 2])], joins: &[(VertexKey, EdgeKey, EdgeKey)]) -> HalfEdges {
    let join = |&(vertex, gone, kept)| {
        let join = EdgeJoin {
            vertex,
            gone,
            kept,
            conventional: None,
        };
        (join, vertex)
    };
    HalfEdges {
        live: live.iter().copied().collect(),
        joins: joins.iter().map(join).collect(),
    }
}

/// An end that stands for itself.
fn own(w: VertexKey) -> End {
    (w, w)
}

fn refuses(read: &Result<Sense, NamingError>) -> bool {
    matches!(read, Err(NamingError::Emission { .. }))
}

/// **An edge that crosses leaves the half that holds the piece ending there,
/// and enters the other**, whichever way a joined edge that holds the piece
/// runs: the piece says it. *Breaks if* the way of the live edge is read.
#[test]
fn a_crossing_is_said_by_the_piece_that_the_half_holds() {
    let (r, c, other) = (e(1), e(2), e(3));
    let (a, b, s, t, far) = (v(1), v(2), v(3), v(4), v(5));
    let operand = [(r, [a, b]), (other, [far, a])];
    let read = |below, above| {
        let at = SplitCrossings::of(operand, [(r, s, c)], [below, above]);
        [at.sense(0, s, (r, s)), at.sense(1, t, (r, s))].map(Result::unwrap)
    };
    let above = || half(&[(c, [(t, s), own(b)])], &[]);
    assert_eq!(
        read(half(&[(r, [own(a), own(s)])], &[]), above()),
        [Leaves, Enters],
        "no join"
    );
    // The half joins `other`, which ends at `a`, to the piece: under either
    // key, and run either way.
    for (kept, gone) in [(r, other), (other, r)] {
        for ends in [[own(far), own(s)], [own(s), own(far)]] {
            let below = half(&[(kept, ends)], &[(a, gone, kept)]);
            assert_eq!(read(below, above()), [Leaves, Enters], "{kept:?} {ends:?}");
        }
    }
}

/// **A later split of a piece moves neither neighbour's end**: `r` is cut at
/// `s`, and its first piece then at `q`, so the piece that ends at `s` is the
/// one the second cut made. *Breaks if* the divided edge's key is read as the
/// piece before every one of its crossings.
#[test]
fn a_piece_cut_again_ends_where_the_first_cut_left_it() {
    let (r, c, d) = (e(1), e(2), e(3));
    let (a, b, s, q, s2, q2) = (v(1), v(2), v(3), v(4), v(5), v(6));
    let below = half(&[(r, [own(a), own(q)]), (c, [(s2, s), own(b)])], &[]);
    let above = half(&[(d, [(q2, q), own(s)])], &[]);
    let at = SplitCrossings::of([(r, [a, b])], [(r, s, c), (r, q, d)], [below, above]);
    let read = [(0, q, q), (0, s2, s), (1, q2, q), (1, s, s)]
        .map(|(slot, w, src)| at.sense(slot, w, (r, src)).unwrap());
    assert_eq!(read, [Leaves, Enters, Enters, Leaves]);
}

/// **So does a later split of the piece after it**: `r` is cut at `s`, and the
/// piece `c` that starts there then at `q`. *Breaks if* a split of a piece that
/// has a key of its own is not read as one of the operand edge.
#[test]
fn a_later_piece_cut_again_is_a_piece_of_the_operand_edge() {
    let (r, c, d) = (e(1), e(2), e(3));
    let (a, b, s, q, s2, q2) = (v(1), v(2), v(3), v(4), v(5), v(6));
    let below = half(&[(r, [own(a), own(s)]), (d, [(q2, q), own(b)])], &[]);
    let above = half(&[(c, [(s2, s), own(q)])], &[]);
    let at = SplitCrossings::of([(r, [a, b])], [(r, s, c), (c, q, d)], [below, above]);
    let read = [(0, s, s), (0, q2, q), (1, s2, s), (1, q, q)]
        .map(|(slot, w, src)| at.sense(slot, w, (r, src)).unwrap());
    assert_eq!(read, [Leaves, Enters, Enters, Leaves]);
}

/// **An edge that closes at the crossing holds both pieces there**: `r` is
/// closed at its own vertex `a`, cut at `s` and joined back through `a`. The
/// half touches the plane from `Inside`, and the other, which holds a vertex
/// and no piece, from `Outside`.
#[test]
fn an_edge_that_closes_at_the_crossing_touches_it() {
    let (r, c) = (e(1), e(2));
    let (a, s, t) = (v(1), v(3), v(4));
    for (kept, gone) in [(r, c), (c, r)] {
        let holds = half(&[(kept, [own(s), own(s)])], &[(a, gone, kept)]);
        let at = SplitCrossings::of([(r, [a, a])], [(r, s, c)], [holds, half(&[], &[])]);
        assert_eq!(at.sense(0, s, (r, s)).unwrap(), Inside, "{kept:?} kept");
        assert_eq!(at.sense(1, t, (r, s)).unwrap(), Outside, "{kept:?} kept");
    }
    // The plane through the closed edge's own vertex: nothing is divided, and
    // the one edge ends there and starts there.
    let whole = half(&[(r, [own(a), own(a)])], &[]);
    let at = SplitCrossings::of([(r, [a, a])], [], [whole, half(&[], &[])]);
    assert_eq!(at.sense(0, a, (r, a)).unwrap(), Inside);
    assert_eq!(at.sense(1, t, (r, a)).unwrap(), Outside);
}

/// **An edge joined on through the crossing holds both pieces and no vertex
/// there**, so the other half's vertex touches it from `Outside`. *Breaks if*
/// the other half is asked for a vertex.
#[test]
fn an_edge_joined_through_the_crossing_is_held_on_both_sides() {
    let (r, c) = (e(1), e(2));
    let (a, b, s, t) = (v(1), v(2), v(3), v(4));
    let passes = half(&[(r, [own(a), own(b)])], &[(s, c, r)]);
    let at = SplitCrossings::of([(r, [a, b])], [(r, s, c)], [passes, half(&[], &[])]);
    assert_eq!(at.sense(1, t, (r, s)).unwrap(), Outside);
}

/// **Each cusp of a pinched half holds one piece**, whichever edge the joins
/// kept: a rim of two arcs `r`, `a` to `b`, and `q`, back to `a`, is touched at
/// `s` within `r` and joined back whole, from one copy of `s` to the other.
/// The edge runs as the one it kept did. *Breaks if* the way is read as `r`'s
/// whatever was kept.
#[test]
fn a_rim_from_cusp_to_cusp_enters_at_one_and_leaves_at_the_other() {
    let (r, c, q) = (e(1), e(2), e(3));
    let (a, b, s, near, far) = (v(1), v(2), v(3), v(5), v(6));
    // `q` runs with `r` round the rim, or against it.
    for (ends, with) in [([b, a], true), ([a, b], false)] {
        for (kept, joins) in [
            (r, [(a, q, r), (b, c, r)]),
            (c, [(b, q, c), (a, r, c)]),
            (q, [(b, c, q), (a, r, q)]),
        ] {
            let holds = half(&[(kept, [(near, s), (far, s)])], &joins);
            let operand = [(r, [a, b]), (q, ends)];
            let at = SplitCrossings::of(operand, [(r, s, c)], [holds, half(&[], &[])]);
            let read = [near, far].map(|w| at.sense(0, w, (r, s)).unwrap());
            let said = if kept != q || with {
                [Enters, Leaves]
            } else {
                [Leaves, Enters]
            };
            assert_eq!(read, said, "{kept:?} kept, `q` with `r`: {with}");
            assert_eq!(at.sense(1, v(7), (r, s)).unwrap(), Outside);
        }
    }
}

/// **Joins that lead to an edge the crossing did not cut refuse**, though that
/// edge ends at the crossing: `y` stands where the piece `c` should. *Breaks if*
/// the way that the last edge runs is taken for a piece's.
#[test]
fn joins_that_end_at_the_crossing_on_no_piece_of_it_refuse() {
    let (r, c, q, y) = (e(1), e(2), e(3), e(4));
    let (a, b, s, near, far) = (v(1), v(2), v(3), v(5), v(6));
    let operand = [(r, [a, b]), (q, [a, b]), (y, [b, s])];
    let holds = half(&[(q, [(near, s), (far, s)])], &[(b, y, q), (a, r, q)]);
    let at = SplitCrossings::of(operand, [(r, s, c)], [holds, half(&[], &[])]);
    for w in [near, far] {
        assert!(refuses(&at.sense(0, w, (r, s))), "{w:?}");
    }
}

/// **An edge that holds both pieces and has one end alone at the crossing
/// refuses**: which of the two that end is of is on no record. *Breaks if* it
/// is read as a touch from `Inside`, as an edge that closes there is.
#[test]
fn an_edge_of_both_pieces_with_one_end_at_the_crossing_refuses() {
    let (r, c) = (e(1), e(2));
    let (a, b, s, t, far) = (v(1), v(2), v(3), v(4), v(5));
    for ends in [[(t, s), own(far)], [own(far), (t, s)]] {
        let holds = half(&[(r, ends)], &[(b, c, r)]);
        let at = SplitCrossings::of([(r, [a, b])], [(r, s, c)], [holds, half(&[], &[])]);
        assert!(refuses(&at.sense(0, t, (r, s))), "{ends:?}");
    }
}

/// **A lost record refuses, and passes for no touch**: a vertex that holds
/// neither piece says `Outside` only where the other half holds both.
#[test]
fn a_crossing_whose_pieces_no_half_accounts_for_refuses() {
    let (r, c, x) = (e(1), e(2), e(3));
    let (a, b, s, t) = (v(1), v(2), v(3), v(4));
    let none = || half(&[], &[]);
    let first = || half(&[(r, [own(a), own(s)])], &[]);
    let second = || half(&[(c, [(t, s), own(b)])], &[]);
    let read = |here, there, cuts: &[_]| {
        SplitCrossings::of([(r, [a, b])], cuts.iter().copied(), [here, there]).sense(
            0,
            v(9),
            (r, s),
        )
    };
    let cut = [(r, s, c)];
    assert!(refuses(&read(none(), none(), &cut)), "neither half");
    assert!(refuses(&read(none(), first(), &cut)), "one piece is lost");
    assert!(refuses(&read(none(), second(), &cut)), "the other is");
    assert!(refuses(&read(first(), second(), &[])), "no cut is recorded");
    // Both ends at the crossing, and joins that lead to neither piece.
    let astray = half(&[(x, [(v(5), s), (v(6), s)])], &[(b, c, x), (a, r, x)]);
    let at = SplitCrossings::of([(r, [a, b])], cut, [astray, none()]);
    assert!(refuses(&at.sense(0, v(5), (r, s))));
}
