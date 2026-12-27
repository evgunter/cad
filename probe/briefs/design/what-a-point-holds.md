# Design question: what an operation reads about two solids at one point

You are a designer. Read `docs/prompts/designer.md` in full first: it binds you. Then `CLAUDE.md`, `docs/DESIGN.md`
(`[one-way]`, `[verdicts]`, `[intrinsic]`, `[simple]`), and `docs/ERROR-DESIGN.md` E6 and E12. Your model is not to be named in
your report, and neither is any guess at another designer's. Two designers have this same text. Neither sees the other's report
before both are in.

This page states a problem and the evidence. It proposes nothing. Two cures are named only because they were built or run and
found false; they are evidence, and no fence. The page is a hypothesis: check it against the tree (`origin/main`, 73d9257c580 or
later), and report a correction first.

## The question

Two solids meet at a point: a vertex of one lies on a vertex, an edge or a face of the other. A Boolean, a split and the check
of a finished body must each say how the two are arranged there. **What does the kernel hold about a solid at a point, what does
it ask of two of them there, and what of that may stand on the record of decisions?**

Two faults have been traced to this ground. Whether they are one question or two is yours to say.

## The setting, in the code's words

- A vertex's *star* is the cyclic list of its edges, with the *corner* of a face between each two (`crates/topo/src/star.rs`, its
  module doc in full; `star/{walk,place,cut,corner,order,run,departure}.rs`).
- A corner of half a turn or more is cut by one or more *dividers*, directions that no user drew and that are no edge of the body
  ("Every sector is convex in its own geometry"). `star/place.rs` moves a divider away from what is read beside it.
- Two solids at a point are read by *sector pairs*: `crates/topo/src/boolean/sectors.rs` (`PairStars::of`, `pair_search`),
  `boolean/vtxfac.rs`, `recl.rs`, `fate.rs`, `insert.rs` (`reconcile_shared`, `record_germ_dir`), and the join's pairing of ends.
- A check of a finished body reads corners too: `census.rs`, `census/` (`gather`, `tangent_sectors`), `link.rs`
  (`FaceSector::of_face`), `validate`.
- **The record.** Every decision that shapes topology is logged with its name and sign. A document is certified over a box of its
  parameters only if replaying it over the box answers every question, and answers it as the nominal build did (ERROR-DESIGN E6).
  A box on which a question is left open is split. A box whose record differs from the nominal's with *nothing left open* is
  refused for good, though no member of it is wrong. "Parts" below means that.

## Evidence 1: a direction that nobody drew decides what is on the record

Whichever way a divider is placed, the readings made against it are logged: whether a partner's edge lies in the piece on one side
or the other, whether two pieces overlap, on which side a germ runs. They name the cut and not the solids. Seen as written against
a divider: `EntersRead::Enters`, `SectorOrder2`, `SectorOrder2Arm`, `BoundSideRead::{SectorSideCurved, ChordSide}`,
`LinkRead::{Wedge, Ahead}`, `SectorPairRead::{CutOnRay, Overlap}`, `GermOrderRead::{Side, Order, Sense}`, `EndRunRead::At`,
`EdgeFacePose::PlaneRun`, `SpanRead::EndChord`.

Three rules for where the cut stands have been held against the record. All three part a box from its own members:

| Rule | What was found |
|---|---|
| main's: move a divider where a reading beside it is in doubt, the doubt read off the middles of the enclosures | parts a box from its nominal; two rows are red on main for it |
| the same, the doubt asked at the scalar itself (PR 11794, not merged) | a divider that was in doubt only through *another divider* moves at the nominal and not over the box, and nobody asks that question again, so nothing is left open. A unit plate 0.5 thick and a triangular post through it, footprint (0.346, 0), (0.589, 0.31), (w, 0.452), w = 0.3460000027 ± 1.3e-9 at ε = 1e-9: main certifies it whole, this refuses it for good |
| no doubt: every divided corner is cut again in its widest gap (run, not merged) | where two gaps are equally wide the choice between them turns on rounding. Of 171 drawn poses that the second rule certifies, 34 part with nothing open. A plain one: a unit plate 0.5 thick, a post 0.2 by 0.5 at x from 0.4 to 0.6, flush with the plate's front, z from -0.3 to 0.2, leaning by 0 ± 1e-9, `Intersect` |

