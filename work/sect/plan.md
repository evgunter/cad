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

**2026-12-28, handed back `ready`, for whoever takes this up cold.** The
sitting of 2026-12-24 finished what it had begun and began nothing new (Ev, in
chat). Nothing of it is in flight: PR 11177 (a corner that moves is placed on
the edge that holds it) and PR 11224 (a fitted section holds only the spans
that its proof needs) are in. The last review's probes for the second are on
`sect/review-11224-r1`, `review-11224-r1/`.

**In order:**

1. `a-path-reading-offers-no-detour-on-a-sphere-a-torus-a-spline-wall-or-to-an-island-chord`
   (P0): plain bodies reach it, among them a ball bored square to its poles
   and a ball with a drum. The row names the readings that lack a detour and
   the candidate.
2. `one-kind-for-the-square-root-curves-is-timed-beside-the-fit` (P1). It no
   longer waits: ten pins through a cylinder, timed again on the compact fit.
   By PR 10856 a curve has a kind where the kind is worth its cost, and speed is
   measured. One ball and rod take about 1.3 s at 1e-9 where they took 3.2, and
   half a second was the aim. The latency row waits for this alone.
3. **Two rows on carriers past ε of the section**, each certified against either
   surface alone, and read together:
   `a-one-span-branch-is-carried-hundreds-of-eps-off-its-section-at-a-small-angle`
   (P1, the one-span Hermite door) and
   `the-gaps-left-unmeasured-out-of-a-node-stand-a-branch-past-eps` (P1). The
   pass that measures the gaps between samples (`sampled_between`,
   `crates/geom-brep/src/ssi/refine.rs`) is what neither door runs in full.
4. What PR 11224 made worse than it was, none of it a wrong body:
   `a-short-loops-last-chart-window-spans-two-rays-of-its-node` (P2),
   `a-long-spans-image-envelope-is-left-near-eps-so-a-volumes-pad-stands-there`
   (P2), `two-builds-at-the-least-eps-refuse-on-fitted-spans` (P3) and
   `what-the-fitted-spans-left` (P3).
5. The three rod and cone rows at the least ε are timed again
   (`work/green/main-red-seventeen-slow-rows-no-row-holds-at-d35fffba5b.md`).

**Two things that this sitting learned late.** A unit that changes a carrier
runs the default set of every crate that depends on `geom-brep`, `topo` first,
before its review, and the whole of `sweep` at 1e-9 and 1e-6: the reviews of
PR 11224 found none of the five losses that those runs found. And a merge of main
is made just before the last runs, not after them.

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
