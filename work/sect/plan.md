# SECT — the plan

The section-first join: one certified section per germ face pair, read
by both operands and the matcher, into which the per-pair section
frames and per-kind-pair join lanes retire.

Opened 2026-10-10 by JOIN's close (`docs/doc-ledger/join-leaves-the-tracker.md`;
Ev approved the plan in chat on 2026-10-10). Every row here moved from
`work/join/` by `git mv` with its id and body unchanged. Nothing is
dispatched.

## The design

Ratified in `[ev]` PR 4313 (`docs/DESIGN-FORK-LOG.md` row 100). The
shape is "The shape to give" in
`work/sect/cylinder-sphere-germ-pair-has-no-join-lane.md`, and it is not
re-litigated here:

- a chord is a sub-arc of its germ face pair's section at the pair's C5
  rung, computed once; foot parameters replace frames, and pcurves are
  derived (C4's projected image where no closed form exists);
- every island closes by the chord's own curve, so `RingClosure`'s
  section plane and the radical-plane code retire;
- `GermLane` carries a section datum per side, and kind dispatch lives
  only in C5, so torus and cone pairs refuse at C5, not in the join;
- coincident and tangent sections (coaxial, an offset or a tangency
  decided Zero, in band) are decided at the section door. They refuse
  there until INTENT stage 4's PR E (`booleans-glue-on-zero`), and from
  E on they glue and record there.

The props and mesher fitted-boundary arms, and PCERT's spline-carrier
mint (fork row 89), are prerequisites for these poses' rows going
`SOUND`, not for the build.

**Ownership.** SECT owns the curved section-frame and lane rows
outright. No per-pair stopgap lane is built on another track: a stopgap
rebuilds what this design retires. Ev left the choice open on
2026-10-10, and JOIN's orchestrator chose ownership.

**The gate has fired.** The build was ordered after INTENT stage 4's
PR A (`the-join-builds-what-the-rest-zip-builds`, PR 4364), which
rewrote the join's ring re-homing on a wall chart and deleted the REST
zip. PR 4364 merged 2026-10-09T21:06Z.

## Where it stands

**2026-12-26, for whoever takes this up cold.** The sitting of 2026-12-24
stops early, since the account's usage ran short (Ev, in chat): what was
begun is finished, and nothing new was begun. `log.md` has the entries.

**Two PRs are begun, and are finished first if they are still open:**

- **PR 11177** (`sect/corner-root`): a flat face that moves places each corner
  along the edge that holds it. One review with three rounds; its one major,
  corners at the edge of a spline cap, is cured in c787f9718. Before the merge:
  all of `sweep`, `step-import`, `editor-core`'s shell and offset rows and the
  three older pose families on the last head, and the reviewer's word on
  c787f9718. Probes are on `sect/review-11177`.
- **PR 11224** (`sect/fitted-spans`): a fitted section holds only the spans that
  its proof needs. It is a dual unit under `docs/OPUS-FIRST-PROTOCOL.md`; the
  draw, both reports, their blind coding and the figures are on
  `analysis/opus-first/sect-fitted-spans`, and the row
  `docs/opus-first-log/rows/PR-11224.md` is owed as its LAST commit. Before the
  merge: a reviewer's word on the certificate edits at 76909a760f, both
  reviewers' sweeps against main with no loss, `sweep` at 1e-9 and 1e-6, and a
  body that says what they show. The SSI lane stacked on it (PR 11627)
  reports three red gates and five `geom-brep` rows red at 1e-6 that main
  passes, in the PR's comments: both are cured or answered first.

**Then, in order:**

1. `one-kind-for-the-square-root-curves-is-timed-beside-the-fit` (P1, parked on
   PR 11224): ten pins through a cylinder, timed again; by PR 10856 a curve has
   a kind where the kind is worth its cost, and speed is measured. The latency
   row waits for this alone.
2. `an-edge-a-plane-cuts-on-a-spline-wall-is-proved-again-past-its-searchs-pivot`
   (P1, LATHE's finding, free for LATHE to build).
3. The three rod and cone rows at the least ε are timed again after PR 11224
   (`work/green/main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b.md`).

## The rows merged back (2026-11-02)

SECTTAIL (cut 2026-10-25) and SECTRUNG (cut 2026-10-28) held this
track's P2/P3 rows, cut out on the priority seam, and SECTSITE (cut
2026-10-28 through SECTARMS) its two one-site and on-carrier P1 rows.
When the budget came to count only the P0, P1 and unbanded rows a
sitting dispatches (Ev, in chat, 2026-11-02), the four measured 3, 3, 8
and 16 points, 30 against 30 together, and the three merged back by
`git mv`, ids and bodies unchanged
(`docs/doc-ledger/secttail-sectrung-and-sectsite-merge-back.md`).

SECTSITE's two rows and the cone's two rung-3 rows are closed.

The P2/P3 rows carry no table here; `python3 scripts/work.py status --program sect`
lists them. What their plans said still holds:

- **Read first.** A pair moved onto the section value can close a
  dispatch, radius or retirement row by construction, so read each row
  against SECT's and SECTARMS' progress before building it. Matching by
  foot parameter may already have closed
  `along-edge-ring-on-a-curved-face-has-no-join-arm`,
  `a-bar-through-a-ball-refuses-at-a-door-that-moves-with-scale` and
  the two travel-slack rows. Build what does not close on the section
  object, never beside it.
- **Where a wrong answer would hide:** `r-tan-carries-the-arms-proof-gaps-as-tangent-carriers`
  (a refusal that misnames its cause) and
  `the-c5-kind-dispatch-is-spelled-twice` (two exhaustive matches that
  can drift).
- **The cost rows.** `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
  (P1, GREEN's slow-test census, 2026-11-02),
  `a-cylinder-sphere-march-near-its-node-costs-seconds-and-refuses-by-budget`
  and `torus-germ-rows-march-for-an-hour-at-a-fine-band` share the march;
  read PR 5961's near-node fix before them.

## Review posture

The repo-wide review tiers (`memories/orchestration-model.md`) apply.
The log names each unit's tier and its reason at dispatch. A lane
measures its row's repro on current main before it builds. A slow-set
row on ground a PR edits is run locally by its lane, since the per-PR
gate does not run it.

## Exit

The slate is closed or re-homed. This plan sets no `## Exit criteria`, so
the program closes without an exit walk.
