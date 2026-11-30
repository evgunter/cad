# The problem: what a definite sign over a face holds

You are a designer. Read `docs/prompts/designer.md` in full first; it binds
this work. This page states the problem and where to look. It proposes no
answer: the options are yours.

## What needs deciding

`crates/geom-core/README.md`, "Float rounding", says what a verdict's lever
is. The lever bullet: a definite sign reads its lever from below, a Zero
from above, and a reader that acts on every sign reads both. The
consumed-extent bullet (as PR 7634 words it on this tree): where a verdict
reads its datum is derived from the extent, and "Its lever is the extent's
far distance from that point; the least over all points is not owed."

A review has demonstrated that this is true for a Zero and false for a
definite sign when the verdict is on the turn between two faces (or a face
and a plane), read at one point `o` of a face and used over the face. The
two then differ at a point `p` by `sin θ · dist(p, A)`, with `A` the turn's
axis through `o`, not by `sin θ · |p − o|`. Since `dist(p, A) ≤ |p − o|`,
the far distance from `o` bounds the departure from above and not from
below. On a face long along `A`, a definite sign levered at the far
distance says the two part by more than the band where they are inside it
everywhere.

Two mints read it so, on main today (base and head of the reviewed PR read
alike), and refuse bodies that have answers:

- the split's whole-face mint, `splitting::parallel_face::face_alignment`
  on `FaceReach`'s two reaches from the vertex;
- the boolean's one-carrier read in
  `crates/topo/src/boolean/carrier_pair/verdict.rs`, over a ball enclosing
  both faces, read from above, which also mints `PairVerdict::Apart`, a
  definite sign, at that lever.

Decide what a definite sign over a two-dimensional extent is and holds,
what it is read from so that it is true of the extent, and what the
ratified text then says. The text is Ev's to change: say exactly which
sentences change and to what.

## Why it goes to Ev

The sentences are PR 7634's, answered by Ev on 2026-11-24: "this phrasing
is a little concerning--is this invalid for some valid possible
consumers?", and then "this state seems like an improvement, though i'm
still not sure if it is fully sound. it can go ahead and we'll see if the
reviewers find any issues, i guess". A reviewer has now found one. Ev is
fluent in differential geometry, probes asymmetries and fudged invariants,
favours structural enforcement over run-time discipline, and prefers text
that says what a thing is.

## Where to look

This worktree is the reviewed head of PR 7931 plus the review's commit
(`e876ea0b5`). It holds PR 7634's sentences.

- The review: `analysis/oneround/whole-face-verdicts/review-report.md`,
  its M-2 and its section "The three sentences". Its M-1 (a graze at a
  cone's apex levered over the face where it is used along a ruling) is
  already ruled and is not the question, but it is evidence about "the
  extent it is used over".
- The probes: `crates/topo/tests/review_wfv_probes.rs`
  (`probe_hinged_slabs`, `probe_strip_and_tool`), their outputs under
  `analysis/oneround/whole-face-verdicts/review-mutants/`.
- The text: `crates/geom-core/README.md`, "Float rounding", both bullets.
- The mints: `crates/topo/src/splitting/parallel_face.rs`;
  `crates/topo/src/boolean/carrier_pair/verdict.rs` and
  `carrier_pair.rs`; their consumers in `splitting/rules.rs` and the
  boolean's pair doors.
- The row: `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`
  on `origin/oneround/orchestrator`.
- In flight, read with `git show origin/<branch>:<path>` or
  `git diff origin/main...origin/<branch>`:
  - PR 7619, the turn lever, approved by Ev: "a lever is known from both
    sides; a definite sign about a known line is levered from that line"
    (`origin/oneround/ev-lever-two-sided` for the text,
    `origin/oneround/turn-lever` for step 1's code).
  - PR 7926, with Ev, one record per set of faces
    (`origin/oneround/ev-one-record-per-set`: `crates/topo/README.md`
    `[topo.one-record]`, and its change to the consumed-extent bullet's
    middle clause). Its rule sends a pair that a definite reading rules
    out to the distinct-carrier lane.
  - PR 7942, `origin/oneround/sector-departure`: the departure record, the
    corner's arm as a named type, the both-bounds door.

## What is not known

- Whether a false definite sign reaches any consumer that builds on it
  rather than refuses. The probes show refusals only.
- Which other readers lever a definite sign over a two-dimensional extent
  from one point: the census's and editor-core's readers,
  `merge_faces::faces_continue`, `one_record_across`, the link's fan have
  not been read for it.
- Whether the same holds for an extent that is not planar, or for a datum
  the text fixes by a carrier's form (an apex, a centre).

A third probe in the review (a slab 100 deep, turned 0.5ε per unit: the
face truly parts from the plane by 50ε, and the split refuses
`ConsecutiveOnSectors` a body wholly below the plane) is a different
defect, filed apart. Say so if you find it is the same one.

## How to work

- Work only in this worktree; push nothing; commit nothing.
- No helper agents.
- Write scratch files only under the private directory you were given,
  never in a shared scratchpad.
- You may run the probes if a claim of yours rests on a run. A cold build
  of topo takes 16 to 20 minutes and other builds share this machine: use
  the `CARGO_TARGET_DIR` you were given in every cargo call, wrap cargo
  in `local-scripts/with-build-slot.sh`, never pipe it through `tail`,
  and prefer reading the committed probe outputs.
- Write your report to the path you were given, in the two sections
  `docs/prompts/designer.md` asks for, 150 lines at most. Do not name
  yourself, your model or any other lane in it.
