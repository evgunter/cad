---
id: a-union-panics-where-an-assembly-covers-a-wall-its-flush-half-also-lies-on
kind: issue
title: A union of a block with an assembly of its own lower half and a neighbour over one wall panics in Holdings::of_records
status: open
opened: 2026-12-24
priority: P1
---

Found by a reviewer of PR 10367 (UX), whose random edits reached it; nothing
of that PR is involved. **It panics on main at 51c577cb3.**

    crates/topo/src/boolean/holdings.rs:329
    a dropped B face FaceKey(6v1) is held by kept face FaceKey(6v1), whose
    operand face (0, FaceKey(6v1)) the result holds no piece of, though the
    boolean keeps every kept face

through `Holdings::of_records`, `ops::boolean_op_given`, `nary::run_members`,
`nary::nary_placed`.

## The shortest document

A block, united with an assembly of its own lower half and a copy of the whole
block that covers one wall:

```rust
use crate::fixture::{self, insert, len, on_frame, square};
use editor_core::{Bodies, DocumentId, EvalOptions, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;

#[test]
fn a_block_unites_with_an_assembly_of_its_half_and_a_neighbour() {
    let block = |doc: ProfileDoc, height: f64| {
        let (doc, profile) =
            on_frame(doc, [0.; 3], [1., 0., 0.], [0., 1., 0.], vec![square(0., 0., 0.5)]);
        insert(doc, Node::Extrude { profile: profile.into(), distance: len(height) })
    };
    let bodies = |of: [RecipeNodeId; 2]| Bodies::spelled(of.map(Into::into).to_vec());
    let doc = ProfileDoc::empty(DocumentId::derive("half-and-neighbour"), Tol::witness());
    let (doc, whole) = block(doc, 1.0);
    let (doc, half) = block(doc, 0.5);
    let (doc, half) = fixture::stood_in(doc, half, whole);
    let (doc, beside) = fixture::slid(doc, half, whole, [-1., 0., 0.]);
    let (doc, both) = insert(doc, Node::Assemble { members: bodies([half, beside]) });
    let (doc, joined) = insert(doc, Node::Union { members: bodies([whole, both]) });
    let ev = fixture::run(&doc, &EvalOptions::default());
    assert!(ev.node_error(joined).is_none(), "{:?}", ev.node_error(joined));
}
```

What it needs, one change each:

- **Builds:** the union of the three without the assembly; no neighbour; a union
  in place of the assembly; a subtract or an intersect in place of the outer
  union; the neighbour one more block away, or raised by 0.25. (The last two
  were run on PR 10367's head and not on main.)
- **Refuses, and does not panic:** the whole block in place of the half; the
  neighbour moved 0.25 along the wall (that head only).
- **Still panics** (that head only): a half 0.25 high; the neighbour on any of
  the four sides.

## Likely cause

Read, and not traced. A's wall is kept against the half's wall that lies on it,
so a `SubstitutedFace` row names A's as the holder. The neighbour covers that
same wall whole, so the union drops it as interior. `of_records` takes a face
kept in one contact to be in the result, and here it is not. So the row may have
to be read as lost, and it is not enough to make the panic a refusal. Whether
the solid under it is right was not looked at.

## Beside it, not reduced

Seen on PR 10367's head, with the assembly as the first member of the union:

- a narrow neighbour refuses with "A/B lockstep invariant violated: every chord
  arc separates a loose scaffolding pair";
- a neighbour half as high refuses with "classification invariant violated: a
  vertex at a shared point is the In end of one null edge".

## Priority

P1, by the precedent of `the-nary-door-panics-on-an-accumulation-face-with-no-member-lineage`:
a normal verb is answered with a panic. The overlap is not one that a person
would often draw.

**Closing test:** the document above returns a body or a typed refusal, as a row.

## A second sighting

A reviewer of PR 11074 met it with two assemblies of bricks, none of whose
solids overlap, at that PR's merge base (91b1e93a0) and at its head:
`(⊔ of two bricks apart) ∪ (⊔ of two resting bricks)`, x, y, z spans
a = [(2,4),(0,1),(1,4)], [(1,4),(2,3),(0,3)] and
b = [(2,4),(2,3),(1,2)], [(0,4),(1,2),(0,4)].

## In the kernel alone (2026-12-25, a BYPIECE lane)

Three bricks reach it in one run of the pair Boolean (`ops::pair_run`), drawn by
`crates/topo/tests/a_boolean_of_overlapping_solids.rs` on
`bypiece/boolean-per-solid-2`, about one round of flush draws in 170:

| `a` | the assembly |
|---|---|
| [2, 3] × [2, 4] × [3, 4] | [2, 3] × [3, 4] × [3, 4] and [0, 2] × [2, 4] × [3, 4] |
| [0, 2] × [0, 3] × [3, 4] | [0, 2] × [2, 3] × [3, 4] and [0, 2] × [3, 4] × [2, 4] |

(Each draw had a third brick, left out here because it touches neither; the
two-brick form was not run by itself.) That row's unions skip flush draws for
this, and cite this row.

## 2026-12-29 — three bricks reach it (BYPIECE)

`[3, 4] × [2, 3] × [2, 4]` united with the assembly of
`[3, 4] × [3, 4] × [2, 4]` and `[3, 4] × [1, 3] × [3, 4]`, through
`topo::boolean_op_with`.
