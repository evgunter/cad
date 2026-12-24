# RESTFRONT — the plan

a planar face's region at rest: ring nesting, loop simplicity, check 9's planar arms

Opened 2026-09-27 by ATREST's close
(`docs/doc-ledger/atrest-leaves-the-tracker.md`). Split on 2026-10-29
at 133 budget points against 30 (`log.md`): the rest of the slate went
to RESTCURVE (the region off the plane), RESTSHELL (solids and shells),
RESTGATE (what the at-rest gate admits on), RESTDATUM (a carrier
against its datum and its faces) and RESTWORD (how validate decides
and words its refusals).

## The slate

The board's load column counts P0, P1 and unbanded rows only (`work/README.md`, Track size). The board lists every row.

| pri | item | cost |
|---|---|---|
| P1 | `tier3-never-checks-a-planar-loop-is-simple` | M |
| P2 | `check-6-planar-arm-skips-ellipse-and-nurbs-loops` (spiric and NURBS) | M |
| P3 | `a-corner-is-a-slice-has-three-homes` | M |
| P4 | `validate-rs-reads-the-doubled-cusp-as-the-kissing-union-two-slit-edges` | E |

## Order

1. **Loop simplicity**, which reads edge interiors against each other.
   Check JOIN's corner arm (`pinch_corner_errors`), which closed the
   repeated-vertex half of it.
2. **Check 6's remaining carriers** (spiric, NURBS), following the shared
   winding in `loop_winding.rs`, not a second winding here.
3. **The corner rule's three homes**, and the doubled-cusp prose.

Check 9's in-band readings in its line arm and its one-circle escalation
are PLANAR's, in
`check-9-reads-ring-against-outer-through-the-plane-instance`.

## Review posture

