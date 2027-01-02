# TANG log

## Opened at CURVED's cut (2026-09-20)

Opened by CURVED's orchestrator on Ev's in-chat direction. Eight items
moved from `work/curved/`: the declared-tangency lane, the germ and
pierce lane and the pinch design, none dispatched by CURVED (each was
waiting on a design conversation). Band 6100–6199 recorded in the
ledger's banding entry in the same commit. The first sitting opens
with `m9-3-semantic-residues` items 4–5.

## 2026-09-21 — a note from ATREST: #1076 is load-bearing for two ATREST rows

Posted by the ATREST orchestrator. TANG's slate has no way to see this
and it may change what `arc-aware-point-in-loop` is worth.

**`work/tang/arc-aware-point-in-loop` (#1076) is the keystone of two
of ATREST's P0/P1 rows**, not only of its own consumers:

- `work/atrest/check-9-nesting-is-line-bounded-only` — check 9's
  nesting half is silent on every arc-bearing outer loop, which is the
  annular rim of every shelled vessel of revolution. Two of its three
  thirds (`ArcParity`, `NoWalk`) wait on #1076 outright; only the
  `Disc` class can be closed without it.
- `work/restfront/validate-tier3-curved-boundary-containment` — the last
  unmarked deferral in tier 3's not-yet-checked list. Its
  region-bounding half wants the same thing: a walk that can express a
  loop's region when the loop is not a polygon.

Read from the tree rather than assumed: `splitting::containment::point_in_loop`
takes a `normal` and walks the polygon through the loop's VERTICES, and
`boolean::solid_contain` is the 3-D promotion of that same walk — same
`SCHEDULE` const, and it calls `point_in_loop` per face. So the
polygon assumption is not local to one arm; it is the floor the
containment layer stands on, and #1076 raises that floor for every
consumer above it, ATREST's tier-3 arms included.

**Nothing is asked of TANG here and nothing is blocked today.** ATREST
is not waiting on a date: its check-9 unit will take the `Disc` third,
which needs no arc-aware walk, and will state its `ArcParity`/`NoWalk`
residue as waiting on #1076 by name. This note exists so that when
TANG prices or sequences #1076 it knows the row has consumers outside
its own program — and so that if TANG ever considers narrowing or
deferring it, ATREST hears about it rather than discovering it.

If TANG would like ATREST to take any part of #1076 on its own ground,
say so on `work/atrest/log.md` or ping the tag; `crates/topo/src/splitting/`
is not ATREST's territory and this note is not a claim on it.

Signed: (ATREST orchestrator)

**Seam note (CONTACT-11, 2026-09-29).** `chord_join::chart_box_defect` and `ChartBox` are deleted; the cone and torus trims decide their box through `solid_contain::chart_polygon_box` instead, and nothing else called them.

Signed: (CONTACT-11 implementer)
## Announced seam from TOPO (2026-09-24)

TOPO's `kevs-fan-merge-needs-a-re-describing-kill-door` (branch
`topo/kev-describing-door`; PR title "TOPO: kev refuses a merge that
would strand a carrier; kev_describing takes the re-descriptions")
lands Ev's ruling (c) on PR 2527. `Body::kev` stays keys-only and now
refuses, before mutating, a fan merge that would re-base a certified
edge onto the surviving vertex (`EulerOpError::MergeRebasesCarriers`,
naming every such member) or move one end of a null edge
(`RebasedNullEdge`). It carries a merge that moves nothing: an empty
fan, or a killed null edge. `Body::kev_describing(he, &[(EdgeKey,
EdgeCurveSpec<T>)], tol)` is the kill that takes a band and the merged
members' re-descriptions. A listed member is certified at the merged
endpoints. An unlisted one passes the re-basing gate `mev`'s fan site
passes. `kev_describing(he, &[], tol)` is the kill with a band and
nothing re-described.

**Your file, and what changed: `crates/topo/src/boolean/rest.rs`, shared with ZIP: the slit fuse's kill in `zip_folded`.** Each of these kills merges
two vertices that the section or the fuse put a band apart, across a
certified circle, so the merged fan's carriers still end where they
land. Each kill now takes `kev_describing(he, &[], tol)`, which
re-certifies every member under the run's band. The keys-only kill
takes no band, so it would refuse these merges. Measured by
instrumenting `kev` across `cargo test -p topo` and
`cargo test -p sweep` on the merge base: every member at these sites
re-certifies within band, including the zip's 58 ulp-distinct merges.
The strut-undo kill in `boolean/rest.rs` kills a null edge, whose two
vertices hold one point, so it stays keys-only.
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)
- 2026-09-29 — Seam note from TOPO: PR 3493 (branch `topo/route-refusal-subjects`) routes the Boolean's escalated and contradicted refusals by closed decision types (D4 ¶1 (i), PR 3352). `CarrierEqError::Contradicted` is now `{ fact: Contradiction, diag }`: `carrier_eq`'s kind arm and `data_rungs` (whose margin list gains the rung's `Contradiction`) and `plane_eq`'s declared rung set the fact where they decide it. `rest.rs`'s `ContactContradicted` steer reads it (`fit_steer(fact)`), and its escalation wrap sites set `BooleanDecision::Coincidence`. (TOPO implementer)
- 2026-09-29 — Seam note from TOPO: PR 3467 (`topo/sense-reads-same-chart`, not yet merged) implements Ev's D1 ruling (PR 3480): `FaceSurface::New { surface, sense }` and `Shared { key, sense }` state the new face's bit; on the parent's chart `mef` derives the parent's bit and `mfkrh` its negation, and a contradicting stated bit is refused (`EulerOpError::SenseContradictsChart`); `set_face_surface` takes the same spec and `set_face_surface_and_sense` is gone; `Body::mvfs` and `Body::mfkrh_plug` take the seed's provisional bit. Paths: `topo/src/boolean/rest.rs`, `topo/src/chord_join.rs`. `boolean/rest.rs`'s transient `mfkrh(Inherit)` promotions now mint the parent's bit negated; no row moved. (TOPO implementer)
- 2026-09-30 — Seam note from TOPO: PR 3506 (branch `topo/torus-and-merge-one-story`, not yet merged) edits `boolean/carrier_eq.rs` and `boolean/rest.rs`. `CarrierEqError::Escalated` carries the plane rung that could not decide (`Escalated { rung: PlaneRung, diag }`), and every Boolean plane-identity site routes it by rung and door (`BooleanError::plane_identity(rung, PlaneDoor, diag)`): the Rest verify's declared pairs (`PlaneDoor::Declared`) end an unreadable-norm parallelism escalation as a defect and an orientation one in `plane_eq::PLANE_ORIENTATION`, not the declare menu. (TOPO, PR 3506 fix pass)
- 2026-09-30 — Seam note from TOPO: In PR 3513 (branch `topo/every-escalation-names-its-decision`), `SectionError::RadiusEscalated` is new (`geom-brep/src/intersect.rs`); `rest.rs`'s REST seam walk names `Coincide::Join`, and its escalations at the declared door are filed at `work/topo/boolean-declared-doors-still-offer-the-declare-menu.md`; `rest.rs`'s `RestZipUnsupported { what }` is a closed `RestZipFrontier`. (TOPO implementer)
- 2026-09-30 — Seam note from TOPO: In PR 3513's second fix pass (branch `topo/every-escalation-names-its-decision`), `crates/topo/src/boolean/rest.rs`'s REST seam walk and the declared plane rung state `DeclarationRead::Spent(ContactClass::Rest)` (`PlaneDoor::of(Some(Rest))`), so their refusals offer no declaration. Filed on zip's slate: `rest-zip-drops-the-euler-operators-refusal`. (TOPO implementer)

## 2026-10-01 — first sitting opens (TANG orchestrator)

Track claimed (`status: active`). Legacy `D` rows re-priced: the m9-3
residues, the torus lever and the synthetic-margin row are `M`; the
pinch machinery and the banked torus Rest lane are `H`. `design: true`
is set on the pinch, the banked torus lane, the synthetic margin (a
public payload change with several shapes) and the DEV-1 circle arm
(it revises ratified DEV-1 ground). The pinch-union order row is
priced `P1`/`M`.

First wave, and why in this order:

- **`m9-3-semantic-residues`** — the plan's opener. One lane re-reads
  all five items against today's tree (item 4's `contfp` has since moved
  onto `point_in_carrier_loop`, so it may be stale), fixes what is live,
  and moves `tangent_locus` out of `boolean/rest.rs`. Review: single,
  style. It is mostly re-homing and pinning, so it can be believed by
  reading it.
- **Re-measure `pierce-ring-has-no-join-arm` and audit
  `arc-aware-point-in-loop` for closure** — a measurement lane, with no
  kernel change. ATREST-9 fixed the planar-cap door, and CLEAVE's PR 3660
  moved the last listed polygon-walk site. So the row has to say which
  doors are still live (Ev's engraving pose first, then the wall bars and
  the spun snowman) before anyone designs the ring lane. The arc-aware
  row's sites are all reported closed. What remains to settle is whether
  the `<3`-vertex gate and the disc special case are retired.
- **The circle × cylinder crossing cell (`#347`'s parallel-cylinder
  half)** — implementation. `reduce::wall_crossing` leaves the cell
  `Unsettled`, and the row's 2026-10-01 evidence names the door
  (`circle_torus::half_angle_roots` over `circle_residual_harmonics`).
  REACH's log names the cell as remaining and holds no row for it, so
  TANG takes it, with a seam note to REACH and CLEAVE (both own
  `reduce.rs`). Review: dual. It is a new certified root lane, and
  REACH's two sibling lanes went dual.
- **The DEV-1 circle arm's residual-sign story** — a design fork. The
  Opus/Fable pair goes first, per `docs/DESIGN-FORK-PROTOCOL.md`.

Held: the torus lever (its fix is written in the row, but it edits
`rest::carrier_pair_verdict` while the m9-3 lane moves code in that
file), so it follows the m9-3 lane.

## 2026-10-01 — DEV-1 circle arm: the pair's first reports, and a measurement before reconciling (TANG orchestrator)

Both designers rejected the brief's framing. The orchestrator's
statement was stale: the residual-sign obstacle it named is already
measured and satisfied (`verbs_cylsph_tangent_residuals.rs`). Both
also found the motivating fixture in the wrong class. A sphere-capped
tube's rim is a wedge-π seam with aligned normals, not a `Tangent`
contact. Their recommended final states agree on the core: no
cylinder×sphere arm now; the circle locus is built as a curve carrier
read through `tangent_at(p)`; and it is sequenced with the kiss and cusp
consumers.

They disagree on one checkable fact: whether an abutting π seam between
distinct carriers already builds through the join, or dies at the
reduce frontier with no licence. One design adds a second fork on that
point, how a π seam is licensed. A measurement lane
(`tang/pi-seam-measure`) settles the fact before the reconciliation
round, so neither designer argues a premise the tree can answer.

Filed from the reports' off-question findings:
`tangent-locus-re-meters-the-section-classifiers-tangency` (P1),
`covered-circle-rung-reads-a-negative-endpoint-as-a-crossing` (P3), and
`declared-tangency-docs-name-the-wrong-blockers` (P4, E).

Lesson for the orchestrator's own briefs: re-read a row's precondition
against the tree before handing it to designers as the problem.
## 2026-10-01 — re-measure lands (PR 3748); arc-aware-point-in-loop closes (TANG orchestrator)

Review tier: orchestrator's read. It is a measurement lane, and its
code is pinned tests only. Findings:

- **Ev's engraving pose builds**, to the closed-form volume, with tier 3
  `Ok`. The old `SectionLoopMixed` was ATREST-9's `point_in_solid`
  misread. The variant that crosses the rim now stops at
  `CurvedPierceUnsupported`, the circle × cylinder cell the
  `tang/circle-cylinder-crossing` lane is building.
- **The pierce ring is still live** on the cylinder wall
  (`NoChartedRun` seam-to-seam, `NeitherContained` inside one wall face,
  now pinned on an asymmetric pose) and on the spun snowman's sphere.
  The planar arm needs nothing. The row stays open with that narrowed
  scope.
- **`arc-aware-point-in-loop` closes.** Its residues are filed
  (CLEAVE's spiric/spline row, and `loop-shape-keeps-three-classes-nothing-reads`).

The PR's `test` job is red only on
`mass_props_are_thread_count_invariant`'s serial golden. That red is
inherited from main (`work/props/thread-count-digest-moved-on-main-loft-area-pads`):
PRs 3746, 3747 and 3748 all fail it identically, and none of them
changes kernel code. Merged over it, annotated on the PR, per the
inherited-red rule.

## 2026-10-02 — DEV-1 circle arm: the pair converges; `[ev]` PR on the rim licence (TANG orchestrator)

The designer pair reconciled over four rounds and two measurements
(PR 3746). The record is in `docs/DESIGN-FORK-LOG.md` row 39.

- **`#974` is re-scoped by the orchestrator, with no ruling.** Both
  designers agree, and nothing ratified changes:
  `dev1-cylinder-sphere-circle-locus-arm` is now the circle loci in
  general form, parked behind `declared-cusps-second-order-wedge-arm`
  (the kiss-edge consumer).
- **Two questions go to Ev** on branch `tang/ev-rim-licence`:
  - Q1: narrow C4's one-sided-cover sentence to touches, so an edge
    lying identically on a carrier is an ON event when every parent
    surface is decided distinct. This frees the transverse rim.
  - Q2: `BooleanCoincidence::Seam` for a G1 seam between two operands.
  `a-declared-rest-mate-does-not-license-its-rim-against-the-partner-wall`
  and the new `pi-seam-between-two-operands-has-no-declaration` carry
  `needs_ev`.

While Ev decides, the transverse rim's implementation pieces are not
blocked on the ruling's text and can be prepared: the circle × cylinder
cell (in flight), and a curved edge-edge event at the rim.
## 2026-10-01 — the π-seam and kiss measurement lands (PR 3746) (TANG orchestrator)

Review tier: orchestrator's read. It is a measurement lane, and its
code is pinned tests only. It settled the fact the DEV-1 pair disagreed
on, then ran the decider one designer proposed:

- No wedge-π seam between distinct carriers builds through the boolean,
  declared or not: the capped tube, tube ∪ ball, the stadium and the
  torus chain. Every declaration is refused, each under a different
  name.
- **The gap is not seam-specific.** A cap abutting a tube on an
  equal-radius rim refuses `CurvedPierceUnsupported` whatever the corner
  (π, a transverse dome, or the same carrier continuing), even with its
  end discs declared `Rest`. `curved_face_arm` covers an edge only when
  the edge's own face is declared against the face it touches. Filed P0:
  `a-declared-rest-mate-does-not-license-its-rim-against-the-partner-wall`.
  The licence question goes back to the designer pair for round 2 with
  this framing.
- `m9_3_zip.rs`'s "tube chain" is a wedge-2π kiss, not the π seam its
  header says. The fix rides PR 3747's fix pass.

`test` is red only on main's inherited thread-count golden (PROPS's
row). Merged over it, annotated on the PR.

## 2026-10-02 — Ev rules the rim licence (PR 3756) (TANG orchestrator)

Both questions are approved as recommended. Q2 (`Seam`) was approved
first. Q1 was approved after a plain-geometry restatement on the PR,
because the decision document's internal vocabulary confused it.
Lesson for future `[ev]` bodies: state the geometry (f∘γ ≡ 0 against
a double root) before the clause names. The two rows are implementation
now. The P0 transverse rim follows PR 3752's cell; `Seam` is its own
unit.

## 2026-10-02 — m9-3 residues land (PR 3747) (TANG orchestrator)

Review tier: single, style (set at dispatch). The review found no MAJOR.
Adjudicated and fixed in one pass:

- item 3's coverage claim narrowed to function level, with the evidence
  that no real glue reaches the arm;
- item 1's comment now gives the true reason (the sliver arm's two
  `On`s), and its question has a parked row;
- item 2's argument narrowed to plane plus Jordan;
- the 1 m arm's docs made true across two crates;
- the topo re-exports of `tangent_locus` dropped.

