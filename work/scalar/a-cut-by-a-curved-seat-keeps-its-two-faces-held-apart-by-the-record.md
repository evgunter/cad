---
id: a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record
kind: issue
title: An op that joins two pieces seated along a curved face builds the seat in as a crack, and returns it as sound
status: closed
opened: 2026-11-09
closed: 2026-12-25
priority: P0
cost: M
refs: [a-declared-wall-is-read-only-by-a-vertex-crossing-it, a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections, the-census-cannot-record-a-curved-seat-between-two-solids, a-seat-held-apart-across-two-shells-of-one-solid-passes-the-gate]
---

## It is live, through public doors (2026-12-25)

A pin of its bore's own radius stands in a bored block: one operand of two
solids, finished with no record handed in. A clamp round the outside, clear of
the bore, unites the two. Measured on main at `da1eed6f35`, in both operand
orders:

| Pin | The operand, by `validate_pseudomanifold` | The union | The result, by `validate_pseudomanifold` |
|---|---|---|---|
| of the bore's radius | 2 solids, no record, 20 findings | `Ok`, 1 solid, 1 shell | **9 findings** |
| the same, with a square head on the block's top | 2 solids, no record, 40 findings | `Ok`, 1 solid, 1 shell | **29 findings** |
| short of the bore by 1e-6 | 2 solids, valid | `Ok`, 1 solid | valid |
| loose, 0.3 in 0.4 | 2 solids, valid | `Ok`, 1 solid | valid |

So this is `an-op-does-not-see-an-operands-unread-contact` for a curved seat.
The result gate reads the flat pairs of two pieces that an op joins
(`crates/topo/src/boolean/ops.rs`, `Held::joined`, PR 11129), and passes over
the curved ones.

## What decides it

**The contact is read from the two faces, as the census reads it**, and not
from a class that the record carries. `[topology.records]` says so: a record
has no stored granularity, and whether a contact is a point, a curve or a patch
is read from its two cells' geometry. The gate already does this for a flat
pair. So the question below is answered by its option 2, and no class is
stored.

## Done when

An op that joins two pieces of one operand whose curved faces lie on one
carrier, facing each other, refuses typed unless the two are certified to share
no area. A pin that touches its bore along a line, one short of it, and one
seated elsewhere on the same carrier still build. A row pins each.

## History, as SEAL filed and narrowed it

Filed by SEAL's lane on PR 6613's fix pass, from R2's review (by
inspection, not executed: the lane did not build a coaxial fixture).

## What