The orchestrator's read for P4 and prose rows, a single review for a
new check arm, and a dual pair for a change to what tier 3 refuses on a
body a kernel door produces (`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.

## RESTCURVE's slate, merged in 2026-11-02

RESTCURVE merged into RESTFRONT on 2026-11-02 (`docs/doc-ledger/restcurve-leaves-the-tracker.md`). Its plan follows as it stood, headings one level down; its rows are now in `work/restfront/`.

RESTCURVE — the face region off the plane: chart singularities, curved containment, curved meeting arms

Opened 2026-10-29 by RESTFRONT's split (133 budget points against 30;
`work/restfront/log.md`, 2026-10-29). Every row came from
`work/restfront/` by `git mv`, ids and bodies kept. The sibling
tracks, all on `crates/topo/src/validate.rs`: RESTFRONT (a planar
face's region), RESTCURVE (the region off the plane), RESTSHELL (solids
and shells), RESTGATE (what the at-rest gate admits on), RESTDATUM (a
carrier against its datum and its faces), RESTWORD (how validate
decides and words its refusals).

### The slate

| pri | item | cost |
|---|---|---|
| P1 | `check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges` | H |
| P3 | `a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt` | M |
| P3 | `a-loop-the-chart-singularity-walk-cannot-certify-is-exempt` | M |

### Order

1. **Check 9's arms off the plane** (P1: meeting, then corner), and the
   ring-on-a-curved-face wording.
2. **The two exemptions**: the sampled edge, and the loop the
   chart-singularity walk cannot certify.

### Review posture

RESTFRONT's, unchanged: the orchestrator's read for P4 and prose rows,
a single review for a new check arm, and a dual pair for a change to
what tier 3 refuses on a body a kernel door produces
(`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.

### Handoff (2026-10-30, end of the first sitting)

The track is handed back as `ready`. Its P1s wait on Ev, and the dispatchable remainder is P3.

**What landed this sitting:**
- RESTFRONT split into six tracks (PR 6049).
- The P0 chart-singularity refusal (PR 6054, dual review).
- The shared loop structure: one both-sides predicate with two views, plus one empty-surface rule (PR 6088).

**Waiting on Ev, all on `[ev]` PR 6085.** It asks three decisions:
1. A DESIGN tier-3 "one region per face" clause.
2. The point-in-face doors replacing PR 4822's chart-polygon instrument.
3. The pole-form result (fork-log row 222): keep the wrap tip; a tip is any valence-1 end of a wrap edge; the wrap edge is the face's seam kept to its end.

The fork-log rows 221 and 222 carry the recommendation halves. Their second commits (Ev's decision, plus the A/B→model mapping from `analysis/design-fork/restcurve-curved-region` and `…/restcurve-pole-form`) go on that PR before it merges.

**On Ev's yes to 1 and 2:** unpark `validate-tier3-curved-boundary-containment`. Its unit 2 is the region arm: simple and disjoint cycles, then each cycle's side through the doors, open ends, torus windings. `walk_loop` retires and `region::boundary` reads through `surface_cycles`.

**On Ev's yes to 3:**
- Close `sphere-faces-take-a-per-face-chart-or-pole-vertices`.
- Unpark the wrap-tip rows: this slate's tier row, TESSWALK, SPLITDOOR and CARVE (FOREIGN follows).
- Dispatch PR 6097's fix pass (its review is recorded on the tier row): F1, a tip is any valence-1 end; F2, the pole read by identity in the mesh walk and in coherence; F3, a sizing that passes only zero; F5, re-owned to the row-75 crossing row.
- Land `a-wrap-tip-cap-loses-its-side-datum-when-the-chart-image-drops-the-tip` with or before the first door that mints a tip.
- PR 6097 stays held and unmerged until then.

**On a no, or a different form:** re-weigh with the designer pair. PR 6097 is then re-scoped or closed.

**Lessons:**
- Always pass FULL SHAs to cloud review sessions; a short one failed silently and cost an hour.
- Never force-push.
- Read a ratified sentence's code before explaining it to Ev: "a seam is a property of a face" was misread.

**One more lesson (2026-10-31):** never create a cloud session in the same tool batch as the lookup of its SHA. A parallel call sent a short SHA and a placeholder prompt; it failed at start and touched nothing.

### Handoff (2026-11-02, end of the second sitting)

The sitting ended because no P0 or P1 remains. It closed five rows:
- PR 6163: the region arm, `validate-tier3-curved-boundary-containment`;
- PR 6244: torus windows a hair apart at the certified scalar;
- PR 6252: the sphere door settles a pole at the certified scalar;
- PR 6307: the two-leg sphere path, and tier 3's pole side through the door, which retires tier 3's `walk_loop`;
- the hair-gap row it filed.

**State.** Tier 3 reads one region per face on every analytic kind, and reads a chart singularity's side through the face's door. The doors settle poles, hair gaps and antipodal crossings at Interval. Every rule above has rows that a mutant turns red.

**What is left (all P3 or unpriced):**
- `a-loop-the-chart-singularity-walk-cannot-certify-is-exempt`: tier 3 no longer reads `walk_loop`. Only step-import does, through FOREIGN's `import-reads-a-chart-singularitys-side-by-the-chart-walk-tier-3-is-to-leave`. Close this row for tier 3 when that lands, or re-scope it to import.
- `a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt`: `place_on_boundary`'s sampled-carrier exemption.
- `check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges` (H; P1 now).
- `the-cone-door-reads-an-apex-generators-crossings-through-a-cut-angle`: it now cites the readings the other doors move onto (`span_at_nearer_end`, `first_harmonic_root_directions`). ROOTS' `an-angle-opposite-its-spans-middle-…` is the same class across the torus and ruled doors.
- `the-region-arm-is-silent-on-spline-faces-and-off-admits-edges`: it now also lists sphere and cone edges outside the doors' `admits`, which tier 3 exempts since `walk_loop` retired.
- Two unpriced rows.

**Follow-ups noted on PRs, not yet rows:**
- The sphere door keeps its own aimed-path schedule rather than `region::walk`'s (PR 6307's style finding).
- `CircleFamily::Rim`'s own-parameter route could take the point reading (PR 6244).

**Lessons from this sitting:**
- Every review round of a door change found a false refusal at the certified scalar. Brief reviewers to probe Interval hard, and verify each pass's door change with a base-vs-head differential.
- An implementer polling a long sweep in the foreground misses `next`-priority messages; send `now`.
- Two worktrees on one branch name move each other's HEAD. Work in a detached worktree and push by refspec.

## RESTSHELL's slate, merged in 2026-11-02

RESTSHELL merged into RESTFRONT on 2026-11-02 (`docs/doc-ledger/restshell-leaves-the-tracker.md`). Its plan follows as it stood, headings one level down; its rows are now in `work/restfront/`.

RESTSHELL — solids and shells at rest: checks 7 and 10, overlapping material, orientation

Opened 2026-10-29 by RESTFRONT's split (133 budget points against 30;
`work/restfront/log.md`, 2026-10-29). Every row came from
`work/restfront/` by `git mv`, ids and bodies kept. The sibling
tracks, all on `crates/topo/src/validate.rs`: RESTFRONT (a planar
face's region), RESTCURVE (the region off the plane), RESTSHELL (solids
and shells), RESTGATE (what the at-rest gate admits on), RESTDATUM (a
carrier against its datum and its faces), RESTWORD (how validate
decides and words its refusals).

### The slate

| pri | item | cost |
|---|---|---|
| P3 | `check-10-is-silent-where-point-in-solid-refuses` | M |
| P3 | `check-10-is-quadratic-in-shells-per-solid` | M |
| P3 | `check-7-stops-body-wide-so-one-solids-defect-hides-anothers-orientation` | M |
| P3 | `tier-three-accepts-two-coincident-duplicate-shells-in-one-solid` | M |
| P3 | `same-surface-faces-sharing-an-edge-need-not-carry-one-sense-bit` | M |

### Order

1. **Check 10's silences**, then check 7's body-wide stop, the
   duplicate shells and the sense bit.
2. **Cost**: check 10's n(n−1) probes.

### Review posture