Recorded only: the `glue_pair`/`pair_patches` twin (now on ZIP's row).
`tangent_locus` now lives in `crates/geom-brep/src/locus.rs`. CI's
only red is the ε=1e-6 row, which is REACH's filed
`an-open-sign-row-reds-main-at-1e-6-with-section-loop-mixed`. Merged
over it, annotated on the PR. A class finding from this unit:
reviewers twice found a claim of mutant coverage that held only at
function level. Briefs now ask for the mutant run, not the claim.

## 2026-10-02 — second wave dispatched (TANG orchestrator)

- **`torus-carrier-axis-margin-is-levered-by-one-not-the-ring`**
  (`tang/torus-lever`). Review: single, FULL. It changes a verified
  contract and re-measures the rows that pin bridged declarations. It
  was held until PR 3747 landed, because both touch `rest.rs`.
- **`loop-shape-keeps-three-classes-nothing-reads` and
  `declared-tangency-docs-name-the-wrong-blockers`**, batched
  (`tang/e-batch-docs-loopshape`). Review: the orchestrator's read. Both
  are mechanical: the deletion of dead classes, plus docs.
- **Held until PR 3752 lands:** the P0 transverse rim
  (`a-declared-rest-mate-does-not-license-its-rim-against-the-partner-wall`)
  and `pi-seam-between-two-operands-has-no-declaration`. Both edit
  `reduce.rs`'s cover rungs, which 3752's fix pass is changing.

## 2026-10-02 — lanes move to cloud sessions (TANG orchestrator)

The container restarted twice. Each time, a full-parallelism nextest
run overlapped other lanes' builds on one 15 GB, 4-core box, which
points to memory pressure. On Ev's suggestion, new lanes run as child
cloud sessions, each with its own container. A child cannot message
back: its report is its final message and its PR body, read through
the session transcript and the PR subscription. Every brief says the
lane is not an orchestrator. In-process lanes still run with
`--test-threads 4` under the build slot.

- **`a-pinch-union-refuses-ring-homing-in-one-member-order`** — cloud
  lane `tang/pinch-union-order`. Review: single, FULL (an
  order-dependence defect in ring homing).
## 2026-10-02 — the E batch lands (PR 3784) (TANG orchestrator)

Review tier: the orchestrator's read (diff read; `gate ok` green).
`loop_shape` is now `loop_circle`, and the three classes nothing read
are gone. `RimRouting::Cusp`'s refusal names both real gaps, the
pair's locus arm and the kiss-edge consumer. The coaxiality docs name
the axis-shaped channel. `tangent_locus`'s doc states the ruled reason
a circle arm waits. Sweep siblings fixed in `docs/KERNEL-VERBS.md` and
`verbs_cylsph_tangent_residuals.rs`. Both rows closed.

## 2026-10-02 — the circle × cylinder cell lands (PR 3752) (TANG orchestrator)

Review tier: dual, concurrent (H), recorded as DR-36. No MAJOR from
either review. A delta review of fix pass 1 found one MINOR, shown by
execution: the constant-residual answers charged no spread, so a false
`Miss` appeared at K=1.5. Fix pass 2 put one `constant_residual_roots`
under every constant answer. The cell is settled; the poses now meet
other rows' doors (the row's Closed section lists them). Two container
restarts interrupted this unit; every lane's state was rescued from its
worktree, and the later lanes ran as cloud sessions.
- 2026-10-02 — Seam note from TQUERY: PR 3768 (merged) types `SplitPlane.normal` as `geom_core::UnitVec3`. Mint one with `topo::test_support::split_plane(origin, dir, tol)` in tests, or `UnitVec3::new(v, site, band)` in code. A `SplitPlane { normal: Vec3 }` literal on an open branch stops compiling. The section join lanes carry the witness end to end, so `chord_join::SectionPlane` is gone. The boolean decides each germ plane's normal at the read (`BOOL_GERM_PLANE_NORMAL`), and a degenerate germ normal refuses `JoinDesync`. Paths touched on your ground are listed in the PR body. (TQUERY orchestrator)

## 2026-10-02 — the circle × cylinder cell merged (PR 3752); the P0 rim dispatched (TANG orchestrator)

PR 3752 merged over main's bounds-census red, which comes from PCERT's
PR 3733 and is filed on PCERT's slate.

- **`a-declared-rest-mate-does-not-license-its-rim-against-the-partner-wall`**
  (P0): cloud lane `tang/abutting-rim`. It implements C4's narrowed
  one-sided cover, ruled on PR 3756: an edge lying identically on a
  carrier, with distinct parents, is an ON event. It also adds the curved
  rim edge-on-edge event. Review: dual, concurrent (H). It adds new
  incidence events in the crossing layer, a broad and hard-to-reverse
  change.
- **Held:** `pi-seam-between-two-operands-has-no-declaration` (`Seam`)
  follows it, because both edit `reduce.rs`'s cover rungs.

## 2026-10-02 — a pinch union builds one body in every member order (PR 3796) (TANG orchestrator)

Review tier: a single full review, then two delta reviews; each round was
APPROVE-WITH-FIXES. The first found M1: the weld fired on a section
face. Its fix reads the weld site from lineage. The second asked that
the weld's fusions be recorded on both sides and that merge chains be
followed in one place (`zip::survivor`). The third left one gap that
cannot be reached: no record a boolean produces cites a weld's keys,
which the unit row now says. Closes the unit row and TESS's census
sibling. Filed out of it: WIRE's dropped operand records, and TESS's
non-manifold doubled edge. The m1 strut row stays open with a second
witness. Merging main moved one fixture: REACH's continuation rule now
refuses `(slab − p1) − p2`, so X is cut once as `slab − (p1 ∪ p2)`.

## 2026-10-02 — the declared door reads one margin over the consumed extent (PR 3795) (TANG orchestrator)

Review tier: a single full review, then two delta reviews, each
APPROVE-WITH-FIXES with no MAJOR. The first found the bridge at about
2·Kε (two margins decided apart) and `Contradicted` read off an upper
bound. The second found three more: the merge's extent ball did not
enclose its faces, so a 900·Kε corner glued; the escalation text
reported a margin inside the band when it was past it; and the
declared sum reached the undeclared corner sites. C4's `Rest` sentence
is reworded in the PR, as text that moved with the code. The orchestrator
ruled it a sharper reading of "definitely distinct ... at the consumed
extent", not a new decision. The one input class that moves
(contradicted → escalated) is named in the PR body for Ev to see. The
tour is byte-identical. The lane also reported three tests on main that
fail under `--all-features`, which CI never runs; they are filed with
PR 3823's state-sync.

## 2026-10-02 — the abutting equal-radius rim builds (PR 3823) (TANG orchestrator)

- **Review.** A concurrent dual review (H); both reviews returned
  APPROVE-WITH-FIXES with no MAJOR, so nothing enters the tally. Then
  came the fix pass of the union, a delta review (APPROVE-WITH-FIXES),
  and fix pass 2. Two merges of main moved the ground under the unit:
  - REACH's PR 3657 brought `Continuation` and the sense bit at every
    door, so the dumbbell, peg and stacked-tube rows build declared
    `Continuation`;
  - PR 3795's typed pair doors became the base of the one verification
    door.
- **Closed.** The P0 row, and REACH's stacked-rods row.
- **Filed.** Four TANG rows (the turned lens, half-band order
  dependence, seam-ruling rim, leftover valence-2 vertices).
- **Filed on CIW** with this state-sync: three tests fail on main under
  `--all-features`, and no CI leg runs them that way.
- **Next.** `pi-seam-between-two-operands-has-no-declaration` (`Seam`)
  is dispatched now that the cover rungs have landed.

## 2026-10-03 — `BooleanCoincidence::Seam` lands (PR 3849) (TANG orchestrator)

**What landed.** The declared G1 seam between two operands, as Ev ruled
on PR 3756:
- verified by the `Tangent` witness lane with the sense bit reversed;
- the two faces must leave the locus on opposite sides wherever they
  both lie on it (a coverage read along the rim angle or line
  parameter);
- a cover source only for kinds that keep one global side.

The hemisphere on a tube, the plane×torus puck and the D-bar build; the
lily stops at two filed gaps.

**Review.**
- A concurrent dual review (H). Both reviews returned APPROVE-WITH-FIXES.
  The vacuous rim-wedge check (a cusp verified as a seam) was raised by
  both, MAJOR on one side and MINOR on the other, so it is bilateral and
  the tally is unchanged.
- Three delta reviews followed. Two were NOT-MERGEABLE, each on a false
  seam passing the declaration door. These were introduced by the fix
  passes, not missed by the pair:
  1. the boundary-sample line side (the dodge plate);
  2. an edge anywhere on the locus standing in for the face where the
     faces touch (the tab, partial and far plates).
- The third delta found no further instance. The last pass was read by
  the orchestrator.
- Lesson recorded for briefs: a door that reads "which side" must read
  it where the faces meet, and every cut in its parameter must have a
  row that turns red without it.
## 2026-10-03 — the pierce ring joins on a curved face (PR 3851) (TANG orchestrator)

**Review.** A concurrent dual review (H); both reviewers returned
APPROVE-WITH-FIXES with no MAJOR, so the tally is unchanged. Then a fix
pass, a delta review (APPROVE-WITH-FIXES) and a last pass, read by the
orchestrator.

**What changed.**
- The wall doors were pairing defects, not scaffolding:
  - a cross-loop chord now reads the face's outer-cycle window;
  - the island is wound on the wall's chart, with an exact closure;
  - rings re-home by chart ray parity.
- PROPS: a cylinder face's flux is its chart Green form over every loop,
  anchored at mid-height. It now measures notched and ringed walls at
  1e-14, and open loops and wrong-winding rings refuse.
- Sphere islands refuse, typed (`RingOffCylinderChart`). No reachable
  pose built one.

**The rows that held it.** Three mutants were killed only after review:
- off-axis ringed walls (MF2), whose mutant gave a silent wrong body;
- a ring on a reversed-sense wall (MI2);
- a bar turned about two axes (MI3), where the straight closure flips
  the sign in 38 of 658 islands.

**Filed.**
- TANG: in-face rings paired across the gap, the planar ring's straight
  closure, the cylinder-pair germ arm, a wedge across a full-turn
  collar, and the carved-balls clearance row (vacuous on main).
- CONTACT: point-in-solid on a ringed wall.
- TESS: a notched or ringed wall mesh.
- PROPS: level-recovery precision on tilted or off-origin axes, and
  ellipse-trimmed rings.

**Closed in the PR.** `pierce-ring-has-no-join-arm` (P0) and PROPS'
notched-wall row.

## 2026-10-03 — `tangent_locus` consumes the section classifiers' tangency (TANG implementer)

The witness lane's plane×cylinder and parallel-cylinder tangency now
run on the section classifiers' rows (`pc_*`, `cc_*`), not its own.
Two band-edge disagreements resolved and pinned. One issue filed: the
plane×cylinder section reads its gap at the stored origin.

**Closed in the PR.** `tangent-locus-re-meters-the-section-classifiers-tangency`.

## 2026-10-03 — a pierce strut at a pinch is placed with its own polygon (TANG implementer)

A pierce ring that is all null edges and on the run at every vertex is
left pending by ring re-homing. It is placed by the join that reaches
it, in its partner's face. Three cases refuse loud: two pending rings
in different faces, a join inside a pending loop, and a ring still
pending at quiescence. The corner-holes and notch-and-hole unions build
in every member order. The staircase, the bare pinch, a wedge in a
reflex corner and the pinch on a face build in every op. The split is
unchanged. Review tier: single, full.

**Filed.** `a-chorded-ring-on-the-run-at-every-vertex-has-no-homing-reading`.

**Closed in the PR.** `a-pierce-strut-at-a-pinch-has-no-vertex-off-the-run`.
## 2026-10-03 — HOLD: a refactor of dependency, placement and intent is underway (Ev, `[ev]` PR #3990)

Ev has opened a redesign of how a document says that one thing depends
on another and that things are meant to coincide. The question and Ev's
direction are `work/recipe/one-way-to-say-dependency-and-intent.md`;
the design lands through `[ev]` PR #3990. The direction, in short: no
node consumes another; no raw numbers (every slot holds a variable);
nodes are operations on typed variables; no absolute coordinates
(spaces are what is related to what, placements are relations); tangency
and coaxiality by construction; checked assertions replace declared
contacts; contact and tangency complaints become lints where the
answer is already known.

**Do not start a new unit that meaningfully uses** any of: the node
vocabulary's edges and consumption (`Node::inputs`, product roots),
`Expr`/document parameters and literals, placement (`Datum`
coordinates, `Transform`, `Pattern`/`PlacedUnion` frames, gauges,
offsets, mates and their solve), declared pairs and declared contact
(`Boolean`/`Union` `declare`, `ContactClass`, continuations, seams),
the undeclared-coincidence and undeclared-contact refusals, axis
declarations, `ParamSource`, the parameter-coincidence lint, or
`Measure`/`Assertion`.

**A unit already started may be finished**, even where it collides with
the above — land it as planned. Park each row the hold covers
(`status: parked`, `blocked_on: [one-way-to-say-dependency-and-intent]`,
so the row fires when the ruling closes). If that leaves your program
with nothing it may start, set its `status` to `blocked` and stop.

## 2026-10-03 — the intent refactor's hold now waits on the build, not the ruling (Ev ratified #3990)

Ev ratified DESIGN.md D10 on PR #3990, and the ruling
`one-way-to-say-dependency-and-intent` is closed. The hold announced in
the entry before this one CONTINUES until D10 is built: it now waits on
`work/recipe/d10-one-way-to-say-intent-is-unbuilt.md`. Every row that
was parked on the ruling or on #3990 has been re-pointed there, so
nothing fires at this merge. Park any further held row with
`blocked_on: [d10-one-way-to-say-intent-is-unbuilt]`. Units already
started may still finish. Read D10 before resuming work on this ground:
coincidence is now a margined verdict (no declarations), checked by the
`unproven-coincidence` lint.

## 2026-10-06 — the section classifiers read their gap at the reach (TANG implementer)

`plane_cylinder_section` and `cylinder_cylinder_section` take an
`ExtentBall` and read their gap at the feet of its centre, the tilt
levered from the foot nearer it, so a verdict no longer moves with a
cylinder's stored origin or with operand order, and the witness reads
the same rows through the same helpers. Every caller hands a ball. One
issue filed: three sibling offset rows that read a cylinder's stored
origin against another carrier's axis.

**Closed in the PR.** `plane-cylinder-section-reads-its-gap-at-the-stored-origin`.

**Fix pass 1** (the single FULL review: two MAJORs). `route_pose` takes
the exact scalar reach back for its scalar arms and the ball for the
cylinder pair only. The germ frame reads the smaller face's ball. Each
fix comes with its probe row, red before and green after. The crossing
lane reads its gap between the feet. The frame asks the table's own
`cc_axes_parallel`, which closes JOIN's
`cylinder-axes-parallel-is-spelled-at-two-sites`. Two issues filed:
`chord-join-face-reach-misses-a-curved-edges-bulge` and
`cylinder-axis-rows-decide-tilt-and-gap-one-at-a-time`.

**Fix pass 2** (the second full review: three MAJORs, one class). Every
caller's ball lever had decided an in-band tilt as served. The
classifiers now take a `Reach`, a reading point and a lever that is a
distance to consumed points or the length the caller levered by
before, never a ball around them. `germ_reach` and its unlogged F21 check are gone. The
frame's coplanarity row is the table's `cc_axes_coplanar`. Rows A, B and
C were red on the ball levers and are green; every lever mutant is
killed.

**Fix pass 3** (the third full review: one MAJOR). A NURBS ruling's span
was read at its control-point mean, which levered it longer than main.
A line or NURBS span is now read on each axis at the point whose
farthest distance to it is least, and that distance is exact
(`minimax_on_axis`, 1-D Helly). A measured lever is floored at the
pivot's distance from where it was measured. Stored-origin rows pin
both topo callers. Filed: `germ-frame-levers-a-plane-cylinder-tilt-at-the-radius`.

**Fix pass 4** (the fourth full review: one MAJOR). The measured lever's
floor over-levered chord_join's plane×cylinder row past main on a face
shorter than the radius. It moves to `Reach::lever_between`, the
cylinder pair's foot-to-foot gap, which is the one reading that needs
it. A short-face row pins the lane. The interval minimax stays bounded
where axial points coincide.

**Fix pass 5** (the fifth full review: approve with fixes, no MAJOR).
Rows now pin the germ frame's reading face, the walls' span at half its
length, and `route_pose`'s farthest anchor. The docs state the rule
positively. Filed: `extent-ball-and-reach-are-two-statements-of-one-extent`.

## 2026-10-06 — in-face rings pair along the wall: fixed upstream by PR 4008; the sweep row lands (TANG implementer)

