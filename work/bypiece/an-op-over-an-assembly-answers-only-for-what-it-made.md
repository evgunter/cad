---
id: an-op-over-an-assembly-answers-only-for-what-it-made
kind: issue
title: After an op over an assembly, cells carried unchanged between two pieces keep their meeting unread, the op reads what it made once (a touch recorded, an overlap from added material reported), and nothing but records rides the body (Ev, PR 7068, decision 3)
status: parked
opened: 2026-11-18
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding, a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool, the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean, a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census]
blocked_on: [the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean, the-at-rest-gate-certifies-embedding]
---


## Ruling

Ev on PR 7068 (2026-11-18), its third decision as rewritten after Ev's
three questions: "1 is good, the rest of 2 is good, 3 is good"; on the
fillet, "yes, new interference finding at the fillet, no refusal"; on
an overlapping assembly as a cut's tool, not a rule ("the same as
cutting by one of the interfering parts and then the other"). The text
is `docs/DESIGN.md` `[topology.tiers]` (the finished-body paragraph),
`[operations.operators]` and `[topology.records]`. The PR body holds
both designers' final texts with their worked cases.

## The rule

An assembly (`⊔`) keeps its pieces separate: a touch between them is
recorded, an overlap is reported as an interference finding and never
refused. When a later op (a Boolean, a split, a shell, a blend) is
applied to the assembly:

1. **Carried, not read again.** Between two result solids that descend
   from different pieces of one operand, cells the op carried
   unchanged keep the meeting they arrived with. A recorded touch
   keeps its record, carried through the op's lineage. A reported
   overlap stays the `⊔`'s finding, reported once, where it was. No
   gate reads that pair again.
