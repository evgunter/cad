---
id: a-rest-whose-area-is-not-read-finishes-with-no-finding
kind: issue
title: Two opposed faces whose shared area the census does not read are left to their cells with no finding, and a union builds the seat in as a crack
status: closed
opened: 2026-12-25
priority: P0
cost: M
closed: 2026-12-25
pr: 11106
---

`docs/DESIGN.md` `[failure]`: a cap decides whether there is an answer, never
which. `opposed_area` (`crates/topo/src/census.rs`) asks the region door what area
two opposed faces on one decided carrier share, and drops its refusal. Where the
faces' own reading does not prove them apart, `planar_face_pairs` leaves the pair to
the sweeps of its cells, and nothing is found. The aligned pair beside it is a
finding (`found.unread.push`).

**A wrong body, at the bound's own value** (the review of PR 10977, its finding 1).
Two bars at rest across each other, flush at a corner, the far end of each a half
circle of chords. The tool is both through `finish_assembled`. The target is an L
that joins the bars away from the seat.

| Segments of the two seat faces | Census | The union of the L and the tool |
|---|---|---|
| 64 + 64 | no finding, one face pair | refused, `TouchesItself` |
| 67 + 67, past `WITNESS_SEGMENT_CAP` (128) | no finding, eight lower cells, no face pair, `Bar::Tier3Prime` | builds one solid with the seat left inside it as a crack: 150 faces for 148, area 120.711 for 118.711 |

`Held::apart` (`boolean/ops.rs`) is the guard that is lost: it looks for the face
pair's record. `boolean/nary.rs`, `boolean/material.rs` and `boolean/vtxfac.rs` read
face pairs too. A slab less the same tool refuses as `EdgeInFace`, "a kernel defect;
report it".

**The same crack with no bound** (its finding 10): three two-bar tools with true arcs
have findings at the census and no record of the face pair, finish at `Bar::Tier3`,
and a union with an L builds the crack.

**Closed where** two opposed faces on one decided carrier whose shared area is not
read are recorded as the rest that they are, or are a finding that carries the
region door's refusal.

## Closed by PR 11106 (2026-12-25)

One question, `rests_over_area` (`crates/topo/src/census.rs`), says whether two opposed
faces on one decided carrier share an area: the region door in either frame order, and
where it refuses, a point certified strictly inside both faces. Where neither answers and
the faces are not shown apart, the pair is a finding that carries the region door's
refusal.

**Left to other rows.** An operation still reads no contact that an operand's census left
open, and joins the operand's pieces across it:
`an-op-does-not-see-an-operands-unread-contact`. A joint on record still clears a whole
curved wall: `a-vf-record-defers-a-whole-curved-face-pair-at-the-backstop`.