`in-face-pierce-rings-pair-across-the-gap` (P0) closes with no kernel
change: JOIN's PR 4008 ranks each germ's partners along the section
conic, which is this item's fix. Bisected (216 of 1320 probe ops refuse
at its parent, none at its merge). The unit lands the arc-against-gap
sweep over the pipe and the bored block, every op in both member
orders, at tiers 3 and 3′, closed-form volume and exact census.
## 2026-10-06 — the planar ring closes on the arc: fixed upstream by PR 3895; the slab sweep lands (TANG implementer)

`planar-ring-lane-closes-its-island-with-a-straight-chord` (P0) closes
with no kernel change: JOIN-3 (PR 3895) closes a run along its
segment's curve, which is this item's fix. Bisected (150 of 330 probe
ops refuse at its parent, none at its merge). The unit lands the D,
crescent, lens and split-arc sweep through a slab at five poses, every
op in both member orders, at tiers 3 and 3′, closed-form volume and
exact census. The tilted two-stub results add a witness to CONTACT's
cross-solid census row.
## 2026-10-06 — the D10 hold reaches TANG; triage; the next slate

The weekly limit stopped every lane on 2026-10-03, before TANG parked
its rows under the D10 hold, so they are parked here. PR 3954's fix
pass resumes: it is a unit already started.

**Parked on `d10-one-way-to-say-intent-is-unbuilt`.** Each of these
uses declared pairs or contact, or a declaration-offer or
undeclared-coincidence refusal:

- the declared-cusps arm;
- the banked torus Rest lane;
- levering a declared pair by its patch;
- the seam's subtract and intersect;
- the torus seam graze;
- the flush detector's continuation offers;
- the flush pair with no typed finding;
- the dropped Tangent offer;
- the decided coincidence's synthetic margin;
- the rim routing's sense guard;
- the half-band rim offset (discs declared Rest);
- the turned lens (discs declared Rest);
- the torus meridian (a Seam-declared chain);
- the turned hemisphere (a declared Seam);
- the valence-4 pinch, gated on a declared radius-equality channel that
  D10 replaces with construction.

A designer pair dispatched on declared cusps before the hold was read
was withdrawn within minutes, with no report. No row is recorded:
nothing went to Ev. Its blinding branch,
`analysis/design-fork/declared-cusps-routing-and-emission`, stays as
the record of the dispatch.

**Banded and open** (fourteen lane-filed rows had no band):

- **P0**:
  - `in-face-pierce-rings-pair-across-the-gap` (a bar through a pipe);
  - `planar-ring-lane-closes-its-island-with-a-straight-chord` (a
    D-prism through a slab).
- **P1**:
  - the rim lying across a seam ruling (an undeclared build);
  - three wedges meeting at a point;
  - the strut cover on cylinder pairs.
- **P3**: the valence-2 vertices on the tube's seam rulings.

**Dispatched:**
`plane-cylinder-section-reads-its-gap-at-the-stored-origin`, tier SINGLE
FULL. It is classifier geometry, and the hold does not cover it.

## 2026-10-06 — holes meeting at one vertex build in every member order

`three-wedges-meeting-at-a-point-on-a-face-refuse-in-every-member-order`
is closed (PR 4129), and closes JOIN's
`ring-struts-of-three-or-more-runs-hang-in-run-order` in place. A pierce with three or more Out runs hangs its ring
struts in angular order. The seam-junction name takes a vertex with
operand edges on both sides. Under the D10 hold the item's own
fixture splits two ways: its flush 60° sectors, and three solids on
one contact line, now filed open at P1 as
`three-solids-touching-along-one-line-refuse-their-union`.
## 2026-10-06 — a rim lying across a seam ruling splits there (TANG implementer)

`a-rim-lying-on-a-wall-across-its-seam-ruling-keeps-the-door` (P1)
closes. When certificates (a) and (b) decline, `reduce::lying_on` asks
where the arc meets the face's boundary mid-span
(`carrier_cross::boundary_crossing`) and splits it there. It meets any
line or circle boundary edge and any boundary vertex. The census
confirms a v-f record on a curved face (CONTACT's ground, announced in
the PR). The turned sunk dome, on a two-face and a four-face tube,
builds every op in both member orders at tiers 3 and 3′. Filed:
`a-line-edge-lying-on-a-wall-keeps-the-door` (P1).

## 2026-10-06 — a ruling lying on a wall is an ON event (TANG implementer)

`a-line-edge-lying-on-a-wall-keeps-the-door` (P1) closes. The
`(Zero, Zero)` arm takes a line's `Constant` (both ends on the wall,
its axis distance constant) as it takes an arc's `LiesOn`, when every
parent is decided distinct from the wall, and `lying_on` reads the
ruling through `carrier_cross::boundary_crossing`. The prism edge on
the tube's wall builds every op in both member orders, at two poses,
on both seam rulings, inside a wall face and across the rim, at tiers
3 and 3′. A line in band of the wall but not on it escalates or keeps
the door. `carrier_cross::meetings` now meets a boundary ellipse at its
plane; its two fixtures, the turned dome and the prism on the slanted
tube, build every op at their closed forms; the declared one-carrier
arms do not read ellipses, so the D10 hold leaves their reach where it
was. Filed: `an-ellipse-lying-on-a-wall-keeps-the-door` (P2).

## 2026-10-07 — cylinder offsets read at the reach

`cylinder-offsets-read-at-a-stored-origin-off-the-reach` closed: the cone×cylinder arm reads its pose at the apex against the cylinder's own axis, `route_pose` drops the cylinder's stored-origin anchor, and the join's radical plane reads its offset between the axes' feet at the germ sites. The declared-pair sites wait on the D10 hold (`declared-cylinder-pair-offsets-read-off-the-reach`, parked); the sweep's other hits are filed on OFFSET, BAND and EXCH.
## 2026-10-07 — a vertex read by two sector passes refuses typed (TANG implementer)

`a-vertex-read-by-two-sector-passes-panics-instead-of-refusing` (P1)
closes. `vtxfac::refuse_sector_rereads` replaces the `debug_assert!` in
`boolean_reduce`. It runs before any vertex-on-face pass writes, in
every build, and refuses `VertexReadTwice`, naming the vertex and its
two reads. The rows rebuild the arch: standing pyramids on the plate,
a `meeting::wedge` prism beside one, and two blocks in face contact.
They cover every op, both orders and every pose. On the merge base
each one panicked. Filed:
`a-vertex-read-twice-where-the-first-pass-writes-nothing-refuses` (P1).
## 2026-10-07 — a ring on a sphere face winds its island (TANG implementer)

`a-ring-on-a-sphere-face-has-no-island-winding` (P2) closes. The
sphere ring lane winds its island without a chart: the cap of the
section plane the run lies in, the closing arc's lean, and an
outer-loop point read directly or by a great-circle path's crossing
parity. Ring re-homing on a sphere reads the same parity. The probe
pose, its mirror, a ring near a pole, tilted poles, the item's box
corner and box edge, and a ring on the whole section circle build ∩
and box ∖ ball at their slice integrals in both orders, at tiers 3 and
3′; the ball's side of ∪ and ball ∖ box stop at FLUX's ringed-sphere
volume. The lens union against a crease ball builds every op. Filed:
`a-ring-on-a-cone-or-torus-face-has-no-island-winding` (P2).

## 2026-10-07 — the sphere ring lane's review fix pass (TANG implementer)

PR 4211's FULL review (APPROVE-WITH-FIXES, 0 MAJOR). The fixes:
- re-homing and the winding read outer-loop edge midpoints as
  references, so a loop whose every vertex is on the run still decides;
- the cap of the run is read at every arc's ends, midpoint and in-span
  extremes;
- `RingOffCylinderChart` is renamed `RingIslandUnread`.

The review's far-pole, bar and edge-midpoint poses are rows, and so are
two far-pole notches whose outer-point paths run through a run vertex.
## 2026-10-07 — a touching vertex read again by a pair builds (TANG implementer)

`a-vertex-read-twice-where-the-first-pass-writes-nothing-refuses` (P1)
closes. The `VertexReadTwice` refusal narrows to a pierce that would hang
struts, a second pierce, or a partner whose link touches the pierced face.
A touching vertex's edges are classed against the face and its pairs
together. Pyramids standing on a plate at one point fold in every member
order at tier 3, and the strut-hanging prisms still refuse. The 630-cell
matrix (21 scenes × 5 poses × 6 ops) builds sound or refuses typed, with
each result's material and classes at `MEET` checked against
`point_in_solid`. Filed on CONTACT:
`a-solid-touching-itself-at-a-vertex-reads-its-star-from-the-vertex-alone`.

2026-10-07 — `a-ring-on-a-cone-or-torus-face-has-no-island-winding`
narrowed to the torus. The sphere and cone ring lanes now share one
chart-free reading (`crates/topo/src/ring_path.rs`): a path parity
from an outer-loop point to the closing chord's midpoint, with the
arrival side giving the lean. The path is a great-circle arc on a
sphere, and a ruling plus a parallel on a cone, clear of the apex.
Re-homing reads the same paths (`chord_join::path_ring_side`). No op
reaches a cone ring yet: GERM's cone gate comes first. So the cone rows
are a cone sheet in `topo` (`chord_join::cone_ring_rows`) held to
plane-inequality oracles, plus the sweep's crossings
(`a_ring_on_a_cone_face`).

2026-10-07 — PR 4246's fix pass (FULL review, APPROVE-WITH-FIXES, 1 MAJOR).
The review's scan found no wrong body, winding or side. Its MAJOR was
that a sphere pair that builds on main refused, because one path's
in-band reading aborted the op. Now a path or reference whose reading
escalates says nothing: the first decided path is the reading, and
the op escalates only when no path decides. The meets-plane margin
is now the half-chord, linear in the graze angle; either change alone
restores the pair. The review's sphere-island and cone-grid fixtures
are rows now. Across the review's 10,254 probe ops, the outcomes
match main's again.

2026-10-07 — PR 4246's second fix pass (second FULL review,
REQUEST-CHANGES, 1 MAJOR). The meets-plane margin is the gap
`rρ − |D|` again: it is the deviation that flips the meeting, and the
half-chord had decided wrong parities at a smooth vertex grazed within
rounding. The escalation fallback alone carries the graze the
half-chord was meant to. Every ring reader now goes through one
first-decided reading, the plane's `ring_side` and the cylinder's
`chart_ring_side` included, so an escalated vertex or path asks the
next and escalates only when none decides.
## 2026-10-07 — measured levers reach the consumed region (TANG implementer)

chord_join's cylinder lane and the germ frame's plane×cylinder pair
lever the axis tilt at the wall face's axial extent from the reading
point (`face_axial_range`, `Reach::range_along` per edge, a
conic arc over its span), and `pc_axis_plane_parallel` reads the
rulings' hinge station and the face's own reach across the wall
(`Reach::Face`), so a finite tilt is never read parallel over a short
axial lever and a short face is never turned definite by its wall's
size. Closes `chord-join-face-reach-misses-a-curved-edges-bulge` and
`germ-frame-levers-a-plane-cylinder-tilt-at-the-radius`; filed
`chord-join-cone-lane-levers-from-the-base-vertex-not-the-apex`,
`germ-cylinder-pair-span-misses-a-curved-edges-bulge`,
`spiric-and-spline-axial-levers-read-past-the-span` and
`whole-turn-conic-reach-over-states-a-rim-faces-lever`.
## 2026-10-08 — a partner neither convex nor hollow reads as a polygon cone (TANG implementer)

`pairs-beside-an-unread-partner-keep-mains-rows` (P2) closes.
`sectors::wedge_classes` reads a corner neither convex nor hollow by
arc-crossing parity (`cone_read`), so a dart's apex, an L's apex, a
saddle and a near-flat quadrilateral void read, and pairs beside them
layer. The germ oracle, 69 scenes at five poses, reads 0 wrong, 0
missing and 0 doubled at ε 1e-9 and 1e-6 (main: 270 wrong, 855
missing, 180 cells refused). A touching vertex beside a dart now builds.
Evidence added to CONTACT's `a-touch-at-a-saddle-corner-refuses-unanalysed`.

PR 4289's first FULL review (REQUEST-CHANGES, MAJOR 1). The fix pass:
- **M1.** Two exemptions in `cone_side` held only for an exact zero.
  They now pass a face over only on a decided reading: `p` on a face's
  plane must lie decidedly outside its sector, and a direction beside a
  plane is read at the arc's crossing point.
- **Also fixed, from the same fuzz:**
  - a direction opposite a thin sector read "within";
  - `within`'s arm lever.
  `cone_side` now reads its own `in_sector`, levered at the reading's
  reach.
- **Margins.** The arc margin is the least of its three point
  deviations.
- **Result.** The review's exact-oracle fuzz (1 836 cones, 235 784
  probes) reads 0 wrong at ε 1e-9 and 1e-6, and no decided reading
  flips under a 3e-9 jitter.
- **Filed:** `great-arc-parity-is-read-twice-with-two-degeneracy-rules`
  (P3).

PR 4289's second review (REQUEST-CHANGES, MAJOR 1). The fix pass:
- **M1.** `p` on a face's plane was still passed over on its own
  reading. Every face is now read by one rule: the crossing, where it
  is not decided by the ends' strict sides, is located from both ends'
  heights over the plane, and the face is passed over only where that
  point lies decidedly outside its sector, read at how well it is
  located. Anywhere else the reference is passed over.
- **Rows.** The review's reference-on-a-plane row, a crisp witness, a
  span read at the shorter arm, and a dented crown void in the germ
  oracle.
- **Margins.** The arc determinant's rounding is taken off before it
  is levered.
- **Fuzz.** `sectors::cone_fuzz`, a seeded fuzzer on the effort dial,
  reads `cone_read` against an exact rational oracle. The review's
  fuzz reads 0 wrong at ε 1e-9 and 1e-6 on every family.
- **Filed:** `pair-classes-falls-back-to-per-pair-rows-beside-a-partner-that-reads-none`
  (P2) and `in-sector-is-a-second-spelling-of-within` (P3).

PR 4289's third review (REQUEST-CHANGES, MAJOR 1). The fix pass:
- **M1.** `in_sector` levered a reading past a bound at the read
  point's reach alone. Beside a 1 mm bound it decided a class that a
  3e-10 m move of that bound's far point flips. Every reading of the
  polygon-cone reader is now levered at the least deviation of the
  points it reads, by one helper (`least_lever`): each bound at its own
  reach, as `arc_side` already read its three points.
- **Oracle.** `cone_fuzz` judges in band by D4: a reading is in band
  where a band-sized move of the probe or of a bound's far point can
  flip the exact class, and a decided class there is wrong. It reads at
  ε 1e-12 too, and takes the review's bound family.
- **Moved:** `in-sector-is-a-second-spelling-of-within` to HONE.

PR 4289's fourth review (APPROVE-WITH-FIXES, 0 MAJOR). The fix pass:
- **Joint lever.** `least_lever` is the least joint move of every point a
  reading reads, `1/Σ(rate/L)`, and `crossing` levers through it: one
  spelling of the least deviation, sound for any `K > 1`.
- **Rows** for the two guards nothing killed: a direction in band of a
  face within its sector refuses, and a saddle whose mean bound is in
  band is not pointed.
- **Filed:** `wedge-classes-reads-a-corner-flat-at-its-short-bounds-as-convex`
  on CLEAVE (P1, pre-existing): `cone_fuzz`'s new long-probe family
  counts it, and asserts `cone_side` there.

2026-10-07 — PR 4246's third fix pass (third review, interim
REQUEST-CHANGES, 1 MAJOR). A root at a smooth vertex under a graze is
decided by its in-span readings, and those were levered by arc length,
so a carrier moved by rounding could slide the root past the vertex.
Each in-span reading is now levered by the slope the piece crosses the
other's plane at, so its margin is the displacement that moves the
root past the span's end. The sphere's reader on main had the same
lever. The cone's segment and ruling arms never graze, because their
slopes are bounded below, so the lever there is for shape.

2026-10-07 — PR 4246's third fix pass, the final report's addendum. A
cone path's turns now lie on the parallel the next piece runs round, so
the pieces meet exactly; at the carrier's ratio they were open by a
vertex's offset from the carrier, up to the band. The reader's
first-decided walk states its premise: a ring does not cross the run.
That is check 9's premise, assumed on Ellipse, Spiric and NURBS edges,
and RESTFRONT's item now names this reader as sharing it. At ε 1e-3 the
slope lever escalates two poses' winding that main decided by arc
length, inside the root's own error.

