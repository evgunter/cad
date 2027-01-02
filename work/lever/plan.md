# LEVER — the plan

An orchestrator holds the track on `lever/orchestrator`.
Live state is `work/lever/log.md`'s tail and the item files beside this
plan.

Branch prefix **`lever/`**; away-channel tag `(LEVER orchestrator)`.
Branches cut before 2026-12-22 keep their `oneround/` names.

## Charter

A definite answer over a face or an edge is a claim that something
proves, and a lever is read from the geometry it is used over. The rule
is approved; this track makes the code read it, and shrinks the gates
that pin what does not (`scripts/gates/lever-doors.sh`, the `unsourced`
doors).

ONEROUND opened this track on 2026-12-22 by splitting along its question
(Ev, in chat). It keeps f64 rounding. Its narrative up to that day, this
track's included, is `work/oneround/log.md`: search it by PR number.

## What Ev has approved, and where the text is

The text lands with the code, on **`oneround/ev-definite-sign`, PR
7948's branch**, which is this track's integration branch: units branch
from it and merge into it. It reached main's merge at `b0a400f7a6`.

- **PR 7948**: what a definite sign over an extent is.
- **PR 8214**: the three claims by name, `AllZero`, `AllNonzero`, `SomeNonzero`.
- **PR 8239**: the claims as types in `geom_brep::claim`, minted by two doors.
- **PR 9594**: an arm read as where geometry stands is a claim over the extent; one that only lets a formula divide is a licence held at the quotient's budget. (It answers the scoping's Q2.)
- **PR 9596**: a point decided to lie in a face is known on it, and a refusal says in band or unread.
- **PR 9905**: a one-sided claim, `AllOnSideOrZero`, and `AllNonzero` renamed `AllOnSide`; the side between two edges out of a corner; what a split reads of a face at a vertex.
- **PR 7619** (into main, open on purpose, not `[ev]`): a dihedral along a line edge is levered from the edge's line. It merges with the code of `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line`. Its text predates PR 7948's; the unit merges the two and checks they agree.
- **Ev's standing word (PR 8299):** a class of valid bodies that newly refuses comes to Ev only if it would refuse geometry someone is likely to write naturally.

Landed on the branch: the claim types (PR 9004), the split's plane
half (PR 9598) and the spline tube check (PR 9842, which closes
`spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter` there).

## In flight

Each lane is a cloud session of its own. What binds them all is
`briefs/lane-rules-2027-01.md` on `lever/briefs`, and each lane's brief is
beside it. This track and ONEROUND run under one account now and can
message each other.

| unit | PR, branch | state |
|---|---|---|
| main into the integration branch (H, single) | `lever/main-merge-2` | lane, `main-into-integration.md` |
| the side between two edges at a corner (H, dual) | PR 10741, its fixes on `lever/corner-side-2-fix`; then `lever/corner-side-3` (M) | lane, `corners-finish.md` |
| pipes and elbows, a side read over the face (H, dual) | `lever/side-over-the-face`, stacked on the corners | the same lane, after it |
| the key rows, into main (own read); then the pen from the last written coordinate, into main (H, dual) | `lever/key-rows-hold-the-ids`; `lever/pen-from-written` | lane, `pen-and-key-rows.md` |
| a length is the `min` or `max` of an offset or a distance, into main (larger than H) | `lever/lengths`, in place of PR 11261; the rule is PR 11282 | lane, plan first, `lengths.md` |
| neighbouring faces stay two (H, dual) | PR 11333, `lever/faces-stay-two`; then the importer, `lever/import-stays-two` | waits for Ev on `[ev]` PR 10863 and for the merge of main |
| the line hinge (M, single full) | `lever/shared-row-describers`, into main if it does not rest on the integration branch: two doors that store an edge ask a class they do not need. `lever/line-hinge-2`, into the integration branch: PR 7619's and PR 7948's text as one (own read). PR 10486 closes when the first opens | building. The readers that do need a class wait for the shorter run (PR 12084), and the parallelism cap with them |

ONEROUND's briefs, which a new brief can name, are on `oneround/briefs`.
This track's are on `lever/briefs`.

## Order

1. **The hinge**: `a-dihedral-along-a-line-edge-is-levered-from-the-edges-line` (P1, H). It moves the wedge readers that RESTFRONT's check-4 meter (PR 9727) leaves, and caps certification's parallelism check by the same run. It is stacked on `restfront/check4-meter` and merges after that unit is on main. After it, on `lever/graft-reach`: `two-doors-read-a-bound-from-below-off-a-boundary-that-is-not-yet-on-its-face` (P1), by which a boolean refuses by the order of its operands.
2. **The two units PR 9905 released.** Three parked P1 rows wait on the first.
   - **Corners:** `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray`, a stack of three on `lever/corner-side`.
   - **The split's face reading:** `parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`.
3. **A section's class** (README "Open", item 2): what it holds its reach against, and which points of it are known. It gates `decide_across`'s callers and step-import's `faces_run`. Not urgent before 2.
4. **The offset doors** (`the-offset-doors-pose-words-claim-more-than-their-arms-prove`), specified by PR 9594.
5. **The ladders' words** (`the-datum-level-verdicts-say-holds-and-differs`): the carrier half lands with the face-pair door; the identity half follows it. PR 9536 of the CIW series is on main, and 9537 and 9538 are open.
6. **The levers' umbrellas**, `unsourced-levers-await-a-source` and `lever-doors-pinned-sites-await-a-geometry-read`: each names sites that a unit above converts. Re-count what is left after 2.

`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` is the
umbrella over 1 to 5. The scoping behind this order is
`scoping/definite-sign-2026-12-18.md` on `oneround/dsu-rescope`; its
"waits on" column is out of date where a line above says otherwise.

## Shared with ONEROUND

- `crates/geom-core/README.md`'s "Float rounding". ONEROUND's PR 9580 (the admission floor) and PR 9588 (a chart corner's readings) edit it too. Whichever lands second merges the text.
- `crates/geom-brep/src/extent.rs`. PR 9580 reads a carrier's stored extent there.
- **Nothing at `f64` holds, combines or decides a rounding bound** (Ev, PR 8299). It binds units here as well. No door is added to `geom_core::running`.
- A unit that changes a shared reader runs the slow set of the crates that read it before it merges. The PR gate does not, and five slow-set reds reached main that way.
- **Read Ev's answers from state, not from a time window:** at each check-in, take Ev's newest comment on every open PR of the track, and check that the body or a later comment answers it.
