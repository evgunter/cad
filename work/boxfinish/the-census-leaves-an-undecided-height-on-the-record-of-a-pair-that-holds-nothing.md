---
id: the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing
kind: issue
title: The census leaves an undecided height on the record where every reading of the pair finds nothing, so a clean leaf is refused as final
status: closed
opened: 2026-12-24
priority: P1
cost: M
refs: [10719, a-census-edge-face-pair-leaves-its-attempts-under-each-sign-of-an-undecided-residual-on-the-record, a-leaf-is-refused-as-final-where-a-split-could-decide-it]
branch: boxfinish/the-census-leaves-an-undecided-height-on-the-record-of-a-pair-that-holds-nothing
closed: 2026-12-24
pr: 10922
---

Found by asking whether the census's edge against a face
(`pair_edge_face`, `crates/topo/src/census.rs:4828`) has what PR 10719
cured where a line is asked against a plane.

**It asks another question.** It asks which side of the plane each end is
on, and then whether the edge crosses the face, lies on it, or neither. It
reads both ends' vertices as they are stored, so it has no point to form at
`f64`, and in its answer no end speaks by its place: an undecided end is read under every
sign it can take. What it leaves on the record is wrong, in two ways.

**1. A pair that holds nothing leaves its undecided heights on the record.**
The heights are decided and logged first (`census.rs:4839`). Where no sign
finds anything, `read_undecided` answers `None` (`census.rs:4872`) and no
finding is pushed, but the escalations stay, and the pair is answered
`Unread`. The vertex against a face does the same (`census.rs:4588`). The
drive reads a node's first escalation before anything else, on a node that
built too (`log_read`, `crates/editor-core/src/drive.rs:2557`). One wholly in
the band's gap is final there, so the leaf is refused as a sliver.

**2. Where the pair is undecided, the start's height is logged before the
stop's, whatever each says.** A start in the gap at every member is final,
though the stop alone may clear the pair on a smaller box.

## The pose

At eps 1e-9 (`K` 10), one body of two solids: the unit cube, and a block
0.2 m wide in `y` over the middle of its top. The block's underside is
5 eps over the plane of the top at `x = -1`, and `h` over it at `x = 2`. No
vertex of the block is over the cube. The census alone was run
(`census_and_certify`), with `h` a parameter of `Sym<Interval>`:

| `h`, in eps | the census finds | first on the record |
|---|---|---|
| 45, at `f64` | nothing | a height of 5 eps, undecided |
| 31 to 60 | nothing | a height of 5 eps, final |
| 2 to 60, the block first in the body | 24 refusals | the start's 5 eps, final |
| 2 to 60, the cube first | 24 refusals | another pair's height, 3 to 42 eps, not final |

So over 31 to 60 eps every member is clear, the census says so, and its
record says final (1). Over 2 to 60 eps the upper half is clear, and whether
the leaf is divided turns on which solid the body holds first (2). With the
block's far end over the cube, at `x = 0.1`, the clear box still reads final.
A block wholly beside a triangular top, 5 eps over its plane, finds nothing
and leaves 18 undecided heights, a vertex's first.

**Driven.** The two assembled, then a union of the assembly alone, or a
subtract of a corner from it: over 31 to 60 eps the drive certified nothing
and refused the box in one leaf, `SliverTerminal` at
`topo::CensusRead::EdgeFace`. Both build at `f64` and over the box. With the
block's near end 50 eps up and not 5, both certify whole. The assembly alone
certifies: its node holds no census reading. It costs certified mass, never a
wrong certificate. None of the known draws is attributed to this.

## What was built

`pair_under_signs` (`census.rs`) reads a pair with an undecided height as one
question of the reader door (`k_stats::ask`), for the edge against a face and
the vertex against one.

- **Clear where every sign that the heights can take reads clear**, and then
  nothing is left on the record. It is the signs' own answers that say so,
  and not that nothing was found: a contact that is on record finds nothing
  and leaves the pair open. Two opposite signs whose lever is within eps
  place no crossing, and read clear, where they read undecided before.
- **One escalation otherwise**, of the reading that `speaks` names. The
  refusal is final only where one height is in the gap at every member, the
  other is too or is nowhere past the band, and all that the signs left
  undecided is final. No order enters.
- The attempts under each sign leave nothing, which is
  `a-census-edge-face-pair-leaves-its-attempts-under-each-sign-of-an-undecided-residual-on-the-record`.

A boundary chord of undecided length has the first fault and another cure:
`a-boundary-chord-of-undecided-length-stays-on-the-record-where-it-cuts-nothing`.

The other reader that PR 10719 named, `one_record`'s `boundary_pieces`, has
neither fault. It asks how far two planes part over a face. Its point is
formed at `f64`, but it is read against the difference of two normals that
are parallel to the band, so its rounding is of second order
(`PlaneGap`, `crates/geom-brep/src/plane_gap.rs`), and it names a cell by the
size of its gap, not by its place.