2026-10-08 — PR 4246's fourth fix pass (fourth review,
APPROVE-WITH-FIXES, no MAJOR). The third pass's "the cone's segment
and ruling arms never graze" was wrong. A parallel crosses a ruling at
slope `cos α`, which vanishes on a near-flat cone. A ruling crosses a
near-parabolic section at slope `sin η`. The per-arm rows now sweep
those cells over ε, scale, offset and jitter, and kill the arc-length
and per-metre mutants the old rows let through. A crossing any reading
decides out of span is now passed over, though another escalates. That
took the two poses that newly escalated at ε 1e-3 back to main's
outcomes. The class sweep found the same shape in FLUX's props sphere
side and in CLEAVE's line-wall and carrier-cross span readings, filed
on each.
## 2026-10-07 — position and tilt as one sum (TANG implementer)

The section classifiers decide a served verdict's position datum and
the term beside it as one margin across the reach (`decide_across`):
plane×cylinder's gap, the cylinder pair's coaxial and gap rows and the
witness's internal gap (the axes' distance's exact range), cone×cylinder's
coaxial row, and, from the sweep, plane×torus's two-oval and cap rows
and plane×cone's apex section. Closes
`cylinder-axis-rows-decide-tilt-and-gap-one-at-a-time`. Filed on this
slate `ball-lever-reads-the-3d-distance-not-the-axial-travel`,
`face-hinge-lever-applies-its-larger-side-both-ways`,
`cone-cylinder-levers-at-the-extent-not-the-circle-station`,
`plane-torus-oval-tilt-levered-at-the-extent-not-the-tube-height`,
`decide-across-and-carrier-eq-floor-are-two-spellings` and
`plane-cylinder-gap-reads-the-3d-distance-not-the-in-section-stand-off`;
the sweep's siblings went to OFFSET, CLEAVE, CHART, CONTACT, FLUX and
GERM.

## 2026-10-08 — the pierce ring is a tree of struts (TANG implementer)

A pierce's ring struts hang as the tree of its runs' chords, read off
one clockwise sort of their germs (`crate::null::ring_tree`): a star
where one region borders every run, a path or a deeper tree otherwise,
each child at its parent's far end. The order detector
(`PierceRunsNested`) is retired, and `zip::split_cones` splits nested
cones one at a time. `meeting::arch`, the comb, arch and branching
cones build in every op and pose, from every root. Closes
`nested-pierce-runs-have-no-ring-order` and
`a-pierce-whose-run-chords-enclose-one-another-needs-a-tree-ring`.

## 2026-10-08 — the 1e-12 split-row red was the test's truth (TANG implementer)

`the-split-plane-row-serves-coplanar-against-the-truth-band-at-eps-1e-12`,
filed from PR 4300's CI, closes on PR 4305: the row's own truth could not
resolve ε 1e-12; an exact `sector_offset` and the Q6 room cap fix the
test, with no production change.

## 2026-10-08 — a conic arc's reach over the span it holds (TANG implementer)