2. **What the op made is read once against the other pieces.**
   - A touch along cells the op minted or moved is the op's own
     record, citing the op. `−`, `∩`, a split and a shell cannot make
     an overlap between pieces, but can leave a bare touch where the
     tool's boundary passes through the curve where two pieces' skins
     cross: two bars crossed and overlapping at the centre, the centre
     cut out, leave four stubs touching along four edges the cut made.
   - A wall cut where the pieces already overlapped (a hole wall, a
     shell's cavity wall) is the old overlap. Nothing new is said. Old
     or new is read off the operand, which the op holds.
   - Where material the op added to one piece overlaps another (a
     fillet filling a concave corner that reaches the neighbouring
     piece), that is a new interference finding at that op, never a
     refusal. `fillet(p ⊔ q)` is `fillet(p) ⊔ q`.
3. **A solid that crosses itself never passes**: a `∪` whose added
   material fuses two overlapping pieces into one solid refuses on the
   per-solid embedding certificate.

Nothing rides the finished body for this but its contact records.

## Where the code stands (read by the designers, not run)

- `wire_subtract` sends a `⊔` operand through
  `editor_core`'s `distribute::assembled`, which sets a fresh
  `product::Census` over the cut pieces: every pair is decided again.
  That is the measured defect of
  `work/bypiece/a-cut-distributed-over-a-seat-re-decides-the-seat-and-reports-its-split-tool.md`
  (P1: `(bolt ⊔ plate) − pin` raises one finding to six), and
  `work/bypiece/the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean.md`
  retires the distribution for the kernel's whole-body op.
  `work/heldrecords/a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census.md`
  is the same subject. This row's rule is their "done when".
- `wire_shell`, `wire_split` and `wire_blend` take the assembly whole.
- Lineage: the Boolean's `holdings` and `Shelled::lineage` state which
  operand cells a result cell holds. Split merges its operand's solids
  before cutting and states no solid-to-piece descent; blend's
  (`blend/naming.rs`) was not read through.
- `fillet_edges` and `chamfer_edges` are generic over the finished
  body, with no one-solid refusal found.

## Waits on

`embed/records` (HELDRECORDS's first unit): the finished body holds its
records and every door carries them through its lineage. The read in
point 2 is over that lineage.

## Facts the unit settles first

- Whether each door's lineage tells a carried cell from one the door
  minted or moved, and which operand piece a result solid descends
  from.
- Whether the census tells a bare touch from an overlap at a made cell
  on curved pieces (planar it does, `rest::judge`).
- Whether a door can read "did these pieces already meet here" for a
  face that is part old, part new.

## Pins

- An overlapping assembly cut, met, split and shelled finishes with
  one interference finding, at the assembly, and no gate read between
  carried cells of different pieces. Mutant: the gate reads that pair.
- The crossed bars with the centre cut out give four edge records,
  each citing the cut.
- `(bolt ⊔ plate) − pin` reports one finding, not six.
- A `∪` fusing both overlapping pieces refuses with an embedding
  finding.
- A fillet whose added material reaches the neighbouring piece
  finishes, with a new interference finding at the fillet.

## The first facts, read on main `b4d0615bba` (EMBEDGATE, read-only lane, 2026-12-06)

Read from code, not run. PR 7124 put records on the finished body; "waits on `embed/records`" no longer holds.

1. **Lineage per door.** `topo::Lineage` (`lineage.rs`) keys input cells to `Fate::{Kept, Substituted, Divided, Removed}`; `Lineage::from_source` tells a cell moved under its key. It says nothing about solids.
   - **Boolean** (`boolean_placed`, `nary`): publishes no `Lineage` (one is built inside `ops::carried` for carried records' cells and dropped). Made-vs-carried is derivable from `BooleanNaming` (fragment, seam, merge rows), `Holdings` and `FaceDescent::source`, with no named reader. **No solid descent** (a piece bounded only by tool faces, inside a hollow tool, has no operand face to read it through). Sure.
   - **Shell**: `Shelled::lineage` tells kept, divided, minted, removed and moved; `ShellNaming::thickened` maps solids. Sure.
   - **Split**: `SplitResult::lineage` tells made from carried; **no solid descent**, since `split` files every shell under one solid first and `topo::pieces` re-sorts. Sure. (Since PR 9739 the split keeps each shell's operand solid inside the door, `OperandSolids` in `splitting/mod.rs`, for its own nesting and piece sort; it still publishes none.)
   - **Blend**: `BlendNaming::lineage` with `from_source` tells carried, moved and minted; solid keys kept in place. Likely.
   - **Editor `wire_subtract` → `distribute::assembled`**: pieces are known by construction (`Assembled::arrival_of`), but the reassembly's fresh `product::Census` decides every pair again (the 1 → 6 findings defect), and the ⊔'s cross-piece records are dropped (`Operand::units` takes no doc).
2. **Touch or overlap on curved pieces: partly.** Planar `link::rest::judge`; a planar link against a sphere or cylinder face interior via `rest::by_round`. Two round faces, a curved face at a corner, cone, torus and spline faces read `TouchUnread::Curved(..)`, which the census renders `Undecided`; curved edge–edge meetings are found (`census/curved.rs`) but not sided. So the fillet case and curved crossed bars read unread today.
3. **"Did these pieces already meet here" for a part-old face: no.** Touches re-land through the records carry (`ContactRecords::carried_through`, `landings`); overlaps are recorded nowhere (`Censused.findings` is dropped; the editor's census keeps them at the ⊔ node), `AtRestBody` keeps no arrival map, and no code asks the operand whether a new cell lay inside another piece (`solid_contain` is the nearest machinery).
4. **Records through each door** exist (Boolean `Ledger::carried` with `minted_meeting` deciding a meeting of minted cells only where a record already sat; shell `carried_through`; split `Sides::carried_across`; blend `carry_contacts`; ⊔ `graft_finished`). The gate confirms records (`census::confirm_only`) and searches for no meeting. The gates of the whole-assembly doors (shell, split, blend) do not read a carried pair again, but the product's census did: their results did not say that a door had decided their pieces, so it read each as one arrival and reported every meeting inside it (run at `1002ace14b`: 36 could-not-look findings for the shell of the crossed bars, five for its split across x = 0.25, 14 for its far fillet). Split and shell now say which pairs of solids they decided and read the cells they made; the blend does neither yet, so a fillet's added material is read by nothing.
5. **Coupled work, live 2026-12-06:** HELDRECORDS `nested-cut` (`a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census`, same `distribute.rs`), `records-on-operand` (`BooleanInputs`), `zip-stale`, PRs 7421 and 7481, and its held gate flip (`the-gate-raises-no-unbacked-meeting-…`), which needs the carried-pair exemption in place before finishes search for meetings. TALLY's distribution retirement needs the Boolean's solid descent.
6. **Lane C** is needed only for pin 4 (a `∪` fusing overlapping pieces refuses).

**The cut, from these facts:** (A) kernel solid descent for the Boolean and split; (B) one reader of made-vs-carried cells per door; (C) the distribution keeps the ⊔'s records and reads only made cells (after A, B; beside HELDRECORDS' `nested-cut`); (D) a made-cell read at shell, split and blend, planar first, with a findings channel the shell and blend lack; (E) pin 4 after lane C; (F) first, probes: the split of an overlapping ⊔, and a Boolean whose A holds two crossing solids, through `topo::pieces::sort` (two crossing `Outer` shells may refuse `PieceSortError`; read, not run).

## Probes of ops over an overlapping `⊔`, run (EMBEDGATE piece F, 2026-12-06)

Run through the document (`Node::Assemble`, `Split`, `Subtract`,
`Union`, `Intersect`, `Shell`, `Fillet`), at f64 and at Interval; pinned
in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`. The
operand: crossed bars `x` 4 × 1 × 1 and `y` 1 × 4 × 1 from z 0.25,
interiors overlapping in the centre cell, `x ⊔ y` (2 solids, 8, one
interference finding). Volumes are each solid's, summed; every build
had the volume the pieces give separately, so **no silent wrong answer
was found**.

| case | today (f64 / Interval) | the rule | row |
|---|---|---|---|
| split across x = 0.25, across z = 0.5 | builds both sides, 2 solids each, right volumes, the `⊔`'s 1 finding | same | holds |
| split of a tee (`y`'s end inside `x`) across y = 0 or z = 0.5 | refused `Split(Pieces(Overlapping))` at both; across x built. Since PR 9739 builds across y, z and x, piece by piece | builds, piece by piece | holds (`a-split-of-an-overlapping-assemble-refuses-its-pieces-as-overlapping`, closed) |
| `⊔ − t`, `⊔ ∩ t` (t through both) | builds by piece (2 solids, 4.25 / 3.75), **2** findings: the cut's census decides the overlap again | 1 finding, at the `⊔` | TALLY `a-cut-distributed-over-a-seat-…` (this row's pin 3) |
| `⊔ ∪ t` (t through both) | refuses `JoinDesync` at both; `x ∪ t`, `y ∪ t` alone build | refuses on the embedding certificate | pin 4, piece (E) |
| `⊔ ∪ t` (t reaching `x` only) | builds, 2 solids, the `⊔`'s 1 finding | same | holds |
| centre cut out | 4 stubs, 6.0; 4 edge–edge records + 8 vertex–edge at their ends, each citing the cut's own decided rows; the `⊔`'s 1 finding | four edge records citing the cut | holds at the editor door: the distribution's census reads the made cells (the "read by nothing" of fact 4 is refuted here; it holds at the whole-body doors) |
| shell of the `⊔` | f64 builds, 2 hollows, 1 finding; **Interval refuses `CavityCrosses`** (each bar alone builds there) | builds | SHELL `a-shell-of-an-overlapping-assemble-refuses-cavity-crosses-at-interval` (P1) |
| fillet of `x`'s far edge | builds, 2 solids, 1 finding | same | holds |
| fillet of an L's concave edge reaching a neighbouring piece | builds at both, a new finding at the fillet | same | holds |
| kernel Boolean of a split side holding both crossed pieces | `−`/`∪`/`∩` t refuse `JoinDesync`; a slab through `x`'s piece alone refuses `SectionLoopMixed`; through `y`'s builds; the same slab builds against an apart side or one bar | the cut and the meet by piece | `a-boolean-of-a-body-whose-solids-overlap-refuses` (P1) |

What this settles for the cut: fact (F)'s suspicion holds for a tee and
not for the crossed pair (the sort's refusal is vertex-shaped); the
Boolean case is wider than suspected: the kernel whole-body Boolean
refuses any A whose solids overlap, so the editor's distribution
cannot retire for it until piece (A) lands. The interference findings
were read at f64 only.

## Evidence: a split built one shell crossing itself and the gate passed it (2026-12-22)

Found by `bypiece/split-of-overlapping-assemble` (PR 9739), which fixed
both splits; rule 3 and pin 4 are about the gate gap they went through,
which is still open. Both are planar, valid overlapping `⊔`s, through
the document:

- A tube 4 × 4 × 4 with a 2 × 2 bore `⊔` a rod 3 × 3 × 2 from z 1 that
  fills the bore and reaches into the wall, split across z = 2. On main
  `2a127ebccad` each side built **one solid of one 16-face shell crossing
  itself** (the rod's section had taken the tube's bore as a ring),
  volume right (33), and the f64 and Interval gates both passed it.
- The block 4 × 4 × 4 less a blind pocket 1 × 1 from z 2 `⊔` a rod
  1 × 2 × 2 through the pocket's floor, split by the plane x + z = 3.5
  (`fixture::plane_on_frame` through (1.5, 2, 2), normal (1, 0, 1)). At
  PR 9739's first head `c1ae8c4e` side 0 built **one solid of one
  18-face shell**, 39.5 (the block's slit ringed into the rod's
  section), and `finished()` passed it at f64.

Both are now the fixtures
`a_split_of_a_rod_filling_a_tubes_bore_keeps_each_section_its_own` and
`a_split_through_a_pockets_floor_edge_inside_a_rod_keeps_the_slit_its_own`
in `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`, which
build two solids a side. To reproduce the shell the gate passes, revert
`section_loops::may_hold` to `Ok(true)`: no tier-3 check reads a shell
whose faces cross each other (no embedding certificate is built).

## What is left (2026-12-26)

Pieces A, B and D are built, or in review (PRs 11130, 11327, 11330). Left:
piece C, `the-editors-distribution-over-a-seat-retires-for-the-kernels-whole-body-boolean`,
and piece E (pin 4), which waits for the gate of
`work/embedgate/the-at-rest-gate-certifies-embedding.md`.