RESTFRONT's, unchanged: the orchestrator's read for P4 and prose rows,
a single review for a new check arm, and a dual pair for a change to
what tier 3 refuses on a body a kernel door produces
(`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.

## From RESTDATUM (merged 2026-11-20)

RESTDATUM — checks 1 and 4: a carrier read against its datum and against its faces

Opened 2026-10-29 by RESTFRONT's split (133 budget points against 30;
`work/restfront/log.md`, 2026-10-29). Every row came from
`work/restfront/` by `git mv`, ids and bodies kept. The sibling
tracks, all on `crates/topo/src/validate.rs`: RESTFRONT (a planar
face's region), RESTCURVE (the region off the plane), RESTSHELL (solids
and shells), RESTGATE (what the at-rest gate admits on), RESTDATUM (a
carrier against its datum and its faces), RESTWORD (how validate
decides and words its refusals).

### The slate

| pri | item | cost |
|---|---|---|
| P3 | `a-cusps-second-order-arm-caps-at-the-curvature-arm-where-its-walls-part-definitely` | M, design |
| P3 | `tier-3s-planar-arm-never-reads-an-edges-carrier-ends` | E |
| P3 | `check-4-gives-no-arm-verdict-to-a-mixed-or-nurbs-adjacent-edge` | M |

### Order

**Check 4's arm**: the carrier ends, the mixed and NURBS-adjacent
edges, the cusp's second-order cap (designers first).

### Review posture

RESTFRONT's, unchanged: the orchestrator's read for P4 and prose rows,
a single review for a new check arm, and a dual pair for a change to
what tier 3 refuses on a body a kernel door produces
(`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.

## From RESTGATE (merged 2026-11-20)

RESTGATE — what the at-rest gate admits a finished body and an operand on

Opened 2026-10-29 by RESTFRONT's split (133 budget points against 30;
`work/restfront/log.md`, 2026-10-29). Every row came from
`work/restfront/` by `git mv`, ids and bodies kept. The sibling
tracks, all on `crates/topo/src/validate.rs`: RESTFRONT (a planar
face's region), RESTCURVE (the region off the plane), RESTSHELL (solids
and shells), RESTGATE (what the at-rest gate admits on), RESTDATUM (a
carrier against its datum and its faces), RESTWORD (how validate
decides and words its refusals).

### The slate

| pri | item | cost |
|---|---|---|
| P2 | `a-finished-body-is-gated-at-tier-3-alone-so-a-body-the-census-refuses-finishes` | H |
| P3 | `dual-operand-read-passes-an-orientation-it-cannot-measure` | M |
| P4 | `at-rest-body-verdict-is-not-tied-to-its-symbolic-session` | M |

### Order

The finished-body gate first: it decides what "finished" means, and
the dual operand's read follows from it.

### Review posture

RESTFRONT's, unchanged: the orchestrator's read for P4 and prose rows,
a single review for a new check arm, and a dual pair for a change to
what tier 3 refuses on a body a kernel door produces
(`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.

## From RESTWORD (merged 2026-11-20)

RESTWORD — how validate decides and words its refusals: one funnel, one ending per reading

Opened 2026-10-29 by RESTFRONT's split (133 budget points against 30;
`work/restfront/log.md`, 2026-10-29). Every row came from
`work/restfront/` by `git mv`, ids and bodies kept. The sibling
tracks, all on `crates/topo/src/validate.rs`: RESTFRONT (a planar
face's region), RESTCURVE (the region off the plane), RESTSHELL (solids
and shells), RESTGATE (what the at-rest gate admits on), RESTDATUM (a
carrier against its datum and its faces), RESTWORD (how validate
decides and words its refusals).

### The slate

The board lists every row.

| pri | item | cost |
|---|---|---|
| P3 | `validate-classifiers-and-lower-displays-classify-refusals-differently` | M |
| P3 | `validate-window-leads-say-no-length-on-a-zero-arm` | E |
| P3 | `an-inside-out-findings-end-on-the-kernel-defect-ending` | E |
| P4 | `census-unexamined-recourse-lists-certifying-scalars-without-the-symbolic-tier` | E |
| P4 | `ring-contact-and-sliver-split-endings-want-their-decisions` | M |
| P4 | `an-at-rest-certify-lead-calls-a-gates-definite-rejection-undecided` | M |

### Order

The classifiers row covers about a dozen arms and most of the others are
instances of it, so cut it into units by site rather than one row at a
time. The endings that name no tolerance value are in
`ring-contact-and-sliver-split-endings-want-their-decisions`, and topo's
calls past the classification funnel are ONEDOOR's
`topo-calls-k-stats-decide-doors-past-validates-wrappers`.

### Review posture

RESTFRONT's, unchanged: the orchestrator's read for P4 and prose rows,
a single review for a new check arm, and a dual pair for a change to
what tier 3 refuses on a body a kernel door produces
(`memories/orchestration-model.md`).

No exit criteria are set: the program closes when its slate is empty.