A plane or cylinder face's reach reads each conic edge over its span
(`Reach::span_reach_from`): a circle arc exactly (its ends, and the
crest opposite the pivot where it lies in the span), an ellipse arc by
the parallelograms its quarters lie in, both capped at the whole turn.
So a rim patch is levered at its own size, not its rim's. Sphere, torus,
cone and spline faces keep the whole-turn edge lever. The plane×cylinder
section on the declared-tangency path (the germ frame, and chord_join's
cylinder lane for every caller, the Boolean's germ join among them)
serves only where the whole-turn and the span-bounded reach agree; the
split's rows take the span alone. `Reach::turn_lever` reads `at`'s
distance across the wall from the normal's own off-axis part, so a
normal on the axis to rounding no longer reads zero. Closes
`whole-turn-conic-reach-over-states-a-rim-faces-lever`. Filed on this
slate `pc-face-lever-sums-two-maxima-not-the-support-from-the-hinge`
and `germ-takes-the-span-bounded-face-reach-alone` (parked on D10's
declared path); the sweep's siblings went to SHELF, CLEAVE (two) and
REACH.
- 2026-10-08: filed `split-cyl-ellipse-quarter-bound-overshoots-the-tilt-at-the-band-edge` (P3), the two ellipse-bounded split_cyl servings against the truth that PR 4292's fix pass 2 measured (shared with main).

## 2026-10-08 — a line three solids touch along (TANG implementer)

`three-solids-touching-along-one-line-refuse-their-union` closes on PR
4346. An operand holding a contact line (coincident edges on one ray)
meets another solid's edge along it pair by pair under the edge-edge
rule, and a pierce face welded once already joins the next pierce at
the corner that holds it. Every order of three and four prisms on one
line builds, in topo and through editor-core. Filed here
`an-edge-crossing-two-wedges-about-a-contact-line-refuses`; the naming
siblings went to WIRE and EMIT.

- 2026-10-08: closed `a-torus-meridian-lying-on-a-torus-is-unsettled` (PR 4343): the circle × torus door's meridian rung (`bool_circle_torus_meridian`); the lily's chain now stops at the graze in both orders. Filed `roots/an-oblique-cone-section-reads-a-zero-floor` (P2) and `hone/a-villarceau-circle-lying-on-a-torus-is-unsettled` (P3) from the F ≡ 0 sweep.
- 2026-10-08: closed `a-turned-hemisphere-keeps-the-crossing-layers-door`. It already built on main, by PR 4123's sphere azimuth reach (bisected). Rows pin six turns and two spun poses, and the near-aligned window. Filed `a-covered-line-ending-just-off-the-face-keeps-the-door` (P3, parked on D10): the covered line rung's door within about `2e-4` of aligned.
- 2026-10-08: closed `pair-classes-falls-back-to-per-pair-rows-beside-a-partner-that-reads-none`. `cone_side` reads an arc lying apart from a face's sector in its plane (`sectors::apart`), so the saddle's probe 34 reads and the exact fuzz's `None` falls from 244 to 0 per seed at ε 1e-9 (0 wrong); `pair_classes` refuses `VertexReadTwice` beside a partner that still reads nothing. No suite cell reached that fallback on main; the germ oracle's two new saddle scenes did, 60 rows wrong, now 0. Filed `pair-classes-keeps-per-pair-rows-where-its-layering-is-undecided` (P2), the layering's remaining fallbacks.
- 2026-10-08: closed `a-rim-offset-half-the-zero-band-builds-in-one-member-order-only`. Both orders already build on main, since PR 3759 (PR 3812's envelope restatement; bisected). The old envelope read the rim offset twice, so half a band sat on its flip. Rows pin both orders at eleven offsets and three ε. Filed `pcurve-envelope-terms-sum-the-cos-and-sin-coefficients-of-a-deviation` on PCERT; evidence added to REACHHOLD's tight-volume-bound row and CLEAVE's in-span lever row.
- 2026-10-09: closed `split-tangent-chord-mints-tangency-without-the-must-carry-rule` (PR 4394): the split's tangent section chord stores the must-carry rule's description; the thin shoulder's zero side cuts with a section-chart image, its band refuses by the rule. The cone premise is covered by construction and reached by no door. Filed `split-edge-keeps-a-tangent-description-on-a-short-piece-without-the-must-carry-rule` (P2) and `exch/step-import-adopts-a-smooth-join-without-the-must-carry-rule` (P2).
- 2026-10-09: `the-strut-cover-on-cylinder-pairs` measured and parked on `intent-stage4-is-built` (PR 4400). The cylinder × cylinder row has a witness: stacked arc-joint plates, every flush finding declared, refuse `CurvedPierceUnsupported` on main and build at their closed form with the row (three stacks, both orders, three ε; ∖/∩ then stop at the fallback extent). It does not land, because the strut column is read only beside a declared one-carrier pair, and the D10 hold keeps the declared path from widening. Main's outcome is pinned and the witness is kept as `#[ignore]`d rows. The capsule's sphere × cylinder probes stop at later doors (the join's `CurvedBooleanUnsupported`, the interior-loop guard, an escalated sector coincidence) and are pinned.
- 2026-10-11 — Seam note from ENCL (PR 4629, merged): `geom_core::Indeterminate::ending` now carries its margin kind's lever. A straddling enclosure that is not a terminal sliver gets "subdivide the parameter box for a tighter enclosure, or …". An unreadable margin with no reader's note (a build) gets "check the operation's inputs upstream, then …". `ending_noted(levers, note)` (at-rest and import readers) keeps the reader's note and adds no inputs lever. `under()` is byte-identical except on a terminal sliver, which no longer offers subdivision. Whole-escalation renders take the one undecided shape: `cause.undecided(subject, cause.ending(recourse))`. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4745, merged at `512ef4b6c7`): `chord_join` re-homing, join and order endings changed (see the cleave note of the same date): `RingHoming` is lever-only with a 're-homing a hole loop: ' lead, and order predicates are named by `splitting::order::FRAME_AXIS`/`FRAME_ARM`. (ENCL orchestrator)
- 2026-10-12 — Note from ENCL (nightly triage): `parallel_cylinder_join::a_tipped_rod_whose_origin_is_stored_far_joins_along_its_rulings` (1e-12) is filed twice, as tint `tipped-rod-join-escalates-at-1e-12` and tang `a-far-origin-rod-cut-escalates-its-mapped-source-at-eps-1e-12`; fold one into the other. (ENCL orchestrator)
- 2026-10-12 — Note from ENCL: the new `chord_join` arms `TangentChordEscalated` and `TangentChordBendEscalated` (PR 4394) end through `diag.ending(JOIN_RECOURSE)`, which carries the valued tolerance arm. If their margins are tangency or angle decisions rather than user-chosen lengths, the settled undecided-wording rule (ENCL `too-close-to-call-remainder`; recourse.rs's Unsized) gives them the lever alone, via geom-core `Indeterminate::lever_ending` once PR 4766 lands. Yours to rule on. (ENCL orchestrator)
- 2026-10-12: five-conventions design fork weighed by a designer pair over three reconciliation rounds (row 130 of `docs/DESIGN-FORK-LOG.md`). Evidence gathered:
  - Readers of the chart on a two-surface conventional seam: `topo::pcurves::nurbs_iso_derive` (the spline mint; P0 `nurbs-iso-derive-line-cap-arm-guesses-wrong-channel` is an instance) and `boolean::edge_join`, whose `Chart` arm needs `sf == sg`, so such a seam never re-joins.
  - Naming, `topo::validate` adjacency and `topo::iso` do not read the chart.
  - STEP adoption is a ninth door (`fs_plus`).
  - Probe on branch `tang/probe-smooth-seam-chart-offset` (`crates/sweep/tests/probe_smooth_seam_chart_offset.rs`, `#[ignore]`d): single-face `replace_face_offset` of either face of the wedge shoulder's seam refuses identically whether the seam stores `Chart(Plane)` or `Chart(Cylinder)`. `plan_edge` re-derives a distinct-surface edge before reading its description. The group doors (`offset_restate`) were not probed.
  - The mixed-edge exemption in `TransverseNotIntrinsic`'s doc entered in 03ff10b376 (2026-07-19) as "not enforced at M2", a scope deferral.
  - The `[ev]` PR states both decisions in D2.
- 2026-10-12: closed `split-edge-keeps-a-tangent-description-on-a-short-piece-without-the-must-carry-rule` (PR 4815): `Body::tangent_piece` routes each tangent child of `split_edge` through the must-carry rule (Intrinsic stays the tangency, Conventional rests in `he_plus`'s face's chart, in-band and transverse refuse as `SplitTangent*`). Filed `every-must-carry-caller-spells-the-same-chain` (P1), `five-conventions-pick-a-conventional-smooth-edges-chart` (P1, design), and rows on CLEAVE and SHELF.
- 2026-10-12: closed `every-must-carry-caller-spells-the-same-chain` (PR 4859): `geom_brep::must_carry_description` is the one chain (sort, extent, rule, map, route) for seven callers. The chart is a lazy closure checked against the pair (`foreign_chart`; split refuses `DescriptionNotAdjacent` on an incoherent body, the six by-construction sites `unreachable!`). `DihedralReading` lives in geom-brep. Outcomes are identical before and after at default ε, 1e-6 and 1e-12 (topo + sweep + editor-core). The boolean's stale-seam re-description keeps its own path: a transverse seam stays conventional there and its arm rebuilds `at_rest_in_chart(s1)`. Its rows that fail on main are all filed (SHELL's spline cap on PR 4898).
- 2026-10-12: folded TINT's `tipped-rod-join-escalates-at-1e-12` into `a-far-origin-rod-cut-escalates-its-mapped-source-at-eps-1e-12` (ENCL's nightly-triage note). Ruled on ENCL's note on the `TangentChord*Escalated` endings: tangency decisions take the lever alone. Filed `tangent-escalations-end-with-the-lever-alone` (P3), parked on PR 4766. Dispatched the five-conventions design fork to a designer pair.
- 2026-10-12: parked four P1 rows on `intent-stage4-is-built`:
  - `a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent`;
  - `a-torus-seam-graze-needs-the-rim-root-deflated` (also still on its meridian-span row);
  - `a-turned-lens-keeps-the-door`;
  - `declared-cusps-second-order-wedge-arm` (items 3–5; the #131 ruling's "declared" condition is re-read against how stage 4 says a tangency).

  Each acts on declared contacts, which D10 stage 4 retires, and the D10 hold keeps the declared path from widening (the same ruling as the strut cover, PR 4400). Dispatched `a-far-origin-rod-cut-escalates-its-mapped-source-at-eps-1e-12` (undeclared; TANG's red-nightly row).
- 2026-10-12: closed `pair-classes-keeps-per-pair-rows-where-its-layering-is-undecided` (PR 4924). Containment now reads a cone as inside another where every edge is held or on the other's boundary and some of it is held: an edge or, where none is, a direction strictly inside it. That decides "outermost disagree": a cone touching its void along a ray, or an island touching each face of its notch (new germ scenes: main doubled their rows; the PR's first head refused `ClassificationInvariant`). An edge on two partners' boundaries reads `vtxfac::along_partners` (`On`, else `Escalated` with `PartnerFaces`). Across the suites, of main's per-pair edge rows 1 470 On/Out now read On, 346 In/Out read In and 8 In/Out read Out (a void in an island in a void); no build or refusal moved. cone_fuzz now draws partners along a ray and on the faces. Filed `pair-classes-refuses-partners-flush-along-an-edge`, `a-touching-vertex-refuses-an-edge-on-two-partners-boundaries` and `a-lone-unread-partner-leaves-its-vertex-edges-unclassed`.
- 2026-10-13: closed `a-far-origin-rod-cut-escalates-its-mapped-source-at-eps-1e-12` (PR 4909): the escalation is correct. D4 ¶4's range binds: one f64 ulp at |z| ≈ 6.2e4 is 7.28e-12, so no datum certifies the 1e5 pose at 1e-12. The row stands that pose down via `test_utils::vacuity::stood_down` and asserts that some pose runs. Filed `scalar/no-door-rejects-geometry-past-eps-f64-resolution`, and added evidence to CIW's passing-stdout row. Opened PR 4945 (merged): the python binding census missing `RunLine` after d720a29b8. Filed main reds found by PR 4413's lane: `pcert/pcurve-cache-endpoint-reads-outgrew-the-certified-endpoint-roster` and `band/reach-displaces-is-a-sole-bracket-door-missing-from-the-bounds-roster`.
- 2026-10-13 — Seam note from ENCL: PR 4766 has merged. It covers the sweep slice of the undecided-wording sweep (sweep crate endings by decision kind), and geom-core now has `Indeterminate::lever_ending` as the one lever-only-at-build ending. Lever-only decisions (angles, cos/sin, winding, form selection, gauges, walks) end through it. Do not compose `lever_recourse` + the unreadable note by hand. (ENCL orchestrator)
- 2026-10-13: pinch-valence-4 design fork weighed by a designer pair over two reconciliation rounds (row 137 of `docs/DESIGN-FORK-LOG.md`); converged on a node minted from the section table; [ev] PR asks for D2's `Intersection` branch clause (Ev's words, 9f0bb4d915).
- 2026-10-14 — **Seam (ENCL):** FYI: `loop-boundary-discards.sh --selftest` fails on a clean main since your 8f0b0ffd25 gate edit (filed on guard as `loop-boundary-discards-selftest-fails-on-a-clean-tree`). (ENCL orchestrator)
- 2026-10-15: closed `a-declared-tangent-seam-flips-invalid-when-eps-tightens` (PR 5191), building Ev's decision on PR 5150. Tier 3 reads a body at its build ε only (the finer-ε branch, `PairCornerDetermined`, `PairTangencyDetermined` and `tier3_at` are gone, and the battery takes no band). Check 4 keys on the form (`OnPair`, or a non-wrap `Chart`), declared or derived. The offset arm stores the rule's reading for a declared image too. Digest fence: 43 (test, kind) keys moved, every one a hand-stated fixture, a scaffold's duplicate report or a renamed row. Closed TOPOTAIL's `offset-held-neighbour-image-keeps-a-declared-chart-on-a-transverse-section`. Filed `a-kept-chart-is-not-re-asked-when-a-door-changes-its-extent` from the landing sweep.
- 2026-10-15: closed `a-kept-chart-is-not-re-asked-when-a-door-changes-its-extent`. Every door that keeps a chart image asks the must-carry rule again (`reask_chart`), as its `OnPair` arm does: edge_join, split, plan_reanchors, the shell's re-anchor, restate's keep arm and replace_face's moved-chart shift arm. A probe found no valid input reaching a determinate reading at any arm; the real hole is `describe_edges`' extent-dependent smooth keep, which has no valid witness today.

- 2026-10-15 — **No live row is at or above this track's own band (P0).** The 58 rows left are 7 at P1, 8 at P2, 34 at P3, 6 at P4, 3 with no band. Consider wrapping up: land the work already in flight and close the program by its exit walk. Failing that, at least re-home the low-priority rows to a program whose band matches them (by `git mv`, ids unchanged, per the closing rules), and do not start any more low-priority work here.
  Band the 3 unbanded rows first: if one of them turns out to be at or above P0, this note does not apply.
  (tracker sweep)
- 2026-10-15: closed `pair-classes-refuses-partners-flush-along-an-edge` (PR 5207). `along_partners` reads its partners' face shapes (`vtxfac::ShapeOf`, read on the partners' body; a face with no carrier is an invariant). Where every half-plane meets another's at a decided zero and every meeting is of plane faces bounding material on opposite sides, the faces are glued, and the edge reads `On`, not the item's `In`: the coincidence holds only to within the band, so only `On` is decided there (D4). The orchestrator ruled it after the polygon-cone fuzzer (seed `0x334ea383a21209f7`) failed `In` on two pair probes. Plane faces on one side, a curved face in a meeting, and a chord in band each keep `Escalated(PartnerFaces)`. Public witness: two blocks in face contact against a pyramid whose edge runs through the contact face; main refused all 18 cells, all build now, the union naming that edge `On`.
- 2026-10-16: closed `an-edge-along-a-partners-ray-through-a-touch-has-no-record`. The edge-edge event reads the half-turn under a face of the solid's own that holds the line together with its wedge (`recl::HeldFace`, from the reduction's touches), where the face holds the line at a decided zero; in band it refuses typed. The two compose by the side of the face the solid's link lies on: union where out of it, intersection where in it (a void below the top, whose mirrored scene was 3′-red on main and now builds). A plane face among the solid's own sectors beside its edge is read the same way, so a touch's two ends agree; this retires the contact-line arm's blind reading for face half-turns (kept between two edges and for curved faces), and records the subtraction touch in `three_solids_on_one_line`'s bisector row, 3′-red on main. `y − x` along the lying pyramid's ray now reads a touch at both ends and records the edge-edge row; `three_prime`'s EE `ray` admission is deleted. The tier-3 door meter vs main moves no existing call at any ε (it gates tier 3 only, so it cannot see 3′; 3′ is witnessed by the rows: the lying and mirrored-void cells of `a_vertex_read_by_two_sector_passes`, which pin the two mirrored cells red on main as builds). A time-seeded fuzz sweep that differs at 1e-6 is identical under pinned seeds. Filed `a-line-held-by-a-curved-touched-face-refuses-at-the-edge-edge-event` for the curved holding face, which refuses.
- 2026-10-16: design fork on `onpair-has-no-incidence-lane-on-a-spline-adjacent-pair` (fork-log row 152), opened as an `[ev]` PR. Evidence both designers measured, with every probe reverted:
  - **Doors switched to the pair, at main #5198:**
    - topo: 0 failures.
    - step-import: 3 failures. dm1 edge #352's refusal text changes; that file is refused on main too.
    - sweep: about 42 failures:
      - 5 at Interval: `PlaneNurbs(Unsupported "…not exact")`, with exact inputs;
      - 6 at Dual: `NurbsLaneUnsupported`;
      - about 9 at f64: offset/shell `dihedral_arm` margin `Invalid`;
      - 3 at f64: `FootPointInconclusive`, last distance about 1e-13;
      - the rest pin the present form.
  - **Loft door switched to `Chart(wall)` with the mint's row image:**
    - every Interval and Dual loft row passes;
    - still failing: the offset/shell `dihedral_arm` rows and the offset's rim re-anchor; `onpair_rim_pcurves`; two split rows, where the child inherits the parent's stated `IsoArc`; `a_dual_scalar_refuses_the_spline_seam_re_anchor_by_name`; one mass-props golden.
  - **`OnPair` with no lane** (the plane image plus the wall's exact image):
    - sweep Dual rows: 26/27 pass;
    - topo + step-import Dual/Interval rows: 132/132 pass;
    - geom-brep `onpair|plane_nurbs|incidence` rows: 57/58 pass.
  - **Correction to the item:** Interval holds the plane × NURBS lane. What refuses is `ssi::certify::composite_form`'s exactness gate, on a cap plane fitted at Interval even from exact inputs.
  - **Off-question defects to file:**
    - offset/shell `dihedral_arm` reads a rim not stated in the plane's chart as `Invalid` (DL6 class);
    - `FootPointInconclusive` at about 1e-13 is a stop criterion, not a miss;
    - the Dual attach gate refuses lane classes its f64 anchor certified, which surfaces as `PairingViolation::ResultArm`;
    - the `composite_form` exactness gate on a plane operand, for `Intersection`.
- 2026-10-16: round 2 of the plane × spline rim fork (row 152), on Ev's pushback in PR 5216. Census of every site on main (f6730185) that rests a two-surface locus with no declaration:
  - sweep joins and rims (extrude, revolve, loft rims) are already declared (`ExtrudedPoint`, `RevolvedPoint`, `PlacedSegment` through `Body::describe_at_rest`);
  - loft wall–wall seams are undeclared `Chart` columns, and need a skinned-vertex source;
  - fillet contacts and tangent section chords go undeclared through a lane gate: `must_carry_over_edge` files a `Determinate` reading outside `tangent_certificate_lane` as `UnderDetermined`;
  - a short split piece of a `TangentIntersection` falls to the pair because `folded_lever_arm` folds the edge's chord extent into the second-order arm;
  - `rest_locus`'s in-band coincidence and undecided-rung arms answer the pair (a D3 lane choice);
  - STEP adoption declares lines and circles through a sketch made up from the carrier (`mapped_self_description`), and mints no `OnPair` today.
- 2026-10-16: rounds 3–5 of the plane × spline rim fork (row 152), on Ev's PR 5216 comments.
  - Measured on main f6730185: 202 undeclared `OnPair` certifications across sweep, topo and step-import, from five path types:
    - `chord_join.rs:2261`, a shallow tangent ruling;
    - `split.rs:356`, short pieces of a `TangentIntersection`, with join, offset and chord rows;
    - `blend/surgery.rs:5421`, fillet corner arcs;
    - `splitting/finish.rs:1219` → `carrier_pair.rs:666`, the in-band coincidence arm, which reaches rest in `split_through_an_apex`'s in-band corner rows;
    - import: none in the corpus.
  - The first three are lane-shape gaps that planned units close: the lever arm over the faces, pose-based witness certificates, and blend rails as structural selectors. The fourth is the in-band case D2 forbids a conventional form for.
  - Retracted: the round-2 claim that a G2 join's margin falls in band. The order-3 jet margin is about 1e-3 m, against a band of about 1e-8.

## 2026-10-16 — the orchestrator hands the track back

- Merged:
  - [ev] PR 5216 (D2: a two-surface edge is `{ pair, selector }`, Ev's decision; fork-log row 152);
  - PR 5220 (the half-turn under a solid's own face at the edge-edge event);
  - PR 5204 (U-lever);
  - PR 5203 (U2p).
- U-lever's item closes. The pinch item records U2a, U-lever and U2p as built; U2b and U2c remain.
- Not dispatched: the D2 selector build (units 1–8 on `onpair-has-no-incidence-lane-on-a-spline-adjacent-pair`, P2) and the rest of the open slate. No row is at P0 or above.
- The orchestrator steps off, and the program goes `ready`. No lanes are live, and no check-ins are scheduled.

## 2026-10-17 — the priority-seam cut

Ev, in chat: split TANG into multiple programs. TANG measured 142.5 budget points against 30, with 70 live rows. Four successors opened on its priority seam, each under its ceiling. Their rows moved by `git mv` with ids and bodies unchanged:

- **SELECT** (P2, 28.5 points): the D2 selector build and the `OnPair` and chart-image rows it retires or keeps honest.
- **LEVER** (P2, 28): the levers that still read the wrong extent.
- **TWICE** (P3, 28): one question read twice; reach measures read past their span.
- **TANGTAIL** (P3, 30): the contact-line and ring corners, the banked torus rest lane, Approx and offset readings, fixtures.

TANG keeps the pinch machinery (U2b, U2c), the declared-tangency arms parked on the D10 hold, and the contact corners nearest them: 28 points, 20 live rows. Four rows that carried no band were banded at the cut: `a-lone-unread-partner-has-no-class-rule` P2; `an-iso-arc-certificate-…`, `a-carrier-pair-tangency-…` and `chord-join-serves-lines-…` P3. Every in-tree citation of a moved row's path is re-pointed.
- 2026-10-25 — **Band rule (work/README.md, Priority):** `a-torus-meridian-rims-span-bound-is-wider-than-the-band` re-banded P2→P1, it gates `a-torus-seam-graze-needs-the-rim-root-deflated` (P1): until the meridian rim's seam verifies, the G1 tube chain escalates at the witness lane and never reaches the graze. (band-rule triage)
- 2026-10-26 — **Moved here from CLEAVE** by `git mv` in CLEAVE's priority-seam cut (Ev, in chat, 2026-10-26: CLEAVE at 270.5 budget points against 30), ids and bodies unchanged, each row with a dated `## Slate triage` note giving its band: `a-two-surface-conventional-seam-never-rejoins`, `rejoining-a-tangent-seam-cut-refuses-the-union`, `a-plane-plane-pair-never-rejoins`. TANG was already over budget; these follow Ev's direction that seam and rejoin rows TANG filed go back to TANG. (CLEAVE orchestrator)
- 2026-10-27 — (seam, CLEAVE PR 5842) The volume backstop left the boolean's operation path under `[ev]` PR 5780 (its relations are a test oracle, `topo::test_support::volume_relations`): `rejoining-a-tangent-seam-cut-refuses-the-union` re-pointed: its `ResultVolumeImplausible` cells no longer refuse there; the other three refusals stand.

- 2026-10-28 — **Seam (ATREST):** `atrest/aligned-arc-or-curved-faces-that-abut-are-flush` adds `crates/topo/src/boolean/carrier_eq.rs` `exact_curved`, the cylinder and sphere kinds the undeclared ladder decides exactly, as the one home of that list for the census's curved aligned arm and its flush door. No behaviour moves.
- 2026-11-20 — (tracker sweep) **TANGTAIL merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 8 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From TANGTAIL` sections of `program.md` and `plan.md` (`docs/doc-ledger/tangtail-and-tangrim-merge-into-tang.md`). (tracker sweep)
- 2026-11-20 — (tracker sweep) **TANGRIM merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 20 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From TANGRIM` sections of `program.md` and `plan.md` (`docs/doc-ledger/tangtail-and-tangrim-merge-into-tang.md`). (tracker sweep)
- 2026-11-23, 17:01Z — (ONEROUND orchestrator) **Seam note: ONEROUND's PR 7442 (`oneround/readings-not-levers`, in its delta read, not merged) changes what a refusal from `geom_core::k_stats::decide_across` offers.** A far row refused in band used to offer a tolerance at which the row's floor still refused; it now offers (|m| − s)/K where the bracket's floor has a size, and no tolerance where the bracket holds zero. No verdict moves (the lane's differential over every caller, nine crates on the `ci` profile: 0 of 15,530 tests change at ε 1e-9); what moves is the refusal's payload, for callers in `geom-brep/src/intersect.rs`, `locus.rs`, `pair_section/cylinders.rs`, `pair_section/torus.rs` and `topo/src/boolean/join.rs`: of 290 such refusals in that run, 27 now offer none and 17 a smaller tolerance (the per-name table is in the PR body). A row or a recourse of yours that reads the offered tolerance of one of those names reads the new one after it merges.
- 2026-11-25 — (INSIDE orchestrator) Seam note, unverified: `a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent` (the sphere-capped tube's ∖ and ∩) is likely moved by PR 7602 (2026-11-23), whose plane arm now asks the section certificate before refusing; it cleared INSIDE's tube-in-ball poses at the extent scan. Worth re-measuring.
- 2026-11-25 — Note from the CONTACTHOLD close (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): 6 rows moved here by `git mv`, ids unchanged, each with a dated Moved note: `a-brick-on-a-tube-ruling-in-the-zero-band-glues-then-meets-the-pierce-refusal`, `a-dipping-round-refuses-at-a-run-boundary-on-its-coplanar-bottom-sector`, `a-material-crescent-face-face-record-refuses-typed-at-the-op-and-the-carry`, `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`, `a-rim-locus-tangency-through-two-faces-interiors-mints-no-face-face-row`, `tangent-parallelism-between-samples-is-certified-by-no-row`. (tracker sweep)

## 2026-11-29 — an orchestrator picks the track up

The program goes `active`. Fable is unavailable for this sitting's first ~8 hours (Ev, in chat): every lane, reviewer and designer runs on Opus 5.5 (dual-Opus where a tier or fork calls for two), and **no experiment rows are recorded** for this sitting's units (Ev's instruction). Especially tricky design work waits for the reset.

The sitting's slate is the nine dispatchable P1 rows. Unilateral decisions:

- **Held for the reset:** `pinch-carrying-machinery-valence-4` (`design: true`, U2b/U2c), and the build of `declared-cusps-second-order-wedge-arm`'s items 3–5. The cusp row's re-read against the built code (a measurement, no build) runs now, so the build is specced when the reset comes.
- **Not cut, though over budget (38/30):** the overage is the rows the 2026-11-20 and 2026-11-25 sweeps merged in; four of this sitting's rows are re-reads that may close on measurement. Re-measured at hand-back, and cut then if still over.
- **Lanes and tiers** (all Opus 5.5):
  - `tang/edge-join-pair-loci` — `a-two-surface-conventional-seam-never-rejoins` + `a-plane-plane-pair-never-rejoins` (one `edge_join` lane): single FULL review (a join that changes what is stored at rest).
  - `tang/capped-tube-fallback` — `a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent`: re-measure first (INSIDE's note: PR 7602 may have moved it); tier set on the measurement.
  - `tang/turned-lens-undeclared` — `a-turned-lens-keeps-the-door`: pin the undeclared lens; single STYLE review if it is tests only.
  - `tang/strut-cover-cylinders` — `the-strut-cover-on-cylinder-pairs`: find the read that covers the stacks; admit or retire the row; single FULL.
  - `tang/elbow-into-pipe` — `an-elbow-bent-back-into-its-pipe-meets-it-along-a-rim-and-a-crossing`: measure where it stops, then the arm or its typed refusal; single FULL.
  - `a-torus-meridian-rims-span-bound-is-wider-than-the-band`: its gate-or-blend question goes to two Opus designers first; the build then takes a dual-Opus review (a certified bound's soundness).
  - `declared-cusps-second-order-wedge-arm`: the re-read lane; orchestrator's read of its report.
- 2026-11-29 — Dispatched. Cloud-session lanes (own containers; this one has 4 vCPU and a build mutex of 1): `tang/capped-tube-fallback` (session_01VyvYnKfZvN3GFosM6oJcwC), `tang/turned-lens-undeclared` (session_01VyvYnHCAM1No79Z1juSHH2), `tang/strut-cover-cylinders` (session_01VyvYnHguUwdmPna57UpAZ8), `tang/elbow-into-pipe` (session_01VyvYnLa6XkzaHpn62PboXv). Local subagents: `tang/edge-join-pair-loci`, `tang/cusps-reread`, and the two torus-bound designers.
- 2026-11-29 — The torus span-bound fork is settled without an [ev] PR. Both designers agreed after two rounds; the decision is in the row. Build dispatched: `tang/tangent-witness-limb2` (session_01VyvYnHxrvFvsmANXqtfkQF), review tier dual (two Opus reviewers). Filed: `splice/the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` (P1) and `germ/torus-curvature-bound-splits-its-residual-term-by-term` (P2).
- 2026-11-29 — Re-read of `declared-cusps-second-order-wedge-arm` (PR 7864). The premise question is settled as option (a), on the orchestrator's read. The tier-3 text Ev merged in #3990 dropped PR 3317's clause that an op owns the wedge-end refusal, so today's text agrees with D10. The refusals built on that clause are unbuilt arms, owed by the material-crescent rows, not policy. The lane continues on the same PR with item 5's pins and the stale prose; `dev1-cylinder-sphere-circle-locus-arm` reopens, held for the Fable reset (H, new carrier design). Filed by the lane: `a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material` (P2).
- 2026-11-29 — `tang/tangent-witness-limb2` stopped on a fork (head 43712fd7). Read through limb 2, each operand passes at limb 2's rounding floor, about 0.5–1e-12. The summed touch is in band at ε 1e-12, so about 20 coaxial-fillet sweep rows refuse there; at Interval a single limb stalls. Two Opus designers weigh the fork; the lane holds. The lane closed `a-torus-seam-graze-needs-the-rim-root-deflated` as moot on its branch and filed `pcert/limb-2s-torus-lever-is-an-area-decided-against-a-length`.
- 2026-11-29 — `tang/capped-tube-fallback` (PR 7865) stopped on a fork. Its no-crossings exemption for glued junctions also built the G1 torus chain's ∖/∩, on `torus_torus`'s stand-in `Counted`; the tori cross along two more curves. Ruled (1), on the orchestrator's read: exempt only where the section value certifies its one tangent loop is the whole section, carried as a typed claim on the value. The alternative, wholesale exemption with an L1 argument, is a new certificate. The ball-in-cup cells had already moved on main (PR 7602).
- 2026-11-29 — The limb-2 1e-12 fork is decided on the orchestrator's read, after two designer rounds (the decision is in the row). The touch is one signed reading; limb 2 frames a surface of revolution by its axis, never by u_ref; the SHELL torus-composite row goes to P1 with its fix shape. Round 2 crossed: one designer moved to the target-refined sum, the other to the signed form. Both call the signed form exact, so it is taken on final-state grounds. The lane resumes.
- 2026-11-29 — Merged PR 7864 on the orchestrator's read (tests and docs; kernel, app and lint green; the hung mesh-budget job is GREEN's P0, inherited). It closes `declared-cusps-second-order-wedge-arm`, pins item 5's consumers, measures cusp-band triangle quality (worst aspect 102, 0.70° at chordal 1e-3; mesh states no shape bar, so nothing filed), and unparks `dev1-cylinder-sphere-circle-locus-arm`, which waits for the Fable reset.
- 2026-11-29 — PR 7865 ruling refined: a typed certified-vs-stand-in split of `Components::Counted` is too large for this unit (about eight stand-in arms and their readers). The guard reads `pair_section::coaxial_tangent_circle` instead; the typed split goes on `secttorus/torus-torus-tangent-arm-counts-a-stand-in-loop`. The lane filed `boxfinish/a-retrying-drives-ladder-closes-no-decision-on-main` (P0). Its three kernel reds are inherited, reproduced on clean main.
- 2026-11-29 — Merged PR 7863 (turned lens; row closed). It went through a single STYLE review and a fix pass: band-scaled turns now run all three arms at every ε, and the in-band refusal pins its decision and margin. The mesh-budget job was inherited.
- 2026-11-29 — PR 7870 (elbow): single FULL review, no MAJOR, all six claims hold. A fix pass is dispatched: escalations superseded when the refusal is renamed; nested_rim's copy of junction_of's routing; the duplicate station schedule; negative-case pins; docs; recourse wording; the blind-spot row.
- 2026-11-29 — PR 7880 (limb-2 tangent witness) opened. Dual review dispatched, two Opus reviewers that do not see each other: one local, one a cloud session (session_01VyvYnJtps1HG34tfm6FEBB).

## 2026-11-30 — Fable is back; usage restored

- Fable usage returned about 00:15Z, and the account's weekly limit (which stopped every lane about 20:50Z) reset at 00:00Z. Every lane was resumed where it stopped. Units dispatched in the outage stay on Opus 5.5 and record no experiment row; the note is on `analysis/model-compare/tang-2026-11-30`.
- **`pinch-carrying-machinery-valence-4` U2b** (the sweep's node split and tag; the node pass's claim and mint, built to Ev's PR 5178 design): letter M, tier **dual**, because it is a valence-4 topology change whose logic is especially tricky. Under the model comparison's rule 2 for an M unit the two reviews run sequentially. Implementer drawn per protocol. Branch `tang/pinch-u2b-node-split`.
- PR 7880 (limb-2 witness): both Opus reviews are in. Neither found a soundness break; both found the touch unguarded against a permissive mutant (touch = 0 and divisor ×2 leave every suite green), and the doc link that reds lint. One fix pass takes the union.
- PR 7875 (edge join, both rows closed on its branch): single FULL review dispatched.
- 2026-11-30 — `dev1-cylinder-sphere-circle-locus-arm`: three designers dispatched under the design-fork protocol (draw on its analysis branch). The question: what a coaxial kiss along a circle owes at every op after D10, and whether C7's touch-only reading extends from lines to circles. Labels only until Ev decides.
- 2026-11-30 — Merged PR 7870 (elbow: `RimOverlapArmUnbuilt`, a typed limit, where a nested rim's bend changes sign; the arm is filed as `a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm`, P2). It had a single FULL review and one fix pass. The kernel red is the inherited `offer_rows` row and the python red is `parts_sym`. PR 7865 (capped tube, with `coaxial_tangent_circle` as its guard; the G1 chain refuses again) has gone to single FULL review.
- 2026-11-30 — [ev] PR 7882 opened: `dev1-cylinder-sphere-circle-locus-arm`'s three designers agree that a coaxial kiss along a circle follows the line's rule (C7 and tier 3, "tangent line" → "tangent locus"). Subscribed for Ev's answer. Filed from the designers' off-question notes: `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported` (P1) and `rim-cusp-arm-unbuilt-cites-a-removed-row-and-has-no-raiser` (P4).
- 2026-11-30 — Merged PR 7875 (edge join: an `OnPair` seam joins on its carrier, symmetric in key order, with one station walk; `IsoJoin` renamed `CarrierJoin`). It closes `a-two-surface-conventional-seam-never-rejoins` and `a-plane-plane-pair-never-rejoins`, after a single FULL review and one fix pass. Filed by the lane: `a-step-chord-on-one-plane-record-never-rejoins` (P2), `a-carrier-join-reads-only-its-stations` (P3), `an-offset-keeps-a-tangency-verbatim-over-its-new-extent` (P2). Filed by the orchestrator: `boxfinish/main-red-the-python-binding-census-reads-evaluation-parts-sym-unlisted` (P0).
- 2026-11-30 — PR 7865 (capped tube): single FULL review MERGEABLE, no MAJOR; the guard's meridian argument held on every admitted arm, and the adversarial poses decide Positive or Apart. A short fix pass is out: pin the newly built partial-rim and cylinder×torus junctions at ∖/∩, strike the dead plane arm from the doc, read the pose once, correct the green row's figure.
- 2026-11-30 — PR 7883 (strut cover): the stacks are covered by the glue door's line Tangent, and no strut-only cover entry is ever read, so the lane retired the Strut source (option b). Row closed on its branch; filed `a-rod-reaching-past-a-capsules-joint-has-no-circle-cover` (P2). Single FULL review dispatched. The README 'Sources' clause looks like verbatim-moved mechanics; provenance is a review claim.
- 2026-11-30 — PR 7880 (limb-2 witness): after two fix passes taking the union of both reviews, a delta verification by the first reviewer found no MAJOR; every mutant now reds a row. One topo negative row and a refusal-text fix are asked for, then merge.
- 2026-11-30 — Merged PR 7880 (the tangent certificate reads C2 limb 2 for its witness; the touch is one signed separation; limb 2 framed by axis; the torus lever decided as a length). Closes `a-torus-meridian-rims-span-bound-is-wider-than-the-band`, `a-torus-seam-graze-needs-the-rim-root-deflated` (moot) and `pcert/limb-2s-torus-lever-is-an-area-decided-against-a-length`. Dual Opus review, two fix passes, one delta verification. Kernel CI red only on inherited rows.
- 2026-11-30 — U2b PR 7886 opened. The pipe cross builds at every op with valence 8/6/4/3 at the closed forms. The lane read an extruded wall as two half-cylinder faces, so tags are per face pair; the review asks whether that is inside the approved design. First review dispatched (dual sequential; model drawn per protocol). Filed: `a-nodes-edge-along-a-branch-refusal-has-no-row-that-reaches-it` (P3), `green/main-red-offer-rows-neighbours-lifted-in-band-quotes-a-positive-margin` (P2).
- 2026-11-30 — PR 7883 (strut cover) holds for Ev. Its review found the strut source Ev-ratified: PR #3613, Decision 2, fork-log row 29. My provenance check had missed it because `git log -S` cannot see past this checkout's shallow graft, so an [ev] PR record is the better instrument. Three designers dispatched under the fork protocol. The lane adds the guard fixture meanwhile and files the corner-rod order dependence.
- 2026-11-30 — Merged PR 7865 (capped tube: the no-crossings pass answers a rim junction's lone tangent parallel, read from the held pose; ∖/∩ of the capped tube, ball-in-cup and four rod-cap junctions pinned). Closes `a-declared-seam-subtract-and-intersect-stop-at-the-fallback-extent`. Filed `green/main-red-sym11-r2-link-frozen-rose-to-669-over-its-ceiling-656` (P0).
- 2026-11-30 — U2b PR 7886, first review: NOT-MERGEABLE-AS-IS, one DEMONSTRATED MAJOR. A partner seam's passing through a node is decided by the containment door's distance, not by its own root separation, so near-node poses depend on operand order: a panic, a body failing tier 3′, an escalation. Four MINORs. Fix pass dispatched to the implementer; a second review on the fix head follows (protocol rule 2, M unit).
- 2026-11-30 — Strut-source fork: all three designers recommend retiring it (labels only until Ev decides). PR 7883 becomes the [ev] question once the lane pushes the agreed README line, the principle sentence and two guard rows.
- 2026-11-30 — PR 7883 is now [ev]: retire the one-sided cover's structural source (three designers agree; fork-log row 7883 recorded, labels only). Subscribed for Ev's answer.
- 2026-11-30 — Filed `strut/main-red-the-pncad-facade-neither-carries-nor-lists-profiles-reversed-joint` (P0), found as PR 7883's `test (app)` red after its main merge.
- 2026-11-30 — U2b fix pass in (one owner per edge through `node_landing`; the panic made unreachable by `Fan::mint_order`). Second review dispatched to the other model on head 05b5dc81b8 (rule 2, M unit). Closed my STRUT reversed_joint row: f7ee1e73e5 fixed it on main.
- 2026-11-30 — U2b second review (the other model, on fix head 05b5dc81): APPROVE-WITH-FIXES, no MAJOR. MAJOR-1 confirmed fixed and mutation-red. New MINOR-A: the door's in-band escalation still decides before the partner edge's own separation, so the refusal kind differs by order. A final fix pass is out; then merge on the orchestrator's read.
- 2026-11-30 — Merged PR 7886 (U2b: the sweep's node split and tag; the node pass's claim and mint; the pipe cross builds at valence 8/6/4/3/2 at its closed forms, both orders, three ε). Dual sequential review: the first raised one MAJOR (the partner seam's passing decided by the door's distance), the second APPROVE-WITH-FIXES. Model-compare row PR-7886 recorded as the PR's last commit. U2c (rims) is next on the pinch row.
- 2026-11-30 — Next dispatches, specced before their draws. `pinch-carrying-machinery-valence-4` U2c (rims: the one-sided fan; a germ whose gap holds no face gets no strut; the tee with its seam at a node and off it, both capped): letter M, tier dual (topology at the node, same machinery as U2b). `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported`: letter M, tier single FULL (measure first; a touch's typed answer). Branches `tang/pinch-u2c-rims`, `tang/ball-on-brick-pole`.
- 2026-11-30 — Dispatched (implementers drawn per protocol): U2c on `tang/pinch-u2c-rims` (session_01VyvYnL1bvYXwFfgNa4tFCX) and the ball on a brick on `tang/ball-on-brick-pole` (session_01VyvYnJCo4nhoBBsc4b5bpE).
- 2026-11-30 — PR 7905 (ball on a brick): it was point touches in general, not the pole vertex. A new point-touch door glues a decided point touch (convex sphere×plane, sphere×sphere outside), and every case builds at its closed form at three ε. Row closed on its branch; four P2/P3 rows filed. Single FULL review dispatched (model drawn per protocol). Whether its C7 paragraph is description or binding text is a review claim.
- 2026-11-30 — U2c PR 7906: the tee and the capped cross build at the row's censuses, three ε, both orders; four mutations red. Neither NodeWhy variant retires. First review dispatched (dual sequential; model drawn per protocol).
- 2026-11-30 — PR 7905 review: NOT-MERGEABLE-AS-IS only for its C7 paragraph (new binding text). Code unbroken over about 95 poses × 3 ops × 2 orders × 3 ε. Ruled: the paragraph comes out of the README; the outcomes follow from DESIGN's 'verdicts decide Zero … an assemble records the touch', and the near-band bound is an implementation's soundness bound, documented in the module. Fix pass dispatched with the MINORs.
- 2026-11-30 — U2c PR 7906, first review: NOT-MERGEABLE-AS-IS, one DEMONSTRATED MAJOR. A capped rod's rim vertex in the √band ring of a node faults (Euler DescriptionUncertified) where main refused typed; the near-rim row stopped short of the ring. Also: an OnBoundary(A) arm is reachable; a bore's steep mouth builds unpinned; the U2 retirement is unscheduled. Fix pass dispatched (typed refusal in the ring, not listed apart); second review to follow (rule 2).
- 2026-11-30 — Merged PR 7905: the point-touch door glues a decided point touch (convex sphere×plane, sphere×sphere outside), and a ball resting on a brick builds at its closed forms in every op and order at three ε. Closes `a-ball-resting-on-a-brick-at-its-pole-refuses-curved-boolean-unsupported`. The C7 paragraph was removed (mechanism in the module doc). On m3 the lane rightly declined an allowlist entry (those are Ev's ratifications) and read the radius through the box door. Model-compare row PR-7905 recorded.
- 2026-11-30 — U2c fix pass: M1's ring now refuses typed via `rim_arc_refusal`, which renames the certification's transversality refusal NodeUnbuilt(OnBoundary) when a rim node was minted. Disclosed: the mapping does not prove the failing arc ends at the node. Steep mouth pinned; the square mouth and the reflex foot filed P1 design (`a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`). Second review dispatched to the other model, told to attack the rename for misattribution.
- 2026-11-30 — U2c second review (the other model, on fix head 426a0250b): NOT-MERGEABLE-AS-IS, narrowly. `rim_arc_refusal` renames any transversality failure in an operation with a rim node. Demonstrated: an unrelated arc 5 units away (M-A), and an order-dependent finish failure (M-B). No wrong body and no regression against main. Fix pass dispatched: carry the failing arc's identity and rename only an arc ending at a minted rim node, in one place.
- 2026-11-30 — U2c: the lane stopped, as briefed, when attributing the failing arc needed new payloads in two key spaces. Ruled B (orchestrator's call; no ratified text): withdraw rim_arc_refusal, and make the transversality refusal typed where it is raised, at the chord join's mint and at the finish's RebasedCarrier, so every arc refuses for its own cause. U2b's seam cells re-pin to it; M-B's order split is listed apart and its row goes to P2.
- 2026-11-30 — Ev approved [ev] PR 7883 ('sounds good!', comment 7285096888): the one-sided cover's structural source is retired, and the cover reads only the glue door's records. Fork-log row 7883 completed (decision plus mapping: A and B Opus 5.5, C Fable 5.2; all three matched Ev). Merged; closes `the-strut-cover-on-cylinder-pairs`.
- 2026-11-30 — Ev on [ev] PR 7882 (comment 7285168618): 'this sounds good, but would it make sense to not just add the circle case but instead generalize it to any similar case?' The same three designers are resumed for a round on the general form (any tangent curve, and the point), the rule's shape-independence where κ_rel varies or vanishes, the text, and the build.
- 2026-11-30 — [ev] PR 7882 updated in place for Ev's comments. All three designers (rounds 2–3) agree on the general text: C7 and tier 3 state the rule for any tangent locus, per piece (κ_rel one definite sign), with neutral points as section nodes and every unbuilt curve refusing typed. Only the coaxial circle is built. Round 3 settled B against A and C on the neutral point; B moved. Waiting for Ev's answer.
- 2026-11-30 — Ev approved [ev] PR 7882 ('looks good!'): the general tangent-locus text, with the circle built. Merged; fork-log row 7882 completed (A and B Opus 5.5, C Fable 5.2; all three matched, with Ev's generalization). The circle build's step 1, `a-cylinder-through-a-hole-tangent-along-a-ruling-with-no-vertex-there-refuses-curved-pierce`, is re-banded P1 (blocker rule) and specced: letter M, tier dual (crossing-layer reading every circle pose depends on). `dev1` is parked on it. Branch `tang/glued-locus-touch`.
- 2026-11-30 — U2c delta check (head 15d5c670): MERGE. The rename is gone; Minted/Moved name the failing arc; 26/26 bisector_nodes rows pass; mutating the Minted arm turns 6 rows red. Small follow-ups sent to the lane before merge: tighten the seam matcher to Minted, scope the rebase mapping, generalize the sentence's recourse, note the Split/BoolPlanar apex fault on its row.
- 2026-11-30 — Merged PR 7906 (U2c: rims through a node; the tee and the doubly capped cross at their closed forms, three ε, both orders; a nearly tangent section arc refuses typed `SectionArcTangent` naming its own chord or edge). Last pass took the delta check's (a), (c) and (d); (b), scoping the moved-edge mapping, was not done (the lane hit its Fable limit), and the sentence no longer asserts different parts. Model-compare row PR-7906 recorded as the PR's last commit. The pinch row's remaining work is `a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt` (P1, design).
- 2026-11-30 ~19:50Z — Fable's weekly limit was reached (the U2c lane's last turn: "resets Dec 7"). Following Ev's earlier outage ruling, new dispatches run on Opus and record no model-compare rows until Fable is back. A Fable draw is not run. Design forks that need a Fable designer (`a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`) are held for the reset, unless Ev rules otherwise.
- 2026-11-30 — PR 7936 (circle build step 1: a covered edge's touch on a glued line is read off the glue's locus; a vertex-free internal kiss's JoinDesync carry fix) opened by the glued-locus lane. First review dispatched on Opus (Fable out; no draw run, no row). A second review runs only on a MAJOR.
- 2026-11-30 — PR 7936, review 1 (Opus, head 63827af6e9): NOT-MERGEABLE-AS-IS, two DEMONSTRATED MAJORs. M1: an edge passing the glued line inside the zero band's √(2R·band) strip is read as no meeting, and the body ships with that touch unrecorded (main refused). M2: more material-crescent poses than the disclosed one now build a body that 3′ contradicts, where main refused. Rulings: the strip keeps its deferral (typed, as on main; reading it as a touch is filed P2); every newly reached material-crescent op refuses typed, preferably at the FF row per the open P2 row. Minors: a duplicate filing dropped, tests to assert 3′, records and every op. Fix pass dispatched; a second review on Opus follows (Fable out).
- 2026-11-30 — (VGEOM, `vgeom/boolean-site`) crossing note: `topo::BooleanError::site()` and `topo::NaryRefusal::site()` are added in `crates/topo/src/boolean/site.rs` (additive; no refusal's behaviour or text changes). `site()` matches `BooleanError` exhaustively with no catch-all, so a new variant must say in it which operand entities it cites before it compiles.
- 2026-12-01 — PR 7936 fix pass after review 1 (head 3caed127a).
  - M1: the deferral is kept when a deferred edge meets the line nowhere; the arms' own band reading is the strip test. Pinned at the bore offsets. The touch reading is filed P2.
  - M2, route (a): the result gate reads each same-solid FF record through the census's tangent reading (`CuspEdgesMissing`). Every material crescent this PR reaches refuses typed, and plate ∖ rod does too, for free. The crescent row's op half is advanced.
  - Minors taken. NOTE 7 filed P3. A GREEN P1 is filed: two editor-core slab rows are red on bare main.
  - Hosted CI is backlogged; the lane's local sets are green. Second review dispatched on Opus (Fable out); it attacks the new gate read for false refusals.
- 2026-12-01 — PR 7936 review 2 (Opus, head 3caed127a): APPROVE-WITH-FIXES. No wrong body in ~1,300 calls against base; nothing base built is refused.
  - MAJOR-1: an unselected slow row (`a_rod_in_a_bore_refuses_at_the_crossing_layer`) goes red because 14 poses now build correctly. Its refusals depend on half-face order: re-pin it and file the order dependence P2.
  - MINOR-1: the M2 gate (`Held::cusps`) is a second reader; main's record-reading finish already refuses every crescent as `ContactContradicted`. Ruled: remove the gate and re-pin to the finish.
  - Strip row strengthened; a stale premise fixed; a moved pin's 3′ given the union's records; style. Last fix pass dispatched, then a delta check and merge.
- 2026-11-30 — (VGEOM, `vgeom/resting-tool-site`) crossing note: `nary::cut_by_material` now reads the B side of the cut's refusal back to the tool's keys through `material::Through` (`impl site::ReadBack for Through`, `BooleanError::read_back_b`); the refusal's variant and text are unchanged. `site.rs`'s `each_cited!` is now the one table both `site()` and the read-back match, so a new `BooleanError` variant states its cited keys there.
- 2026-12-01 — Merged PR 7936 (circle build step 1: a covered edge's touch on a glued line is read off the glue's locus; a vertex-free internal kiss's carry keyed apart).
  - Review 2: APPROVE-WITH-FIXES (Opus; no wrong body in ~1,300 calls against base).
  - Its fix pass: the rod-in-bore slow row was re-pinned and its face-order dependence filed P2. The redundant `Held::cusps` gate was removed, since main's record-reading finish refuses every material crescent as `ContactContradicted`. The strip row was strengthened.
  - Delta check: MERGE.
  - The cone-wall slow test is equally slow on main at default ε; the ~5 min nightly figure is its 1e-6 row.
  - Hosted kernel reds are inherited and filed: the ruling 1e-12 row, the prism corner, offer_rows, square_search.
  - One merge conflict with main (`.config/nextest.toml`, union). No row (Fable out).
  - Steps 2–4 of the circle build are next.
- 2026-12-01 — Circle build steps 2–4 (`dev1-cylinder-sphere-circle-locus-arm`) dispatched on Opus (Fable out; no draw run, no row). Letter M, tier dual (sequential). Branch `tang/circle-locus-arm`, which may split with `tang/circle-locus-sectors` for step 4. Step 1's review lessons are in the brief: the band strip beside the locus, no second gate reader, slow rows re-run.
- 2026-12-01 — PR 7987 opened by the circle lane: circle build steps 2–4 in one PR.
  - Step 4 needs no reader of its own: κ_rel is constant along a coaxial circle (one piece), and main's finish refuses a material crescent.
  - All six coaxial poses answer every op at closed forms, three ε. Main refused every one.
  - A torus R-tan guard is kept for GERM's line×torus door.
  - First review dispatched on Opus (Fable out; no row).
- 2026-12-01 — PR 7987 review 1 (Opus, head 464c56308c): APPROVE-WITH-FIXES, no MAJOR. Across 396 probe outcomes nothing ships wrong or unrecorded. Fix pass dispatched:
  - the n-ary ball-on-torus refusal: pin it, and fix or file it;
  - the coaxial cylinder×torus poses the guard refuses: pin them and file P2;
  - a row that pins the coaxiality's share of the margin (mutation M2 survived);
  - a probe of an ellipse edge beside a torus circle; a MAJOR if it ships wrong;
  - style and stale comments.
  A delta check follows.
- 2026-12-01 — PR 7987 delta check (eed12079b): FIX FIRST.
  - The lane's ellipse probe is a regression. An elliptical edge beside a glued torus circle faults (`ClassificationInvariant`, Aborts) at d = 1e-6 and 1e-5, where main refused typed (`CurvedPierceEscalated`). It builds unchecked at d = 1e-2, and a second pose's ∪ escalates the census.
  - Ruled: extend the torus guard to every non-circle edge so these refuse typed. Pin both poses across d, ops, orders and ε. Check ellipse edges beside other glued circles.
  - Also: body honesty (two inherited ε reds, one unfiled), carry the certified circle via `Rim::on_frame`, and tighter n-ary and cyl×torus pins.
  - The merge resolution and the M2 row held. A second Opus review follows the fix.
- 2026-12-01 — PR 7987 fix pass after the delta check (head 8c402132b). The MAJOR's cause was the glue's one-sided cover vouching for every edge of a face.
  - The guard now sits at the glue door: a coaxial circle whose torus face has a non-circle edge of the other operand within reach is not glued.
  - A germ on a glued circle refuses typed. New `beside_the_circle` rows (two ellipse vertices, a ball under a tilted top; five offsets, every op, both orders, three ε) are green.
  - Pins tightened. The near_misses 1e-6 red is filed on GREEN. The rounding-close circle (Q2) is filed P3 rather than built.
  - Second review dispatched on Opus. It attacks whether the cover's vouching is sound edge by edge on non-torus pairs too.
- 2026-12-01 — PR 7987 review 2 (Opus, head f3a63e209): NOT-MERGEABLE-AS-IS, one DEMONSTRATED MAJOR.
  - When an edge crosses the glued circle, so that a glued face holds only an arc of it, the union's finish census escalates (Aborts) where main refused typed. Seen with: a tilted block top cutting a ball's equator, a notch through a bore, an off-axis hole crossing a torus's touch circle.
  - The delta-check fix holds: the re-run probe shows no fault anywhere.
  - Ruled: one glue-door rule for all four pair kinds, telling crossings the census confirms (seams, the headline poses) from those it cannot. Decline to glue the latter, so main's path holds. Crossing offsets join the rows. If no clean rule exists, the lane stops and reports.
  - A third review follows.
- 2026-12-02 — PR 7987 fix pass after review 2 (head 1c79fd2f0).
  - One glue-door rule for every pair kind: a coaxial circle is left unglued where an edge of either operand stands within the pad of it, unless that edge is a rim riding the circle or every one of its faces is uncut by the circle (one carrier with the glued face, or ending on the circle). The torus clause stays.
  - Measured: seams, riding rims and capsule seams build; edges of faces cutting the trim escalate. With the crossing clause off, the notch, hole and tilted-top rows go red.
  - Rows now cover crossing offsets. Local ci profile is green. Third review dispatched on Opus.
- 2026-12-02 — PR 7987 review 3 (Opus, head 1c79fd2f0): NOT-MERGEABLE-AS-IS, one DEMONSTRATED MAJOR.
  - The glue-door guard's reach is the first-order pad (~1.2e-8). Tangent carriers part to second order, so a notch floor √(2k·zero) above a ball's equator escapes the guard, and both unions fault (`EdgeInFace{Crossed}`, Aborts) where main refused typed.
  - Exemptions (a) and (b) held against every pose built.
  - Ruled: the reach is the second-order strip (step 1's lesson), one reach for every pair kind; notch rows at k ∈ {0.1 … 1000} on all three pair families.
  - Minors: the half-rod lost build filed P3; the guard at fold steps; the exact outcome pinned where cells build; the unread kernel ε reds must be listed.
  - The guard has now found a wider case three times. If the next check finds another, the PR narrows to poses it can defend.
- 2026-12-02 — PR 7987 fix pass after review 3 (head 38fe05d55, with main merged in).
  - The guard's reach is now the second-order strip, max(pad, 2√(2ρm)+m). The radius ρ is the pair's relative curvature radius across the circle, read from a new `CoaxialTangent.parting`.
  - The guard also runs at n-ary fold steps.
  - Notch rows k ∈ {0.1 … 1000} on three pair families, three ε, all pinned exactly. Cutting the reach back to the pad turns them red.
  - Hosted CI read to the end: every red is on an open main-red row.
  - The half-rod lost build and the torus-clause exemption are filed P3.
  - Focused delta check dispatched: ρ per pair, the strip's edge, the pins, the fold step.
- 2026-12-02 — PR 7987 focused delta check (38fe05d55): FIX FIRST.
  - What held: ρ is right per pair, the strip ends near k≈80ρ, and the rows bite.
  - The failure: at ε 1e-12 only, the ball-in-notched-bore poses between the strip's end and k=1000 Abort (`Euler(DescriptionUncertified{MappedSource})`), as do the n-ary folds. Main refuses all of them typed.
  - This is the fourth wider case. Narrowed as planned: the guard's reach becomes scale-relative, max(strip, ρ), one parting radius. Near-circle builds main refuses anyway are given up.
  - The 1e-12 MappedSource escalation will be filed P2 as the condition for later widening. A last delta check follows.
- 2026-12-02 — Merged PR 7987 (circle build steps 2–4: a coaxial pair tangent along its circle is glued and read at every op; the glue-door guard reaches one parting radius). The last delta check found no Aborts, no off-closed-form build, no mixed cell and nothing lost against main, across 17 offsets × 6 families × 3 ε. The reach mutation goes red. No row (Fable out). The circle row is closed.
- 2026-12-02 — Hand-back. The P1 slate is done apart from two design rows held for the Fable reset (Dec 7): the rim-through-a-node fork, and the pinch row, which waits on it. Program status set to `ready`; plan.md has the hand-back; load is 14/30.
- 2026-12-03 — (GREEN, lane `green-p1-batch-a`, PR 8086) A crossing on your ground: `bounds_census` rosters `geom-brep/src/pcurve_cache.rs`'s `limb2_twin` (`7f99220ae1`) as a Selection.
- 2026-12-03 — (GREEN U27, PR 8085) Crossing note: ORBIT's `the-off-face-touches-at-x250-escalate-a-tangent-locus-ahead-of-the-rods-pins-at-1e-12` names your PR 7987 (`tang/circle-locus-arm`) as the likely mover. On 12-01 a touch at ×250 refused FallbackExtentUnsupported at ε 1e-12, and it now escalates `Coincidence(TangentLocus)` at `st_critical_gap`. Not bisected.
- 2026-12-03 — (GREEN U24, PR 8109) Crossing note: your PR 7880 (`dc6604a106`, `tang/tangent-witness-limb2`) moved editor-core's sym11 `r2_link` frozen column 656 → 669 at ε 1e-9, with symbolic and numeric unchanged, so thirteen newly frozen nodes and no decision moved. Bisected in CI and judged an expected consequence. The pin's doc now names 7880; the row is `work/green/main-red-sym11-r2-link-frozen-rose-to-669-over-its-ceiling-656`.
- 2026-12-09 — Fable is back (Ev: "usage is back"). TANG is re-taken (status active) for the held P1 design fork `a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`. Designers were dispatched per DESIGN-FORK-PROTOCOL; the draw is committed on `analysis/design-fork/tang-rim-through-a-node-cap-2026-12-09`, three designers, labels A, B, C. Each was handed the same problem statement, with no candidate answers.
- 2026-12-09 — The rim-through-a-node fork: three designers. In their first reports they agreed on the substance: no new read, a point touch, no DESIGN or README change. They split on the mechanism (fan extension vs the vertex star) and on the foot's post ∖ rod shape. In round 2 all three met on the star reading and one at-rest table; maximal edges puts the trace line through the node. [ev] PR 8818 is open, with the row's design section, the U2 retire line amended and the fork-log row (labels only). Waiting on Ev.
- 2026-12-09 — Ev approved [ev] PR 8818 ("sounds good!"), and it is merged. The fork-log row is completed: B and C matched; A's first recommendation was withdrawn in round 2; Fable 5.2 = C, Opus 5.5 = A and B. The rim row is decided (design flag removed).
- 2026-12-09 — The build of the decided design (`a-rim-through-a-node-whose-cap-the-partner-wall-crosses-is-unbuilt`) is unit **U2d**. Letter **M**, tier **dual (sequential)**: it reworks the node pass's site reading at valence-4 nodes, which is tricky shared logic, like U2b and U2c. Under SECOND-REVIEWER-PROTOCOL the implementer runs on Opus 5.5 with no draw; the arm byte is drawn at the first review's dispatch. Branch `tang/pinch-u2d-star`.
- 2026-12-09 — The U2d lane stopped, as briefed, on the join reading. At a touch the code keeps two vertices on one point key with no record, where the decided table said vertex–edge records. Ruled with no fork: DESIGN.md's finished-body paragraph is ratified ("two vertices it knows to be one point share a point key … the gate never infers one"), and edge_join keeps a pinch's cones (Ev, PR 4057). The code is right. The row's at-rest table is amended in the unit's PR, and the PR body says so. Before that stop, all 180 cells built at their closed forms at default ε, where main refused all 180.
- 2026-12-09 — U2d: PR 8825 opened (head a7631064f). The first review is dispatched on that frozen head (sequential tier); the second-reviewer draw is committed on `analysis/second-reviewer/tang-pinch-u2d-star`. The arm is not named here until the row lands.
- 2026-12-10 — U2d, PR 8825, review 1 (head a7631064f): APPROVE-WITH-FIXES, no MAJOR. The star held against ~2,500 of the reviewer's own cells; no new read, no new abort; four mutants killed. By the sequential tier, a first review with no MAJOR is the only review.
  - The fix pass is dispatched:
    - m1: as-extruded rods (seams at the nodes) refuse `EdgesInOneSector`. The row is re-banded P1 with three poses, unless the order is already decided.
    - m2: parallel caps give a NaN margin; they get a named reason.
    - m3: redundant VertexVertex records on same-key vertices; find the source, and pin every record kind.
    - m4: an unfiled 3′ cell.
    - The unreached reasons are filed; arm 3's operand naming is fixed; style.
  - A delta check, then merge.
- 2026-12-10 — U2d m1: the lane stopped as briefed and found the seam-at-node cases split three ways. Arm 1 (two star edges in one sector) is decidable by the star walk with no new read. Arm 2 (a seam in the sector the partner's rim cuts) needs the sweep's existing seam-side decision plumbed to the node pass. Arm 3 (tangent rims) is second-order. Ruled (b): PR 8825 stays as reviewed; all three arms are pinned refusing; the row is re-banded P1 with arm 1's and arm 2's routes written on it; arm 3 stays out of scope. Arms 1 and 2 are the next unit.
- 2026-12-10 — Merged PR 8825 (U2d: the node reads its star). The bore's square mouth, the rod's foot, two rims with opposite gaps, the steep end, the steep foot and the mouth against a foot answer every op at their closed forms at three ε; main refused all 180 cells. `OnBoundary` is replaced by named reasons: CurvedNeighbour, TangentNeighbour, Corner, EdgesInOneSector, TangentRims, CoplanarCaps, TwoVertices, ContactsPastNode, UntaggedBoundary. R1 (APPROVE-WITH-FIXES, no MAJOR) was the only review. The delta check said MERGE. The second-reviewer row PR-8825 is the PR's last commit.
- 2026-12-10 — Next unit, U2e: `a-nodes-edges-in-one-sector-refusal-has-no-row-that-reaches-it` (P1), arms 1 and 2, the as-extruded case. Letter **M**, tier **dual (sequential)**, for the same reasons as U2d (the node pass's fan walk, plus a sweep decision plumbed to it). The implementer is Opus 5.5 with no draw. Branch `tang/pinch-u2e-seam`.
- 2026-12-10 — U2e: PR 8839 opened (head 4a4f0dc55). Arms 1 and 2 build; gate ok is green.
  - Residue: for the as-extruded square mouth and foot, the rod's seam lies in the cap, so it is the trace germ. Filed P1, design: `a-seam-along-the-partners-trace-at-a-node-is-unbuilt`.
  - First review dispatched on that frozen head (sequential tier). The draw is committed on `analysis/second-reviewer/tang-pinch-u2e-seam`.
- 2026-12-10 — The seam-along-trace fork (`a-seam-along-the-partners-trace-at-a-node-is-unbuilt`, P1, design): designers were dispatched per DESIGN-FORK-PROTOCOL. The draw is committed on `analysis/design-fork/tang-seam-along-trace-2026-12-10`: two designers, labels A and B. Both were given the same problem statement, with no candidate answers.
- 2026-12-10 — U2e, PR 8839, review 1 (head 4a4f0dc55): NOT-MERGEABLE-AS-IS, one DEMONSTRATED MAJOR.
  - `LineSides` is keyed without the edge, so two seam pieces at one vertex, or a glued ring, read the wrong side. 36 cells of two composite rods abort where main refused them typed.
  - Arms 1 and 2 otherwise held on about 2,600 cells per ε.
  - Fix pass dispatched: key the record by the exact edge, and refuse typed when no line matches; pin the trace rule; pin the near-node kinds; give the residue its own name (`SeamAlongTrace`); measure the recording cost.
  - A second review follows the fix pass (sequential tier, the drawn arm).
- 2026-12-10 — The seam-along-trace fork: two designers, one final state at first report, so no reconciliation was needed. Build it: the seam lying in the partner's cap is *on*, using the sweep's kept lying fact; it folds by `fold_on_bound`; its germ is named by the edge (`Locus::OnEdge`); the at-rest table equals seams off. EdgeAlongBranch keeps its refusal. A says the decision is Ev's, lightly; B says likely not. Put to Ev as [ev] PR 8848, which adds one paragraph to the PR 8818 design and the fork-log row (labels only). The build follows U2e (PR 8839) once Ev answers.
- 2026-12-10 — Ev approved [ev] PR 8848 ("sounds good!"); it is merged. The fork-log row is complete: both designers matched; A = Fable 5.2, B = Opus 5.5. The seam-along-trace build is U2f, dispatched after U2e (PR 8839) merges, since it builds on U2e's LineSides.
- 2026-12-10 — U2e, PR 8839: fix pass after review 1 at head dc973ad57.
  - `LineSides` is now keyed by the read edge and looked up only on the half-edge's own line edge (through `Mints::parent`). The reviewer's composite rods: 48 build, 24 refuse typed, none abort.
  - The trace rule is pinned and the near-node kinds are pinned.
  - New `NodeWhy::SeamAlongTrace`.
  - Recording cost: about 71 records per boolean, negligible.
  - Second review dispatched on the fix head, reviewing the whole unit, as the sequential tier's drawn arm requires.
- 2026-12-10 — U2e, PR 8839, review 2 (head dc973ad57): APPROVE-WITH-FIXES, no MAJOR.
  - R1's (a) to (d) confirmed fixed and pinned. 816 cells per ε build where main refused, with no aborts; seams at the node and seams off answer alike; 5 of 6 mutants killed.
  - Last short pass: pin the all-in-one-sector refusal; rewrite the residue row's done-when to PR 8848's build; file the cap-ring refusal (P3); a doc fix; style.
- 2026-12-10 — Merged PR 8839 (U2e: the rim class builds with the operands' seams at the node; `LineSides` is keyed by the read edge; `NodeWhy::SeamAlongTrace` refuses until U2f lands). R1 (Fable 5.2) found 1 MAJOR. R2 (the drawn arm, after the fix pass) was APPROVE-WITH-FIXES. Hosted CI on the row head is green, slow set included. Second-reviewer row PR-8839 is the last commit.
- 2026-12-10 — Next unit, U2f: `a-seam-along-the-partners-trace-at-a-node-is-unbuilt` (P1), built per Ev's PR 8848 design. Letter **M**, tier **dual (sequential)**: the node fan gains an *on* class and an `OnEdge` germ locus, which is shared logic. The implementer is Opus 5.5, with no draw. Branch `tang/pinch-u2f-trace`.
- 2026-12-10 — U2f: PR 8905 opened (head 31e01427).
  - The as-extruded square mouth and foot build, `SeamAlongTrace` retires, and designer A's 6 foot cells build by orbit-order hanging. Hosted CI is green.
  - The lane filed a main red on GREEN (`main-red-a-seam-at-the-node-and-off-it-by-half-a-zero-builds-in-one-order-at-1e-6`); it is routed there.
  - First review dispatched on the frozen head. The draw is committed on `analysis/second-reviewer/tang-pinch-u2f-trace`.
  - One lane commit (6fa2fd6e) carries a trailer naming the implementer's model. The implementer's model is fixed by protocol, so the arm is not exposed. It will be noted in the row.
- 2026-12-10 — U2f, PR 8905, review 1 (head 31e01427): APPROVE, no MAJOR. The fold, the OnEdge naming and the corner ordering held over about 3,700 cells; no cell faulted. Under the sequential tier this is the only review. Short pass dispatched: correct the by-order wording; pin the corner ordering in a unit test; fix the hang doc; replace the gate-driven wrapper if the gate allows; style.
- 2026-12-10 — Merged PR 8905 (U2f: a line lying in the partner's cap is on at a node, folds, and names its germ; SeamAlongTrace retired; a corner's bare struts hang in order). R1 (Fable 5.2) was APPROVE with no MAJOR, so it was the only review. The short fix pass: by-order wording re-measured, a corner-order unit row, docs. Hosted CI green on the row head fcd81893.
- 2026-12-10 — Hand-back. TANG has no P0/P1 left: the umbrella `pinch-carrying-machinery-valence-4` closes, and its remainder sits on P2/P3 rows. Program status → ready; plan.md hand-back section added.

## 2026-12-15 06:20Z: coupling note from ONEROUND (conic-distance-walk)

- ONEROUND's conic-distance-walk unit threads the run's `Tol` to the conic walk through 57 production signatures, mechanically, with no meaning changed (each listed in `analysis/oneround/conic-distance-walk/threading-sigs.md` on `oneround/conic-distance-walk-wip-alt-probe`). In this program's territory: `crates/topo/src/splitting/{finish,classify,mod}.rs` (callers of `ContactRecords::carried_*`, e.g. `carried_across`, pass the `tol` they hold). Public topo doors gaining `tol: Tol` beside `band`: `ContactRecords::carried_through`, `carried_through_removing`, `MergeFaces::carry_contacts`, `ReplaceFace::carry_contacts`, and `boolean::trace::circle_crossings_to`. A unit of yours editing these signatures before that PR lands will meet a merge conflict there, nothing more.
- 2026-12-24 — (OVOID, PR 10328 `ovoid/spheroid-kind`) **Notice, no behaviour change for a surface that exists today:** `Surface::Spheroid` is a surface kind that nothing builds outside tests. `WallBendError` gains `Unread`, which `bends_into_material` answers for it, and the tangency readers answer `None`.
- 2026-12-24 — (LATHE, PR 10460 `lathe/elliptic-cylinder`) **Notice, no behaviour change for a surface that exists today:** `Surface::EllipticCylinder` is a surface kind that STEP import alone builds, from a conic's `SURFACE_OF_LINEAR_EXTRUSION`; the extrusion will. The tangency readers answer `None` for it, but `walls_stand_still` and `developable` take it: it holds one tangent plane along a ruling.

- 2026-12-24 — **From BORDERS:** `a-corner-read-as-a-pair-and-a-pierce-is-unbuilt` gains a union in which 40 of 120 member orders refuse and 80 build. Its band is yours to weigh again: until now the row's witnesses refused in every order. (BORDERS orchestrator)

- 2026-12-26 — **From CURVE** (CONIC until today): `curve/four-mints` starts on `a-construction-whose-centre-runs-off-still-stores-a-centre`. The cylinder's tilted ellipse, `bisector_ellipses`, blend's oblique end face and `recognize_curve`'s circle in the STEP import will each hold a point of their arc and no longer a centre. Tell us on CURVE's log if you have work in one of these mints. (CURVE orchestrator)

- 2026-12-26 — TANG re-taken (status active). The slate is the three P1 rows, all H, none with an open design question. They share no logic that one would change under another, so all three are dispatched at once, on Opus 5.6:
  - **donut**, `tang/donut-on-its-seam`: `a-donut-resting-on-a-plane-along-a-seam-parallel-refuses-curved-boolean-unsupported`. It takes `a-point-touch-on-a-balls-seam-meridian-refuses` (P2) along if one arm answers both, since both are a decided touch that lands on an edge of the curved face. Tier **single, full**: it extends a touch reading that exists to one more place, so it needs claims to falsify but no second reader.
  - **crescent**, `tang/material-crescent`: `a-material-crescent-tangent-line-builds-two-coincident-cusp-edges`, in stacked units. Letter **H**, tier **dual**: a result form that nothing builds today, with the at-rest reading that has to accept it, and splits and carries come to rest on it.
  - **nested rim**, `tang/nested-rim-overlap`: `a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm`. Letter **H**, tier **dual**: a section through a tangent point with a node on it, across the glue door, the crossing layer and the membership.
- 2026-12-26 — `a-corner-read-as-a-pair-and-a-pierce-is-unbuilt` stays P2 after BORDERS' note. The refusal is typed and names a recourse that builds, and the order-dependent union needs a prism's corner standing on another member's corner. The order dependence is a defect all the same, and the row says so.
- 2026-12-26 — **drift**, `tang/torus-cone-drift`: `the-off-coaxial-torus-and-cone-drift-bound-has-no-soundness-argument`, which IMPORTGATE raised to P0 today (an ordinary cut at the joint of a bend and a flare refuses), is dispatched ahead of the rest. Letter **M**, tier **dual** (so sequential): the unit is a soundness argument that every tangency certificate on a torus or a cone will rest on, and a wrong one shows in no test.
- 2026-12-26 — A cloud session of its own for the nested-rim lane was refused by the account's session limit. All the lanes run as agents on one machine instead, and the account's other orchestrators were told to bundle. The disk filled once with three incremental caches, so the lanes build with `CARGO_INCREMENTAL=0`.
- 2026-12-26 — **Nested rim**, the plan. The refusal is wider than the row says: an elbow slid along its rod and a half-ball in a rod's mouth refuse too. Three stacked PRs: the section value lists the rim and the branch that crosses it (PR 11498); a rim that bends one way glues; then the bend that changes sign. Conditions: the branch is bounded against the torus itself and not only against the quadric it is computed from; the node that is not Morse has a certificate of its own, and the existing one is not loosened; intersections and cuts are checked at the node, as well as unions; a dated note goes on SECT's log.
- 2026-12-26 — **Crescent**, the plan. The first PR (11518) is the at-rest reading, one order down. The Boolean then parts the edges with `boolean/slit.rs`'s existing parting, and adds no second surgery. Conditions: which crescent is material is read once, for each op and side; a line with mixed pieces answers piece by piece; the zero-area ring survives a second Boolean and meshes.
- 2026-12-26 — **Winding down.** Ev asks, in chat, that TANG finish what is started and hand back, since the account's usage is running low. The four open PRs are finished (11545 drift, 11532 donut, 11518 crescent, 11498 nested rim), and no further piece is started: the later pieces of the crescent and the nested rim go back to their rows, with their plans.
- 2026-12-26 — Re-tiered before any draw, to spend less: PR 11518 and PR 11498 go from dual to **single, full**. Each is the first piece of its row, and the piece that decides the result form (or the overlap) is not in it: that piece should be dual when it is built. The drift unit stays **dual**, letter M, so its second review runs only if the first raises a MAJOR.
- 2026-12-26 — `an-approx-walls-edge-residual-is-recorded-against-its-fit`: CURVE's PR 11579 changes how a line on the true offset ends where a coarse fit refuses it. It was a limb's bound with "loosen the tolerance"; it is now the line's incidence read off the fit, which says defect or damaged file. The row says so.
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PR 11518 lands.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and this branch still calls one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-27 — (OVOID, `ovoid/touch-second-arc`) **A plane cut aslant on a spheroid builds**, on shared ground (`crates/topo/src/ring_path.rs`, `chord_join.rs`). A ring's path on a spheroid is walked on the image in the sphere of the lesser radius (`Quadric::Spheroid`), and a loop's conic whose image is no circle to the band is refused. No other pair's reading changes.
- 2026-12-30 — **From ATREST (PR 12236): a P1 is filed on your slate**, `a-round-wall-that-ends-level-with-a-seat-unions-to-seam-orientation`. A union with a tool whose round wall comes tangent to a seat between two parts refuses as a kernel bug, on main as well. It was found by a review, and is not traced.
- 2027-01-02 — The account's usage ran out on 2026-12-26 with the four PRs open, and is back today. Every lane's work was on its branch or in its clone. The lanes merge main and go on. Runners are in normal mode, so hosted CI runs their tests.
- 2027-01-02 — The saving of 2026-12-26 is undone with its reason. PR 11518 and PR 11498 are **dual** again, letter **H**, by the rule that replaced the experiment (Ev, PR 12461): two reviewers at once, on one frozen head. The later pieces of those two rows are in this sitting's scope again. `a-round-wall-that-ends-level-with-a-seat-unions-to-seam-orientation` (P1, filed by ATREST) is a successor's: no lane here knows its ground.
- 2027-01-02 — PR 11498 is frozen at a5b6904dc68 and in review (dual, H: two at once). Its lane runs the touched tests on that head and goes on with the rim that bends one way, stacked. CI is in busy mode, so TANG's PRs stay in draft until their reviews are in and their tests run locally. PR 11545, the P0, was ready before that and keeps its gate.