- Members built at `f64` themselves record differently according to where the cut stands (`SectorPairRead::Overlap`,
  `EntersRead::Enters`). So it is not the box alone.
- For the third rule: 67 boxes that the second leaves open certify under it, and no `f64` pose was lost.
- `star/place.rs` says "It is a choice, and no body hangs on it", and `two_equal_gaps_leave_either_pick_as_clear` holds that a tie
  of gaps does no harm. That is so of the body, and not of the record.
- A divider can also stop a build at `f64`, where a partner's edge leaves within the band of it:
  `work/splice/a-corners-divider-along-the-partners-edge-in-band-refuses-the-corner.md` (P0). Kin:
  `work/sectarms/a-partner-cones-trace-is-not-among-what-a-flat-corner-is-cut-clear-of.md`,
  `work/lever/a-reflex-corners-turned-rays-read-at-the-lesser-bound.md`,
  `work/lever/the-sector-machinerys-defects-found-while-weighing-what-a-bound-holds.md`,
  `work/lever/the-bound-side-reading-takes-the-departure-record.md`.
- The review with its measurements: `git show 750cb4e88f83ad74faf941f3984bbf6dfe60929e:probe/briefs/11794/findings.md` (the
  orchestrator's decision at its end, for the third rule, was withdrawn after the 171 poses). Its probes:
  `git fetch origin review/a-cut-in-doubt`, `probe/11794/`.

## Evidence 2: a face is read by one corner where it has two

A solid's face can pass through one point twice: two of its corners, at two vertices of one place, on one face that touches itself
there. Every reader at such a point believes a face to hold there what its corner *at one vertex* spans. The pairs are gathered by
the point and then handed out by pair of vertices (`PairStars::of`), so no reader has all of either solid.

- Smallest document, the trace, the readers, and the counts:
  `git fetch origin cc8db4e73965810e84c512b4aab122f3c89ee5c6` and `git show
  cc8db4e73965810e84c512b4aab122f3c89ee5c6:work/boxfinish/a-boolean-at-a-point-where-a-face-touches-itself-refuses-most-operations.md`.
- In short: of 3,782 drawn documents 194 have such a face. No wrong body was seen. Most operations on them refuse. In a trial
  where the one pair of coincident corners asks the whole solid, five of the six operations answer far more often, and 3,588
  other documents come out byte for byte the same. The sixth moves on to
  `a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges`.
- The check of a finished body already gathers all of a face's corners at a point (`census::gather`, `link::FaceSector::of_face`).
  The Boolean does not.

## What an answer has to say

- what a solid is held to be at a point, and where that is read, once;
- what is asked of two solids there, and which of those questions go on the record;
- what becomes of the reading of a corner of half a turn or more, with curved faces, a cone's apex and a slit's tip among them;
- what the answer makes impossible: for each kind of evidence above, whether it can occur again;
- what becomes of the readers named above: the Boolean's, the split's, the check's;
- in what order it could be built, and whether any part stands by itself. (Cost does not rank the answers; the order matters since
  documents are refused today.)

## How to work

- You may read everything and run small things. **This machine has 16 GB and is shared.** Compile only if a claim that carries your
  answer needs it; then one build at a time, wrapped so:
  `flock /root/.local/share/cad-work/build.lock env CARGO_TARGET_DIR=/root/.local/share/cad-work/<your folder>-target CARGO_BUILD_JOBS=2 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 RUST_MIN_STACK=8388608 cargo …`,
  and never topo's or sweep's own test binaries.
- Work in a worktree of your own, which your prompt names. Change nothing on any branch, push nothing, comment nowhere, start no
  agents.
- Do not look at branches under `analysis/`, at `docs/DESIGN-FORK-LOG.md`, or in another worktree.
- Your final message is the report: at most 150 lines, as `docs/prompts/designer.md` section 5 says, the recommendation first.