On main, `cap − seat` (the bolt on the plate, its seat recorded, cut
from a cap that covers the whole of the bolt's foot) built a silently
wrong body. It was one solid of 11 faces, volume 0.168. Its floor was
the bolt's foot reverted and lying on the plate's top reverted, inside
one shell, held apart by the carried record, so tier 3 and 3′ passed
it. PR 6613 refuses that shape at the result gate
(`ops::Held::apart`): a shell that holds both faces of a carried area
record refuses `ToolSeatCrossed` in a cut by the record's holder, and
`TouchesItself` otherwise.

The gate reads only a record of two **planar** faces
(`crate::contact::area_record`), because a curved record may be a
tangency along a line, which tier 3′ reads inside one shell (`sweep`'s
`face_face_touch`, a rod resting on a plate, bridged). So where the
tool's seat is curved, the same body is still built:

- a shaft in a bore, the seat the shaft's wall and the bore's;
- cut from a block covering the whole seat, or one that crosses the seat
  by faces alone, as the cap does;
- with no vertex of the cut part on the seat, so the vertex pass reads no
  wall;
- the result keeps the bore's wall and the shaft's wall, both reverted,
  on each other inside one shell.

## Done when

A coaxial fixture (a shaft in a bore as a `⊔`, its seat recorded) cut
from a block that crosses the seat by faces alone either builds the
op's body or refuses typed. The gate must tell a curved area record
from a tangency without re-deciding the carriers (the carry's lineage,
or the record's own backing), and a row must pin the outcome.

## Dispatch (2026-11-10)

Branch `seal/curved-seat`. Review tier: **single, FULL**. The fix closes a silent wrong body, so correctness is at risk: a gate that refuses too much would refuse a rod resting on a plate, and one that refuses too little leaves the wrong body in place. The direction is the row's own ("the record's own backing"): the carried record's class says whether it holds two pieces apart over an area (`Rest`, one carrier) or along a tangent locus (`Tangent`, distinct carriers), with no carrier re-decided. The lane executes the coaxial fixture before anything else, since the defect was found by inspection.

## Lane findings (2026-11-10): reproduced, and the dispatch's mechanism does not exist

The lane stopped before building, as it should have. The dispatch claimed the carried record knows its class. It does not: the orchestrator had checked that `ContactPair { a, b, class }` exists, not that the gate is handed one.

**Measured on main `06840491a5`:**
- **The fixture:** a plate `bored_block_of_arcs(2, 2.0, 0.5, 0.4)` bored at (1, 1), r = 0.4; a shaft `cylinder_of_arcs_at(2, 0.4, (1, 1), z −0.5..1.0)` turned 90° about its axis, so its seams are off the bore's; the two grafted into one body of two solids. The block `[0.4, 1.6]² × [−0.2, 0.7]` covers the whole seat with no vertex on it, and is cut as `block − ⊔`.
- **The wrong body:** one solid, 16 faces, volume 0.374938, with both faces of all four records in one shell. Nothing refuses. The right body is two solids of the same volume, so a volume check cannot see it.
- **The planar control:** a square peg in a square hole refuses `ToolSeatCrossed { record: 0 }`.
- **Flush shaft (z 0..0.5):** one solid in two shells, 18 faces, volume 0.576; the right body is two solids. Each record's two faces lie in *different* shells of one solid, so a gate that checks shells misses it even once curved records are read. Filed as `a-seat-held-apart-across-two-shells-of-one-solid-passes-the-gate`.
- **Arcs aligned with the bore's seams:** refuses `CarryRefused { Unread }`, because two hand-made pairs touch only along a seam.
- The probe is kept at `/tmp/claude-0/-home-user-cad/1dc20da4-ec95-5f44-ba30-f41a85f77ec3/scratchpad/seal-seat-probe.rs` (session scratch; re-derive it from the numbers above).

**Why the class is not there:**
- In `Held::apart` (`crates/topo/src/boolean/ops.rs` ~5705), `carried` is `CarriedRecord<FfContact>`, and `FfContact` holds `{ a, b }` only (`boolean/mod.rs` ~775).
- `ContactRecords::carried()` (`records.rs` ~610) builds it from the record's cells.
- The class lives in the backing row's `relation` (`SameOpposite` / `SurfaceTangent`), which the boolean is never handed.
- The ratified `[topology.records]` (`docs/DESIGN.md` ~889; `crates/topo/README.md` ~828) says a record carries "no stored granularity". Whether a contact is a point, a curve or a patch "is read from the two cells' geometry by the census (CONTACT-DESIGN C3)".
- `area_record` has a second caller, `vtxfac::pierced_and_paired` (`vtxfac.rs` ~144).

**Reachability, and why P2:**
- No door mints a curved area record today. The at-rest census returns `CensusUndecidable` for every curved seat pair (filed as `work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`), and a union merges two curved faces glued at rest.
- So the wrong body is reachable only through caller-supplied `BooleanInputs`. Even then the ⊔ operand fails tier 3′ under its own records (five findings).
- It goes live when the census can record a curved seat. Settle the design before that lands.

**The design question (weigh as a fork):**
1. **Carry the class from the record's backing.** `FfContact` or `OperandRecords` gains it, and `carried()` (52 call sites, including `editor-core` `eval/wire.rs` ~3401) needs the rows, and the op history for `Carried` chains. Arguably this is stored granularity on the carried form, against `[topology.records]`.
2. **Read it from the two faces as the census does.** `contact::area_record` takes `census::confirm_face_pair`'s routing (`census.rs` ~10813–10849): two planes, or `carrier_pair_relation` reading one carrier or in band, is an area; distinct carriers is a point or line touch. The census, the gate and `vtxfac` share that one function. This matches the ratified clause, but it re-decides carriers in the gate (against this row's "without re-deciding") and needs the senses to tell `Continuation` from `Rest`.
3. **Surface kinds alone.** Ruled out: two cylinders can be one carrier or tangent.

Either way, the gate likely compares solids rather than shells (the flush finding).

## Narrowed (2026-11-12): a cut no longer reaches it

`a-cut-across-its-tools-seat-leaves-a-sliver-between-the-seats-two-sections` landed the cut that reads its tool as material (`crates/topo/README.md` `[topo.cut-material]`, `crates/topo/src/boolean/material.rs`). A cut by a tool whose solids rest on each other fuses them on its face–face records before it cuts. A record of two curved faces is not taken as a glue, since it may be a line tangency, so the cut refuses `ToolSeatUnread` naming it, before any pass writes. The shaft through the bore and the flush shaft, cut by the block, are pinned at that refusal (`crates/sweep/tests/a_cut_by_a_curved_seat_refuses_its_material.rs`). The wrong body this row measured is no longer built by a cut.

What remains is an op that keeps the pieces: a `∪` that bridges a curved seat and joins its two pieces elsewhere, where `Held::apart` reads only planar records. `S − X` and `∩` keep both pieces and do not join them. The "Done when" now reads: a bridged `∪` of a curved seat refuses typed or builds the op's body, with a pinned row. A cut by a curved seat builds once the record's class can be read without a band decision; that is this row's open design question (options 1 and 2 above), now asked for the fuse rather than the gate.

## Closed (2026-12-25)

The result gate asks a curved pair of two joined pieces what it asks a flat one
(`crates/topo/src/boolean/ops.rs`, `Held::joined`;
`crates/topo/src/census.rs`, `opposed_rest`). A pair found to rest refuses
`TouchesItself`, and one that no reading parts refuses `JoinedRestUnread`. The
pin of the bore's radius and the headed one refuse; the short and the loose pin
build. The rows are in
`crates/sweep/tests/an_op_never_joins_two_pieces_that_rest_on_each_other.rs`.

Two faces on two surfaces, of one kind or of two, pass only where a known point
of each is past the band from the other's surface
(`crates/topo/src/census/off_surface.rs`). So a cone of almost no taper in a
cylinder's bore refuses, and so does a coin turned a few tolerances in its bore.
A pair with a spline face in it is not read, and passes only where a direction
parts the two: a loose spline peg refuses unread
(`work/atrest/a-loose-spline-peg-in-a-round-bore-is-not-certified-apart.md`).
