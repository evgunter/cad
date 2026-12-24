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

Handed back 2026-11-21 (`ready`). The 2026-11-20 sitting closed the P0
(PR 7181, the coaxial union's ring re-homing), the closed edge on a wall's
wrap edge (PR 7177), `RimSide`'s retirement into one reader (PRs 7187,
7220), the endpoint-census red (PR 7218), and on the ball × cylinder
latency row two levers: closed forms in `section_bounds` (PR 7173) and a
certificate read by its support, with its decisions replayed (Ev's ruling
PR 7182, built in PR 7193).

**Left at P1: the ball × cylinder latency** (target ~0.5 s per operation).
`a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`
is parked on every stage over a tenth of the operation that has a row,
and was measured again on 2026-12-23: about eight times slower than on
11-21, most of it two regressions that SCALAR and EMBEDSMOOTH fix. The
projected certificate is at two fifths of its cost (PR 10138), and an
edge rests on the certificate of the curve it is cut from (PR 10303).
Here: the splines that an operation builds more than once
(`a-boolean-builds-one-spline-again-and-computes-its-meters-again`, PR
10297), a net's speeds held by knot span (PR 10528), and a spline wall's
chords, which still store a cut net
(`a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again`).
Elsewhere: LATHE's side reading and SSIARITH's
one-arc walk and narrow rung.

## The slate

| pri | item | cost | status | title |
|---|---|---|---|---|
| P3 | `a-surface-pairs-section-is-carried-in-operand-order` | M | open | A surface pair's section is carried in operand order, so A∪B and B∪A march different carriers and cut different chord bits from one pose |

## Order

The build's steps are closed. What is left at P1 is the latency under
"Where it stands". The row above also holds the sharing of a carried
section across operations; PR 6056 measured the march at 3–16 % of the
rows' time.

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
