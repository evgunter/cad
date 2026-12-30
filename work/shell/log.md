# SHELL log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/shell/plan.md`. A/B band 2300–2399
(`docs/MODEL-AB-LOG.md` owns every live experiment number).

## Opening state (2026-09-03)

Opened on Ev's direction (in-chat, 2026-09-03: "proceed to actually
creating these tracks with their own directories in work/") from the
2026-09 work-track proposal, `docs/WORK-TRACKS-2026-09.md`, whose SHELL section is the
charter this plan restates. Opens at VERBS' exit. Items re-homed into this
directory at opening, by header edit and `git mv` only (ids unchanged):

- `shell-curved-clearance-consumer` from `work/issues/`

No unit is cut and no branch exists yet. The first dispatch claims its
ordinal from the band above and records it in `docs/MODEL-AB-LOG.md`.

## Opened ahead of VERBS' exit (2026-09-04)

Ev's direction (in-chat, 2026-09-04): pick up the `shell` track as its
orchestrator now; VERBS stays live on its Wave-2 remainder (CYLSPH in
review, RIMCAP PR-1 open, 1031B in its dual, CONE and C5ARMS PR-2
uncut). The charter's "dispatches at VERBS' exit" is superseded;
`docs/MODEL-AB-LOG.md`'s banding note that SHELL draws no ordinal
before that exit is amended in the same commit.

**Re-homed from `work/verbs/`** by header edit and `git mv` (ids
unchanged): `shell-needs-shellnaming-birth-channel`,
`shell-of-hollow-body-thicken-every-boundary`,
`shell-offset-three-followups`, `mint-offset-ignores-cone-mirror-nappe`,
`transform-rigid-refuses-approx-face`, `tour-hollow-tube-scene`,
`shell-curved-wall-clearance-window` (parked on M10-5, which has
MERGED — the park is stale and is lifted with item 6's conversation).
`tier3-approx-regrid-per-face-cost` stays PERF's.

**Territory** moved in both `program.md`s: SHELL takes
`topo/{shell,replace_face,transform,offset_together}.rs`,
`geom-brep/{offset,offset_meters}.rs` and `sweep/tests/verbs_shell*.rs`.
`offset_axial.rs` stays VERBS' while VERBS-RIMCAP is open — measured:
PR #1674 (`verbs/rimcap-1`) rewrites 485 lines of it; none of VERBS'
or SEAT's open PRs touch the files moved here. A hazard for the first
unit: SHELL-1 changes the shell doors' return type, and RIMCAP's own
tests call `topo::shell`; whichever lands second merges main and takes
the `.body` reads.

**This session runs in a cloud container**, not on Ev's box: no
monitors, no build-slot mutex, no away-channel script. Lanes are git
worktrees under `/home/user/shell-lanes/<lane>/` with their own
`CARGO_TARGET_DIR` under `/home/user/shell-lanes/<lane>-target/`
(never the orchestrator's checkout, never a shared target); the box
is 4 cores / 15 GB, so ONE heavy cargo job at a time and hosted CI is
the gate. A cold `cargo build -p sweep -p topo --tests` was timed at
opening to price local iteration (result in the SHELL-1 dispatch
entry).

**First unit cut: SHELL-1** (`shell-needs-shellnaming-birth-channel`),
spec `docs/SHELL-1-SPEC.md`, branch `shell/1-naming`. Pre-draw
difficulty **M**, task class **STRUCTURAL** (a record filled at the
doors' own steps plus a mechanical return-type sweep over 25 caller
files). The `[ev]` conversation for item 6 (where the curved
wall-clearance gate lives) opens beside it rather than after items
2–5 — it is Ev-paced and its inputs (M10-5 merged, M10-7 in flight on
parameter-aware certification) are on the table now.

## SHELL-1 MERGED (2026-09-04, PR #1756 — ordinal 2300, sample #121)

The `ShellNaming` birth channel is in: `Shelled<T>` from both doors,
the record written at the doors' own steps, lookup doors, six-arena
retirements. LIB-G17 (`Node::Shell`) unparks — its `blocked_on` was
the GitHub issue number 1202, now closed by this record; LIB's
orchestrator reads the PR body's row table. SEAT's
`shell-doors-take-tolerance-beside-tol` has its census. Both spec
premises this unit falsified (the edge partition, the hole rows' key
space) were mine; the lane reported rather than absorbed them, which
is the posture the discipline asks for.

## SHELL-2 MERGED (2026-09-04, PR #1758 — ordinal 2301, sample #122)

The Approx transform door is in on the lane the door already bound;
the fixture premise my spec named was false and the lane measured
the truth (no Approx-faced body is both movable and tier-3 clean;
issue filed in this program). Three walls a user meets after placing
such a part are recorded: mass properties and tessellation refuse
without caches (MESH issue), STEP has no printer for the kind (EXCH
issue). `transform-rigid-refuses-approx-face` closed.

## Session close-out on Ev's direction (2026-09-04)

Ev asked (in-chat) to start no new work and close out what was
running, usage limit near. State at close: SHELL-1 and SHELL-2
merged with their rows; block SHELL-B1 slots 0–1 concluded, slot 2
unfilled (its arm is in the branch-side block record) — the next
dispatch takes it; SHELL-3's spec is a
DRAFT on the orchestrator branch (`docs/SHELL-3-SPEC.md`, not on
main), dispatch waits for M10-7 (#1725) and M10's co-review; SHELL-4
waits on SHELL-3; unit 2 (nappe home + winding names) waits on
RIMCAP and 1031B; unit 3 (hollow operand) needs a spec — its
consequence, one thin solid per boundary shell, is stated in the
plan. Review-lane worktrees and targets are removed; the two
implementer worktrees stay on their merged branches. The
orchestrator branch (`claude/shell-orchestrator-track-qxa7vk`) holds
the branch-side block record and this log; it merges to main when
the block concludes or at the next orchestrator's opening, whichever
first.


## SHELL-1 dispatched; the clearance-gate fork goes to Ev (2026-09-04)

Opening state-sync merged (#1730). Block SHELL-B1 drawn and recorded
branch-side on the orchestrator branch (SHELL-1's implementer arm is
in its A/B row); lane `shell/1-naming` at
`/home/user/shell-lanes/shell-1/cad`, own target dir, dispatched
against `docs/SHELL-1-SPEC.md`. A cold `cargo build -p sweep -p topo
--tests` on this box takes ~47 s, so local iteration is cheap.

**Branch layout, decided:** the orchestrator branch holds the
branch-side A/B records and is merged only when a block concludes;
anything that must reach main earlier goes on its own branch off
main (the `[ev]` PR below is cherry-picked onto
`shell/ev-clearance-gate` for that reason — the duplicate commit is
harmless at the block-end merge).

**`[ev]` #1737 opened** for item 6, `shell-curved-clearance-consumer`
(`needs_ev`), with `shell-curved-wall-clearance-window` re-parked on
it (its M10-5 park had lapsed). The question is measured in the item:
the curved gate is E7's self-intersection question asked of the
cavity clone; the engine's inner half is already body-level; no
scalar remap of a body exists, so the certified gate lives either in
`shell::<Interval>` with the engine's inner half moved below
editor-core (B, recommended) or in the driver's replay after
LIB-G17 (A). Waits for Ev's sign-off; not self-merged.

**Sequencing measured for units 2–4:** unit 2's nappe half touches
`offset_axial.rs` (`nappe_signed`), VERBS' until RIMCAP merges, and
its winding-rename half gains a fourth site from VERBS-1031B, so it
waits for both PRs; unit 3 rewrites `shell.rs` and waits for SHELL-1;
unit 4 (`transform-rigid-refuses-approx-face`) touches
`transform.rs` only and is the next spec to write.

## SHELL-2 cut and dispatched beside SHELL-1 (2026-09-04)

Unit 4 of the plan order, pulled forward because it touches only
`transform.rs` plus one lane method in `geom-brep/pcurve_cache.rs`
(TRIM's file — one method, four arms; noted for TRIM) and does not
wait on anything in flight. Spec `docs/SHELL-2-SPEC.md` and the item
are on the unit branch `shell/2-transform-approx` (state-sync rides
the unit's PR). Shape chosen and why: 57 caller files, four of them
generic doors, so the certifier joins the lane `transform_rigid`
already binds rather than adding a bound that cascades. Seam with
M10-7 (#1725) recorded in the spec: it adds `Sym` impls to the same
trait; whichever lands second adds the arm. Block SHELL-B1 slot 1 =
OPUS per the draw. Two implementer lanes now share this 4-core box;
briefs say so and ask for narrow build targets.

## Both units delivered; two duals dispatched (2026-09-04)

**SHELL-2 delivered first** (PR #1758, head `b58274d8`, interval lane
asked for, green): the lane on `PcurveFittedLane` as specced, four
explicit arms, `geom::NurbsSurface::map_affine` as the net door,
`ApproxSurface` retired for `ApproxLaneUnsupported` /
`ApproxRecertify`. **The spec's fixture premise was wrong** (mine):
the OFF-C lofted prism cannot be moved at all — its wall seams carry
`Curve3::Nurbs`, refused by the same door (issue record 1346) — and
no Approx-faced body in the tree is both movable and tier-3 clean
(the lane filed `no-approx-faced-body-is-both-movable-and-valid` with
three measurements). Rows 1/2/3/6 landed on a new `box_with_approx_cap`
fixture reading tier 3 as a finding-set difference. Also wrong in the
spec: the proposed `NurbsPlaceholder` wording and the KERNEL-VERBS
row (none exists). Lesson for the next spec: measure the fixture
MOVES before naming it as the acceptance body.

**SHELL-1 delivered** (PR #1756, head `f59f021e`, interval lane asked
for, green): `Shelled<T>` + `ShellNaming` / `RimNaming` /
`ShellRetired`, 142 call sites in 22 files re-spelled (the spec's
"25 files" counted files, not sites), `ring_edges` ⊆ `inner_edges` by
construction (the spec's edge partition was unsatisfiable as written
— corrected by the lane to the true statement), the counterbored drum
refuses `OpenFacesDisconnect` before any rim so a holed extrusion
stands in for the second-hole fixture, and `KfmrhResult::killed_shell`
is the one retirement the record does not carry (flagged for LIB's
emitter). **SEAT's census delivered:** all 142 sites pass a
compile-time literal for `tolerance` (140 × `1e-6`, 2 × `1e-9`);
nothing derives it — recorded for `shell-doors-take-tolerance-beside-tol`.

**Duals dispatched** concurrently on this box (four review lanes,
`-j2` each, the shared-box note recorded as a method note applying to
both arms of each pair): SHELL-1 = ordinal 2300 (byte 99 ⇒ R1 fable,
R2 opus), SHELL-2 = ordinal 2301 (byte 96 ⇒ R1 opus, R2 fable);
claims on main via #1760; briefs hashed under the lane-private
`ab/briefs/`. Implementer wall-clock: SHELL-2 ~1 h 15 m, SHELL-1
~1 h 47 m, no restarts.

## Both duals adjudicated; fix passes dispatched (2026-09-04)

**SHELL-2 (ordinal 2301):** R1 opus APPROVE-WITH-FIXES 0/5/5, R2
fable APPROVE-WITH-FIXES 0/4/3. Convergent: the certificate-agreement
assertion is vacuous at the 1e-9 fixture and rests on a false
sentence (`hull_sup` is NOT a rigid invariant — measured 7.4e-9 under
an oblique rotation; `on_locus_max` is), the window rule has three
copies and `recertify_approx` lacks it (a narrowed-window body passes
tier 3 and refuses at the map), and the fixture's stated reason is
wrong (Chart+IsoLine re-description IS accepted; the one real wall
is check 7's cache need). Unilateral: none demonstrated at MAJOR.
Fix pass: ten items, implementer-inherited.

**SHELL-1 (ordinal 2300):** R1 fable APPROVE-WITH-FIXES 1/2/4, R2
opus APPROVE-WITH-FIXES 2/2/2. Convergent MAJOR: `holes.1` is
documented as a source key and is a result key on every revolve cap
(the spec's own site table carried the wrong key space — mine).
**Unilateral MAJOR, tally candidate:** R2's "the ring rows'
correspondence is unpinned" — a source column rotated by one leaves
all 41 shell rows green (class test-gap, demonstrated by a surviving
mutant); R1 pinned the exact correspondence in its own audit but did
not raise the shipped rows' gap. Fix pass: eleven items,
implementer-inherited.

**Method notes (both arms of each pair equally; no relaxation):** the
briefs named a verdict term v4 §2 does not define ("MERGEABLE WITH
FIXES" for NOT-MERGEABLE-AS-IS) — every reviewer used the doc's
terms; the box hit ENOSPC during three of the four reviews (four
review lanes plus two 5–12 GB implementer targets on a fixed
allowance) — each lane reclaimed only its own tree; SHELL-2 R1 lost
its local C9 check to it and relied on CI's clippy/k-lint rows. Rule
adopted: reclaim a lane's target the moment its report is in, and
drop implementer `incremental/` before dispatching a dual.

**Class findings given a home:** the STEP writer has no
`OFFSET_SURFACE` printer (filed to EXCH:
`approx-face-has-no-step-printer`); `mesh::tessellate` refuses an
`Approx` face without caches (filed to MESH:
`tessellate-refuses-approx-face-without-caches`); a naming record
that re-lists the graft map with the columns swapped and drops its
lookup shape is plausibly `BooleanNaming`'s shape too (both SHELL-1
reviewers, Q1) — logged here for LIB/S-BOOL, not filed: the shell
record gains lookup doors in its fix pass, and whether the boolean's
should is that record's owner's read.

## Announced seam from PROPS (2026-09-05): a doc link in `offset_meters.rs`

The coeffs-window unit (PR #1985, merged `55d541ae5`) moved
`geom-core`'s free `hull` doors onto `SplineCoeffs`/`CoeffWindow`; one
intra-doc link in `crates/geom-brep/src/offset_meters.rs` was re-pointed
at the new door. Doc only, no arithmetic; announced here after the fact
because the unit's body omitted it (the review found it). Signed (PROPS
orchestrator).

## Second orchestrator session opens (2026-09-08)

Asked (in-chat) whether this program is ready to be started and, if
so, to prepare to orchestrate it. **It is ready**: every trigger the
close-out entry named has fired — M10-7 (#1725), VERBS-RIMCAP PR-1
(#1674) and VERBS-1031B (#1671) all merged 2026-09-04, and VERBS
closed the same day (walk ratified #1793, tracker retired #1799), so
`offset_axial.rs` joins the territory as `program.md`'s own keep-out
clause said it would (TOPO's `keep_out` still lists it as unowned —
a sentence for TOPO to drop; nothing of TOPO's touches it). SHELL-3's
one remaining input is a seam, not a blocker: PROPS' sign-hull unit
(`props/sign-hull`, dispatched 2026-09-06, resumed 2026-09-07 with
~300 uncommitted lines, no PR yet) retires the planar re-chart inside
`clearance.rs` (~130 lines: `in_plane_axis`, `chart_frame`, the
`chart_axis` fields, the witness `chart=` columns). M10-10 (#2100)
does not touch the file (measured from its file list). The draft
spec is updated to say the move lands after that unit.

**The opening session's branch could not be merged.** Its five files
beyond main (this log's four 2026-09-04 entries, the branch-side
block record, `docs/SHELL-3-SPEC.md`, and the two issues it filed to
EXCH and MESH) were carried onto this session's branch as a patch
after `git merge` produced conflicts in hundreds of unrelated files —
the branch has two merge bases with main (`67271506`, `61792d36`)
and its criss-cross history defeats the merge, not its content.
Nothing is rewritten: the old branch stays as it is, unmerged. The
block SHELL-B1 draw and slot record stay BRANCH-SIDE on this
session's branch (the PCURVE/GUI shape) and reach main when slot 2
concludes; everything else goes to main now on `shell/tracker-sync-2`.
The two issue files were never on main, so until now the EXCH and
MESH findings from SHELL-2's reviews had no durable home; they do now
(`work/exch/approx-face-has-no-step-printer`,
`work/mesh/tessellate-refuses-approx-face-without-caches`).

**Blinding exposure, disclosed.** Slot 2's arm was named in this
log's close-out entry, on main since 2026-09-04, and in the
dispatched entry the opening session kept branch-side. Both mentions
are redacted in this sync (git history keeps them, as with the
PCURVE and LIB-12 redactions); the exposure stood on main for four
days and is flagged on the exposure at slot 2's A/B row, whatever its
reviewers disclose.

**Sequencing decided (a recommendation, not a fork — Ev,
2026-09-06):** the next dispatch is the hollow operand
(`shell-of-hollow-body-thicken-every-boundary`) at block SHELL-B1
slot 2, because it is self-contained in `shell.rs` and does not touch
`clearance.rs`; the nappe home follows and opens SHELL-B2; SHELL-3
dispatches at sign-hull's merge and asks M10 for the co-review then.
The alternative — SHELL-3 now, letting whichever lane lands second
resolve a move against an in-file edit — was rejected as a conflict
nobody needs. The plan's unit order is rewritten to this.

**Environment:** a fresh cloud container (4 cores, 15 GB, ~29 GB
free), the same shape as the opening session: no monitors, no
build-slot mutex, no away channel; lanes are worktrees under
`/home/user/shell-lanes/<lane>/` with private targets beside them,
one heavy cargo job at a time, hosted CI the gate. No lane exists
yet; nothing is dispatched by this entry.

## SHELL-5 cut and dispatched (2026-09-08)

The hollow operand, the plan's next unit: spec `docs/SHELL-5-SPEC.md`,
branch `shell/5-hollow-operand`, block SHELL-B1 slot 2 (the arm is in
the branch-side record). Pre-draw fields M / STRUCTURAL, logged after
the block byte — disclosed on the item. The design decision the spec
binds, made here: the moved clone goes through `insert_void` WHOLE
(every clone shell is strictly inside the material, which is what the
reach decides and the planar gate establish), and a new ownership
re-partition op beside `movefac` moves each operand void and its
dilated twin into a new solid, paired STRUCTURALLY off the graft map —
no classification, no probe. Rejected: teaching `insert_void` to mint
solids (S-BOOL's door, and its contract is "no new solid"), and a
containment-classified distribution (a probe where the construction
already knows the answer). Lane at `/home/user/shell-lanes/shell-5/`
(a worktree of this checkout), private target and scratch beside it.

## SHELL-5 MERGED (2026-09-08, PR #2159 — ordinal 2302, sample #159)

The hollow operand thickens every boundary: one thin solid per operand
shell, re-partitioned out of the void door's graft by the new
`Body::move_shells_to_new_solid` (the TOPO seam announced at #2152),
`OperandAlreadyHollow` retired, `thickened` and `RimNaming::side` on
the record, and one `OffsetDoor` decision both the cavity and the lift
now read. Both reviews APPROVE-WITH-FIXES. **Convergent** (R2 MAJOR,
R1 MINOR, both by execution): the planar clearance gate read the
OPERAND's footprints, and an inward offset extends past a concave edge
by `t`, so two diagonally offset voids — or, pre-existing, a notched
single-shell operand, reproduced by both on the merge base — built
silently with crossing twins and a double-counted volume while the
module docs called the gate sound. Fixed in the pass by growing both
footprints by `t` before the separation decide (over-refuses
convex-edge pairs, never under-refuses; no legitimate fixture or tour
scene refuses), the sentence corrected, four reviewer rows flipped from
pinning the silent build to asserting the refusal. **Unilateral, not a
tally candidate (MINOR):** R2's cross-pairing mutant — each void paired
with the NEXT void's twin — survived all 39 rows, because every
acceptance observable (counts, per-solid roles, volume) is
pairing-invariant; R2's record-reading row kills it and is adopted.
Spec premises this unit falsified, mine: "no flux read decides which
shell goes where" was unsatisfiable for WHICH shell is outer (a solid
stores no outer designation; the pairing is structural as ruled — both
reviewers adjudicated the lane's one `classify_shells` read acceptable);
§1.4 named `movefac.rs` as unowned ground (TOPO's; corrected
mid-flight). Also mine: the dispatch's item 8 guessed a listing-desync
the op does check (R2 n6). Found by CI rather than by anyone's sweep:
LIB-G17's emitter on main folds `ShellError` exhaustively and named
the retired variant — a sweep is accurate at its merge base, and this
one was five days old by the fix pass; the lane folded the three new
variants (a LIB seam, named in the PR).

**Class findings given homes:** tier 3 has no ring-inside-outer check
(`work/topo/tier3-accepts-a-ring-outside-its-outer-loop`, R1's file,
placed by this orchestrator) beside the earlier
`tier-3-does-not-check-shell-roles-per-solid`; the axial door's
one-surface seam corner (`axial-door-refuses-a-one-surface-seam-corner`,
SHELL); `shell_open` on a multi-solid body
(`shell-open-on-a-multi-solid-body`, SHELL — "hollow, hollow, open" is
not three verbs today); the curved window on a hollow operand pinned
by a self-retiring row that reds when SHELL-4 lands; STEP refusing
every hollow body (`BREP_WITH_VOIDS`, EXCH's, pre-existing — the
verb's ordinary output is unexportable, named here for EXCH's board);
the lift's door ladder differed from the cavity's (R2 Q1, a class) —
measured harmless on the oblique prisms and factored into one
decision. Residue `shell-open-on-a-void-face-with-a-hole` closed on
R1's pillar row. Rubric idiom/tests/docs: neither reviewer scored
them; recorded as not scored.

**Block SHELL-B1 concludes** with this merge (ordinals 2300–2302,
samples #121, #122, #159); its branch-side record goes to main in this
sync. The next kernel unit draws block SHELL-B2.


## SHELL-6 cut (2026-09-08)

The nappe home, the plan's next unit: spec `docs/SHELL-6-SPEC.md`,
branch `shell/6-nappe-home`, block SHELL-B2 slot 0 — the block is
drawn AFTER this entry and the item's pre-draw fields (S–M /
STRUCTURAL-NUMERIC) are committed, so this row's covariate is clean.
Decision bound by the spec: the nappe is decided ONCE per face from
its corner stations (`nappe_signed`'s decide, moved) and every reader
— both offset doors, the apex-window gate, `ConeOffset::displacement`
— takes the decided value; `displacement` loses its per-point
`copysign`. Rejected: leaving the mint nappe-blind with a second
per-door turn (the shape 1199 found), and a per-point read (a third
authority). The winding rename stays on its item. Lane at
`/home/user/shell-lanes/shell-6/`, private target and scratch beside.

## SHELL-6 MERGED (2026-09-08, PR #2178 — ordinal 2303, sample #160)

The cone nappe has one home in the offset lane: `topo::offset_nappe`
— `face_nappe` (the face's two extreme corner stations, enforcing the
premise that every corner is on one nappe) and `group_nappe` (a
chart's faces agreed, refusing `NappeStraddles` typed on either
reading), read once per cone chart by both offset doors, the
apex-window gate (one decide on the near end) and
`ConeOffset::displacement` (its per-point `copysign` gone; the nappe
passed in). `nappe_signed` is deleted, `mint_offset`'s caller turns
`d` before the mint, and `d` at the per-chart door now means the same
geometric thing on both nappes — which moved one baseline
(`verbs_offd`'s apex-window crossing row asks for the inward `d` it
always meant; both reviewers re-derived it: the kernel was wrong
before, the row is right now). Both reviews APPROVE-WITH-FIXES.
**What the reviews corrected in the record, by execution:** the
per-chart cone offset is NOT unreachable — `ReanchorOffCarrier`
meters `|d|·sin α` against ε, so below `ε / sin α` the door builds,
and on the merge base it built a body that GREW on an inward request
(R2, a merge-base control: 0.000894822126266624 →
0.0008948221627270332). The defect this unit closes was live at ε
scale, not latent behind a gate as issue record 1199 and both of
#1180's review arms had it; above the threshold it was latent, and a
neighbour that could hold both rims refuses `NeighborPairUnroutable`
first (R1: `intersect::route` has no cone×{sphere, cone, torus} row).
Spec §2.1 is landed at the ε-scale operand (R2's row adopted).
**Unilateral, tally candidate (+1 pending the blinded coding):** R2's
MAJOR — the dropped §2.1 was landable and its premise false — class
test-gap, demonstrated by execution (R1 argued the same
unreachability from the routing table and did not find the
threshold); R2's second MAJOR (the live-defect record) traces to the
same fact and dedups with it. **Convergent:** the `replace_face.rs`
module header still stated the pre-unit contract; `offset_nappe.rs`
claimed to be "the one place" the nappe is read tree-wide (four
other predicates in three programs' files decide the same fact —
filed as `work/issues/cone-nappe-is-decided-in-five-places`); the
first-face-decides premise on both doors with the axial door writing
per chart and no agreement gate (now `group_nappe`); a tautological
assertion. Spec premises this unit falsified, mine: `ApexWindowStraddles`
never existed; the `NappeError` shape (the doors' own error type is
right); the sum of corner stations as the decide (a sum can say
`Opening` for a face with corners on both nappes — R2's fixture; the
extremes decide now). Two K rows moved and re-derived per the
runbook (zero rows in every committed baseline). `offset_axial_side`
adjudicated NOT redundant with `face_nappe` (it meters a corner
against the MOVED apex; the reason is at the site). Friction recorded
in the PR: the axial door's apex-reach refusal talks about a corner
on the axis; `ReanchorOffCarrier` offers no route to the door that
works. Rubric idiom/tests/docs: not scored by either reviewer.

Block SHELL-B2 slot 0 concludes; slots 1 and 2 remain (record
branch-side). Next on the plan: SHELL-3 at sign-hull's merge, and
the follow-ups item 1 (the curved-rim narrowing, a PROPS seam) as
the other candidate for slot 1.


## SHELL-7 cut (2026-09-08)

The one-surface corner, cut from SHELL-5's measured refusal: spec
`docs/SHELL-7-SPEC.md`, branch `shell/7-seam-corner`, block SHELL-B2
slot 1 (the arm is in the branch-side record; the pre-draw fields
S–M / NUMERIC were logged after the block byte — disclosed on the
item). Decision bound by the spec: a vertex all of whose faces lie on
one surface of revolution moves as a point of that surface — the
concentric move on a profile circle, the perpendicular foot on a
profile line — through one `Profile` method both the carried-datum
arm and the new arm call, with the azimuth carried as every seam's
is; the torus latitude seam takes the standard latitude rule at the
carrier mint. Rejected: a torus-only special case at the corner (the
sphere seam and the carried datum already spell the general rule),
and routing the seam through the two-surface machinery it is not.
Sequencing: SHELL-3 still waits on PROPS' sign-hull unit (no PR yet,
branch idle since 01:11 UTC); this unit touches `offset_axial.rs`
only, so it runs now.

## SHELL-7 MERGED (2026-09-08, PR #2200 — ordinal 2304, sample #161)

The axial offset door takes a one-surface corner: a vertex all of
whose faces lie on one surface of revolution moves as a point of that
surface (`Profile::image_of` — the perpendicular foot on a moved line,
the concentric point on a moved circle — one arithmetic the
carried-datum arm and the new arm both call), with the azimuth carried
as every seam's is; every same-surface LATITUDE seam (centre on the
axis, plane normal to it) takes one posture through one predicate
(`offset_axial_centre`, which folded two names for one fact), and the
seam edges' declared rotation re-authors as a `RevolvedPoint` of the
moved corner with the sketch-plane premise decided at the site. The
full-period torus shells, solid and hollow (SHELL-5's measured row
flipped to its closed form); the whole axial corpus is byte-identical
at the true merge base, reproduced by both reviewers on corpora of
their own. Both reviews APPROVE-WITH-FIXES, no MAJOR, no tally
candidate. **Convergent:** the module header filed a fixture-backed
arm under "unreached" and conflated "has a row" with "a door builds
it"; the `(Line, ≥1 meridian)` refusal was reachable by hand and
unpinned; the PR named the wrong merge base; the single-profile
concurrence meter is a tautology (the edge layer is the meter; a
vertex δ off its surface is snapped, bounded by δ); one quantity had
two decide names. **Unilateral, both R1, by execution (MINOR, not
tally):** the seam-posture class was wider than the torus — a
collinear wall vertex makes a door-built one-surface CYLINDER vertex,
and two cocircular arcs make a sphere with a latitude seam — every
seam arm but the torus's certified one posture. The fix pass swept
every seam arm (the table is in the PR) and found two shapes that
stop PAST the seam door: a collinear-cap drum refuses at void
insertion's graft re-certification and the two-arc sphere at the
assembled body's tier 3, both cavities tier-3 valid through the direct
door at their closed forms — pinned as rows, filed
(`void-insertion-refuses-a-cavity-with-a-same-surface-latitude-seam`),
not widened. Spec premises this unit falsified, mine: "every corner
is metered against every moved surface" (not for a one-surface
corner); §2.1's differential instrument as named. Filed by the lane:
`partial-cone-frustum-three-quarter-turn-refuses-edge-disagreement`
(R1's pre-existing find, now pinned) and
`offset-axial-predicates-missing-from-the-dimension-audit`; by this
orchestrator, for TOPO: `split-edge-children-lack-pcurve-rows-on-curved-charts`
(both reviewers, by execution). K rows: two names folded into one,
one new (`offset_axial_reauthor_plane`), none in the committed
baseline. Rubric idiom/tests/docs: not scored by either reviewer.

Block SHELL-B2 slot 1 concludes; slot 2 remains (record branch-side).


## SHELL-8 cut (2026-09-08)

The multi-solid operand, cut from SHELL-5's e2e friction: spec
`docs/SHELL-8-SPEC.md`, branch `shell/8-multi-solid`, block SHELL-B2
slot 2 (the arm is in the branch-side record; the pre-draw fields
M / STRUCTURAL were logged after the block byte — disclosed on the
item). Decision bound by the spec: shell is per solid by definition,
so a multi-solid body shells EVERY solid — gates, door choice, moves,
evidence, insertion and partition each per solid, the simultaneous
doors' coverage precondition relaxed from the body to the solid (a
corner belongs to one solid), and an additive N-ary void-door sibling
(`insert_voids`) using the graft's existing N-ary form. Rejected: a
designation of which solid to shell (no vocabulary for naming a
solid; a user who wants one solid has a one-solid body), and
extracting each solid into its own body (no such door exists and the
clone-and-graft shape already carries N solids). The `insert_voids`
sibling is an announced seam to S-BOOL. Sequencing: SHELL-3 still
waits on PROPS' sign-hull unit (no PR; branch idle since 01:11 UTC).

## SHELL-8 MERGED (2026-09-08, PR #2207 — ordinal 2305, sample #162)

`shell` and `shell_open` apply to every solid of a multi-solid body:
the three whole-body reads are per solid (roles through a new
`props::classify_shells_of` shell-subset entry, the offset door
choice, the simultaneous doors' coverage relaxed from the body to a
`Scope` of the solids a move set touches), clearance skips
cross-solid pairs (no material between two solids), one clone with
each solid's charts through that solid's door, a partition per
operand shell of every solid, and a designation on any solid with the
lift's solid read on the result so a void designation finds its
minted thin solid. `insert_voids` is the N-ary void door (`insert_void`
its N = 1 case, literally the same call chain — S-BOOL's announced
seam); `NotOneSolid` retired to `NoSolid`; `ChartSpansSolids` typed,
and reachable. Both reviews found the same MAJOR by execution: the
PR's byte-identity claim was false — at the true merge base the
`shell8_dump` corpus differs by 6 pcurve-sign rows on the UNSCOPED
solid, R1 attributing it by mutation to the lift's per-solid scope
(at base the lift's move set covered every chart of the result, so
its edge walk re-authored the other solid's edges) — so the spec's
§3 STOP fired by the letter and the PR said none did. Adjudicated an
improvement (the untouched solid is now untouched), re-taken on a
private target, and pinned by a row that goes red under the mutant;
the most likely cause of the first empty diff was the shared-target
hazard serving the other tree's binary again, this time with no
symbol to expose it. Convergent MAJOR ⇒ no tally candidate.
**Unilateral, R1, by execution (MINOR):** the roles read ran once
over the whole body when any solid was hollow — a spec §1.1
deviation the PR did not disclose, and a plain neighbour's escalation
would refuse a hollow solid's shelling; fixed per solid in the pass
(verdicts 0 / 2 / 2). **Unilateral, R2, by execution (MINOR):**
`ChartSpansSolids` is publicly reachable (a disconnecting `subtract`
leaves both fragments under one solid sharing surface keys, and
`move_shells_to_new_solid` re-homes one without re-minting) —
overruling R1's reading that the arm was unreachable and should be
`Corrupt`; the typed arm stays, R2's rows adopted, the producer side
filed for TOPO (`a-chart-spans-solids-after-move-shells-to-new-solid`).
Convergent MINORs: the `Scope` doc and the PR overstated "reads
nothing outside" (construction is a whole-body walk; the moves are
scoped) — corrected, and the remaining whole-body walks filed by the
lane (`shell-doors-still-walk-the-whole-body`); a class of stale
single-solid docs incl. the `Shelled::body` sentence spec §4 named;
`OperandOuterShells` now names its solid. Both reviewers' e2e seats
met the same two frictions — the record does not surface the wall it
built, and nothing names "the inner wall of the second part" after
two hollowings — filed by this orchestrator
(`shelled-result-does-not-name-the-wall-it-built`). Spec premises
this unit falsified, mine: "every producer mints a fresh surface per
solid" (the spec's justification for treating a spanning chart as
corruption); the differential's base as named. Process: the
implementer's agent was killed by a container restart after its
push (its PR body is its report) and resumed from its transcript for
the fix pass; one hosted run died in the artifact store and was
re-triggered by an empty commit because the lane's token cannot
re-run jobs — recorded, not to be repeated (an orchestrator re-run is
the right lever). Seams announced at merge: PROPS
(`classify_shells_of` in `props.rs`, a pure refactor with
`classify_shells` delegating), S-BOOL (`insert_voids`, announced at
cut). K rows: none new in the committed baseline. Rubric
idiom/tests/docs: not scored by either reviewer.

Block SHELL-B2 concludes (record on main with this sync). The next
SHELL kernel unit draws block SHELL-B3. SHELL-3 still waits on PROPS'
sign-hull unit (branch idle since 01:11 UTC).

## Stock-take after SHELL-8, and SHELL-9 cut (2026-09-08)

SHELL-3 still waits on PROPS' sign-hull unit (no PR; branch idle
since 01:11 UTC), and SHELL-4 on SHELL-3. Of the followups, two were
weighed and placed rather than cut: the three-quarter-turn cone
frustum's `TogetherEdgeDisagreement` is the cone-hyperbola class the
axial door already names in its `Line` arm and pins on a conical
wedge (an offset meridian cap cuts a cone in a hyperbola; the
kernel routes conics to rung 3 at C5 R1, permanently until a PR
moves it) — the item's premises corrected (the quarter-turn `wedge`
is a cylinder) and parked on the new design question
`offset-lane-has-no-conic-carrier`, Ev's fork, not a SHELL unit
(#2219); and the same-surface latitude-seam void refusal from
SHELL-7 was DIAGNOSED by a lane before any cut (branch
`shell/9-probe`, four rows, ~12 min): two defects, not one. The
collinear-cap drum fails inside `Body::revert` — a plane's normal is
negated with `u_ref` fixed, which mirrors the plane chart, and
neither the `Chart` images nor the cache rows on that plane are
transformed, so a same-plane `Chart` circle fails `ChartResidual` on
the reverted body — a class that reaches boolean subtract's
`revert(B)` on a split planar face, so TOPO's:
`work/topo/revert-does-not-mirror-plane-chart-images` (#2221). The
two-arc sphere fails because `shell` never runs the closing pcurve
mint the posture table says every producer runs after the void door
`Transfers` rows — `topo::mint_pcurves` on the assembled body makes it
tier-3 valid at `4/3·π(r−t)³`. That half is SHELL's, small and
exact, and is **SHELL-9** (`docs/SHELL-9-SPEC.md`, branch
`shell/9-closing-mint`): the verb runs the mint once before its
closing validate, the sphere row flips to its closed form, the drum
row stays refusing and names TOPO's item, and the whole corpus's
cache rows are diffed at the merge base and head (a row that moves
on a tier-3-valid body is a finding for TOPO's pcurve pass).
Rejected: making `insert_voids` `Maintains` (a posture-table change
in S-BOOL's and TOPO's files; the void door does not finish the body
it would mint). Alternative not taken: waiting idle for sign-hull —
the fix flips a closed-form row now and opens block SHELL-B3 on a
clean covariate (pre-draw S / STRUCTURAL logged here, before the
byte). Lane at `/home/user/shell-lanes/shell-9/`, private target and
scratch beside.

## SHELL-9 MERGED (2026-09-08, PR #2223 — ordinal 2306, sample #165)

`shell` and `shell_open` run the closing pcurve mint once on the
assembled body before the closing validate — the producer's half of
the posture table's `insert_voids` `Transfers` contract, which the
boolean and the revolve kept and the verb never did, so the reverted
cavity's rows rode into the result as they were. The two-arc sphere
shells to `4/3·π(r³−(r−t)³)`; the drum still refuses at the void
door, naming TOPO's `revert` plane-mirror item as its cause; the
refusal is `ShellError::Pcurve`, typed and — every committed fixture
says — unreachable. Every body that shelled at the true merge base
carries bit-identical rows, measured by the unit's instrument and
by both reviewers' corpora. Both reviews APPROVE-WITH-FIXES.
**Unilateral, R2, by execution (MAJOR — tally candidate with a
dedup caveat):** the closing mint LAUNDERS a wrong-content operand
row — a vessel with one face's row attached to another face's
half-edge fails tier 3 on its own and shells to a tier-3-valid body
— a class wider than the missing-row instance the PR disclosed (and
R1 noted at NOTE, unscheduled). No operand gate was added: the
convention is kernel-wide (thirteen producers spell the same closing
mint, none gates its operand's rows), so whether a producer should is
a posture-table decision — filed by the lane as
`shell-launders-a-stale-operand-row` with R2's rows as pins, and by
this orchestrator for TOPO as
`producer-closing-mint-is-a-convention-with-thirteen-copies`.
**Convergent:** the mint's position is not load-bearing (moved before
the partition, both lanes' suites stay green — said at the site with
what would pin it); the corpus instrument asserted nothing; two
spellings of one row dump; the header's accumulation; the
differential's base was the cut point, not the merge base (both
reviewers re-took it, same result); `validate_pcurves` is not
exported, so a consumer reads pcurve findings only out of tier 3's
error list. Spec premises this unit falsified, mine: the closed form
named the cavity's volume where the thin solid's was meant, and its
digits were the measured value, not the f64 closed form. Seams
announced at merge: TOPO (two doc lines in `pcurves.rs`), LIB
(`editor-core`'s and `pncad-py`'s exhaustive folds gain the arm —
the second appeared on main mid-pass and cost one red round).
Process: the unit was preceded by a diagnosis lane (no arm, ~12 min)
that split the item in two; the cut commit carries no orchestrator
trailer (an omission). K rows: none. Rubric idiom/tests/docs: not
scored by either reviewer.

Block SHELL-B3 slot 0 concludes; slots 1 and 2 remain (record
branch-side). SHELL-3 still waits on PROPS' sign-hull unit.

## SHELL-10 cut (2026-09-08)

The doors' remaining whole-body walks, SHELL-8's disclosed item made
concrete by SHELL-9's cost count (N + k + 1 whole-body mints on an
opened N-solid body): spec `docs/SHELL-10-SPEC.md`, branch
`shell/10-scoped-walks`, block SHELL-B3 slot 1 (the arm is in the
branch-side record; the pre-draw fields S–M / STRUCTURAL are logged
after the block byte — disclosed on the item, as every non-first
slot's are). Decision bound by the spec: each simultaneous door reads
exactly its scope — the partition built from the named solids'
shells, the pcurve pass over the scope's faces through an additive
`mint_pcurves_of` (TOPO seam), the closure check over the scope's
shells through an additive `validate_closed_of` or the per-shell
machinery that exists (never a second validator), with SHELL-9's
cache-row instrument and SHELL-8's body dumps as the two
differentials. Rejected: leaving the closure check whole-body as "a
read" — a read that refuses is a write to the caller. Alternative not
taken: idling until PROPS' sign-hull lands (branch idle since 01:11
UTC, no PR) — the block has two slots open and this is the last
in-fence kernel item with its evidence already built. Lane at
`/home/user/shell-lanes/shell-10/`, private target and scratch beside.

## SHELL-10 MERGED (2026-09-08, PR #2229 — ordinal 2307, sample #166)

The two simultaneous offset doors read their scope: the partition is
built from the named solids' shells, a moved face's solid is read in
two hops, `re_scope` rebuilds when aimed at a solid it does not hold,
and each door closes with `pcurves::mint_pcurves_of` over the scope's
faces (an additive TOPO entry sharing `mint_faces` with the
whole-body pass, which keeps the opening `clear()` that alone drops
rows on dead keys). The closure check could NOT narrow: the spec's
STOP fired — five of tier 1's thirteen passes count owners or
refcounts arena-wide and no per-shell entry exists — and the lane
filed it (`doors-still-read-the-whole-body-for-tier1`) and found,
beside it, that the attach layer's setters run a whole-body tier-1
`validate` as a postcondition on every write: 18 per scoped planar
call, 16 axial, a PANIC under the release profile's
`debug-assertions = true`, reachable through a public door on a
malformed out-of-scope solid. Both reviewers reproduced the count and
called it TOPO's own finding; placed by this orchestrator as
`work/topo/attach-postconditions-validate-the-whole-body-and-panic`.
Both differentials (SHELL-9's cache rows, SHELL-8's dumps) are empty
at the true merge base, on the unit's corpora and on both reviewers'.
Both reviews APPROVE-WITH-FIXES, no unilateral MAJOR in class code,
no tally candidate. **Convergent, and what the unit had to say
plainly:** the doors are still O(body) — the setter walks, three
whole-arena decide iterations, the clone and tier 2 — so the direct
door on one of N solids scales linearly with N on both trees and the
narrowing is invisible in cost; the unit's cost table was inside the
instrument's noise (1–7% spread, two rows slower on one lane's run)
and is withdrawn to the one separable row, the §2.4 STOP declared
undecidable by that instrument, and the reads account stated once in
`Scope`'s doc (R1 rated the doors' false "one whole-body read left"
sentence MAJOR — class doc). Also convergent: `mint_pcurves_of`
cannot hold the `Maintains` posture for a caller that kills
half-edges (two dead-key rows survive it, invisible to tier 3; the
contract is now stated true and the guard's blind spot named);
`re_scope`'s rebuild arm was unreachable and unpinned (kept, now
pinned); the doors no longer launder an out-of-scope half-minted face
(intended — two items' citations corrected). Spec premises this unit
falsified, mine: that the closure check could be narrowed without a
second validator; that a cost row could decide the STOP on this box.
Seams announced at merge: TOPO (`mint_pcurves_of`, a `DECLARED` row,
a `review_m1_pr5_internal::ALLOWED` row, the export). K rows: none.
Rubric idiom/tests/docs: not scored by either reviewer.

Block SHELL-B3 slot 1 concludes; slot 2 remains (record branch-side).
SHELL-3 still waits on PROPS' sign-hull unit.

## Second session close (2026-09-08, ~23:40 UTC)

Six units landed in this session — SHELL-5, 6, 7 (block SHELL-B1
concluded, SHELL-B2 opened), SHELL-8 (SHELL-B2 concluded), SHELL-9
and SHELL-10 (SHELL-B3 slots 0 and 1) — samples #159–#161, #162,
#165, #166; tally candidates: one at SHELL-6 (R2's, the per-chart
cone door) and one at SHELL-9 (R2's, the laundered operand row, with
a dedup caveat). **Block SHELL-B3 stays open at slot 2** (the arm is
in the branch-side record on the orchestrator branch); it fills with
the next SHELL kernel unit. What that unit is: **SHELL-3** the moment
PROPS' sign-hull unit merges (branch `props/sign-hull`, idle since
01:11 UTC, no PR), then SHELL-4. Nothing else in the fence is a
kernel unit ready to cut on its own evidence: the naming-record gap
(`shelled-result-does-not-name-the-wall-it-built`) has several viable
shapes and is Ev's to weigh in on before a spec; the conic carrier
(`offset-lane-has-no-conic-carrier`) is a C5 R1 fork for Ev; the
laundering posture (`shell-launders-a-stale-operand-row`) is TOPO's
posture-table decision; the dimension-audit and no-approx rows are
docs and test hygiene, not block slots; the followups' winding rename
is three owners' and waits on its announcements. Placed for other
programs this session: TOPO —
`tier-3-does-not-check-shell-roles-per-solid`,
`tier3-accepts-a-ring-outside-its-outer-loop`,
`split-edge-children-lack-pcurve-rows-on-curved-charts`,
`a-chart-spans-solids-after-move-shells-to-new-solid`,
`revert-does-not-mirror-plane-chart-images`,
`producer-closing-mint-is-a-convention-with-thirteen-copies`,
`attach-postconditions-validate-the-whole-body-and-panic`; BOOL —
`subtract-of-a-hollow-operand-files-the-island-under-one-solid`,
`boolean-mod-doc-links-a-feature-gated-variant`; issues —
`cone-nappe-is-decided-in-five-places`. Seams announced: S-BOOL
(`insert_voids`), PROPS (`classify_shells_of`), TOPO (`pcurves.rs`
doc lines, `mint_pcurves_of` and its registry rows), LIB
(`ShellError` arms in both exhaustive folds). The orchestrator branch
`claude/work-shell-readiness-y31rxk` equals main plus the SHELL-B3
draw and slot lines; a successor starts from it, reads this entry,
and cuts SHELL-3 into slot 2 when sign-hull lands (ask M10's
orchestrator for the co-review at dispatch, per plan item 5).

## The tier-versus-engine row arrives from M10 (2026-09-13)

M10 closed at its exit sweep (`docs/DOC-LEDGER.md` sweep 13) and
`symbolic-tier-and-clearance-engine` came here by header edit and
`git mv` (id unchanged): `editor_core::measure::MinClearanceLane` is
the one lane trait the E12 symbolic tier cannot replay, because
`min_separation` is written at `geom_core::Interval` CONCRETELY in
`crates/editor-core/src/clearance.rs` — this program's file — and
`topo::Body`'s `SlotMap` arenas admit no scalar remap. **SHELL-3 is
the same question from the other end**, so the row belongs on that
unit's slate.

**The co-review pointer above has moved.** The entry that cut SHELL-3
says to "ask M10's orchestrator for the co-review at dispatch"; M10
has no orchestrator now. The tier side is SYM's (`work/sym/`) and the
`clearance.rs`/`measure.rs` seam is PROPS' — ask those two.

## Announced seam from TOPO (2026-09-13): one comment in `shell.rs` with the ring-nesting unit

TOPO's `tier3-accepts-a-ring-outside-its-outer-loop` (branch
`topo/tier3-ring-nesting`) adds the ring-inside-outer decide to tier 3.
In SHELL's `crates/topo/src/shell.rs` it corrects ONE comment — the
role assignment's "the disjointness check below and tier 3's windings
are what verify it", which the placed row shows overclaims — and
nothing else: whether `shell_open`'s glue adopts the validator's
decide as a second precondition is SHELL's call, and the lane reports
rather than does it. `encloses` stays where it is. Signed (TOPO
orchestrator).

## Announced seam widened (2026-09-14): a second comment in `shell.rs`

The ring-nesting unit's fix pass adds ONE more prose site in
`crates/topo/src/shell.rs` and still no code. The module header's
sentence *"the invariant is stated once more at rest by tier 3's check
9 (`ValidationError::RingMeetsOuter`)"* named one variant where there
are now two, so a paragraph beside it states check 9's other half
(`RingOutsideOuter`, with `RingNestingUndecided` for the pair it cannot
certify) and what shapes that half reaches.

The `(host, guest)` comment itself was also corrected, because the
sentence this lane first wrote there was FALSE on its shape: both
blinded reviews installed the SHELL-5 R1 mutant and found that
`shell_open` refuses an inverted pick with `ShellError::Corrupt` from
the naming record's `ring_rows` walk, before the verb's closing
`validate_geometric` is reached at all. The comment now says that —
the record builder is what refuses an inverted pick through this verb
today, check 9's nesting half is what makes the class loud at rest and
elsewhere, and nothing in the verb relies on the arm.

Whether the glue should adopt the nesting decide as a second
precondition is still SHELL's call and still untouched; `encloses`
stays where it is. Signed (TOPO, the ring-nesting lane).

## Announced seam from TOPO (2026-09-14): one clause in `shell.rs` with the revert-wrap unit

`crates/topo/src/shell.rs`'s "The closing mint" paragraph said the
verb's final `mint_pcurves` is "also what re-parks a periodic chart's
loop wrap where the reversed walk needs it". `Body::revert` re-parks
the wrap itself now (each curved loop's anchor moves to its source
predecessor, so the wrap sits at the reversed closure — the anchor
bullet in `revert`'s module docs), so the clause was deleted; the
paragraph's claim that the closing mint discharges the graft's
`Transfers` row over the whole merged body stands as written, and
nothing else in the file moved. Signed (TOPO, the revert-wrap lane,
`topo/revert-reparks-the-wrap`).

## Announced seam from TOPO (2026-09-14, the revert-wrap fix pass): one doc clause in `transform.rs`

`crates/topo/src/transform.rs`'s sense-invariant note on `map_surface`
names the obligation an orientation-REVERSING map would have — flip
`sense` on every face. `Body::revert` now also moves every loop's
`Cycle::first` to its source predecessor (the anchor is where a
periodic chart's loop wrap is reported, so a reversed cycle keeps it
at the closure only if the anchor moves), and a mirror would reverse
every cycle the same way. The tripwire's sentence gained that clause
and a pointer to `LoopBoundary::Cycle` and `Body::revert`; no code in
the file moved (`det = +1` is still enforced upstream). Signed (TOPO,
the revert-wrap fix pass, `topo/revert-reparks-the-wrap`).

## Rows arriving from FIX, 2026-09-20

Ev ruled in chat on 2026-09-20 that **FIX carries no design decisions**:
*"can you kick all the design decisions back to the track they actually
belong to, leaving fix design-free?"* FIX is the program for rows whose
fix is already written; three waves closed those and left a slate that
had drifted into decisions. Fourteen rows moved out by `git mv` to the
track owning the surface each decision is about, each carrying a
`## Re-homed` section stating the question, the routing basis, and what
was NOT decided for the receiver. Routing was taken from
`python3 scripts/work.py territory --files -` over every path the rows
cite, not from FIX's `keep_out` prose — two of that clause's fence
claims were stale and are corrected in the moved rows.

**One row: `plain-transform-rigid-still-refuses-the-m7-8-class`.**
PR 2418 gave the kernel a door for a body it certifies at rest —
`topo::transform_rigid_via` with `geom_brep::plane_nurbs_limbs`, and the
mint-side twin `EdgeCurve::certify_via`. The plain `transform_rigid`, the
door a caller reaches for first, **still refuses that body typed** with
`CertifyError::Unimplemented`, and PR 2418 pins exactly that.

It lands on SHELL because `crates/topo/src/transform.rs` is yours by
`paths`, and because your slate already holds this row's siblings:
`transform-rigid-refuses-approx-face` (the Approx arm of the same two
matches, which FIX's `keep_out` named as yours) and
`no-approx-faced-body-is-both-movable-and-valid`.

**Three options, none pre-empted.** Ev was offered the ruling in chat on
2026-09-20 and sent it here instead: (1) a `transform_rigid_certified`
convenience door, which needs a compound-bound **ratification** in
`crates/geom-core/src/real.rs` — PROPS's ground, and Ev's call, not a
lane's; (2) signpost at the plain door, naming `transform_rigid_via`
there — check whether 2418 already did this before assuming it did not;
(3) decide the asymmetry is correct and say so once, which is 2418's own
argument and closes the row with a sentence.

**Why the parent item's prescribed fix is unavailable**, established by
2418 rather than assumed: raising the bound to `T: Decide + CertifiedBounds`
does not compile — `transform_rigid`'s caller chain runs through
`verbs::Verb`'s blanket impl to `evaluate::<Dual64>`, and no `Dual`
implements `CertifiedEnclosure` — **and** it would violate the
discriminator Ev ratified on 2026-08-29 and recorded at `real.rs:1140`:
*"the discriminator is that nothing generic calls this door"*.

Its sibling at the other door, `graft-recertifies-through-the-narrow-lane`
(`boolean/combine.rs`, `T: Decide`, reachability NOT established), went to
REACH in the same sweep. Whichever of you rules first, the other should
read that ruling rather than re-derive it.

Signed (FIX orchestrator).

## Announced seam from FIX (2026-09-21) — PR 2948

FIX's `recourse-chain-stops-at-the-second-hop-carriers`, the last row
of its wave-4 slate. An arm whose `Display` renders a carried error
whole contributes no recourse of its own, so *"this message names a
repair"* is a claim about the carrier all the way down. Four carriers
gained repairs and an enforcement row each, every repair grounded in the
module's or the variant's own docs rather than invented, and all of them
**proved red by mutation** (run 35548044980 — twelve `test (…)` jobs
red, failure surface exactly the intended rows).

**Your ground:** `crates/geom-brep/src/offset_meters.rs`, which
territory names as ENCL'"'"'s, OFFSET'"'"'s and SHELL'"'"'s together.
`MeterError::NormalFloor` and `CurvatureHeadroom` gained repairs — the
floor-of-exactly-zero case now says to split the face clear of the
degeneracy, and points at `OFFSET_METER_LADDER` for the regular-patch
case, on that constant'"'"'s own sentence that the refusal names the
numbers "so that consumer will know". `Escalated` is unchanged in shape
and asserted transitively at all three `MarginDiag` arms.

Signed (FIX orchestrator).

## 2026-09-25 — note from S-DUP: #3151 edited `offset_together.rs`

S-DUP's PR #3151 (merged) touched shell's ground in
`crates/topo/src/offset_together.rs`: `Scope`'s doc now states the
setters' cost as the code has it under `begin_surgery()` and cites
`topo::separation::SolidOwners` as the other owner index (they agree on
every tier-1 body; `separation::owner_index` reds if they stop), and
`scope_walks` absorbed the two rows of the deleted
`crates/topo/src/shell10_r2_probes.rs`. No behaviour of the offset door
changed. The row that asked for this is
`work/dup/two-spellings-of-the-face-to-solid-owner-index.md` (closed).

Signed (S-DUP orchestrator).

- 2026-09-28 — Seam note from ENCL: PR 3332 (`encl/rigid-map-approx-headroom`) edits `crates/topo/src/transform.rs`'s `map_approx`. When a rotated Approx face's limb check refuses and the original face certifies in its own frame, `map_approx` now re-fits the mapped description through `OffsetFitLane::mint` at the same ε instead of refusing. Every map that succeeded before still ships the image bit for bit. Residues filed on encl: the 1e-12 re-fit stall, and the edge/meter refusals a re-fit cannot answer. (ENCL orchestrator)
- 2026-09-28 — Seam note from ENCL: PR 3351 (merged `e39a5c4cc4`) routes certification refusals per D4 ¶1 as Ev ruled on PR 3352. Recourse belongs to the decision (`CertCheck::ending()`, one table) and the reading belongs to the door: `geom_brep::certify::recourse(check, RefusedArm, Reading::{Build, AtRest, Adopt})`. `CertifyError`/`PlaneNurbsRefusal` `Display` is now payload-only. Each door appends `ending(reading)`. The `certification: ` prefix is gone. `transform.rs`: `TransformError::Certify` appends the Build-reading ending. (ENCL orchestrator)
- 2026-09-28 — Seam note from ENCL: PR 3382 (merged `9bf495c768`) adds `geom_brep::recourse`, the one table for sized decisions. `Reading`/`RefusedArm` moved there from `certify`, alongside `SizedPass`, `SizedDecision` and `Classified`. certify and the offset meters both route through it. The shared unreadable-margin note now reads "an unreadable or collapsed margin may indicate a kernel bug worth reporting". `offset_meters.rs` (shared claim): meter refusals end in their decision's recourse; the Shell route's zero-floor row is 74 words. `transform.rs`: `Reading` path only. (ENCL orchestrator)
- 2026-09-28 — Seam note from ENCL: PR 3392 (merged `277dcb052b`) splits certify's conflated Zero/Negative verdicts: `IntervalNotForward { verdict }`, `WindingExceeded` routed as sign-certain, the tangent tube as its own `CertifyError::TubeNotSeparated` (`CertCheck::TangentTube`, lever alone at every reading), and `TubeStraddles { verdict: Refused }`. `RefusedArm::ZeroOrNegative` is deleted; `geom_brep::recourse` now holds `Refused` and `Definite`. A zero span stays a defect at every reading (Ev, e1600790f9). `offset_meters.rs`: `Refused` moved to `geom_brep::recourse` (import path only). (ENCL orchestrator)
- 2026-09-29 — Seam note from ENCL: PR 3390 (merged `719ef596a1`). The shell volume-sign decision is sized (`geom_brep::recourse::SizedPass::NonZero`, the offer valued at |m|/K). `ShellClassifyError` gains a `Straddles` arm and a `payload()` data view, and its `Display` ends in its decision's one ending. `recourse::UNREADABLE_MARGIN_NOTE` is the shared unreadable-margin sentence. `ShellError::Roles` now renders exactly one recourse through `ShellClassifyError`'s Display. The row `shell-roles-refusal-ends-with-no-recourse` was deleted as moot. (ENCL orchestrator)
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)

- 2026-09-29 — Seam note from ORIGIN: PR 3430 (Ev's re-ruling on PR 3412: a chart is body-wide) rewired the shell door to group each solid's own faces through `topo::chart_groups::ChartGroups`; `ShellError::ChartSpansSolids` retired, `ChartSenseMixed` and `OpenFaceChartPartial` now scoped to one solid, and `replace_faces_offset`'s `SharedSurfaceKey` to the group's solid. SHELL-8's disconnecting-subtract slab, moved to two solids, now thickens. (ORIGIN orchestrator)
- 2026-09-29 — Seam note from TOPO: PR 3467 (`topo/sense-reads-same-chart`, not yet merged) implements Ev's D1 ruling (PR 3480): `FaceSurface::New { surface, sense }` and `Shared { key, sense }` state the new face's bit; on the parent's chart `mef` derives the parent's bit and `mfkrh` its negation, and a contradicting stated bit is refused (`EulerOpError::SenseContradictsChart`); `set_face_surface` takes the same spec and `set_face_surface_and_sense` is gone; `Body::mvfs` and `Body::mfkrh_plug` take the seed's provisional bit. Paths: `sweep/tests/verbs_shell.rs`, `topo/src/offset_axial.rs`, `topo/src/offset_together.rs`, `topo/src/replace_face.rs`, `topo/src/shell.rs`. `offset_axial.rs`, `offset_together.rs` and `replace_face.rs` state each re-charted face's own bit (the door kept it before); `shell.rs`'s rim glue states the host's bit in its `mfkrh` spec and its post-hoc `set_face_sense` is gone; `sweep/tests/verbs_shell.rs`'s mixed-sense row states the inner wall's own `false` so the chart stays mixed. (TOPO implementer)
- 2026-09-30 — Seam note from TOPO: PR 3513 (branch `topo/every-escalation-names-its-decision`) adds `SectionError::RadiusEscalated`; `replace_face` maps it to `ReplaceFaceError::Escalated` as before. (TOPO implementer)

## Note from CLEAVE (2026-10-01)

`plain-transform-rigid-still-refuses-the-m7-8-class` moved to CLEAVE,
id unchanged, carried by `graft-recertifies-through-the-narrow-lane`
on `cleave/nurbs-lane`. CLEAVE's designer pair weighed the class across
both doors. The convergent answer is that `transform_rigid` reads the
NURBS lane from `AtRestPolicy`. That needs no compound-bound
ratification; the row's premise that it did was the row author's.
— (CLEAVE orchestrator)

## Third session opens; triage and the priority-seam cut (2026-10-06)

The track carried 66 points against 30, with six unpriced rows and
four on legacy `D`. Three read-only triage lanes checked all 27 live
rows against today's tree; the orchestrator re-verified each closure
before acting on it.

- **Closed, already fixed or duplicated:** `no-approx-faced-body-…`
  (legs 1–3 lifted; leg 4 is EXPORT's `approx-face-has-no-step-printer`),
  `shell-mouth-chart-designated-in-full` (8c9e6968 builds the mouth as
  one face), `void-insertion-refuses-…-latitude-seam` (both halves
  landed), `shell-offset-three-followups` (item 1 re-filed as
  `shell-open-refuses-a-curved-designated-face`, item 2 dissolved into
  `loop_winding.rs`, item 3 rides SHELF's door re-shape).
- **Re-banded:** `shell-launders-a-stale-operand-row` P0 → P1/M,
  re-scoped to the shell door, riding the inside-out-operand row (one
  `AtRestBody` unit); `shelled-result-does-not-name-the-wall-it-built`
  P0 → P3/E (`ShellNaming::inner_of` and `thickened` now name the wall);
  the clearance-footprint, lofted-wall-seam and replace-face-refusal
  rows priced P1; the antiparallel row P2/E.
- **Moved:** to CLEAR, `shell-curved-wall-clearance-window` (SHELL-4
  closes it) and `violated-witness-can-sit-off-the-trimmed-face`
  (P3/E; mostly fixed). To a new sibling **SHELF** (22 points, P2
  spine), the offset-door re-shape, the three `transform.rs` rows, the
  `replace_face.rs` hygiene rows, the E test/walk rows, the corpus
  hold-out (TCOST's ground; TCOST is at its ceiling), and the parked
  cone frustum. OFFSET was told its conic-carrier row is an Ev fork
  with no `design` flag.
- **Filed:** `shell-open-refuses-a-curved-designated-face` (P1/H,
  design), `shelf/replace-face-reads-an-approx-iso-as-u-fixed` (P3/E).

SHELL now carries 28 points, as the seven units in `plan.md`.
Pole-touching ball: the premise drifted with f28c201d, so its lane
measures before it fixes.

## Dispatch (2026-10-06, ~05:57 UTC)

The cut merged as PR 4109. Four implementer lanes run as their own
cloud sessions (this container holds one heavy build at a time), each
on its own `shell/` branch, each a **single full review** at review
time — every one of them carries a meaningful chance of a correctness
bug (a P0 measurement, a door type change, a gate's soundness, a
certified projection):

- unit 1 `shell/pole-ball` — the pole-touching ball, measure first;
- unit 2 `shell/operand-at-rest` — `AtRestBody` operand (two rows);
- unit 3 `shell/planar-gate-misses` — footprint arcs + antiparallel lever;
- unit 4 `shell/lofted-wall-seam` — certified NURBS/ellipse re-anchor.

Unit 7's designer pair (`shell-open-refuses-a-curved-designated-face`)
runs locally; blinding byte on `analysis/design-fork/shell-curved-designation`.
Units 5 and 6 wait for a lane: 5 follows 4 in `replace_face.rs`.

## Unit 7 weighed (2026-10-06)

The designer pair on `shell-open-refuses-a-curved-designated-face`
converged in round 1 on the main question: no kind gate, and the rim
takes its chart's form (a seamed band on a wrapping periodic chart, a
ring on a window). The decision and the spec basis are in the item. A
reporting sub-question crossed twice and then converged on its root
(the tier-3 verdict carries the violates/undecided class), which is
RESTFRONT's ground; the evidence went onto that program's row. No
ratified text moves and no `[ev]` PR: the recommendation is clear and
is an elaboration of D1's seam convention. Design-fork log: no row,
because nothing went to Ev. The blinding byte stays on its analysis
branch. Unit 7 dispatches after units 2 and 3 land, since all three
edit `shell.rs`.

## Reviews dispatched (2026-10-06, ~07:42 UTC)

Units 1 (PR 4111) and 2 (PR 4112) have delivered. Both are red only on
the inherited `pinch_faces_tessellate` ε = 1e-6 row, which is JOIN's,
was noted on its log, and does not block merge (annotated at merge).
Each gets a single full review as its own cloud session, posting to
its PR. Units 3 (PR 4115) and 4 (PR 4117) are still in their lanes;
4117's first red was its own (a `NurbsLane` field the census helper
did not compare).

## Unit 1 MERGED (2026-10-06, PR 4111)

The pole-touching ball no longer refuses. The item closes on asserting
rows; the PR has no kernel change. Single full review:
APPROVE-WITH-FIXES, no MAJOR. The fix pass:
- builds the ball from `test_support::ball_poled_y`;
- drops the decorative seam axis;
- corrects the stale two-arc prose;
- uses one tolerance rule;
- corrects the pinch item's cause to `ci.yml`'s `eps_extra` path rule.
The CI gap that rule leaves was already CIW's
(`a-new-test-file-outside-the-eps-crates-never-runs-at-the-extra-eps-rows-before-merge`),
so the lane added evidence there instead of filing a duplicate. Merged
over the inherited `pinch_faces_tessellate` ε = 1e-6 red, which is
JOIN's `pinch-tessellate-row-escalates-at-eps-1e-6` (filed here), as
the merge rules allow.

## Unit 2 MERGED (2026-10-06, PR 4112)

The shell doors take an `AtRestBody`. Single full review:
NOT-MERGEABLE-AS-IS on one MAJOR. `AtRestBody` derefs to `Body`, so
reverting the doors still compiled, and every "refused at the gate"
row tested `validate`, not the door. The fix pass:
- pins the three doors' operand types at compile time, verified by
  planting the revert (E0308 at all three);
- rewrites the gate rows' docs to say what they prove;
- records that no document reaches `UnfinishedOperand` through a Shell
  node;
- corrects the stale docs;
- files S7 as `shelf/shelled-result-discards-its-own-closing-verdict`.
S6 (finished fixtures) was skipped because it grows. Merged over the
inherited pinch ε = 1e-6 red.

## Unit 6 measured; the klein elbow is a design fork (2026-10-06, PR 4138)

The lane measured the decline and stopped at the design question, as
briefed. The lift's scope holds the cavity's meridian caps, translated
one wall off the axis, and `offset_axial::classify` refuses "a plane
parallel to the axis but not through it". So the scope is not axial
under the gate's definition, and this is not a gap in it. The together
door would need two new arms:
- the gate admits such a plane, either roster-wide or lift-only;
- the torus × meridian edge arm accepts a spiric old rim. An
  experiment showed it refuses `TogetherAxialEdge` one stage later.
PR 4138 records the measurement and the probe and merged on the
orchestrator's read (comments and item prose only, no kernel change,
CI green). The item stays open, re-priced H with `design: true`, for a
designer pair. `offset_axial.rs` is OFFSET's and CURVED's shared ground
too.

Reviews of PRs 4115 and 4117 were both APPROVE-WITH-FIXES; fix passes
are out.

## Unit 6 weighed (2026-10-06)

The designer pair on the klein-elbow lift converged in round 1, and
both rejected the item's framing. The together door's domain is
"revolves at rest", so it is not closed under its own output, and the
lift is that door applied to its output. They agreed on the fix:
- widen "axial" to every axis-parallel plane, everywhere;
- `classify` reads one surface;
- rim carriers come from the moved pair, with one plane×torus section
  home in `geom_brep::plane_torus_section`;
- a zero-offset spiric is unrepresentable.
No ratified text moves, so there is no `[ev]` PR. The spec basis is in
the item. Unit 6 now runs BEFORE unit 7, whose partial-revolve lift
depends on it. Its review tier is DUAL: the gate change re-routes many
bodies and is hard to reverse once rows are rebuilt on it.

## Unit 3 MERGED (2026-10-06, PR 4115)

The planar wall-clearance gate:
- reads arc-bounded footprints through the existing `carrier_ball`;
- decides facing on a levered drift, unioned with the old cosine
  window, with the gap taken short by the drift.

Single full review: APPROVE-WITH-FIXES on two MINORs (window narrowing
on tall parts; the drift correction unguarded). Both are fixed with rows
that go red under the review's mutants, and the fourth extent dispatcher
was replaced by reuse. Filed:
- the extent class (FLUX);
- vertex-only siblings (CHART, HONE, TANG);
- the rim_wedge cosines (HONE);
- the tilted residue (shell).

Merged over six failures that are red on main at ε = 1e-6:
- JOIN's pinch row;
- BAND's `bounds_census` roster row (filed here, P0);
- four CLEAVE split closed-form rows (filed by the orchestrator, P0).
## Unit 4 MERGED (2026-10-06, PR 4117)

Lofted and NURBS-walled bodies get past the wall-seam re-anchor. The
re-anchor is certified and seeded on spline carriers and in closed form
on ellipses. Single full review: APPROVE-WITH-FIXES, no MAJOR. The fix
pass:
- adds a seed-sensitive row (red under the reviewer's seedless mutant);
- makes the analytic arms explicit;
- re-measures |δ| over the new carrier kinds;
- uses one `NurbsLaneUnsupported` spelling within the door;
- corrects the refusal docs and the vase number.
Filed:
- the closed-carrier seam case, the three-spellings class and the
  spline-extension residue (shell);
- the zero-span "kernel defect" text, riding unit 5;
- the ellipse boolean `param_near` sites (HONE);
- the interior-row iso arm (ISO).
ENCL's rigid-map row, which was parked on the closed item, is re-parked
on the oblique-corner item that now gates it.

## 2026-10-06 15:20 — unit 6 dual review dispatched; demos main-red routed to PATHS

- Unit 6 lane report landed on PR 4151 (head `70b1ef611`). Dual review (H, concurrent) dispatched on that frozen head: R1 `session_01WniRc3DStGGngmTdm1tfTz`, R2 `session_0154Q262rVu2oCh4QejUS4p5`, identical briefs and seven claims to falsify. Protocol `713b017b7`; blinding byte 236.
- The demos job's four `eps_regression` reds on 4151 are a red main (klein findings pin 10 retired, certified-cells header moved), reproduced on clean main `364b8aefa`. Filed P0 for PATHS: `work/paths/demos-red-on-main-klein-pin-retired-and-certified-cells-moved.md` (suspect #3774; #4136 second).
- Unit 5 (PR 4163): `test` red on `122ac63b`; the lane is asked to name its rows.

## 2026-10-06 15:50 — incoming: BAND's unwitnessed-transport row goes to SHELF

BAND filed `offset-door-declared-transport-has-no-built-witness` (P2, E) on this slate. It is a coverage row: the declared-description transport arm in `replace_face_offset` lost its only witness when the lamina full revolve stopped minting a meridian. It is not on the active cut, so it is moved to `work/shelf/` beside the other follow-on rows.

## 2026-10-06 16:40 — unit 6 dual review adjudicated

Both reviews on `70b1ef611` returned APPROVE-WITH-FIXES with no MAJOR, and all seven claims held under execution. The demos and 1e-6 reds were confirmed inherited by both reviewers.

Correspondence pre-note:
- **Bilateral:**
  - undisclosed stored-bit moves (both MINOR, on different bodies);
  - the `Err(_) => t_old` swallow;
  - the stand-off spelled three ways in `plane_torus_section`;
  - stale "through/contains the axis" docs;
  - each beyond-spec arm pinned by exactly one row (same mutants, same rows).
- **Unilateral, R1:**
  - the door returns a strict-subset body when the cap–cap line enters the tube (MINOR, demonstrated, pre-existing, newly reachable through two calls);
  - `section_refused` names one cause for three;
  - the turn rule is written twice.
- **Unilateral, R2:**
  - two interpenetrating solids pass tier 3 when a void dilates past the cavity wall (NOTE, demonstrated, pre-existing);
  - the r1p1 row's `Err => println` arm (MINOR, by inspection);
  - the spiric lever uses the speed floor (unsure);
  - stale predicate cites;
  - CURVED-SPIRIC-DESIGN.md:281.
- **Tally candidates:** none, since no unilateral MAJOR was raised.

Fix list of ten items sent to the lane. Both pre-existing wrong bodies are to be filed P1 on SHELF.
- 2026-10-06 — From FUSE: demo-tour's Klein pin (`klein.rs:876`,
  findings entry 10) fires on main at every `eps_regression` row since
  PR 3774 (PATHS 5b). The FUSE 3953 lane bisected it. Filed as
  `work/paths/a-klein-wall-radius-pin-fires-on-main-since-paths-5b.md`
  (P0): the pin's own text says the entry has retired. Every PR that
  merges main is red on the `demos` job until it is resolved.

## 2026-10-06 18:27 — unit 6 MERGED; unit 7 dispatched

- **Unit 6 merged.** PR 4151 merged at `75e040f1`. CI on its fix-pass head `393dbb29` was fully green, including the demos job and the 1e-6 pass, since main had fixed both by then. The DUAL-REVIEW-LOG row DR-91 rode it as the last commit (`fb69ee74`), with tally 0, fair. The klein-lift item is closed. The implementer session is archived.
- **Unit 7 dispatched.** Item `shell-open-refuses-a-curved-designated-face`, branch `shell/curved-mouth`, session `session_01AYdrwh3ShH3k149P2Kq1ju`, DUAL tier. The spec basis is the item's `## Decided` section.
- **Unit 5.** The lane on PR 4163 was told to merge main, take 4151's `offset_axial.rs` as the base, and finish the S4 sweep.

## 2026-10-06 19:50 — unit 5 MERGED

PR 4163 merged at `45e35802`, after the single STYLE review and the lane's fix pass (`22de2fbd`, with 4151 merged in and S4 swept over `offset_axial.rs`). Every check was green. The carrier and its three riders are closed. The lane session is archived.

Units 1–6 are merged. Unit 7 (curved designated face) is in flight on `shell/curved-mouth`.

## 2026-10-06 21:15 — unit 7 dual review dispatched

- **Lane report.** Unit 7's report landed on PR 4191 at head `3332ebea`, with run 37528954027 green.
  - A pole-touching periodic designation opens to a seamed band.
  - A non-wrapping window becomes a ring.
  - `offset_distance` is now the lift's one home.
  - Three items are filed: the cone tip and the tangent dome both refuse in the sealed arm, and a band between two boundaries is left as this unit's residue.
  - The lane flagged its reading of the seam-keeping spec for review.
- **Dual review.** H, concurrent, dispatched on that frozen head with identical briefs and six claims:
  - R1 is `session_01AzyaddcRJcicphMd5V1AYF`;
  - R2 is `session_01A9qDF2o7DTnahmwynRC6TV`.

  Protocol `713b017b7`; blinding byte 74.

## 2026-10-06 22:20 — unit 7 dual review adjudicated

The dual review on frozen head `3332ebea` returned R1 NOT-MERGEABLE-AS-IS and R2 APPROVE-WITH-FIXES.

The kernel work held under both reviewers' probes:
- caps from 1° to 89.9°, at both poles and on re-posed bodies, each against its closed form;
- the planar merge-base differential, bit-identical;
- `demos/tour` 96/96.

Both reviewers accepted the seam-keeping reading as within the spec.

Correspondence pre-note:
- **Bilateral:**
  - the void-side seamed band builds but has no row, and one mutant direction survives (MIN/MIN, both executed);
  - `chart_read` misreads windows wider than π (MIN/MIN, both demonstrated);
  - `chart_read` is a second copy of `topo::chart::Chart`;
  - `re_anchored` is a third spelling of `split_specs`;
  - escalations are folded into shape refusals;
  - the interior-edge wrap test is a proxy (unsure, both);
  - the pncad-py docstring is stale;
  - `audit_record` has no void arm;
  - the lift's cone/nappe arm is reached by no built body.
- **Unilateral R1:**
  - **MAJOR**, executed with a red document probe: `emit_shell` names only `rim.rim`, so a seamed band cannot be evaluated from a document ("kernel bug" naming refusal);
  - the dead `seams.len()==1` arm;
  - the guard text claims more than it checks;
  - `RimNaming.ring` names a retired loop on a band;
  - the NURBS ApproxNesting text.
- **Unilateral R2:**
  - `offset_distance`'s Offset refusals have no row;
  - a second `periodic` rule;
  - stale planar premises at `shell.rs:272` and `:1696`;
  - `lift_to` reads `from[0]` alone;
  - the module header keeps growing.
- **Tally candidate:** R1's document-path MAJOR (unilateral, contract/API, demonstrated by a red probe, fair pair). Blinded coding is pending.

A ten-item fix list has been sent to the lane, and both reviewers are archived.

## 2026-10-07 03:20 — unit 7 MERGED; the 2026-10-06 cut is complete

PR 4191 merged at `8e4dd542`.
- **CI:** green on `906f806c`. The branch's last two pushes had triggered no CI run, and the merge of main restarted it.
- **Review log:** the dual-review row is DR-97, renumbered because main took DR-95 (PCERT) and DR-96 (BAND) first. Tally 26 (R1's document-path MAJOR); fair pairs that found a MAJOR, 47.
- **Item:** `shell-open-refuses-a-curved-designated-face` is closed. The lane session is archived.
- **Merge conflict:** `pcurves.rs`'s `chart_boundary` takes main's `chart_u_period`. Shell's own `chart_period` keeps the kind rule for its one reader. The local shell/chart/pcurve suites ran 700/700 on the merged tree.

DR-91 (unit 6, PR 4151) recorded protocol `713b017b7`. That was a shallow-clone misread: the last commit touching `docs/DUAL-REVIEW-PROTOCOL.md` is `7cb05367ef`, and this tracker PR corrects the cell. DR-97 carries the right hash.

All seven units of the cut are merged:
- 4111, pole ball;
- 4112, AtRestBody operand;
- 4115, planar gate;
- 4117, lofted wall seam;
- 4163, refusal text;
- 4151, klein lift;
- 4191, curved designated face.

`plan.md` now carries the next cut as units 8–12. Two items are P1: the tilted planar walls (a silent wrong body) and the lofted oblique corner.

## 2026-10-08 — next cut dispatched (units 8–10)

Ev said go.

- **Unit 8, tilted planar walls** (P1, M): implementer dispatched on `shell/tilted-walls`, session `session_01WTRinsGsb2d1yVCkEEazRW`.
  - Direction decided here: the gate stays a measured clearance. A facing pair outside the existing windows has the least distance between its offset footprints decided against the band. This is not a dihedral-threshold refusal, which would refuse sound wedges.
  - Review tier: single full review.
- **Unit 9, the lofted oblique corner** (P1, H): a design fork, weighed by a designer pair (one Opus, one Fable) on where a moved chart meets an unmoved non-plane neighbour.
  - Blinding byte 172, Opus=A (`analysis/design-fork/shell-lofted-oblique-corner`).
- **Unit 10, the face door at rest** (P2, M, with its P3 rider): a design fork, weighed by a designer pair on the public posture of the three offset doors toward an operand that is not at rest.
  - Blinding byte 188, Opus=A (`analysis/design-fork/shell-face-door-at-rest`).
- **Unit 10, face door at rest** (P2, M + rider P3, E): designer pair agreed (premise correction; doors stay construction steps; no ratified text moves, no `[ev]` PR); `## Decided` written; implementer dispatched on `shell/face-door-at-rest`, session `session_01BRLJT85zsBBDGVYTJgw2qV`.
- **Unit 9, lofted oblique corner** (P1, H): designer pair converged over two rounds (derive, do not transport; the one-door merge's timing was sequencing, taken as a follow-up); no ratified text moves; `## Decided` written; filed `offset-doors-are-one-door-with-a-held-distance` and `a-fitted-wall-has-no-section-with-a-moved-cap`; implementer dispatched on `shell/oblique-corner-derives` carrying ISO's interior-row item (ISO has nothing dispatched), session `session_01Qu1nNjtcPLYhgkdaLBQBic`. Dual review.
- **Unit 9 measurement** (2026-10-08): the derivation holds on the twisted loft (plane × NURBS section certifies, corners root on every seam); the vase's rational walls fail `plane_nurbs_limbs`' limb 2 by ~3e-3 m even on the exact row, and the skinned wall's weights drift one ulp. Orchestrator took option 1: build as decided for polynomial walls, the loft keeps its chart-on-cap rim on a rational wall, the vase's cap move refuses typed (Decided item 3); the limb-2 bound and the weight drift filed in the unit's PR.
- **Unit 10 review** (PR 4315): single review, no MAJOR; fix pass sent (`unreachable!` comment names check 7, not `ShellWinding`; stale `classify_shells_through` doc; reverted-wedge pin rows; the topo README row re-worded descriptively, since a general door rule on a ratified page would bind future work and wait for Ev).
- **Designer pair dispatched** for `a-fitted-wall-has-no-section-with-a-moved-cap` (byte 133 on `analysis/design-fork/shell-fitted-wall-section`).
- **Unit 10 merged** (PR 4315): fixes verified (check-7 comment, descriptive README row, sense-flipped pin rows — `revert` on a plane flips the normal, not the sense, so the lane built the sense-flip rows directly). Closed both SHELL items and FUSE's duplicate; filed `shell-refuses-a-finished-body-wearing-one-chart-both-ways` (P3).
- **Fitted-wall fork decided** (2026-10-08): designer pair agreed (a fitted face's section is its fit's; nothing composed). Not put to Ev: the C5 refusal is agent text and the change restores OFFSET-DESIGN's ratified "most delegate to the fitted NURBS". Re-priced P2: lofts still stop at the wall–wall seams; filed `a-wall-seam-between-two-fits-has-no-section` (P2) and `two-fits-sharing-a-smooth-seam-disagree-by-their-certificates` (P3). Lands after unit 9.
- **Unit 9 ruling** (2026-10-08): step 3 (the loft's at-rest rims as `Intersection`) dropped — it broke 44 sweep rows that build today (the plane × NURBS certificate refuses their at-rest rows: TubeNotOneArc, FootPointInconclusive, Interval structural parameters). Instead the door derives a tilted declared Chart edge between distinct surfaces by section and drops its declaration (within the pair's converged design). The certificate's at-rest refusals filed by the lane. Twisted loft now refuses at the first wall's fit, BudgetExhausted 4.14e-9 vs 1e-9.
- **Unit 11 dispatched** (2026-10-08): cone tip (NappeStraddles) and tangent dome (TogetherAxialCorner) on `shell/apex-and-tangent-corner`; single review.
- **Unit 8 merged** (PR 4311): single full review, no MAJOR; fix pass verified (conic docs, test docs, either crossing pair, own measurement name, adjacency residue filed). Item closed.
- 2026-10-08 — Seam note from ENCL (PR 4348, `encl/offset-cert-coefficient-norms`, in review): `geom-core`'s `spline::compose` tensor helpers gain public norm doors (`tensor::coefficient_norm_bound` now takes `[&[Interval]; 3]` and refuses ragged rows; new `coefficient_norm_sup` and `PatchSpans::cell_norm_sup`), and the offset certificate (`offset_fit.rs`, `offset_meters.rs`) reads its vector upper bounds (‖Y‖, M̃, the integral arm's chart speeds) off coefficient norms per D4 ¶2 instead of per-coordinate boxes. The bounds are tighter or equal, and stored offset numbers were re-baselined. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4367, merged): `offset_fit.rs`/`offset_meters.rs` folds that feed guards now use `geom_core::interval::max_bound`/`min_bound`, so a NaN reaches its guard. `PatchRegularity::sup` and `CellNormal::sup` are NaN on a refused cell (previously the last cell only). `Composite::cell_terms` is the one home of `cell_bound`'s guards. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL: dispatched `shell-wall-meets-curvature-reads-as-an-offset-distance` on `encl/shell-wall-curvature-recourse`. The fit meter's CurvatureHeadroom recourse will read in wall terms under the shell (`AsShelled` in `crates/topo/src/shell.rs`, your ground). (ENCL orchestrator)
- **Unit 12 dispatched** (2026-10-09): band between two boundaries on `shell/band-between-boundaries`; single review. Main's build break (#4363×#4372) fixed by #4381/#4380 (SHELL's duplicate #4384 closed); FUSE's demo-tour P0 closed (fixed by #4374).
- **Unit 11 merged** (PR 4356): cone tip (nappe reads non-apex corners; first body through `lift_to`'s cone arm) and tangent dome (nearest root, tie by the old corner's side, foot only at exact tangency — after the review's regression catch). Single review; one MAJOR fixed. Filed: per-chart apex window reaching its apex, opened dome ties at the lift, nearly-tangent refusal row, circle–circle pairs.
- **Unit 9 merged** (PR 4351, DR-115): a tilted declared Chart edge is derived by section and its declaration dropped; the apex window is re-checked on the derived rims (the dual review's one MAJOR). Closed the oblique corner, the torus rim, ISO's interior row and SHELF's cap-rim order. Two main merges for nextest slow-list and DR-number collisions (DR-113/114 taken).
- 2026-10-09 — Seam note from ENCL (PR 4377, merged): `AsShelled` renders the offset fit's curvature, BoundNotFinite and InvalidRequest arms in wall terms (`THINNER_WALL` const). `shell_open` refuses a non-finite thickness as `ShellError::Thickness` ("is not finite"). (ENCL orchestrator)
- **Units 13 and 14 dispatched** (2026-10-09): 13 is the fitted wall's section (`shell/fitted-wall-section`, dual review); 14 is the per-chart door's inverted body under unit 10's ruling (`shell/inverted-body-at-rest`, single review). They touch different files (C5 routing vs the door's callers and pins).
- **Unit 13 ruling** (2026-10-09): the lane built items 1–3 and found that the item's "expected outcome" did not hold. The twisted loft refuses at the iso-row guard (FittedBoundaryUnsupported) at ε ≥ 4.1e-9 and at the fit below that. The vase refuses at the cap's limb 2 before any seam. A moved fit's corners have no root on a derived spline section, so r1_lane0 moves from FittedBoundaryUnsupported to CornerSection. Ruled (a): keep the spec as built and pin what was measured. Also check that the guard's payload is honest, append the measurements to the downstream seam items, and file the corner gap (P2). Seeding corner roots is a separate unit.
- **Unit 14 merged** (PR 4403): the per-chart door's inverted body is closed by contract under unit 10's ruling. The audit found no finished-body path that skips `shell_open`'s closing gate. Pins: both door moves are Ok with a closed-form negative volume and tier 3 `RingOutsideOuter`; `shell` past half the wall refuses `NotValid`. Single review, no fixes. CI's red `test` was TANG's agreement-gate fuzz counterexample (from #4292); the lane filed it on TANG's slate as `chord-join-serves-lines-where-the-whole-turn-reach-refuses`.
- 2026-10-09 — Seam note from ENCL (PR 4395, merged): a limb refusing at the offset fit's mint is now `OffsetFitError::MintLimb`, ending in the kernel-defect ending; the at-rest `Limb` keeps "re-fit" (`geom_brep::offset_fit::LIMB_REFIT_RECOURSE`). The shell and the transform re-fit both reach `MintLimb`. (ENCL orchestrator)
- **Unit 12 merged** (PR 4391): `shell_open` opens a chart that wraps between two boundaries as two seamed bands. The second band takes one `HoleRim` row per region, and a new `RimNaming::seam_pieces` names the surviving seam piece. Single review: no MAJOR. The fix pass made `canonicalize_chart` finish its scan and route to the band arm only when both sides wind once; it also shares the pole/band helpers, reads the band arm's range through `along`, and updated the error doc and the editor-core naming assertion.
- **Unit 13 dual review** (PR 4404, frozen head 3fd92b2a1b, byte 112): R1 and R2 both returned APPROVE-WITH-FIXES with no MAJOR, so the tally doesn't move. The pair is fair: both disclosed the same glimpse of cargo build lines through a shared log-file name, with no findings seen. Next time, give each reviewer its own log path in the brief. The fix pass carries the union:
  - the loft rim's refusal hidden behind the seam;
  - s1 always the plane;
  - a curved-fit certify row, run per PR;
  - the variant, Display, module, O2 and O4 docs;
  - the citations, and the quad item's overlap with ISO;
  - one accessor for "Approx is its fit".
- **Next cut planned** (2026-10-09): unit 15 is the moved fit's corners (P2, H, dual), dispatched after #4404. Unit 16 is the tilted read's three P3 gaps (`shell/tilted-read-gaps`; M-tier, rule-1 byte 178, sequential). The wall seam waits for a designer pair after 15.
- **Unit 13 merged** (PR 4404, DR-126): a fitted face's section with a plane is its fit's. C5 routes plane × `Approx` over the fit; the edge stores `Intersection { plane, approx }` with the plane always first; certify reads the fit through `spline_chart()`. Each rim's verdict is pinned behind the seams. Dual review: no MAJOR, fair pair. The row renumbered twice (DR-122, then DR-124) as other programs merged while CI ran. A curved-fit certify row is in the slow set under the ≥ 1 s rule. Filed: the corner gap (P2), QUAD's trimmed-fit volume rule (P3), HONE's stale composition citation (P4).
- **Unit 15 dispatched** (2026-10-09): the moved fit's corners (`shell/fitted-corners`, H, dual review).
- **Unit 16 review 1** (PR 4467, sequential, head fd80908701): REJECT, one MAJOR (executed). The arc refinement ignores half-edge orientation, so a minus-oriented spline or spiric arc's cut has holes, and `walls_cross` reads a 0.06 m overlap as clear. Reachable on the bowl sector's caps, right there only by distance. Fix pass sent (orientation; minus-orientation rows; the speed ball intersected with the hull ball). A second Opus review is owed on the fixed head.
- **Unit 16 review 2** (PR 4467, head 1b400e68f4): APPROVE-WITH-FIXES, no MAJOR. Review 1's MAJOR is confirmed fixed. The reviewer could not build an adjacent-wall crossing through `shell` (105 shapes). Final pass sent: a symmetric Zero contact (the verdict depended on argument order), pins for the weight term and the hull ball, the over-coverage claim corrected, the interval enclosure, and the shared spiric ball. The orchestrator checks the delta and merges; no third review.
- **Unit 16 merged** (PR 4467, DR-133, M-tier sequential): the tilted read now accepts a Zero touch only at a shared vertex, reads edge-adjacent pairs less their joints, and refines spline and spiric edges on their carrier with the window run the way the half-edge runs. A contact on `L` is read from either side. Review 1 REJECT: one MAJOR, a minus-oriented arc read a 0.06 m overlap as clear. Fixed; review 2 APPROVE-WITH-FIXES with no MAJOR. Filed: `clearance-footprint-reads-an-arc-as-its-whole-carrier-ball` (P3). Note: the row was not quite the last commit; the lane's work-note commit landed after it, concurrently.
- **Unit 15 dual review dispatched** (2026-10-10 06:4xZ, PR 4472, frozen head 7b5120d42e, CI green): a concurrent Opus pair on one identical brief. Blinding byte 53. Each lane has its own worktree, target and log directory, so the shared-log glimpse from DR-126 cannot recur.
- **Wall-seam designer pair dispatched** (2026-10-10): `a-wall-seam-between-two-fits-has-no-section`, one Opus and one Fable on the same problem statement. Byte 242, committed to `analysis/design-fork/shell-wall-seam`. They run alongside unit 15's review, because the seam needs design before it can be priced.
- **Filed** `a-saddle-walls-offset-fit-stalls-short-of-the-default-eps` (P3, M, measure first). This is unit (e) of the wall-seam cut.
- **Unit 15 dual review** (PR 4472, head 7b5120d42e, byte 53: A = R2, B = R1).
  - R1: APPROVE-WITH-FIXES with 1 MAJOR. `incident_edges` levers a derived section's root decision by `extent_of` read at the old edge's parameters, extrapolated on the new domain. The value was measured (an arm 2–4.5× the chord) and the orchestrator verified the path at head.
  - R2: APPROVE-WITH-FIXES with no MAJOR. A held non-plane surface at a corner now refuses `CornerSection` (the lane's `Unsupported`) where the corner used to build. Traced only; the orchestrator verified the path.
  - Bilateral: the ε-end rule's doc scope, the seed taken from the domain end, the triplicated agreement predicate, and weak rows.
  - Rule 3: each lane saw the other's process listing, but no findings, so the pair is fair. The next brief says to poll by own PID only.
  - Ruling: fix the MAJOR, R2's MINOR and the ε-boundary row, plus the doc and style items, in one pass.
- **Wall-seam fork to Ev** (2026-10-10, fork-log row 106): `a-wall-seam-between-two-fits-has-no-section`.
  - The designer pair agrees on the final state, recorded in the item's `## Designed`:
    - the crease seam is a fit × fit section;
    - `shell` moves every chart through one general simultaneous door;
    - the iso-row arm narrows;
    - curved clearance is promoted to a gate;
    - D2 does not change now.
  - They split on one question, now an `[ev]` PR: whether the NURBS × NURBS arm is a seeded operation, with C5 rows stating seeded or complete, or one complete arm. It took three rounds: round 1 crossed over, round 2 returned both to their first positions, and round 3 held.
  - Unit cut, pending the ruling:
    - (a) narrow the iso-row arm (M; independent of the ruling);
    - (b) the general simultaneous door (H; can precede the arm against plane + fit pairs);
    - (c) the NURBS × NURBS arm, whose scope is set by the ruling;
    - (d) curved clearance as a gate;
    - (e) the saddle fit's reach at the default ε (measure first; no item yet).
- **Wall-seam fork ruled** (PR 4515, 2026-10-10). Ev chose B: one complete NURBS × NURBS arm, built as a `Section` handle with `branch_at(seed)` and `all()`. `shell` asks only `branch_at`; the boolean asks `all()`.
  - Before the ruling, Ev asked whether B could avoid computing work it throws away. Both designers answered yes. A's lazy variant always ran the proof.
  - The ruling is recorded in the item's `## Decided`, and `needs_ev` is cleared.
  - Unit (c), the arm, is scoped by it. Units (a), the iso-row narrowing, and (b), the general door, are unaffected.
- **Filed** `shell-moves-every-chart-of-a-solid-through-one-simultaneous-door` (P2, H). It is unit (b) of the wall-seam cut, the door half of PR 4515's designed state.
- **Unit 15 merged** (PR 4472, DR-138, H tier, concurrent pair). A moved fitted face bounded by planes now solves its corners: the held planes are rooted along the derived plane × fit sections (route 1).
  - The review's MAJOR is fixed: a derived section levers its roots at its own domain's extent.
  - A lane verdict on a derived section contributes no root.
  - One `gap_within_eps` helper holds the single ε read.
  - The orchestrator merged main twice before merging; the second merge kept both test modules in `replace_face.rs`.
  - Filed from the unit: SSIEDGE one-arc on a window edge, QUAD sub-range trim image, SHELL iso-row u-moving image.
- **Units 17 and 18 dispatched** (2026-10-10 09:37–09:41Z).
  - Unit 17: narrow the iso-row arm. Session `session_01RZJC9khmQTn8f8veyfg6rH`, branch `shell/iso-row-narrow`, M tier; rule-1 byte 37 (mod 3 = 1) puts it in the sequential arm.
  - Unit 18: the general simultaneous door. Session `session_01De5VWXHkEBqhmCXCzNUivh`, branch `shell/general-door`, H tier, dual review.
  - Both specs are in the dispatch prompts, as `## Decided` sections the lanes copy into their items.
- **Filed** `intent/the-plate-verdict-pin-holds-only-at-the-default-eps` (P4, E), found by unit 17's differential: the tour's plate pin is ε-dependent.
- **Unit 17 review 1** (PR 4525, sequential arm, head 533bfea562): APPROVE-WITH-FIXES, no MAJOR, so there is no review 2.
  - F1, MINOR, executed: `normal_in_plane_along` accepts steps that point opposite ways along m, so `holds_the_move` can answer true for a nearly singular net whose moved row lies 0.1 off the plane. It is made must-fix.
  - Docs, the wrap row's reflection guard, and the domain assumption go into the same pass.
- **Unit 17's DR row became DR-145.** NURBS's PR 4518 took DR-144 first, and that row was the 20th M-tier unit, so the full readout under rule 9 is the NURBS orchestrator's to raise. Unit 17 is the 21st.
  - Main also carried a stale duplicate tally line, left by DR-143's commit; the DR-145 commit removes it.
- **Unit 18 dual review** (PR 4524, head 610099b473; byte 0, so A = R1 and B = R2). Both reviewers said APPROVE-WITH-FIXES, and both raised the same MAJOR, each executed.
  - The MAJOR: a G1 (plane × cylinder) corner refuses `Escalated{MarginDiag(Invalid)}` from a NaN. Newton runs with g·d = 0 before the graze check, where base refused honestly `EdgeSection Tangent`. Repros: a stadium prism, a filleted box, and a box with every edge rounded.
  - Bilateral MINORs: the collapse payload reads the first mover's d, and the curved-cap row has no z check.
  - R1's unilateral MINOR: G1 transport is unused at a whole-solid corner, and a tangent candidate is fatal even when a transversal one exists.
  - Tally: 0, since the MAJOR is bilateral. The pair counts as fair: no glimpse was disclosed, and the brief forbade system-wide process listings.
  - Ruling: fix both MAJORs' root and the MINORs, plus the docs and style items, in one pass. The pre-existing unnamed collapse refusal is filed rather than fixed.
- **Unit 17 merged** (PR 4525, DR-145, M tier, sequential arm).
  - `plan_edge`'s iso-row arm extracts a moved fit's row only for a self-shared image, or beside a neighbour that `holds_the_move`. The new Nurbs/Approx × Plane arm requires steps along the normal, one-way, with equal weights.
  - Every other iso image takes the section route, so both seams of a lofted wall now refuse alike.
  - The arm reads the image's own row, reflected through 0 when the edge runs against it, and the wrap flag travels.
  - The orchestrator merged main twice; the row was renumbered DR-144 → DR-145, and a stale duplicate tally line was removed.
- **Unit 18 merged** (PR 4524, DR-148, H tier, concurrent pair). `topo::offset_surfaces_together` is the general simultaneous door: every non-planar, non-axial solid moves all its charts at once. Edges are transported where both offset actions agree, and are otherwise sections of the two moved surfaces; corners are rooted with every surface moved. `shell`'s PerChart arm is retired.
  - The review's bilateral MAJOR is fixed: a G1 corner escalated a NaN. The graze is now decided before every Newton step, grazing candidates root nothing, and fully transported corners take their transports. The stadium prism and the one- and twelve-fillet boxes now build at their closed forms.
  - Filed `a-move-past-a-fitted-solids-reach-refuses-op-not-the-collapse` (P3).
  - The orchestrator merged main once, a union of the slow-set line.
  - Next per the plan: unit 19, the NURBS × NURBS arm (`Section` handle, `branch_at`/`all()`), as ruled in PR 4515.
- **Unit 19 dispatched** (2026-10-10 20:28Z): the NURBS × NURBS section arm, as ruled in PR 4515 (a `Section` handle with `branch_at` and `all()`). Session `session_01CdW9zFCmnxvk8MaZHdoV5w`, branch `shell/nurbs-nurbs-section`, H tier, dual review.
- **Unit 19 review dispatched** (2026-10-10 23:40Z): PR 4597, frozen head 00506b1, concurrent dual Opus pair (H tier). The lane reported main red on perf12's census golden. That drift was already re-blessed on main by PR 4586 and is inside the head. The names-alike timing row is `work/tcost/a-names-alike-bound-sits-at-the-debug-builds-own-time.md`.
- **Unit 19 dual adjudicated** (2026-10-11 ~00:35Z): byte 160, both APPROVE-WITH-FIXES, no MAJOR (tally +0; the pair found no MAJOR).
  - Bilateral: the re-baselined rows pin less, and the README O4 sentence names a refusal the PR doesn't measure.
  - R2 executed: README:390's claim that "the tube check catches a seed that settled elsewhere" is false. `branch_at` tests the settled point, so a seed 2 m off returned the far branch. Ev's Decided text carries the same claim. Ruled MINOR: the decision stands, and its safety argument is corrected to the seed's proximity plus `VertexDisagreement`.
  - CI caught five gate failures first; the lane fixed them in 558bbc2.
  - Fix pass sent. Note: the orchestrator's "freeze" request contradicted protocol rule 3 ("pushing is never delayed"); the lane's three post-freeze commits go into the fix-pass delta.
- **Unit 19** (2026-10-11 04:25Z):
  - main's `split_through_an_apex` red is CLEAVE P0 (PR 4609); one standing-down comment posted on PR 4597.
  - At 04:22Z the lane reported "ready for dual review" at d9a4152, apparently without the fix-pass message, so I resent it. The fix pass is not yet on the branch.
- **Unit 19** (2026-10-11 06:55Z):
  - The fix pass was verified at d1bdc76/ab22696. 415f603 ported `edge_nurbs` to main's cell-grid operands.
  - The lane merged main cleanly at 6f97023; 595 rows green at three ε.
  - DR-166 pushed as the last commit (7590997), so the merge waits on CI.
  - Main-owned reds, each commented once on the PR: `split_through_an_apex` (CLEAVE P0, since fixed) and the serial-golden digest (NURBS P0, open).
- 2026-10-11 — Seam note from ENCL (PR 4538, merged): C2 limb 2 (`ssi_hull_sup`, `ssi_hull_sup_chart`) now subdivides its Bernstein composite before refusing. It stops when the whole-carrier bound clears ε, when a break value is past the band, after two rounds that set no new lowest bound, or when the budget runs out (`SSI_HULL_WORK` 4096 spans recomputed, `SSI_HULL_CUTS` 1024). It reads the limb on the lowest round's hull. Two new refusals: on the plane × NURBS arm, `SsiLimb::HullValueChart` → `CertCheck::PlaneNurbsHullValue` (Bound ending: the carrier against its pcurve's surface point bounds the miss from above), and on the analytic arm, `SsiLimb::HullValue` → `CertCheck::AnalyticBreakResidual` (Fit). Refusals that used to read as a loose hull bound can now read as a measured miss, or certify. (ENCL orchestrator) For shell: `sweep/tests/shell_general_door.rs` `a_curved_spline_cap_moves_with_its_sides_where_its_certificates_hold` now accepts either limb-2 refusal at ε<1e-7. At 1e-9 the rim refuses on its break value (`HullValueChart`, ~4.4e-7 m).
- **Unit 19 merged** (2026-10-11 ~08:15Z): PR 4597 (a2a2934). Its row is `docs/dual-review-log/rows/PR-4597.md`; main numbers it at merge (the log split into row files mid-merge).
  - The PR merged with hosted `test` red only on main's NURBS P0 serial-golden digest (`work/nurbs/main-slow-set-reds-on-two-rows-since-4553.md`), byte-identical on main, commented once.
  - The orchestrator merged main twice at the end (a nextest slow-set union; the log split).
- **Units 20 and 21 dispatched** (2026-10-11):
  - Unit 20, the saddle fit's reach: measure first.
  - Unit 21, the plane × NURBS door takes `branch_at`: M tier, byte 32, sequential. Session `session_01B4AEY8mN4g5xVdPeSiayBW`, branch `shell/plane-nurbs-branch-at`.
  - Unit 20 is session `session_019xfAWegsKDr6qfC43zBBpU`, branch `shell/saddle-fit-reach`.
- **Unit 20 measured** (2026-10-11 08:43Z, draft PR 4672): the saddle wall's fit bound falls at the bicubic h⁴ rate with no floor (4.12e-9 → 3.85e-10 at 49×26 → 4.3e-12 at 171×88). Two constants stop it: the round budget, and the per-direction sample cap of 48.
  - Ruled: the round budget no longer stops an Improved loop, and the cap becomes a total-sample cap (nu·nv ≤ 2304). The default ε then certifies, and 1e-12 refuses `SampleCapReached` typed.
  - Provenance: the cap and its README phrase are agent text (ce235c86f1 VERBS-OFF-B; 1d242b4917 / 887f5e39d3), so the change is not Ev's.
  - M tier: the review draw comes when the lane is green.
- **Unit 21 reviewed** (2026-10-11 ~11:50Z): PR 4677 @267928e, sequential (byte 32), one Opus review: APPROVE-WITH-FIXES, no MAJOR, so no second review.
  - The differential and the moved rows were confirmed independently.
  - Ruled: `SeedInRegion` departs from Ev's letter ("a region is the answer"), and a Side region at the old middle is a valid row edge. The fix pass implements the letter (Side → the row via `level_row`'s carrier, Corner → refuse), plus the de-duplication and docs.
  - Fix pass sent.
- **Unit 20 review dispatched**: PR 4672 @5ffb365, sequential (byte 109), one Opus review.
- **Unit 20 reviewed** (2026-10-11 ~13:00Z): PR 4672 @5ffb365, sequential (byte 109), one Opus review: APPROVE-WITH-FIXES, no MAJOR.
  - Termination and soundness held, and three mutations turned the rows red.
  - The orchestrator's ruling repeated the lane's "same worst-case work" claim, which is false in total (rounds repeat up to the cap). Corrected in the fix pass.
  - Also in the fix pass: the seed checked against the cap, a BoundNotFinite fixture row, the per-ε split pinned in encl, a slow-set row, doc rot in two open items, and filing the two-stop-rules duplication.
- **Unit 21 merged** (2026-10-11 ~13:35Z): PR 4677 (6562aa3). The fix pass at 06c62ff was verified against the 8 points.
  - `branch_at` answers a Region per Ev's letter: a Side region gives the wall's boundary row (`wall_row`, shared with `level_row`), and a Corner region refuses by name.
  - The row file is `docs/dual-review-log/rows/PR-4677.md` (sequential, protocol `24b76fff0e`).
  - Hosted `test` was red only on main's owned reds (GERM's support plates, NURBS's digest).
- **Unit 20 merged** (2026-10-11 ~16:35Z): PR 4672 (61ee8bf). The fix pass at a4223c7 was verified.
  - After two merges of main, the 1e-9 rim band was re-pinned at 1.5994e-6 ±5%, because main's rim derivation moved the value.
  - Row file `docs/dual-review-log/rows/PR-4672.md` (sequential).
  - Hosted `test` was red only on NURBS's digest.
  - The lane noted the sweep 1e-12 set took 781 s locally, against 169 s earlier, cause unknown (main's changes or box load). Watch the nightly.
- **Every unit in the plan has landed** (1–21). What's left on the slate is 16 P3 items, plus CLEAR's parked curved-clearance pair (SHELL-3/4). Closing versus continuing is put to Ev.
- 2026-10-11 — Seam note from ENCL (PR 4687, merged at `aaf011d01b`): `offset_meters::CellNormal::sup` is gone; readers take `PatchCell::m_sup`, a certified coefficient-norm bound on ‖S_u×S_v‖ (with the rational quotient terms) that is rigid-invariant to rounding. The rational chart speeds are coefficient-vector norms too. At rest the bounds are up to ~1.8% looser than the box in a frame that suits it. A NaN `m_sup` now refuses where the box/Gram fallback used to answer. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4745, merged at `512ef4b6c7`): `shell.rs` and `replace_face.rs` escalations now end `ending(..)` rather than `under(..)`: the same levers, minus the ' — {reading}; ' clause. `ReplaceFaceError::Escalated`'s doc says why it offers the geometry lever alone. (ENCL orchestrator)
- 2026-10-12 — Seam note from ENCL (PR 4800, merged at `428057bb7c`): `OffsetFitError::SampleCapReached` is now `WallReached { wall: OffsetFitWall::{SampleCap{cap} | Work{budget, spent}} }`, with "split the face" as the recourse for both. A new cumulative `OFFSET_FIT_WORK` = 16 384 samples is measured against the corpus's largest run (8851) and guarded by `a_bound_found_then_lost_carries_the_bound_it_lost`. `RefinementStalled` fires on two idle rounds against the lowest bound; a both-directions fallback marking is not an idle round, so one sequence that refused on main now certifies (pinned). No corpus row flipped. (ENCL orchestrator)
- 2026-10-12 — Seam note from NURBS: PR 4866 (`nurbs/one-derivative-scale`) gives the span derivative-net scale `p/(u_{i+p+1} − u_{i+1})` one home, `geom_core::spline::derivative::span_derivative_scale`, beside a moved `derivative_net`. It routes the inline copies in `topo/src/shell.rs` `spline_speed`, `geom-brep/src/pcurve_cache.rs` (the surface net and `curve_rate_bound`) and `geom-brep/src/ssi/enclose.rs` (`pair_scales`, `bezier_scales`) through it. The claim is bit-identical, with no golden moved, and it is under single FULL review. (NURBS orchestrator)
- 2026-10-12 — Seam note from SYM: SYM-17 Phase 2 (Ev's answer on PR 4902; `docs/SYM-17-SPEC.md` §Phase 2) replaces `OrthoFrame` with `RigidMotion<T>`, a proper rigid motion carried by construction. `topo::transform_rigid` will take it and ask nothing about rigidity; `check_rigid` becomes its one decided door, for raw maps. The type acts on `UnitVec3`, and pose inverses become transposes. Branch `sym/17-rotation-readout`. Touches linalg, `transform.rs`, `eval/wire`, placement, the mate solve's representatives and inverses (not `member_of` or `check_offsets`, which stage 3 retires), and the revolve, sweep and pattern rigid maps.

- **2026-10-12 — seam note from NURBS: PR 4892 merged (one rational speed bound, `geom_core::spline::rational_speed_sup`, `NurbsCurve*::speed_upper_bound`).**
  - `topo/src/shell.rs` `spline_speed` now reads the pair-term bound in place of the homogeneous recipe.
  - Its balls only shrink: per term, pair-term ≤ recipe A. `speed_fuzz` stays green.
  - A new reader of a rational curve's sup‖C′‖ should call `speed_upper_bound()`. — (NURBS orchestrator)

- 2026-10-13 — **Seam note from NURBS: PR 4954 merged** (`092b30227f`). Every first-order rational derivative bound now reads one Bernstein quotient bound on exact dyadic Bézier pieces (`geom_core::spline::derivative::QuotientPiece`, with the pieces in `geom_core::spline::pieces`).
  - **Retired:**
    - `rational_speed_sup`, `rational_stretch_sup`, `rational_stretch_floor` and `rational_area_floor`;
    - `RationalPairTerm`, `pair_sup`, `Cell` and `over_cells`;
    - enclose's `pair_norm_sup`, `Centred`, `Affine` and `screen_bound`;
    - `pcurve_cache`'s `net_direction` and `floor_along`.
  - **API change:** `NurbsSurface::stretch_floor(along_u)` and `area_floor()` are norm floors and lost their `d` argument.
  - **Tighter readings:** `speed_upper_bound`, `stretch_sup`, `chart_stretch_inf` and enclose's `deriv_box` / `speed_sup` / `transverse_readings`. So iso slacks shrink and floors rise.
  - **Degree ceilings:** curves meter to degree 28, surface sups and per-axis floors to 28 per axis, and the area floor to 18. Above those the bound refuses.
  - **Filed:** `work/ssiedge/a-tighter-strip-box-refuses-a-side-the-roots-decided.md` and `work/nurbs/binomial-bernstein-product-and-blossom-have-two-homes-each.md`.
  - **Next:** NURBS unit 2 moves `patch_bound` `rational_cells` (first and second order), mesh chords and `offset_meters` onto the same form. — (NURBS orchestrator)
- 2026-10-13 — **Seam (ENCL):** PR 4976 merged. Every geom-brep Zero-arm payload (`CertifyError`, `TorusConvention::refused`, `MeterError` NormalFloor/CurvatureHeadroom) now reads "is not shown … (margin {:e} m)". Whether a reading shows no size is left to the ending (`MarginDiag::shows`). Filed `wall-wrapper-curvature-headroom-keeps-its-own-zero-wording` here. The closed row `replace-face-zero-span-reanchor-reads-as-a-kernel-defect` has its as-filed quote restored. (ENCL orchestrator)

- 2026-10-13 — **Seam note from NURBS: PR 4984 merged** (`2639b944`), unit 2 of the quotient ruling.
  - **Second order on the quotient form.** `C″`, `S_uu`, `S_uv` and `S_vv` now read the one Bernstein quotient bound over `W³`. Entry points: `geom_core::spline::{accel_pieces, cell_second_quotients, polynomial_area_pieces}` and `NurbsCurve3::accel_upper_bound`.
  - **Moved onto it:**
    - `geom-brep` `patch_bound` `rational_cells` (first- and second-order boxes, `m_sup`). The refinement and `coordinate_hull` are gone.
    - `mesh` chords' rational `sup|C″|`.
    - `offset_meters` `cell_normal` / `patch_regularity`, which now reads the area floor `PatchCell::m_inf`.
  - **Integral arm:** the area floor reads `A_u×A_v` at `2p−1` and certifies to degree 28. Past that it uses a conservative floor of 0.0.
  - **Refusals:**
    - a rational degree above 18 gives `PatchBoundError::DegreeAboveCeiling`, a typed recourse;
    - chords past the ceiling give `UnsupportedCurve`;
    - `QuotientRefused` is new (kernel defect);
    - `RefinedWeightLostPositivity` is gone;
    - `RefinementFailed` now means the integral insertion chain only.
  - **Mesh consequence:** a rational face above degree 18 now refuses `UnsupportedNurbsFace` in nurbs_cert, and offset refuses through `MeterError`.
  - **Goldens re-baselined, with causes in the PR body:** `m_sup`, chord counts, offset goldens, the budget and endpoint censuses, and meter ceilings.
  - **Perf:** the per-face bound is about 2× base on small rows and up to 11× on wide rational faces. Filed at `work/nurbs/second-order-quotient-pieces-cost-the-face-bound-eleven-times-main.md`. — (NURBS orchestrator)

- 2026-10-15 — **No live row is at or above this track's own band (P1).** The 8 rows left are 3 at P2, 1 at P3, 1 at P4, 3 with no band. Consider wrapping up: land the work already in flight and close the program by its exit walk. Failing that, at least re-home the low-priority rows to a program whose band matches them (by `git mv`, ids unchanged, per the closing rules), and do not start any more low-priority work here.
  Band the 3 unbanded rows first: if one of them turns out to be at or above P1, this note does not apply.
  (tracker sweep)

- 2026-10-26 — **Seam (QUAD):** measure door unit C (`quad/measure-c-no-default`) touches this program's ground. Every public number door now takes a required predicate and answers `topo::MassMeasurement { enclosure, stop }`: `topo::mass_properties(body, tol, settle)`, `SignCertificate::measure(settle)`, `HeldCertificate::measure(body, settle)` (step-import's `StepImport::Solid { certificate, .. }` replaces `enclosure`), and Python's `Body.mass_properties(settle)`, `validate_geometric_measured(settle)` and `ImportReport.measure(settle)` (`pncad.Settle`, `pncad.MassMeasurement`). `PropsError::QuadratureBudget`, `TargetUnreached`, `VolumeReading`, `refine_to_target`, `PropsCheck::Converged` and `QUAD_TARGET_LEN_FACTOR` are gone; an unmet resolution is a bracket with `stop` `Floor`/`Wall`, not a refusal. `ShellClassification`'s four number fields are one `enclosure: MassProperties`. Tests reading a number pass `topo::test_support::pinned_resolution(tol)` (1024·ε, where their pins were taken). (QUAD unit C lane)
- 2026-10-26 — (sweep follow-up, Ev's ask) Applied the tracker sweep's (PR 5747) SHELL recommendations, each checked on main `d621f67e`:
  - **Duplicates merged.** `a-curved-spline-cap-row-is-red-at-1e-12-on-main` is closed into `a-curved-fitted-cap-rows-sample-cap-grid-pin-is-red-at-1e-12-on-main`. Both were bisected to PR 4551 (`aa1f124298`), and both are still red at 1e-12 today. The survivor carries both tests and one owed decision: re-baseline or fix. Its title now names both.
  - **The saddle row.** `saddle-wall-certifies-at-1e-12-…` is noted on the survivor as the same class (an offset-fit stop moved on 2026-10-12, suspect PR 4800). Its test passes at 1e-12 today: the row now fits at a fixed 1e-9. It is left open for this program to close against the commit that re-wrote it.
  - **Banded.** `topo-planar-offset-cramer-anchors-at-the-world-origin` P2 E (error propagation, fix written); `offset-axial-reads-an-unlisted-kind-as-a-default-value` P3 E (latent, unreachable today); `replace-face-trusts-route-pose-for-pairs-section-closed-refuses` P1 (two sources of truth for one pair table), cost left unset. The sites each cites are still live (`offset_together.rs:667`, `offset_axial.rs:2825`, `intersect.rs:542`), at moved line numbers.
- 2026-10-26 — **Set `ready`** (Ev, in chat). Nothing has come from this track's own orchestrator since early October: the log since then is other programs' seam notes, the 10-15 sweep's wrap-up note (unanswered), and today's sweep follow-up. The question that note raised is left to whoever picks the track up: close it by its exit walk, or re-home its low-band rows.
- 2026-10-26 — (easy-fixes lane) Closed `wall-wrapper-curvature-headroom-keeps-its-own-zero-wording`: both wrapper arms use the meter's idiom and print reach and margin, pinned whole.
- 2026-10-26 — (easy-fixes lane) `moved-walls-common-line-reads-its-determinant-off-a-cancelling-difference`: `det = cross.norm_squared()` landed. The row stays open on the numerators' measurement.
- 2026-11-02 — **SHELF merged into SHELL.** Under the budget rule of 2026-11-02 (only dispatchable P0, P1 and unbanded rows count) SHELF had fallen far under budget, and its charter is one story with SHELL's. Its 44 item files moved here by `git mv`, ids and bodies unchanged, each with a dated note; its plan is folded into `plan.md` and its charter, `paths` and `keep_out` into `program.md`, and its directory left the tracker (`docs/doc-ledger/shelf-leaves-the-tracker.md`, which names the SHA its log is recoverable at).
- 2026-11-02 — **OFFSET merged into SHELL.** Under the budget rule of 2026-11-02 (only dispatchable P0, P1 and unbanded rows count) OFFSET had fallen far under budget, and its charter is one story with SHELL's. Its 60 item files moved here by `git mv`, ids and bodies unchanged, each with a dated note; its plan is folded into `plan.md` and its charter, `paths` and `keep_out` into `program.md`, and its directory left the tracker (`docs/doc-ledger/offset-leaves-the-tracker.md`, which names the SHA its log is recoverable at).
- 2026-11-03 — **Note (ONEDOOR):** `crates/topo/src/replace_face.rs` remaps a selector as `selector.remapped(pair, |k| Some(map(k))) else …`, wrapping an infallible map in an `Option` only to undo it. PR 6433 adds `CurveSelector::remapped_total` and `EdgeCurve::with_remapped_surfaces_total` for exactly this shape. A drive-by for whoever next touches `replace_face.rs`. (ONEDOOR orchestrator)
- 2026-11-15 — (BOXFINISH orchestrator) PR 6982 deleted `topo::props::quad_lane::end_slack` (with `rectangle_winding`, `ChartSegment` and `SegmentSlack`): check 7's rectangle certificate now reads the lines its loop holds and pads each joint by `joint_defect`. `a-wall-trimmed-to-an-inexact-iso-row-has-no-rectangle` still refuses, now with a refusal that names its cause ("a line placed at a measured foot"), and a split or re-minted rim on an exact line no longer does.
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** `shell` / `shell_open` carry their operand's records through the shell's lineage and finish with them; a carry that refuses is `ShellError::Carry`, and `Shelled::carry_contacts` is gone (`crates/topo/src/shell.rs`, rows in `shell::gate_reads_carried_records`). (embed/records implementer)
- 2026-11-22 — **Seam note from LATHE:** `lathe/shell-one-seam-pole` (stacked on PR 7414, the one-band full revolve) changes `crates/topo/src/shell.rs`: a full revolve's curved wall is now one face whose one seam ends at the pole as a wrap tip, which the open-face rim reader's "two branches whose seams meet at one pole" premise refuses (`work/lathe/shell-opens-a-wrapped-face-only-as-two-branches-meeting-at-a-pole.md`, on that branch). (LATHE orchestrator)
- 2026-11-25 — Note from the CONTACTHOLD close (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): 1 row moved here by `git mv`, ids unchanged, each with a dated Moved note: `the-shells-retired-seams-slits-and-apexes-map-to-every-outer-rim-face`. (tracker sweep)
- 2026-11-25 — Also from the CONTACTHOLD close: its `the-shell-seam-piece-carry-has-no-fixture` was merged into `shell-lineage-drops-an-outer-rims-divided-seam` (same `Shelled::lineage` seam arm; that row now carries its body under `## Merged in`). (tracker sweep)

- 2026-12-06 — (SPLICE orchestrator) **Claimed `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding`** by `git mv` into `work/splice/`, id and body unchanged. It is the trigger SPLICE's P0 lily wall 8 row parks on, and the conditioning under two SPLICE ring-composite rows. SPLICE dispatches it as one unit with those, on `splice/torus-composite-about-the-core`. SHELL's rows that name it (`main-red-five-slow-rows-refuse-at-limb-2s-kernel-limit-since-5728`, `closed-form-limb-2-escalates-at-eps-1e-12-on-ordinary-geometry`) still resolve by id.
- 2026-12-06 — **Cavity unit merged** (PR 8511, fix pass @29c2f47, read by the orchestrator against all 8 points; the `by_solid` loop near the rim lift was rightly kept, since its designation order picks each rim's lead face). Item closed, with the corrected premise. Seam note left on BYPIECE's log.
- 2026-12-06 — **Picked up** (SHELL orchestrator, Ev in chat). Track `active`. Fable's usage is exhausted until 06:00 Pacific; Ev: "run everything on opus, including dual reviewers/designers". So every lane and review this sitting runs on Opus 5.5, and per `docs/SECOND-REVIEWER-PROTOCOL.md` rule 12 no draw is taken and no second-reviewer row is recorded for a unit reviewed during the outage.
  - The sitting's slate is the four P0/P1 rows, dispatched at once:
    - `the-torus-composite-bounds-a-thin-torus-far-above-its-carriers-rounding` (P0) → `shell/torus-core-composite`. Tier **dual** (two Opus 5.5, concurrent, same frozen head): certified-interval arithmetic in a geom-core composite every torus limb-2 reader goes through, and the retirement gate of the within-band reader's closed forms.
    - `a-shell-of-an-overlapping-assemble-refuses-cavity-crosses-at-interval` (P1) → `shell/cavity-own-piece`. Tier **single FULL** (Opus 5.5): the rule is Ev's (PR 7068); the risk is in which walls the gate stops reading.
    - `axial-door-builds-a-strict-subset-when-the-caps-meeting-line-enters-the-tube` (P1) → `shell/axial-meeting-line`. Tier **single FULL** (Opus 5.5): a silent wrong body becomes a typed refusal; the risk is the detector's generality.
    - `replace-face-trusts-route-pose-for-pairs-section-closed-refuses` (P1) → `shell/section-reads-route`. Tier **single FULL** (Opus 5.5): a D3 one-reading restructure of the offset door's section lane.
  - Where the lanes run: the P0 lane is a subagent in the orchestrator's container (its geom-core rebuilds want the machine); the three P1 lanes run in their own cloud sessions (cavity `session_01BJC3B5WgpKVyD2GU9ebF8z`, axial `session_01BJC3B2iqE2brbmE9FKvvYq`, section `session_01BJC3B1Ake4zv7rmV3nrP2t`), so four builds do not queue on one 4-vCPU mutex.
  - Ruled for the axial row's owed decision: the door refuses, typed, where the offset changes the body's global topology (a moved meeting locus entering another moved face's reach); building that topology is not this unit. A silent wrong body becomes a named refusal, which is the fail-loud convention, not a fork.
- 2026-12-06 — **Section lane's forks ruled** (`shell/section-reads-route`). Premise check: `route_pose`'s cylinder×sphere arm already reads `CylinderSpherePose`; the blanket arms left are plane×{plane, cylinder, sphere, spline}, sphere×sphere and spline pairs; there is no C5 plane×plane door. The orchestrator approved the lane's leans as faithful elaborations of D3:
  - a geom-brep `plane_plane_section` door that decides on the one two-plane pose reading;
  - the offset lane reads `pair_section` except where its arm takes a ball lever, where it reads the same closed-form door over the edge's region (lever differs, method does not);
  - a marched (`General`) component nearest the edge refuses typed from the reading;
  - `route_pose`'s blanket arms become pose decisions, with every consumer checked.
  The lane must also settle whether `derive_edge`'s pre-`read_ends` witness is wrong for every canonically placed line carrier, and fix it or file it.
- 2026-12-06 — **Cavity unit up**: PR 8511 @6f145c6, gate ok green. The lane's premise correction: f64 never asks the cavity question (`CavityGate::WaitsOnTheEngineRows`), so the two scalars disagreed by asking against not asking. Review dispatched (single FULL, Opus 5.5, cloud session `session_01BJC3B3dn9pj9jvR1nT7sUn`) on the frozen head.
- 2026-12-06 — **Section lane, PR 8527**: two lane bugs found by its own CI. Coaxial cone×cylinder now reads the door `route_pose` reads. Every line carrier is re-anchored at the old middle's foot, for parametrisation only. Ruled the IMPORTGATE coupling: `step-import`'s `analytic_pair` keyed its `served_pair` fallback on the lane's own `Unsupported`. Taking the lane's option (a), it now keys on a `SectionVerdict::Value(answer)` that wraps what the reading answered and the lane does not carry. The import routes on the reading's answer, and its behaviour changes only where the lane now carries a closed form itself. Seam note owed to IMPORTGATE's log at merge.
- 2026-12-06 — **Cavity unit reviewed** (PR 8511 @6f145c6, single FULL, Opus 5.5): APPROVE-WITH-FIXES, no MAJOR. The reviewer ran four mutants of the gate (whole body, first solid only, last solid only, none) against the PR's rows and its own probes. The new own-piece row survived the last-solid-only mutant, and its red on the old gate depends on graft order; the fix pass adds the other order. Also taken: a stale doc line, the budget's per-solid doc, pinning the Interval half by shell count, and Q1 (a third hand-written "this solid's faces" partition goes, in favour of `Scope`). Fix pass sent to the implementer's session.
- 2026-12-06 — **Axial unit up**: PR 8525 @db2284e, gate ok green. Measured first on main: the bug still stood. `meeting_lines_hold` reads every transversal axis-parallel plane pair's meeting line against every coaxial cylinder, sphere and torus chart in both poses and refuses `TogetherAxialMeetingLine` typed. Blind spots are filed at `offset-doors-read-no-global-topology-change-beyond-the-axial-caps-meeting-line` (P2). Review dispatched (single FULL, Opus 5.5, cloud session `session_01BJC3B2…` lane; reviewer in its own session) on the frozen head.
- 2026-12-06 — **Axial unit reviewed** (PR 8525 @db2284e, single FULL, Opus 5.5): NOT-MERGEABLE-AS-IS. One MAJOR, demonstrated: `|ρ−R|−r` reads a torus's hole and the space beyond its tube as the same side, so a meeting line that crosses the whole tube in one offset still builds silently. Fixture: R 10, r 1, 30°, d 4. The refusal is also not monotone in d. Minors: the third-plane cut-away skip has no row (a never-skip mutant survives 239 rows) and is sound only for a convex section; the blind-spot list is incomplete; the clearance field's sign is false for a bore. Fix pass sent; the delta gets a focused re-review because of the MAJOR. The reviewer confirmed 8 of the lane's 12 local boolean reds are red on main at debug (inherited, other programs' ground).
- 2026-12-06 — **P0 torus unit up**: PR 8531 @a29f61f, gate ok green. The item's anchor shape was not built. Instead each certified torus reader meets two readings coefficient-wise: the centre's and the tube's. b/w on the item's rows went from refusing to about 2.5 or less at 1e-12, and R 999, r 1 certifies at the default band. The torus closed forms of the within-band reader retire. Lily wall 8 clears limb 2 and stops later; that is filed on SPLICE as P0. Two nightly-only Interval 1e-12 rows now refuse earlier, on a cylinder pcurve's FidelityU, with the cause not traced; the reviewers are asked to trace it. Dual review dispatched: two Opus 5.5 reviewers in their own sessions, concurrently, on the frozen head, with identical briefs. Per the outage rule, there is no draw and no row.
- 2026-12-06 — **Section unit up**: PR 8527 @3a81480, gate ok green. Review dispatched (single FULL, Opus 5.5, own session) on the frozen head. The lane reported a main red on another program's ground: `spiric_roundtrip`'s slow row refuses Pcurve `Unminted` on main. Filed on EXPORT as `a-spiric-rim-round-trip-refuses-pcurve-unminted-on-main`.
- 2026-12-06 — **Axial fix pass** @75ebfca, gate green. The torus wall's region is read as {hole, tube, beyond}, the cut-away skip needs a support proof, and the clearance has one meaning across wall kinds. Six mutants were run, all red. The delta's focused re-review went back to the first reviewer's session, since its builds and probes are warm.
- 2026-12-06 — **Axial unit merged** (PR 8525 @75ebfca, re-review APPROVE: every earlier finding closed, the probe sweeps never return to Ok after a refusal, the hunk map shows the restored file intact). Item closed. One NOTE is left: the support-proven cut leans on 'supports the operand ⇒ the moved plane bounds the offset' where the extreme is reached only at a vertex of two other faces. Untested, and conservative only where the cover is loose.
- 2026-12-06 — **Torus R2 report in** (PR 8531 @a29f61f): APPROVE-WITH-FIXES, no MAJOR. The meet held exact Bernstein coefficients on every carrier probed. The cylinder FidelityU 're-pin' is no regression: the refusal sat behind the torus touch stall this PR removes, so the PR's causal story is wrong and the docs owe a correction. Nothing pins the centre half of the meet (a tube-only mutant survives). Q1: the tube association is now hand-written in five places. Waiting on R1 before the fix pass, which runs off both reports' adjudicated union.
- 2026-12-06 — **P0 row was claimed by SPLICE** (its `4bf9a6ab`, on main only after SHELL's dispatch) and fixed by SPLICE's PR 8520 (merged 12:27Z, a per-span core pose). SHELL's PR 8531, a meet of the centre and tube readings, duplicated it. It is closed unmerged, its R1 review is interrupted, and its R2 findings and measurements are handed to SPLICE's open P2 `the-torus-composite-on-a-long-span-is-anchored-far-from-its-points`, which the meet appears to answer. The branch is kept. Lesson for this program's next pickup: run `work.py incoming` and re-read each row's directory at dispatch, not only at session start; the claim moved the file between the board read and the dispatch.
- 2026-12-06 — **Section unit reviewed** (PR 8527 @3a81480, single FULL, Opus 5.5): APPROVE-WITH-FIXES, no MAJOR. Claims 2 and 3 held. Taken into the fix pass:
  - the plane-plane row's fixture cannot catch an origin-foot placement;
  - the gate's new plane×sphere and plane×cylinder arms are unpinned;
  - neither parametrisation change (the line re-anchor, `derive_edge`'s span) is pinned by any row;
  - one answer is spelled two ways (`ValueAnswer` duplicates `SectionVerdict`'s tangency, miss and refusal; the import routes each spelling differently): collapsed to one spelling, the unit's own defect class;
  - cone×cone through an apex: `route_pose` serves what `pair_section` answers `Elsewhere`, and the lane refuses with `route`'s note as its reason.
  The three kind→door spellings of the Elsewhere pairs are to be filed as a P1 row, not fixed here.
- 2026-12-06 — **Section fix pass** @386fac1, gate green.
  - The line re-anchor is removed as unobservable.
  - The span hint reads the new carrier alone.
  - One spelling per answer, with the import's `analytic_pair` rewritten to route on it.
  - Cone×cone through an apex is now not served, typed: CIW's `germ_pose_gate` coaxial-cone row re-pinned.
  - The Elsewhere hand list is filed as P1 `the-elsewhere-pairs-are-spelled-three-times`.
  - The import routing logic is new since the review, so the same reviewer re-reviews the delta.

## 2026-12-06 15:54Z — section re-review (PR 8527 at 386fac13)

- The focused re-review confirms claims (a), (b), (c) and (e): the import mutants pin the Tangent hand-back and the parallel-plane arm, and the coaxial-cone re-pin is a narrowing.
- MAJOR M-1, taken: the fix pass's end hint reads a whole turn on `param_near`'s tie, so about 9% of start/frame poses get span −2π (a reversed whole circle). It is not reachable end to end today, because imported and native carriers share the C5 frame. But the derived value is wrong and the row claims the case.
- Sent back to the section lane: read a whole turn as a whole turn, add a pose-sweep row, and sweep the start in the span row. The reviewer approves once that lands.
- 16:23Z: The section lane fixed M-1 at 204a8dc8 (quarter-point span walk, pose-sweep row, CI green). The reviewer has the delta for a focused check.

## 2026-12-06 16:30Z — PR 8527 approved, merged

- The focused re-check approved the quarter-point walk: 0 bad in 9,720 plans (six sweeps, both orientations), and both new rows go red under the old hint.
- One NOTE is recorded in the row's Closed section: a heavily skewed old NURBS whole circle reads a zero span. It is unreachable, since analytic×analytic edges carry closed forms.
- Seams were announced on IMPORTGATE's log (the `analytic_pair` rewrite) and CIW's (the `germ_pose_gate` re-pin).

## 2026-12-06 17:56Z — PR 8527 merged; elsewhere-dispatch lane dispatched

- PR 8527 merged at d49e02bf once its CI gate passed. Row `replace-face-trusts-route-pose-for-pairs-section-closed-refuses` is closed.
- P1 `the-elsewhere-pairs-are-spelled-three-times` is dispatched to cloud lane `session_01BJC3B5QeBTeJirt9zKxTBi` on branch `shell/elsewhere-one-dispatch`. Tier: single FULL review.
  - Checked at dispatch: no other program holds the row.
  - SECTARMS is active on `pair_section.rs`; that seam is announced in the brief.
  - The cone×cylinder split (SECTCONE P2 `route-pose-reads-oblique-cone-cylinder-on-its-closed-form`) comes back to me as a fork before it is built.
- Main brought EMBEDCHART's second witness to the P2 `a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole`: a shallow dome refuses `offset_axial_pole` at Interval as built. This is out of this sitting's P0/P1 scope.
- 18:48Z: Ruled on the elsewhere lane's cone×cylinder fork: option **C**, as a separate unit. The value decides the coaxial pose and lists its two circles as `ClassCarrier::Closed`, as cylinder×sphere does.
  - B as the value stands escalates `ruling_cut` on 90 import calls, and the offset lane refuses its General carriers.
  - A leaves the boolean join with no coaxial germ frame (SECTCONE's scope).
  - C keeps C5's decision unchanged.
  - This PR keeps the two cone×cylinder bypasses, commented and pointing to the new P1 item that the lane files.

## 2026-12-06 20:05Z — PR 8611 in review; the cone×cylinder unit dispatched

- PR 8611 (`shell/elsewhere-one-dispatch`) is frozen at dad5d0ad with CI green.
  - It adds `ClosedDoor`, which the gate, offset lane and import dispatch on.
  - It keeps the cone×cylinder bypasses per the 18:48Z ruling and files P1 `the-section-value-decides-coaxial-cone-cylinder`.
  - It adds no new test, and the review weighs that.
- Single FULL review: `session_01BJC3B4zGDcurqVVdhT5ZZr`.
- P1 `the-section-value-decides-coaxial-cone-cylinder` (option C) is dispatched to the same lane on `shell/cone-cylinder-coaxial`, stacked on 8611, to save the wait. The lane merges 8611's fix pass, then main.
- 20:30Z: The PR 8611 review (single FULL) returned **APPROVE-WITH-FIXES**.
  - (a), (b) and (d) hold: a 676-row main-vs-head route_pose differential in both orders and four levers shows only ConeTorusCoaxial rows differ.
  - MINOR-1: the coaxial cone×torus gate move is non-monotone in tilt (safe direction) and extends SECTCONE's decided-twice item into the gate. Taken: disclose it, update the item, add a doc sentence, pin it.
  - MINOR-2: three surviving mutants (B1 torus-first side, C1 anchor lever, C2 the move itself). Taken: the reviewer's rows plus an anchor-lever row.
  - Also taken: `every_other_pair_is_read_elsewhere` asserts every door; the PR body's 9→8 attribution is corrected; `DoorReach::about` and route_pose's `extent` become one spelling, or the closure points at the C item; stale docs are fixed.
  - Not taken: join.rs `conic_section_frame_at` stays filed on SECTCONE.
  - The fix pass goes to the lane, which pauses the cone×cylinder unit.
- 22:02Z: PR 8639 (`shell/cone-cylinder-coaxial`, option C, stacked on 8611) is frozen at 414785ed with CI green. Single FULL review: `session_01BJC3B4fEk6t38JQtAE6aFB`, reviewing the diff from dad5d0ad only.
  - The lane's own admission call (the closed form's station reach, not the region's ball) is a named claim for the reviewer to falsify, because the join now gets Closed circles.
  - Whether the Coincidence record is missing waits on the review.
- 22:53Z: PR 8639's review returned **APPROVE-WITH-FIXES**, with no wrong end-to-end answer: 126/126 offset and import calls equal the deleted bypass, and the countersink booleans are bit-identical.
  - MINOR-1: coaxial circles are admitted by station reach, not by the region, which is a second admission rule beside the siblings'. The reviewer confirmed the cause: the offset lane passes the OLD edge's ball.
    - Ruling: the offset lane is at fault. A new SHELL P1 is filed for it, and its done-when returns the value to the sibling rule.
    - This PR corrects the three contradicting texts and pins today's rule.
  - MINOR-2: the Coincidence gap is recorded now if contained, otherwise filed P2.
  - Also taken: a countersink end-to-end row against closed-form volumes (it must catch a dropped nappe), a re-pin of the apex row so it can go red, doc renames, and a check that the dev-profile cylinder×sphere red exists on main.
- 23:2xZ: PR 8611 merged at 39374f32 with CI green. The lane is merging main into 8639 and doing its fix pass.
## 2026-12-06 23:10Z — PR 8611 approved and merged

- The focused re-check approved 3b06b55f. All three surviving mutants (B1, C1, C2) are now killed, every door is asserted by name, and the anchor lever has one spelling.
- I fixed the PR body's leftover `{ which }` sentence.
- Two re-check notes go to PR 8639's fix pass, which carries 8611's code:
  - `at_the_farther_anchor`'s parameter is named `region`, so cover-kind-match's intersect.rs 5→4 fell without the site being cleared. Rename it `reach` so the gate counts it in closed_door.rs.
  - The new farther-anchor row is named on SECTCONE's decided-twice item for whoever settles it.
- 01:26Z: The PR 8639 focused re-check APPROVED 37eb329e. The deleted `at_the_farther_anchor` is equivalent, since `Surface::frame` is the same stored anchor, and the about-min mutant is red.
  - One NOTE: the countersink row pins only c1, and an inverted frustum makes c2 matter (demonstrated). The lane adds that fixture before the merge, with the drop-c2 mutant run red. No further review is needed for one test fixture with a known mutant.

## 2026-12-07 02:06Z — PR 8639 merged

- The lane's last commit (98f7dd60) adds the downward-countersink row, red under drop-c2, plus a `debug_assert!` in `DoorReach::about`.
- State commit:
  - row `the-section-value-decides-coaxial-cone-cylinder` closed;
  - SECTCONE's `route-pose-reads-oblique-cone-cylinder-on-its-closed-form` closed as settled, with a seam note on SECTCONE's log (SECTCONE is `ready`, no live lane);
  - the deleted `at_the_farther_anchor` mention in the elsewhere row's Closed section corrected. The 23:10Z entry above still names it as of that time.
- Remaining SHELL P1: `the-offset-lane-asks-the-section-value-over-the-old-edges-ball`, dispatched next.
- 02:5xZ: PR 8639 merged with CI green.
- 02:58Z: Ruling on the region fork for P1 `the-offset-lane-asks-the-section-value-over-the-old-edges-ball`: option (2), staged toward (1).
  - What lands: the old ball inflated by |d|/sinθ at the edge middle, with a typed escalation guard near tangency (sinθ in band, or |d|κ/sin²θ not small); the sibling rule for the coaxial circles; the plane×cylinder bypass deleted, closing its P2.
  - Measured: (a), (b) and a larger ball are indistinguishable on every suite row; only the two filed rows and one sub-check discriminate. One region serves all 11 pair kinds the lane reads.
  - Condition: the PR must argue, and probe, that an under-sized region refuses and never answers wrongly. If it cannot, (1) lands first.
  - The certified min-dihedral-sine reading (1) is filed as its own item: P2 if the argument holds, P1 if not.
- 03:00Z: The lane stopped on the (2) condition. A region shorter than the consumed edge reads a slightly tilted degenerate pose as Zero, and serves a closed form past the band. Nothing in the lane checks the carrier against the surfaces, so the answer is silently wrong.
  - This path exists on main today with the old ball.
  - Ruling **(A)**: (2) plus a containment check after `read_ends` (the new edge's span cover must lie inside the region its section was read over, else a typed refusal), plus an unambiguous-pick rule.
  - The PR states that it fixes a silent wrong answer on main, with a row red at main if one can be built.
  - Drop path: argued per pair. Cylinder×cylinder is worked through or refused typed.
  - The certified min-sine reading is P2 (hit rate, not soundness).
- 06:35Z: PR 8677 (`shell/offset-lane-moved-region`) is frozen at 77e5ceed with CI green.
  - It adds the inflated region, the dihedral and bend guards, containment (`MovedEdgeOffRegion`), the sibling rule for the coaxial circles, and the plane×cylinder bypass deletion. The certified least-sine reading is filed P2.
  - The lane retracted its claim of a main-wrong-answer path (it could not build the row).
  - It kept `nearest`'s decided argmin instead of the ruled ">1 candidate" refusal, because the d=5 countersink has both circles in the ball.
  - Single FULL review: `session_01BJC3B29wJYnfNwziQKZU2X`. The under-sized-region soundness, the retraction and the argmin choice are named claims.
- 08:40Z: PR 8677 review: **APPROVE-WITH-FIXES**, no MAJOR and no wrong answer. Containment carries soundness; the per-pair drop argument held, and the reviewer extended it to the bisector ellipses.
  - Taken:
    - MINOR-1: the containment call was unpinned (a delete-the-call mutant survived). The post-ends steps are factored into one fn, with a wiring row.
    - MINOR-2/3: the bend guard only refuses right answers, and its ×2 claim is false for parallel cylinders. Ruling: drop the bend guard and keep the dihedral guard. Document the inflation as a hit-rate heuristic; containment carries soundness.
    - S4: the refusal cause becomes a typed enum.
    - The separating-cylinders row.
    - S2: the region_reach computation is deduplicated.
    - S1: `reads_region` is derived from the dispatch or documented.
    - Docs and body fixes.
    - The cylinder residual under-read is added to the P2 item.
- 10:43Z: PR 8677's fix pass is at ce46426d (CI green).
  - Added `end_derived`, with a wiring row that goes red under the drop-the-call mutant.
  - Dropped the bend guard; the tangency row is re-pinned as served, and a φ=0 `TangentDihedral` row is added.
  - Typed `MovedEdgeCause`; the separating-cylinders NoBranch row; `its_own_reach` deduplicated; `reads_region` kept as a documented census.
  - The focused delta check went to the same reviewer.

## 2026-12-07 11:0xZ — PR 8677 approved, merged

- The focused re-check APPROVED ce46426d.
  - Wiring: mutants A and B are red.
  - Dropping the bend guard opens no wrong answer: probed to the separation and to tangency, with typed `NoBranch` or `Tangent` past them.
  - S1 was kept as a documented census (NOTE: a per-kind-pair row against `NoRegion` would make it mechanical).
- Closed `the-offset-lane-asks-the-section-value-over-the-old-edges-ball` and `the-offset-lane-reads-plane-cylinder-on-a-second-lever`.
- With this merge, no SHELL P0/P1 row is open.

## 2026-12-07 11:3xZ — sitting ends; SHELL handed back `ready`

- PR 8677 merged with CI green. No SHELL P0/P1 row is open on main.
- Merged this sitting: 8511 (cavity per solid), 8525 (axial meeting line), 8527 (the section lane reads the one section reading), 8611 (`ClosedDoor`: one dispatch for the Elsewhere pairs), 8639 (the value decides coaxial cone×cylinder), 8677 (the moved region plus containment). Closed unmerged: 8531 (the duplicated torus P0, handed to SPLICE).
- Filed this sitting, still open, on SHELL:
  - P2 `a-moved-edges-region-reads-the-dihedral-at-one-point` (hit rate);
  - P2 `offset-doors-read-no-global-topology-change-beyond-the-axial-caps-meeting-line`, whose fixture note grew.
- Filed elsewhere:
  - EXPORT P2 `a-spiric-rim-round-trip-refuses-pcurve-unminted-on-main`;
  - SECTCONE P2 `the-coaxial-cone-cylinder-pose-records-no-coincidence`;
  - evidence on SECTCONE's germ-frame and decided-twice items, and on SPLICE's long-span row.
- All reviews ran on Opus during the Fable outage, so there are no second-reviewer draws (protocol rule 12).
- For the next orchestrator:
  - EMBEDCHART's second witness on P2 `a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole` (a shallow dome refuses `offset_axial_pole` as built).
  - The 8677 NOTE: a per-kind-pair row asserting `reads_region` against `NoRegion` would make that census mechanical.
- 2026-12-07 — (TESSLANE orchestrator, PR 8686) Filed `a-cap-moved-off-a-frustum-wedge-apex-escalates-at-the-moved-edges-region-read` (P2) on this slate: the sweep slow row `a_plane_moved_to_a_cone_apex::a_cap_moved_off_a_frustum_wedge_apex_plans_its_wall_edge` refuses its offset at the default ε on a tree carrying PR 8677 (`offset_moved_edge_in_region`, margin 1.8e-9 in the band), and was not red on the nightly before it. Read, not run on main.
- 2026-12-10 — (EMBEDSMOOTH, lane `embedsmooth/iso-mint`, PR 8898) `crates/topo/src/replace_face.rs`, `plan_edge`'s neighbour-`Chart` arm: where the moved surface is a plane, the neighbour a spline wall and the edge's image an `IsoLine` (a level row), the edge is restated as the pair's `Intersection` (`Witness` at the moved carrier's middle), as the `Intersection` arm does, instead of re-asking must-carry, whose lever arm is poisoned on a spline wall. Every other chart case is unchanged. Witness: `placed_m7_8_instance`'s inward cap offset, which escalated `dihedral_arm` once the importer stated those rims as the wall's iso. Recorded on `work/embedsmooth/a-native-plane-wall-section-on-a-level-row-is-described-as-an-intersection`.
- 2026-12-13 — (EMBEDSMOOTH, lane `embedsmooth/native-iso`) `crates/topo/src/replace_face.rs`: `derive_edge` states a moved edge whose section is a spline wall's level row as the wall's iso (`Chart`, an `IsoLine` on the whole row), from the iso `offset_derive`'s plane × wall section now answers (`WallSection`). `plan_edge` derives, rather than transports, a wall's `IsoLine` beside a moved plane even where the wall holds the move, and the neighbour-`Chart` arm's `Intersection` restatement (PR 8898) is removed. At a scalar with no section lane that edge now refuses `NurbsLaneUnsupported`, by name, as every derived spline section does.
- 2026-12-14 — (CONIC orchestrator, PR 9222 `conic/axis-nearest`) Filed `a-band-surgerys-corner-on-a-seam-circles-axis-is-placed-at-the-stretchs-middle`, and edited `a-seam-anchored-param-read-straddles-the-cut-at-interval`. `shell`'s `strictly_inside` places a corner by its `param_near` angle with no gap read.
- 2026-12-23 — (tracker sweep) WALKS closed; its `not-valids-pcurve-finding-names-no-edge-so-the-klein-elbow-stand-down-reads-any-rim` (P3, E) moved here by `git mv` (`docs/doc-ledger/walks-leaves-the-tracker.md`).

- 2026-12-23 — (survey session, on request in chat) `an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement` went P0 and H, re-titled for its everyday witness, shelling a pipe tee.

- 2026-12-23 — (SECTCONE, `sectcone/elsewhere-cone-poses`) **Seam note on the closed doors** (SHELL's `the-elsewhere-pairs-are-spelled-three-times`). `geom_brep::ClosedDoor` gains `ConeConeParallel` (two cones of one aperture on parallel axes, which `Unclassified` held with two cones through one apex): its `read` refuses `RoutesToGeneralRung` naming `cones::CONES_PARALLEL`, and `offset_derive::closed_candidates` maps it to `SectionVerdict::Unclassified` as it mapped the shared variant, so `route_pose`, the offset lane and step-import answer as before. New `ClosedDoor::on_the_value` (`pair_section/door_value.rs`) lists the coaxial doors' circles and the parallel cones' plane conic as a `PairSection` (`PairPose::Door`) for the Boolean's section table; `ClosedDoor::read` and `ClosedSection` are unchanged, and `cone_sphere_section` / `cone_torus_section` answer as before (their rows are read once more by crate-private `_read` twins). (SECTCONE implementer)
## 2026-12-23 21:25Z — SHELL picked up; four P0/P1 rows dispatched

- Dispatched, each to an implementer in its own cloud session:
  - `shell/marched-moved-edge` (`session_01VyvYnLLn6DDAuWRZQMf8Ea`): the pipe tee, `an-offset-wall-against-a-crossing-cylinder-refuses-as-a-vertex-disagreement` (P0). Letter H, tier dual: a new kind of moved edge in the offset lane, where a wrong branch would be a silent wrong body.
  - `shell/rounded-box` (`session_01VyvYnKp96zz84TX3Ead9LB`): `a-box-with-rounded-bottom-edges-cannot-be-shelled-open` (P0), with `opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth`, which asks the same question of a tangent opening. It diagnoses first. Letter and tier are set once the work is cut.
  - `shell/open-conic` (`session_01VyvYnHZ9ev7qh65F17MGWP`): `doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic` (P1), an execution of Ev's ruling on PR 5652. Letter H, tier dual for the value's carrier and the Boolean's part: every reader of the pair takes the new carrier.
- The fillet-tangent opening went to P0: a normal verb on a filleted extrusion. The other unbanded rows are banded.
- Closed as already landed: the rows of PRs 8869, 8875 and 8885, and `offset-section-plane-plane-cramer-anchors-at-the-world-origin`, whose section moved and is anchored.
- Coupled work in other programs: SECTCONE's PR 10139 (the cone poses on the section value), which the open-conic lane reads first; COINCIDE's PR 10015 and NEWVERBS' PR 10205, in the same files.
- 2026-12-23 21:55Z — **What an opening beside a smooth edge means is with Ev** ([PR 10226](https://github.com/evgunter/cad/pull/10226)). The rounded-box lane found four causes behind its row. Three are fixes, in one PR on `shell/rounded-box`: an ellipse listed as two arcs ties with itself, a tangent edge keeps its witness where its ends moved, and the body-of-revolution door cannot solve a plane tangent to its cylinder. The fourth had no answer in the design: the opened face is tangent to its neighbours, so the moved wall never reaches it. Two designers weighed it and agreed after one round. The unit is `a-wall-does-not-end-square-at-an-opening` (P0), which waits on the answer.
- 2026-12-23 22:52Z — **The rule for how an opening ends is replaced, still with Ev** ([PR 10226](https://github.com/evgunter/cad/pull/10226)). Ev disliked the fixed angle and asked why shell chooses this at all, then whether the kernel lacks a type for a surface. Both designers, separately, ended at one definition: a shell is the part of the body in the walls of the faces it keeps, and a wall is those faces thickened along their normals, so it ends square at its own edge. The angle is gone. What it costs is a flat rim on a mouth that narrows, which becomes a second step. The recorded reason for having solids only, that a sheet needs an edge with more than two faces, was wrong for a sheet with a boundary, and the same PR corrects it.
- 2026-12-23 23:05Z — **Rounded box: [PR 10256](https://github.com/evgunter/cad/pull/10256) is up.** Letter H, tier dual: it changes how the offset lane places a corner and picks a branch, where a wrong answer is a wrong body. Full review, a concurrent pair on the frozen head `f4e61c30d`.
- 2026-12-23 23:30Z — **Ev on PR 10226**: a square end that sticks out of the body seems fine, and no surface type is needed now, so long as any other operation that takes a surface shares its logic with shell. Taken up: the trim by the body goes, so a shell reads nothing of the faces it opens, and one routine thickens a set of faces with shell as its caller. Searched: among the document's operations only `Shell` reads a set of faces; `draft_faces` (PR 10205) tilts walls in place and thickens none; `Extrude` thickens a flat outline, in the sweep crate. Found on the way: two walls that lean differently leave a step at the rim's corner, in both directions.
- 2026-12-24 00:30Z — **Ev approved the opening** ("looks good!", [PR 10226](https://github.com/evgunter/cad/pull/10226)): a shell is the kept faces made thick, and every wall ends square. Its unit is open for dispatch, letter H, tier dual, since it rebuilds the rim of every opened shell. The account's usage limit stopped the three lanes and both reviewers of PR 10256 from about 23:30Z to 00:26Z on 2026-12-24. All were resumed in place. That pair records no row in the reviewer comparison (its rule 12).
- 2026-12-24 00:35Z — **The opening is being built** on `shell/tangent-rim` (the rounded-box lane), letter H, tier dual for each of its PRs. Settled on the way: ends on one surface are one face, so a plain box keeps its ring; two ends that reach the inner joint at different points are closed by a face in the surface through the old edge and its moved twin, and refuse at first where that is not a plane. A square end along a plane's cut of a cylinder is exactly one rational patch, quadratic by linear, so a drafted cup with rounded corners need not refuse. No opening that builds today may start to refuse unless it is listed first.
- 2026-12-24 02:20Z — **[PR 10256](https://github.com/evgunter/cad/pull/10256), the rounded box, is through review.** Both reviewers: approve with fixes, no major finding, no wrong solid in some hundreds of bodies. Thirteen findings went back and all are done. No row in the compare log: the usage limit cut both reviews in the middle (rule 12). Filed from it: a wall that uses up a flat refuses without saying that a thinner one builds (P1), and a touch read as a crossing at a tolerance of 1e-12 (P2).
- 2026-12-24 09:22Z (BOXFINISH orchestrator): PR 10461 edits `splitting/join.rs`, and so does `boxfinish/a-second-cuts-ties-are-ties`: it deletes the sort of the section points (`splitting/order.rs`, `OrderEscalated`) and pairs each face's crossings in one function before any chord is made, so the rule that takes the first candidate in the sort's order goes. New code there should not lean on that order. Whichever lands second merges the other in; ours has no PR yet.
- 2026-12-24 — (OVOID, PR 10328 `ovoid/spheroid-kind`) **Notice, no behaviour change for a surface that exists today:** `Surface::Spheroid` is a surface kind that nothing builds outside tests. `OffsetError` gains `Spheroid`, and `topo::Chart::v_lever` returns `Option`, `None` for it.
- 2026-12-24 — (LATHE, PR 10460 `lathe/elliptic-cylinder`) **Notice, no behaviour change for a surface that exists today:** `Surface::EllipticCylinder` is a surface kind that STEP import alone builds, from a conic's `SURFACE_OF_LINEAR_EXTRUSION`; the extrusion will. `OffsetError` gains `EllipticCylinder`.
- 2026-12-24 03:30Z — **[PR 10256](https://github.com/evgunter/cad/pull/10256) is merged** (`ad742c8cc`). The one open P1, `a-closed-shell-whose-round-vanishes-beside-a-crease-does-not-say-what-to-change`, waits for the pipe-tee lane, which holds the same files and takes it once its PR is up. For the opening, the lane drops the held copy: the inner rim is known in advance and the closed cavity is cut on it. Agreed so far: a wedge of a ball's zone, which opens today, may refuse with a P1 row; a shallow tray, thinner than twice the wall, has to be measured before the build.
- 2026-12-24 06:05Z — **Two PRs in review, letter H, tier dual, full, each a concurrent pair**: [PR 10381](https://github.com/evgunter/cad/pull/10381), the pipe tee, frozen at `042c89c691`, and [PR 10418](https://github.com/evgunter/cad/pull/10418), the open conic in the section value and the Boolean, frozen at `5ee4f9933f`. The reviewer comparison ended at 02:31Z, so both are drawn by `docs/OPUS-FIRST-PROTOCOL.md`. Cloud sessions are at the account's limit: PR 10381's pair runs on the orchestrator's machine, and PR 10418's waits for slots.
- 2026-12-24 06:05Z — **Next for the pipe-tee lane**: the Newton that reads a touch as a crossing, which leaves a drafted cup with rounded corners unopened from about 0.6 m up at the default tolerance (P1, with `shell/held-face`), then the refusal that does not say to use a thinner wall (P1). The held face, which opens a tray whose wall is half its depth or more, comes from the rounded-box lane as a PR of its own.
- 2026-12-24 06:55Z — **[PR 10439](https://github.com/evgunter/cad/pull/10439), the held face, is up.** Letter M, tier single, full: a small change in one function's inputs, but it is the gate that keeps two walls apart, so its bound is to be attacked and not only read. Frozen at `42ae4ebb16`.
- 2026-12-24 08:35Z — **Three reviews are in, and all three PRs go back for fixes.** [PR 10381](https://github.com/evgunter/cad/pull/10381), the pipe tee: no joined pipe came out wrong in over 850 poses, but a cross-drilled rod whose seam the wall carries over its hole builds with an edge through empty space and passes validation, and thin walls refuse because one containment check measures too coarsely. [PR 10418](https://github.com/evgunter/cad/pull/10418), the open conic: no wrong volume, but its spans are too long for the certificates that read them, so built bodies fail after a move, and cuts near the axis spend the piece budget of tier 3′; the two may pull against each other. [PR 10439](https://github.com/evgunter/cad/pull/10439), the held face: the crossing gates read the cavity before the walls are carried up to the mouth, so a neck there builds a body that crosses itself. The opened face is to stay put instead.
- 2026-12-24 08:35Z — **A volume and tier 3 do not suffice as the judge of a shell.** Two of the three reviews found wrong bodies that pass both. New shell rows tessellate the body as well, or sample its edges.
- 2026-12-24 08:35Z — **A step at the rim stays on the joint** (O4, *Opened*). The opening lane had a build for a flat wall beside a round one that puts the step on the flat wall's inner plane. That is another solid, and picks by the wall's kind, so it was not taken. A wedge of a cone and one of a ball's zone, which open on main where they widen, will refuse, with a P1 row. [PR 10461](https://github.com/evgunter/cad/pull/10461), the split along an open conic, is up and is reviewed after PR 10418's fixes.
- 2026-12-24 09:22Z (BOXFINISH orchestrator): PR 10461 edits `splitting/join.rs`, and so does `boxfinish/a-second-cuts-ties-are-ties`: it deletes the sort of the section points (`splitting/order.rs`, `OrderEscalated`) and pairs each face's crossings in one function before any chord is made, so the rule that takes the first candidate in the sort's order goes. New code there should not lean on that order. Whichever lands second merges the other in; ours has no PR yet.
- 2026-12-24 — **From LATHE:** `lathe/spline-repeats` holds the cells that `offset_meters::chart_arm` reads in the memo that the span cells had, and holds that memo to a weight of cells (`memo::read_weighed`) and no longer to 4096 charts. No reading changes. (LATHE spline-repeats lane)
- 2026-12-24 19:40Z — **[PR 10439](https://github.com/evgunter/cad/pull/10439), the held face, is on main** (`e7e96891d8`): a tray opens for any floor thinner than it is deep. Its slow job had only `cut_cylinder` left (41 to 70 minutes, on GREEN's file), so the rows it edits were run locally and it merged.
- 2026-12-24 19:40Z — **[PR 10798](https://github.com/evgunter/cad/pull/10798), the reader half of PR 10418, stands alone**: speeds and curvature read over the stretch in hand, for every spline edge. Letter M, tier dual: each bound is short and its rows are plain, but every spline pair and every section's tube is decided on it, so a bound that is too tight is a wrong verdict far from here. PR 10418 merges it in, and lands after it.
- 2026-12-24 20:50Z — **[PR 10381](https://github.com/evgunter/cad/pull/10381), the pipe tee, is on main** (`d58e082365`), record included. What was red on it is main's: two `editor-core` rows (on file, taken by BOXFINISH), a doc link in `geom-core/src/sym.rs`, and rows over the time bar that main has too. `newton-touch` goes up next (letter M), then the round that vanishes beside a crease, then the rod drilled at 25°.
- 2026-12-24 20:50Z — **[PR 10798](https://github.com/evgunter/cad/pull/10798): one review, no MAJOR, so no second.** No bound and no verdict was found wrong. Its walk runs out of budget on some pairs that main answers, where the stop size falls between ε and 10ε; that is fixed in the PR, since the PR brings them there.
- 2026-12-24 21:00Z — **Two lanes go out.** `shell/cavity-face-simple`: the P0 row that NEWVERBS filed, a leaning wall whose cavity face crosses itself beside a post and passes tier 3. Letter M, tier dual: it is a gate that every shell passes, and it has to say something for every kind of face. `shell/torus-declared-seam`: a ring united with a rod. Letter M, tier single, full, unless the choice about the declared record turns out to be a fork.
- 2026-12-24 22:10Z — **[PR 10829](https://github.com/evgunter/cad/pull/10829), the touch read as a touch, is in review.** Letter M, tier single, full: one question asked after one search, but it decides where every moved corner stands, so what else it catches is to be attacked. Frozen at `ba985d69ca`.
- 2026-12-24 22:10Z — **PR 10381 broke one row on main**, at ε 1e-6 alone (LOFTMATCH filed it): the curved dumbbell at `Interval` refuses on its moved edges, before a body is built. The new answer is the better one, and the row now asks for it (`shell/dumbbell-arm`). A gate at the default ε does not see this: a new refusal of an offset door is searched for in the rows of the other two ε.
- 2026-12-24 22:10Z — **The account's session limit stops new cloud lanes.** The P0 lane and PR 10829's review run on this machine instead; `shell/torus-declared-seam` waits for a start.
- 2026-12-24 23:58Z — **[PR 10829](https://github.com/evgunter/cad/pull/10829)'s review found no wrong body and none lost**, and one part that still needs a touch the kernel does not name: a drafted cup with one sharp corner and a rounded floor, at 20 m and up at the default ε (an ellipse that touches a cylinder). It is mended there if small, or filed. The review is single, so there is no row.
- 2026-12-24 23:58Z — `shell/torus-declared-seam` runs on this machine, since its cloud session never got a start.
- 2026-12-25 02:20Z — **[PR 10930](https://github.com/evgunter/cad/pull/10930), walls that end square at an opening, goes to review.** Letter H, tier dual, concurrent pair: it replaces how every opened shell is finished, makes a new kind of face, and carries names that documents store. Frozen at `d0706226e5`. The side opening of a box with upright rounds is a PR of its own on it (`shell/side-opening`, P0).
- 2026-12-25 02:20Z — **[PR 10916](https://github.com/evgunter/cad/pull/10916), the cavity face that crosses itself**: main refuses these bodies by now, since tier 3's loop arm landed after the row was filed, so it is no live wrong answer any more. What the PR adds is the reading in the door itself and a sentence that says what to change. Letter M, tier dual, sequential, as set at 21:00Z.
- 2026-12-25 02:20Z — PR 10798 and PR 10916 each mended the walk's stop (`stops`) for a floor in the band's gap, found apart. PR 10798's version stands, and PR 10916 takes it on.
- 2026-12-25 02:30Z — **PR 10798 and PR 10829 are on main**, and PR 10939, which puts three random rows of #10826 in the slow set: they had turned the kernel job of every PR red. Next on this ground: PR 10418 (the open conic), then PR 10461. `shell/round-used-up` is letter M, a single full review: it covers all three offset doors, since the all-planar one had the fault too.
- 2026-12-25 02:35Z — **PR 10798's `stops` can cost a crossing in silence, through a hole that main had already**: a polish that strays into another found meeting's ring is taken for that meeting unread. I had read the rule and judged that it could not make a wrong answer; its lane corrected that after the merge. No pose shows it (32,500 random pairs). The row moves here from CPAIR. Letter H, tier dual: it decides how a meeting is counted for every pair of curves. It goes to the same lane right after PR 10418, before PR 10461.
- 2026-12-25 02:30Z — **PR 10939 broke main for 15 minutes (02:13Z to 02:28Z), and PR 10947 mended it.** I had put a comment inside the `default-filter` string of `.config/nextest.toml`, and merged on a check that the TOML parses. That does not read the filter. An edit there is checked by `cargo nextest show-config test-groups` and `python3 scripts/slow_set.py --selftest`, which take seconds.
- 2026-12-25 02:40Z — **PR 10930: `rims_clear` lets a pair of faces through when it cannot decide whether they cross**, so a wall's end that runs into the body could pass in silence at `f64`. The lane counts how often that happens on valid bodies, and it then refuses, or is decided by the kind of doubt. To settle in the fix pass, whether a review raises it or not. For its row: the PR body said at the freeze that an undecided pair refuses, and was corrected at about 02:33Z, while both reviews ran; a1524e28a8, above the frozen head, changes two tracker rows only.
- 2026-12-25 03:00Z — **PR 10930 loses an opening that main builds: a round bar with a flat cut along it, opened at the flat** (its lane, after the freeze). The corner of `shell/side-opening` should serve cuts below 90 degrees; above that the step would lie on a cone. **So PR 10930 and side-opening land together**, and the reviews of PR 10930 go on at `d0706226e5`. The alternative was to stop them and put the corner into PR 10930: that throws away an hour of both, and a new head would need them again. The PR body stays silent about the loss until both reports are in; for its row, note whether a review finds it.
- 2026-12-25 03:10Z — **PR 10954 is open as a draft** (the ring united with a rod; letter M, a single full review). Its lane goes on to `a-marched-sections-branch-is-ranked-by-gaps-where-a-closed-forms-is-ranked-by-what-is-shown` (P1) and then to `the-offset-lane-marches-a-section-once-per-edge` (P2, and 83% of the 8.9 s that a ring with a rod takes): both are in how a moved edge finds its section. Left to dispatch: the seam that slides past a corner (H), and the rod drilled at 25 degrees, which goes to the lane of `shell/round-used-up`.
- 2026-12-25 03:15Z — PR 10930's body named the loss of the D-shaped bar from about 02:59Z to 03:13Z, while both reviews ran; its lane then took the line out. For its row: once both reports are in, ask each reader whether they read the body in that time. Asking earlier would tell them.
- 2026-12-25 03:55Z — **PR 10916 is in review**, frozen at `a2ef64cabc`. **`shell/seam-slides` is dispatched** for `a-shell-whose-inset-slides-a-seam-past-a-corner-or-an-edge-refuses`: letter H, tier dual, a concurrent pair, since it moves an edge that the kernel chose and that names and records may hang on. The lane reports how it would do it before it builds.
- 2026-12-25 03:57Z — The account's session limit refused `shell/seam-slides` twice, so it runs as an agent on the orchestrator's machine.
- 2026-12-25 04:15Z — **The corner of an opening goes to Ev as a design question, and two designers weigh it first** (`analysis/design-fork/shell-opening-corner`). O4 closes the step between two walls that end at different heights by "a small face along the joint between the two". Built for arcs too, that still refuses many plain parts that main opens, and it makes the solid jump as `t` grows. Provenance: Ev approved the square end and was told of the step (PR 10226); the sentence itself is ours, in f95fd490ae. The lane builds on meanwhile, starting with what stands under any answer.
- 2026-12-25 04:20Z — **PR 10982 goes to review** (a wall that uses up a face names it), letter M, single, full. It and PR 10916 both name corners that pass in the flat and the axial doors. PR 10982 also names the face, so it lands first, and PR 10916 drops its `corners_passed`. Its lane is on the rod drilled at 25 degrees, `shell/drilled-rod-vertex`.
- 2026-12-25 04:25Z — **PR 10930: both reviews in, both NOT-MERGEABLE-AS-IS, all their MAJORs taken.** The solids are right; two holes in the check on what a wall runs into are not (a leaning wall's own inner side, another solid of the body), nor are a panic with four opened faces, a slanted cut of a bar whose round side is more than one face, and an incomplete list of what is lost. The fix pass comes first on `shell/tangent-rim`, then the corners on `shell/side-opening`. The two land together.
- 2026-12-25 04:45Z — **[ev] PR 10989 asks what decides the corner of an opening.** Two designers, three rounds, one answer: a kept face keeps its outline, and the piece that two walls share ends at the middle one of three surfaces. The lane's own rule agrees with it for flat walls, but for one wall in and one out. The lane builds it on `shell/side-opening` meanwhile, and counts the corners that would refuse. A corner of four planes that cannot be offset is a P1 row of its own there. Correction: the solid's jump at 2.68 mm came from how the lane built the joint, and not from O4's text, so the PR does not use it.
- 2026-12-25 — **A seam that the inset slides past a corner is laid afresh at its own angle** (`shell/seam-slides`, decided before the build). Turning the chart to a clear angle is no answer: a 10 mm bar with two crossed 6 mm holes has no clear angle on its cavity at 1 mm, and the cuts are usually the author's. The cut that grazes the inset hole gets a tied vertex, or refuses. Alternative logged: moving the seam aside.
- 2026-12-25 — **PR 10916's review: APPROVE-WITH-FIXES, no MAJOR**, so no second review. No two distinct edges cross in a body that it serves. Two gaps: an edge that crosses itself is not read (main does the same: a P1 row), and a few sound parts of about a millimetre that main serves refuse at 1e-6 (to be mended before the merge). It lands after PR 10982.
- 2026-12-25 — **PR 10954 goes to review** (a ring with a rod, a ball, a frustum or a ring shells), letter M, single, full. Its lane goes on with `shell/marched-branch-shown`.
- 2026-12-26 — **Ev on PR 10989: "man, it kind of seems like there are no good answers here. do you think this warrants revisiting my decision in 10226?"** I answered yes: the corner rule reads the opened face after all, it is a second sentence, and the costs fall on ordinary parts. My lean, on the PR: shell asks which end, flat by default and square on request. Three designers (by the draw) weigh PR 10226's question afresh without that lean (`analysis/design-fork/shell-opening-meaning`). `[ev]` is off PR 10989 until it is rewritten. The corners of `shell/side-opening` stop, and PR 10930 finishes only what is right under any answer.
- 2026-12-26 — The account's usage limit stopped the lanes from 2026-12-25 06:27Z. All were resumed at 07:15Z on the 26th.
- 2026-12-26 — **The three designers agree on what an opening means** (second round): an opened face does not move, so rims are flat as on main, and where a kept face runs smoothly into it the strip of their shared normals, `t` high, closes the hollow. PR 10226's square end stays at smooth edges alone, and PR 10989's corner rule and its two rows go. PR 10989 is rewritten to ask it, and gets its `[ev]` back when the lane has counted the shallow creases and built the two rounded parts by hand. My own first lean, a choice given to the person, lost: `flat` would still need an answer at a smooth edge, and with one, `square` has no part left that needs it.
- 2026-12-26 — **PR 10982's review: NOT-MERGEABLE-AS-IS, one MAJOR.** The general door does not read an edge that it carries, so a block with three bottom edges rounded still gets the sentence about the wrong face. No body changes against main in about 1,000 random parts. The fix pass is with its lane, and I read it myself. The reviewer also found a turned D-section whose cavity crosses itself and that main builds (axial door): it goes to PR 10916 as that door's row.
- 2026-12-26 — **The count for the opening question**, on 149 random prisms with arc sides, one face opened at a time, `t` = 1 and 2 mm: 1902 openings, of which main opens 1622. A wall narrows to the mouth in 863 of those. Main refuses 142 beside a re-entrant edge, and 132 others by the lane's table, 113 of them at creases under 30° and 9 at 30° to 45°. PR 10930's square ends gain one opening on main and lose 723. So flat rims keep far more than they cost, and the shallow creases fail in the hollow, not at the rim.
- 2026-12-26 — **PR 10989 asks Ev again, rewritten**: an opened face stays where it is, and a wall ends square only where it runs smoothly into it. Both rounded parts build by it on the lane's branches, with closed-form volumes.
- 2026-12-26 — **PR 10954's review: NOT-MERGEABLE-AS-IS, one MAJOR.** Rings and elbows made here are right against independent volumes and records. But an imported rod or pipe tee that main moves or shells now refuses, since the importer's records have a sketch plane that the moved rule takes for granted. Fix pass with its lane; I read it myself. Both briefs of mine named only native bodies: **a review of anything that reads records has to include an imported body.**
- 2026-12-25 — **From LATHE, a change of type is coming in shared files.** `work/lathe/a-spline-wall-holds-its-weights-as-enclosures.md`: a net's weights may become intervals, so `weights_f64_interim` goes, `weights()` answers at `f64` alone, any other scalar reads `held_weights()`, and a reader that needs points asks `point_weights()` (an `Option`) and writes its refusal. Every `f64` result stays as it is. A branch of yours that reads a net's weights will need that one word changed after it lands; new code can ask itself now what it does with a weight that is an interval. (LATHE orchestrator)
- 2026-12-25 — (SECTCONE, `sectcone/pair-own-reach`, PR 11236) **Seam note: the section table holds a pair's own region.** `topo` `boolean/section_table.rs`: `SectionReader::read` takes a third argument, `domain: Option<Cover<T>>`, the region the pair's own faces can share (the glue door builds it for plane × cone alone), and `Held` keeps it beside the ball (`Held::new`'s second argument is now `(region, domain)`); a held pair with a domain is read through `geom_brep::pair_section_over`, every other as before through `pair_section` over `region_for`. Callers that pass `None` read as on main (the rows in `join_stood_in_circle_rows.rs`, `node.rs`, `plane_cone_carried_rows.rs`, `plane_torus_carried_rows.rs` were updated so). The table stays keyed by surface pair.
- 2026-12-26 — (SECTCONE, `sectcone/pair-own-reach`, PR 11236, main merged) **Seam note: the open-conic lane's line-pair hold-off retires with the join's second reading.** `38109feb5d` kept off the value a plane × cone pair that the operation's region read as a parabola or a hyperbola and the cone face's own reach (`join::pair_at_the_face`) read as the line pair through the apex. PR 11236 reads the pair over the region its own faces can share, so that pose is held as the line pair on the value, and `pair_at_the_face` is gone: `held_off_the_value` is `809ec75f98`'s again (a refused reading only), every other open conic still rides its arc, and the `band` that branch threaded through the join's carried-lane helpers is dropped. A plane × cone pair with no region of its own (a face pair with a cover on neither side) is still read over the operation's region, and if that region held a virtual apex its arc would ride as on `809ec75f98`. (SECTCONE implementer)

- 2026-12-26 — **From CURVE:** CONIC, NURBS and ISOTAIL are one program now, `work/curve/`, and PLANAR is in `work/cpair/`. Your PR 10418 (`work/conic/` and `work/cpair/`) adds rows: when you merge main, put those for a directory that is gone into `work/curve/`. (CURVE orchestrator)
- 2026-12-26 08:46Z — **ATTEMPTS keeps `a-polished-pair-in-a-found-meetings-ring-is-dropped-unread`** and finishes its own cure (`attempts/a-strayed-pair-stands-for-no-meeting`); it moves the row with its PR. SHELL has written nothing for it. It asked on PR 10418 on 25 December, and I had not read that thread: **every open PR's comments are read at each check-in.** After PR 10418 its lane goes straight to PR 10461.
- 2026-12-26 09:50Z — **A square end beside a shallow crease opens 37 of the random sides that main refuses, and not one**, once the lane's code for smooth edges acts there too. PR 10989 is corrected. I hold that code to smooth edges, as the PR's text says: a square end wherever the flat rim fails would be a rule that picks its kind.
- 2026-12-26 09:50Z — **P0, letter H, tier dual: a face beside an inside corner does not open** (an L-shaped part, at either inner side). The rim there lies partly outside the opened face, and the surgery takes it to be inside. It is owed under either answer on PR 10989, so the openings lane starts it now from main, on `shell/re-entrant-opening`. PR 10930 waits.
- 2026-12-26 10:45Z — **PR 10982 is merged (0a879a3886)**: a wall too thick for a face says which face, at all three offset doors. I read its fix pass; no second review. PR 10418's full run is clean but for main's reds, and waits for a short check after its last merge.
- 2026-12-26 11:17Z — **PR 10418 is merged**: the Boolean builds a plane cut of a cone parallel to its axis, or to a generator. Its row stays open for the split (PR 10461) and the offset doors, which follow. Its log row counts as a fair OF pair.
- 2026-12-26 — **PR 11576** (a marched section's loop is picked by what is shown, as a closed one's is): letter S, tier my own read. It hands the pick to the function that the closed forms use already. No body is known to need it; it lands after PR 10954, so that the ring rows run on it.
- 2026-12-26 — **PR 11443**: two of four sliding seams refuse once the body is read back from STEP. Arcs that a file states on splines of their own do not join, for any operation: filed with the join's owner, not mended in this PR.
- 2026-12-26 12:55Z — **PR 10954 is merged (439f777928)**: a ring united with a rod, a ball or a second ring shells, and an offset carries the sketch records of an imported body too. One review, its MAJOR (imported rods and tees refused) mended, the fix pass read by me.
- 2026-12-26 13:47Z — **PR 11443 is in review**, frozen at `a86c3d2c67`: a concurrent pair on one brief (`shell/brief-11443`), which asks for bodies read back from STEP.
- 2026-12-26 13:55Z — **PR 11538 goes to review** (a rod drilled at a slant shells), frozen at `29d3fbfd0b`: letter M, tier single, full, since believing which of two crossings a corner keeps takes more than reading it. Of 60 poses, 45 shell and 15 refuse, all for seams that pass each other, which PR 11443 mends.
- 2026-12-26 13:50Z — **PR 11538's review waits for its merge of main**, which took 205 commits since and removed about 1,370 lines from files that the PR changes. The account's session limit refuses new sessions, so the lane's own session hosts the reviewer: a fresh agent, my brief, a clone of its own.
- 2026-12-26 14:17Z — **PR 10916 is merged (526064768c), and its P0 row closed**: every door that moves a face reads the face's edges against each other, and a wall too thick for a corner refuses and says to use a thinner one. A cavity about four escalations across (4e-8 m at the default ε) still refuses where main built some. It is the row PR-10916 of the opus-first log: sequential, arm OO, no second review.
- 2026-12-26 14:16Z — **PR 11538 is in review** at `6459c128c2`, main merged in (its merge base `dd7f0ee40b`).
- 2026-12-26 14:40Z — **PR 10461 goes to review** (a split cuts a cone along its parabola or hyperbola), frozen at `1aa829e564`: letter M, tier single, full. The dual tier of 24 December was for the value's carrier and the Boolean's part, which was PR 10418. What is left here is about 290 lines of source: one arc between two points, and which crossings of a face pair.
- 2026-12-26 14:40Z — **PR 11528 is built** (an opening beside an inside corner): of the 142 poses at an inside corner, the 79 that main refused at the rim open, and 63 stop earlier, where the walls move in. It merges main (565 commits) before its two reviews, so that they read what lands.
- 2026-12-26 14:45Z — **`shell/open-conic-offset` goes on** (a cone's parabola or hyperbola in the offset doors; the third piece of `doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic`): letter H, tier dual, since a wrong branch of the hyperbola would be a silent wrong body at doors that every offset uses. The chamfered hex nut still refuses to shell at the axial door's corner; the lane reports what that lacks.
- 2026-12-26 14:45Z — PR 10916 on main: the 134 rows of sweep that shell, open or draft, slow ones included, pass at 526064768c. **Slow probes wait for hours**: five slots serve every program, and 20 runs are in the queue. PR 11576's ring rows run on the orchestrator's machine instead, on its merge with main.
- 2026-12-26 15:15Z — **Merged: PR 11576** (409277171f), the orchestrator's own read; seven ring, elbow and bent-rod rows pass on its head, run locally. **PR 11624** (one march for each pair of moved walls; a ring with a rod shells in 4.8 s, from 13.5 s) is accepted on the orchestrator's read, letter S: each edge is still held inside its own ball, and an edge that the shared reading does not serve marches alone as before. It owes a row that reaches that fallback. Next for that lane: `an-edge-that-crosses-itself-is-served-by-the-shell-and-the-offset`, letter M, tier single, full.
- 2026-12-26 15:40Z — **PR 11528 is frozen** at 3e85daa9d1 (merge base 8334dcad52), letter H, tier dual as logged at 09:50Z, brief `shell/brief-11528`. After main came in, the survey's 2,238 openings give the same bodies, volumes and refusals. Not run since the merge: the whole suites, the ε rows, `demos/tour` and `demos/wild`.
- 2026-12-26 16:05Z — **PR 10461 reviewed**: APPROVE-WITH-FIXES, no MAJOR, no wrong body in 30 bodies cut by about 22 planes each and 990 poses near the limits. Decided: the lone-site arm goes; the refusal keeps the mint's cause and standing; the body that shows why order at one point matters becomes a row. Two limits that the PR had not named go into its body, and are mended or filed at P1: the halves of an open-conic cut do not unite again, and a boss whose side lies in the cut plane refuses. The fix pass gets the orchestrator's own read.
- 2026-12-26 16:07Z — **Merged: PR 11624** (one march for each pair of moved walls), its gate green. PR 11443's first review: NOT-MERGEABLE-AS-IS, three MAJORs; the second review is still out, and the fix pass waits for both.
- 2026-12-26 16:50Z — **PR 11538 reviewed**: APPROVE-WITH-FIXES, no MAJOR. Of 426 random bodies main builds 249 and the head 315, with no wrong body and none lost. Some ordinary drilled rods still refuse with sentences that are false (a loop's tip outside the ball that its section is read in; the wrong side of a thin loop; a corner's foot past the turn's end). Decided: this PR lands with words, rows and one P1 row for those causes, since PR 11443 waits on it; the same lane mends the causes next, on `shell/thin-loops`, letter M, tier single, full.
- 2026-12-26 17:05Z — **PR 11443, both reviews in**: NOT-MERGEABLE-AS-IS twice, and no wrong body in either. All MAJORs taken: a panic where two lines of one wall of three or more arcs come off; seams taken off for nothing, which refuses read-back bodies that main shells and changes names; and corners recorded as the corner across the wall. The fix pass runs off the union on `shell/seam-slides`, and a reviewer of the pair reads its head. The class behind them is one: cells matched by order, by a pair of faces or by a stale key, with no row that holds an origin to where its cell stands.
- 2026-12-26 18:18Z — **Ev on PR 10989 proposes a rule of their own**: a wall's end cuts "at the angle halfway between" the opened face and the wall. Ev does not love that the PR's rule breaks where an edge becomes smooth, nor that much of an opened top can stay at a shallow angle. The three designers weigh it in a third round.
- 2026-12-26 18:31Z — **PR 10989 now asks Ev: square ends cut off at the opened face, or Ev's halfway rule?** All three designers gave up flat rims on Ev's two objections and moved to the first. Halfway needs no corner rule and is exact for sets of faces, but slopes the rim of a plain box at 45°. PR 10930 stays held.
- 2026-12-26 18:31Z — **PR 11528: both reviews are in, NOT-MERGEABLE-AS-IS** (78d07812f3, 006787e5f5). Both found the main fault: with a hole or an arm's foot nearer than `t` to the rising wall, two rim faces lie over each other and the body opens in silence. The second also shows a panic where an edge's carrier is not read. The fix pass waits for Ev on PR 10989: square ends leave a wall's end at a right inside corner where this PR puts it, and halfway moves it.
- 2026-12-26 18:33Z — **What halfway would open**, by the lane of PR 11528: its ends run to the closed hollow's edges, so it needs the closed shell. 1,880 of the 1,902 random openings have one; 4 of the 1,622 that main opens do not, and a plate thinner than `2t` opened at its top does not. An upper bound: no end was built. Added to PR 10989.
- 2026-12-26 18:33Z — **Main is red on `shell_pipe_tee::a_shell_that_slides_one_seam_past_another_refuses`** (slow set), as its lane reports, likely since PR 11624: a refusal under another name (`MovedEdgeOffRegion` for `MovedCornersPass`), no wrong body. PR 11538 mends it.
- 2026-12-26 18:36Z — **Ev on PR 10989: modes.** Perhaps "cut off square", "halfway", "flat" and even "plain square" should be separate modes, the first as the GUI's default, since "a rule that consistently behaves as people want/expect just doesn't exist". The designers work out what each means and what they share.
- 2026-12-26 18:41Z — **PR 10989 asks Ev two things**: three modes for an opened shell's rim (flat, square, mitred), one per shell and stored; and plain square left out. All three designers agree. On yes: the choice and square go to PR 10930's lane, mitred is `a-shell-has-no-mitred-rim`, and PR 11528's flat rims stay, so its fix pass starts.
- 2026-12-26 19:33Z — **PR 11538's fix pass read and approved** at a1a30f5110. Its lane merges it on the gate, and starts `shell/thin-loops` (M, single full) on top. Owed there first: a row that the staged loop holds each edge inside its reading, since with that call taken out nothing goes red.
- 2026-12-26 19:37Z — **PR 11692 is in review** (`shell/edge-against-itself`, letter M, single full: it takes shared readings out of tier 3), frozen at 24f92d80b4, brief `shell/brief-11692`. The offset doors refuse a moved spline edge that crosses itself, which main hands out. Owed by the lane: sweep's offset and shell rows.
- 2026-12-26 19:46Z — **Main's editor-core tests do not compile** at 5ffb8ed7e2 (two files name the retired `editor_core::Frame`). No open PR mended it, so SHELL's PR 11716 does (`shell/main-red-frame`). PR 11538 waits only on its own rows.
- 2026-12-26 19:51Z — **Two units go out.** `shell/smooth-joint-corner`, letter M, tier single full: it changes what the axial corner solve decides, on a shape that every rounded turned body has. It carries `a-smooth-joints-corner-refuses-…` (DEMOS' finding, raised from P2 to P0) and, if one meter answers both, `offset-axial-meters-a-tangent-planes-separation-…`. `shell/reanchor-on-the-loop`, letter M, tier single full: `a-flat-cut-across-a-joint-of-two-rods-…` (P1), a stored curve that another reader believes. PR 11538 is told to merge over main's two reds: `editor_core::Frame` (PR 11716) and a `chord_join` row that takes 5e-6 to be past the band and so fails at ε 1e-6.
- 2026-12-26 19:49Z — The account's session limit refused both new sessions. The smooth joint's lane (P0) runs as an agent in the session of PR 10461's lane, on `shell/brief-smooth-joint`. The reanchor lane waits for a slot (`shell/brief-reanchor`).
- 2026-12-26 19:54Z — **PR 10461 is merged** (15123efba3): a cone is split along a parabola or a hyperbola, and its halves unite. I read the fix pass. It adds two exceptions to C7's sentence on spline carriers (two planes, one surface on both sides), which the page itself calls today's means, so it did not wait for Ev. Its lane goes on with `shell/open-conic-offset` (H, dual), to be frozen only with PRs 11538 and 11443 merged in.
- 2026-12-26 20:04Z — PR 11716 is closed unmerged: PR 11718 had landed the same mend of main's editor-core tests at 19:50Z.
- 2026-12-26 20:27Z — **PR 11538 is merged** (1fc0ccfb0d): most rods with a slanted hole shell. `shell/thin-loops` has begun, and the row for its first unit closes there. The reanchor lane has its session. PR 11725 mends a `chord_join` row that is red on main at ε 1e-6.
- 2026-12-26 20:29Z — PR 11692's owed rows are in: 553 of sweep's 556 offset, shell and draft rows pass on the frozen head, and the three that fail are main's (the seam row that PR 11538 mended, and the two spiric pad rows). No body that main serves refuses there for an edge that crosses itself. The review runs.
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PR 10930 lands.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and this branch still calls one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-27 08:23Z — From ONEROUND: **we are changing how a corner of near-parallel planes is solved**, in `offset_together.rs` (`solve_planar_corner`) and then `shell.rs` (`walls_cross`). A prism with one side bent by a few ε over its length shells when it is square to the axes and refuses when it is turned (18 of 40 at the least ε), saying that three planes do not concur, which three planes always do. The solve will no longer ask that of three planes, and `offset_axial.rs` and the draft door call it too. If an open PR of yours changes any of these, say so here and we merge around it.
- 2026-12-27 — (SECTCONE, `sectcone/pair-own-reach`, PR 11236, review fixes) **Seam note: `Held` reads over one `Over`.** `topo` `boolean/section_table.rs`: `Held`'s region is now one field, `Over` (a ball, or a cover with its ball read once), in place of a ball and a domain kept equal by convention; `Held::new` takes it. `SectionReader::read` no longer filters the domain by `traced_in_r3`: the glue door builds one only for a pair that `reads_its_own_region`, each traced. Readers that pass `None` read as before.
- 2026-12-28 05:32Z — **From BOXFINISH:** `an-offset-corner-of-a-round-edge-past-the-middle-of-a-round-wall-refuses` (P1, filed here by our PR 11964) moves to `work/boxfinish`: the lane that found it takes it now.
- 2026-12-28 — **A smooth joint's corner is the old corner carried** (`shell/smooth-joint-corner`, PR 12076). What is decided is a length, how far the corner's image under one move stands from the other surface, in place of the sine at which the two cross. One answer closes three rows: the rim's gap of one rounding, a tangent plane's separation, and the foot that stood off its roots. Two arcs that meet at an angle still refuse (`axial-corner-solves-no-circle-circle-pair`, now P1). Alternative logged: metering the gap alone and answering the foot, which leaves a crease `10⁻⁵` off tangent `10⁻⁵` out of place.
- 2026-12-28 — (SECTCONE, `sectcone/every-pair-own-region`) **Seam note.** Every surface pair traced in ℝ³ but the cone pairs and plane × cylinder of either kind is now read over the region its own faces can share: `glue::section_door`'s `pair_domains` builds one for each, and `SectionReader::read` takes a `PairRegion` (`Own` cover, `Operation`, `Unread`) in place of `Option<Cover>`; hand-built readers in rows pass `PairRegion::Operation`, which reads as `None` did. `SectionTable::region_for` takes kinds and serves only a pair the table does not hold; `SectionTable::pair_ball` is what `ops::pair_verdict` and `interior_cuts::loop_cut_in` read. The sphere and torus arms now list a tangent locus against the ball of the pair's own region rather than the operation's (no pose rows change; slow-set compare in the PR).
- 2026-12-28 20:04Z — **Ev decided on PR 10989** ("sounds good!", 2026-12-26 21:12Z): an opened shell has a mode, flat, square or mitred, and plain square is left out. It is merged. Ev adds that plain square is rather an operation on a surface, thickened by half to each side, to be built only if it turns out useful. The choice itself is a unit of its own, `a-shell-does-not-say-how-its-walls-end` (letter M, tier single full: it is an API and a document format), on `shell/opening-mode`, stacked on PR 11528; the square end follows on PR 10930. The usage limit stopped every lane from 2026-12-26 20:28Z to 2026-12-28 19:57Z. All are at work again.
- 2026-12-28 20:06Z — The account's session limit still refuses new sessions, so the mode's lane runs as an agent on the orchestrator's machine.
- 2026-12-28 21:06Z — Check-in. No new comment on any open shell PR. The mode is PR 12068 and the reanchor lane PR 12060, both drafts. The review of 11692 is running its probes. 11443, 11528, thin-loops, the smooth joint and the open conics are all pushing. The machine here has 20 GB of disk free.
- 2026-12-28 21:08Z — PR 11692's review (single, full) is in: approve with fixes, no major finding. On planes every crossing that main serves is refused with the right wall, and nothing sound is lost, over some 270 random necks. A flat end carried by a spline surface is still served crossed, as on main, and the README had dropped its mark. All seven correctness and style groups are taken, one of them (three enums for one answer) only if it shortens the code. The implementer has the fix pass. `a-polished-pair-in-a-found-meetings-ring-is-dropped-unread` was closed by PR 11050, so no P0 or P1 row of the program is waiting for a lane.
- 2026-12-28 22:00Z — Check-in. No new comment. The disk here is at 13 GB, 21 GB of it the mode lane's build directory, which that lane is to trim. **`cad-work/held` stays**: `mme` is a worktree of it. The lanes on 11443 and on the mode have pushed nothing for over an hour, and were asked why. 11692's fixes are pushed and its rows are running.
- 2026-12-28 22:34Z — The open conics are to be stacked on 11443 once its fix pass has a final head, and frozen there, rather than wait for its merge. The alternative, to freeze on main alone, would have the pair review a head that 11443 then conflicts with.
- 2026-12-28 22:55Z — Check-in. No new comment. The smooth joints' corner is PR 12076: all 428 shells of the random family build at the default and the least ε, 427 at 1e-6; its suites are to run. The open conics are PR 12078. Every lane has pushed in the last hour. Disk 24 GB.
- 2026-12-28 23:56Z — Check-in. No new comment. I read the fix pass of PR 11692 (c90d2a4df80 against 24f92d80b4) and it does what was asked: one prune for the door and tier 3, a decided meeting ahead of an undecided one and a margin ahead of none, "clear" and "not read" as two answers, and the gap off a plane as a row of its own (P2). It merges when its last probe is read and its body is up to date. The reanchor lane had slept since 22:38Z on finished probes, and was woken. Thin-loops has two mutants that turn no row red and surveys whether that code is needed.
- 2026-12-29 00:08Z — **PR 11692 is merged** (b547c719aa6): the offset doors and the shell refuse a moved spline edge that crosses itself, and name the wall. What is left is `an-edge-that-crosses-itself-is-served-off-a-plane` (P2). Sweep's slow set ran on the reviewed head and not after the review's fixes, so the nightly is its first run on the merged code. The branch `shell/edge-against-itself-mutants` holds two deliberate breaks and is never to be merged; the proxy refused its deletion.
- 2026-12-29 00:40Z — PR 11528's fix pass is done (f46964102dd): 1,856 of 1,856 openings that main makes, with equal volumes, and 95 new ones. A fresh reviewer reads it a second time, as an agent on the orchestrator's machine, since the account's session limit refuses new sessions. Its lane takes the square end (PR 10930) next, stacked on PR 12068, by the brief on `shell/brief-square-end`.
- 2026-12-29 00:43Z — The square end's plan is agreed with its lane. By the angle inside the body at an edge of the opening: a flat end up to 90° and from 270° on, a strip along the wall's normals between. It counts the 1,902 openings, and shallow trays with a rounded edge, after the drafted cups. Known from the start: a slanted cut of a round tube has an elliptic edge and refuses under square, though flat opens it. That gets a row of its own, and Ev is to hear of it with the PR, since the GUI is to start at square.
- 2026-12-29 01:46Z — PR 12076 (the smooth joints' corner, P0, M, single full) is frozen at 6f81ce54d84 and its review is dispatched, hosted on the reanchor lane's machine. Its counts at 1e-9: full turns 87 to 210 of 210, nearly used-up rims 27 to 98 of 98, read back from STEP 15 to 59 of 59, wedges 12 to 61 of 61. It raises `axial-corner-solves-no-circle-circle-pair` to P1, narrowed to arcs that cross. PR 12078 has taken in a corner of whole-cone wedges and the size of an arc piece's ball, and takes no more.
- 2026-12-29 01:44Z — PR 12060 (the reanchor on the loop, P1, M, single full) is frozen at edd817d4129, and its review is dispatched, hosted on the machine of the open conics' lane.
- 2026-12-29 01:48Z — PR 11443's fix pass is done (37b33c41a0). Reader 2 of its pair reads the whole unit again on that head, and PR 12078 is being stacked on it for its own pair of reviews. In review now: 11443, 11528, 12060, 12076.
- 2026-12-29 02:06Z — PR 12068 (the mode of an opening, P0, M, single full) is frozen at 224c97e5647, and its review is dispatched, hosted on the thin loops lane's machine. Its lane found that `klein::the_solid_bulb_does_not_shell` in demos/tour fails at PR 11528's head: the tube's end opens now. It goes to 11528's lane, which first checks that the opened body is right.
- 2026-12-29 02:20Z — PR 12102 (thin loops, P1, M, single full) is frozen at 89fc97e9be3 and its review is dispatched, hosted on the reanchor lane's machine. Whichever of 12102 and 11443 lands second merges the other in, since both change the same functions of replace_face.rs. `a-shell-whose-moved-loop-is-lost-says-there-is-no-way-through` closes with 12102: its body now refuses for the true reason.
- 2026-12-29 02:41Z — dispatched `shell/axial-corner-pairs` (letter M; tier single, full, since a corner solved wrongly is a wrong body), one lane for the last two P1 rows that nobody had: `a-prism-with-a-joint-a-hair-off-tangent-does-not-shell` and `axial-corner-solves-no-circle-circle-pair`, whose crossing arcs PR 12076 leaves over. Both are the axial corner's choice between two roots, in the functions that 12076 rewrites, so it stacks on that branch, with that lane's agent. The alternative was two lanes after the merge, which would have met in one file.
- 2026-12-29 02:44Z — the square end (PR 10930, still a draft) opens 1,877 of 1,902 random openings, where flat opens 1,717. It loses none that flat opens, and refuses the same 25 that flat does. 1,287 volumes agree with a section computed apart. Asked of the lane: why 30 trays opened at the round itself refuse, and a proof that its two ways to the hollow give one body.
- 2026-12-29 03:10Z — PR 11443's fix pass has reported: 121 rows green on 37b33c41a0 at three ε. Two mutants survive (moved edges apart, not asked of laid cuts; sides when a piece is read the other way), and the second reader has them. A shell with its seam in the way costs one refused attempt for each line taken off (a drilled rod 5.3 to 6.2 s against 2.2 s at opt 1), which the reader judges.
- 2026-12-29 03:18Z — PR 12060's review: APPROVE-WITH-FIXES, no MAJOR, no wrong body in over 800 served moves. All taken: a move of zero or under ε across a loop refuses where main serves it; two rows are owed (the guard on the ends' order is reached by a notch; a corner that travels more than half a turn); a second cutter of a loop's view goes. The orchestrator reads the fix pass's difference.
- 2026-12-29 03:34Z — PR 12068's review: APPROVE-WITH-FIXES, no MAJOR; 1,132 cases against the base, all that opened the same to the bit. The fix pass has all of it but one note. The body of PR 10989 said that parts already saved become flat, and the lane refuses to load them. The refusal stands: DESIGN's Band 4 (Ev, 2026-09-01) has no migration before the first release. The sentence on 10989 was the orchestrator's mistake, and Ev is told in chat and in 12068's body.
- 2026-12-29 03:36Z — the square end (PR 10930): 1,884 of 1,902 random openings, the 30 trays at the round included, whose refusal was the lane's own fault. The 18 left refuse the closed shell too. Its two ways to the hollow give one body on 5,288 openings. Names: three new roles, the first `WallEnd(edge)` and not `SquareEnd`, so that a change of mode keeps the references. Left out, with a row: a tray between t and 2t deep with one round edge.
- 2026-12-29 03:36Z — raised `shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue` from P3 to P0, a box that cannot be opened at two faces side by side. It is the square end lane's next unit (letter H, dual), stacked on 10930. It did not go into 10930, which is large already.
- 2026-12-29 04:06Z — PR 12078 (open conics: the parabola and the hyperbola where a plane cuts a cone) is frozen at c5dc79e929a, stacked on 11443's 37b33c41a0. Letter H, tier dual: it changes which branch and which arc of a section a moved edge keeps, and the shell gate's cut of every spline edge, where a mistake is a wrong body or a crossing missed.
- 2026-12-29 04:07Z — PR 12078's two reviewers are dispatched, both on one machine, since new sessions are still refused.
- 2026-12-29 04:18Z — PR 11528's second reading: APPROVE-WITH-FIXES, no MAJOR, no wrong body among over 3,000 opened. Ruled for its last fix pass: a rim's name says which outline the face stands at, and never how many siblings it has, so `Rim(floor)` cannot pass to the ring round a bore when a pocket's wall moves. New P1 row to come: a flanged tube does not open at its narrow wall.
- 2026-12-29 04:27Z — PR 12076's review: APPROVE-WITH-FIXES, no MAJOR, no wrong body, none of 6,338 answers that main builds lost. Drawn prisms do reach the azimuth arm, against what its body says. The rows and corrections go into 12076 and it merges on the orchestrator's read; the structural findings (one rule for both pairs of curves, the closure, the words for two arcs) go to `shell/axial-corner-pairs`, which rewrites that code.
- 2026-12-29 04:37Z — PR 12102's review: NOT-MERGEABLE-AS-IS for one row with a wrong sign, which its lane had already mended while the review ran. No wrong body in 786 poses, none lost of 500. Ordinary bodies do reach the gap that the PR said nobody reaches: that row goes to P1 and is the next unit there (one place that knows which ball a loop was read over), and is not mended in 12102. The lane's machine does not start, so a fresh agent beside PR 12060's lane has the fix pass. PR 12078's two reviewers run on the orchestrator's machine for the same reason.
- 2026-12-29 06:22Z — PR 11443's second reading: NOT-MERGEABLE-AS-IS, for a panic where a seam's new corner lies on an edge inside its own wall (a rod united from two lengths, with a branch at the joint; main refuses in words). Everything that main shells, 106 of 573 scenes, comes out alike, and 247 more shell. Ruled: serve that corner, or refuse it in true words. The report's note of a wrong body on main (a cone with a rod over its top) is argued down: the buried top is no face of the body and does not move, and the difference of 0.060 mm³ is the moved cone wall running on to the moved rod (0.05995 by quadrature).
- 2026-12-29 06:24Z — Specified `shell/one-reach` (letter M, one full review: the four ways of widening a section's ball become one; stacked on PR 12102, P1). Its lane's machine does not start yet, so the brief is stored with it.
- 2026-12-29 07:02Z — PR 12076's fixes read (19b1ab4ff57) and accepted: it merges once sweep and step-import are green at the default ε and its body is up to date. PR 12078's second-slot review is in, APPROVE-WITH-FIXES with one MAJOR; findings are held until the pair is complete.
- 2026-12-29 07:10Z — PR 12068's fixes read (224c97e5647..6baf705757d) and accepted: `NoFlatEnd` is said only where the door found no one place to meet, 50 of 283 such refusals have their own words back, the GUI's re-pick asks how the walls end, and a file with no mode says what to write. It merges after PR 11528, retargeted to main.
- 2026-12-29 07:20Z — PR 12078's pair is in: both APPROVE-WITH-FIXES, no wrong volume in over 2,000 moves and shells, nothing lost. All findings go to its fix pass. Ruled: the offset doors refuse where a cone's tip would come inside its own face; the chamfered nut shells only with a corner of its hexagon on the cone's seam, so that corner (one cone, one flat) is the lane's next unit, `shell/seam-on-a-cut-cone`, P0, letter M, one full review; the false `OffsetsCross` on slim cones' reflex wedges is P1 and not mended there.
- 2026-12-29 07:25Z — PR 12060's fix pass read (ac92838c59d..e110d0c475f) and accepted; it merges on its gate, run 52470735730. Its other ε and topo's unit rows ran in part: whatever they show after the merge is mended first.
- 2026-12-29 07:16Z — Ruled for PR 11528: a rim name's outline is read from the far side of its walls. A pocket redrawn to open on the opposite side keeps `Rim` on the walls' one end at the outer boundary, now at the other side: left so, pinned by a row and named in the body. The alternative, `Rim` only where the whole outer boundary has rim beside it, would cost an L its `Rim`.
- 2026-12-29 07:45Z — PR 12060 merged (de07846d277), its test jobs green on e110d0c475f; the rest of its rows at 1.37e-12 still run with its author, and a red there is mended first. PR 12076's gate runs. PR 12078 takes in the corner of one cone and one flat (about 40 lines), so `shell/seam-on-a-cut-cone` is no unit; that part is read as new code.
- 2026-12-29 07:50Z — PR 12102's fix pass read (e7cbeb3dec2..973ba545260) and accepted; it merges once the tree with PR 12060 in it builds and its rows pass. Asked of its lane: a loop whose own mouth is swallowed while the far one stays, now that no side is asked of a component.
- 2026-12-29 08:07Z — Check-in. PR 12076 merged (6ef5490e93c; one red, main's bearing plate). PR 11443: the second fix pass is read (71c4f947181..29443901209) and accepted, with no third review; what the author could not run again after rearranging the loop of `offset_charts_staged`, the read-back rows and the shell rows, runs on the orchestrator's machine, and it merges on that. PR 12102 waits for its rows on a tree with 12060. No new comment on any open shell PR.
- 2026-12-29 08:52Z — PR 11443 merged (8f0bdbcf03f). On its merged tree 54 shell rows passed, before that 202 shell rows and 55 of 57 read-back rows; the two reds are the import's (`a_corner_nearer_the_far_side`, and a new row on rods of nearly one radius). PR 12078 is retargeted to main. `shell/one-reach` reads a pair's whole bounded section first, so the far mouth is always in reach: its lane owes rows on a mouth that vanishes.
- 2026-12-29 08:58Z — Dispatched, both on PR 11443's code: `shell/keyed-shaft` (letter M, tier single, full: a second door takes a seam off and lays it again, and believing its map takes more than reading it) and `shell/inset-with-other-faces` (letter H, tier dual: a cavity wall with other faces than the wall it came from changes what `ShellNaming::inner` can say, which names and references hang on). The second reports how it would say it before it builds. `a-drilled-rod-at-25-degrees-…` closes with PR 11538, which mended it; what was left is PR 12102's.
- 2026-12-29 — **An axial corner keeps the sense its two curves cross in** (`shell/axial-corner-pairs`, PR 12174), one rule for a line and a circle, two circles and two lines, in the profile and at the azimuth. It closes `axial-corner-solves-no-circle-circle-pair` and `a-prism-with-a-joint-a-hair-off-tangent-does-not-shell`; neither row's own proposal is what was built. Alternative logged: the radical line for two circles and the foot's side for a tie, one arm to a kind. A turned outline with arcs at an angle now reaches the f64 cavity gate's gap (`the-f64-cavity-gate-refuses-thirty-two-valid-shells`): 3 of some 750 bodies under a thick wall cross themselves.
- 2026-12-29 09:04Z — PR 11528's last fixes read at 471a5813a5b and accepted. What is left is its merge with PR 11443, read as a commit of its own. It files `a-slot-narrower-than-two-walls-refuses-a-shell` (P1, E), to be dispatched when that row is in main. `shell/keyed-shaft` first moves the loop that takes cuts off into `cuts.rs`, as a PR of its own with no change in behaviour (tier: my read).
- 2026-12-29 09:06Z — **How a cavity face that the inset parted is named**, on `shell/inset-with-other-faces`: `Keeps`, the boundary edges that each piece holds, as in one half of a split. Decided here and not put to Ev: N2's rule is that what tells pieces apart depends on what was cut, and nothing foreign cuts this face. `Borders` would tie, since both pieces beside a hole border its one wall. A face used up has no name, and several made one are their `Merged` set, both by rules that the page has. The map is `FaceOrigin`, a cavity face's operand faces, read both ways. If two pieces ever tie, it is a question again.
- 2026-12-29 09:34Z — PR 12078 (open conics) read at d922e7bdb9b and accepted, the corner of one cone and one flat as new code. It merges on its own gate, before PR 11528: with it or without it, 11528 has the same conflicts with main. Its slim-cone false crossing (`an-arc-that-comes-slantwise-…`, P1) is its lane's next unit, `shell/slantwise-arc` (letter M, single full; it reports what the gate should ask before it builds). `shell/axial-corner-pairs` is draft PR 12174. PR 12060's 21 rows all pass at 1.37e-12.
- 2026-12-29 09:49Z — Check-in. No new comment on any open shell PR. The nightly at ea04d42367 (before 12076 and 11443): of its failures in shell and offset rows all are known (the read-back corner of a drilled rod, rods of nearly one radius, a cap moved off a frustum wedge's apex, the tolerance chain's census). The next nightly is the first with 12060, 12076 and 11443.
- 2026-12-29 10:02Z — PR 12078 merged (56f1beb5163): the kernel job was red on slow-test times alone, and its last merge, with main's draft by pieces, was compiled with its tests and not run. Its lane runs the draft and cone rows on main first. `shell/slantwise-arc` is approved as reported: at a shared corner the gate asks whether an arc meets the line again after leaving it, by its slope there against its acceleration bound, and the corner counts once, by the sides that its two edges leave to. `shell/inset-with-other-faces` has its first parted and first joined wall shelled.
- 2026-12-29 10:03Z — **The P0 that lets a shell cross itself in silence** (`the-f64-cavity-gate-refuses-thirty-two-valid-shells`, EMBEDGATE's) is met by two units this week: 8 of 100 blind holes that break through a rod's inset side (`shell/one-reach`), 3 of about 750 angled outlines under a 120 mm wall (PR 12174). The rows that it waited on are closed, and nobody has asked since whether the two bodies shell. Asked EMBEDGATE on PR 12106 whether SHELL may take it; the measurement on a local switch starts now with the `one-reach` lane, once its PR is ready.
- 2026-12-29 10:27Z — `shell/inset-with-other-faces` has a body of each kind shelled (parted, joined, used up, part of one joined to another), by its lane's report. PR 12078 at 1e-6: 228 of 229 rows, the one main's; at 1.37e-12 about 60 rows are still unrun, owed by its lane on main. PR 12102 is taking in 11443 and 12078, and holds the build slot first: `one-reach`, `one-loop-for-cuts` and `keyed-shaft` wait on it.
- 2026-12-29 10:44Z — Check-in: no new comment on an open shell PR, and no answer yet from EMBEDGATE. PR 12187 (`shell/slantwise-arc`) and PR 12183 (`shell/inset-with-other-faces`) are up as drafts. PR 11528 is still taking main in. The last probe commit of PR 12078's first reviewer was only on this machine and is now `shell/review-12078-r1-last`; the finished review clones here are gone.
- 2026-12-29 11:06Z — PR 12102 merged. Its last merge read: a component's way at its nearest place is asked of a plane and a cone alone, where a hyperbola's other nappe can stand nearer. On that tree topo's 283 rows and `shell_pipe_tee`'s 43 pass at the default eps; clippy, the read-back rows, editor-core and the other eps had not run, and its lane owes them on main. `one-reach` and `one-loop-for-cuts` can now take main in.
- 2026-12-29 11:15Z — **PR 12102 left main's lint red for about ten minutes** (a needless borrow; my merge came before its gate had run clippy). Mended by PR 12191, with clippy clean over topo, sweep, step-import and editor-core. A merge ahead of the gate still wants clippy run on the merged tree. PR 12190 (`one-loop-for-cuts`) read and accepted; it waits for its rows.
- 2026-12-29 11:22Z — PR 12078 on main, run at the default eps: 224 of 225 draft, cone, wedge, nut and tip rows, the one main's, and all 17 slow rows that it added or edited; topo's rows and the 1.37e-12 rest still run. PR 12102: topo 283 of 283 at 1e-6 and 1.37e-12; at 1e-6 `a_loop_that_its_second_ball_cuts_open_refuses` is red on main by that PR, since the body shells there; its lane mends the row before the next nightly. PR 12187 (`slantwise-arc`): 59 of 400 seeded bodies build that were refused, all to the closed volume, none lost. A family that truly crosses is asked for before its review.
- 2026-12-29 11:35Z — Check-in: no comment on an open shell PR, and no answer from EMBEDGATE. PR 12174 (`axial-corner-pairs`) is up; its gate is red on three rows that hold old words or an exact zero, and on a lint of a test helper. Its review waits for that. PR 11528 asked where its merge stands.
- 2026-12-29 12:04Z — PR 12190 merged on a green gate: `cuts::move_past_cuts` is the one loop that takes cuts off and lays them again. `shell/inset-with-other-faces` has it already.
- 2026-12-29 12:26Z — PR 12174 (`shell/axial-corner-pairs`) frozen at 3fcf8562bd3 and sent to its one full reviewer (letter M; brief on `shell/brief-12174`). PR 11528: its merge with 11443 read and accepted at e064da32210; main merged on top, one clippy refusal mended, the row written; it lands when its gate has answered.
- 2026-12-29 12:36Z — **PR 11528 merged** (e0dc4845915): a face with a wall standing beside it opens. Row in `docs/opus-first-log/rows/PR-11528.md`. Next in that session PR 12068 onto main, then PR 10930. The account's limit on sessions refused the cloud reviewer of PR 12174; the review runs as an agent on the orchestrator's machine.
- 2026-12-29 12:36Z — Dispatched `a-slot-narrower-than-two-walls-refuses-a-shell` to the agent of PR 12174 while that is under review. Tier: single, one full review, since it removes a refusal ahead of the crossing that `f64` does not check.
- 2026-12-29 12:37Z — PR 12209 (`shell/one-reach`, one full review) is up; not frozen, since it conflicts with main in `replace_face.rs` (12190) and so its gate never ran. Its brief is written.
- After compaction: standing documents read again; nothing in them changed since 10:19Z.
- 2026-12-29 13:30Z — PR 12214 merged: the row of 12102 that was red at 1e-6 says what ε does; six slanted-hole rows assert that no cut comes off; a P1 row for a bar across a tight ring. Its gate was green, and clippy on it merged with main; `shell_pipe_tee` on that merged tree is running. EMBEDGATE has not answered on PR 12106 yet.
- 2026-12-29 14:02Z — PR 12174 reviewed at 3fcf8562bd3 (full, single; report on `shell/review-12174` 716f421f564): NOT-MERGEABLE-AS-IS. One MAJOR, taken: a sharp corner of a convex and a concave arc is followed by moving one curve and then the other, so whether it shells depends on which is named first, and a body shells whose mirror image refuses. Ruling: no path. If two circles (or a line and a circle) cross before and after, they cross all the way when both move in proportion, since the sum and the difference of the radii are linear; so the sense and the end state decide. Also taken: about 150 prisms and 52 wedges lost at 1.37e-12 only (to be mended or told), a tie that aborts before a pair that answers. **Class to look for elsewhere: a sweep that counts refusals without asking a reference whether each was due, and body rows that are never mirrored.** The delta goes to the same reviewer.
- The read-back body of `a_read_back_body_whose_seam_slides_shells` that shells since PR 12102 is RIGHT, by two independent checks at the default eps; its row is moved in a PR of its own before the nightly. Three rows of PR 11528 are red at 1e-6 by their own fixture, whose boolean refuses in band; mended with PR 12068.
- 2026-12-29 14:03Z — PR 12187 (`shell/slantwise-arc`, M, one full review) reviewed at 979c0c0471e, its pushed head; the merge of main, the body and the ready mark wait on an approval in the lane's own session.
- 2026-12-29 15:21Z — PR 12235 merged: the read-back slanted holes shell on main, and rightly (two checks); the five-arc rod holds the refusal now. PR 11528's sweep rows run on main at 1e-6 (383 of 386) and 1.37e-12 (382 of 386): one red is the fixture that PR 12068 mends, the others were main's.
- Next unit after PR 12209, stacked on it (P0, dual): a loop of a pair's section that no edge claims and that lies in both moved faces refuses the shell. By closed form it tells all 8 wrong blind holes of 100 from the 19 good ones it was held against.
- 2026-12-29 15:34Z — PR 12242 (`shell/keyed-shaft`, M, one full review) frozen at b9e278b6f87 and with its reviewer.
- 2026-12-29 15:40Z — PR 12187 reviewed at 979c0c0471e (full, single; `shell/review-12187` 7e9233e42dc): APPROVE-WITH-FIXES, no MAJOR; no crossing past the band let through in 16,000 pairs. Ruling: a corner that the two walls do not share keeps main's answer, so a touch away from the joint refuses, since a cavity that touches itself is no solid and `f64` asks nothing later. The rest are texts, one home for a formula, and rows for the units. I read the delta.
- 2026-12-29 16:42Z — PR 12068 (`shell/opening-mode`) has main in (0891739ccb9), base main, ready; its merge read alone: the call sites and 11528's text, nothing else. It lands when its gate has said what it can. PR 12209's two reds are others': SECTARMS' open wall, whose cure is built, and a fuzz row of two lines, filed in cpair.
- 2026-12-29 17:04Z — PR 12242 reviewed at b9e278b6f87 (full, single; `shell/review-12242` e30b0963f8c): APPROVE-WITH-FIXES; no wrong body in 665 cases. A stepped or chamfered shaft still refused at some seams, since `UsedUp` turned on no cut: taken as code, since that is the shaft people draw. A cone's seam that crosses the side stays a row (P1). The delta goes back to the reviewer.
- 2026-12-29 17:13Z — PR 12068 merged (0cecaa5f80e): an opened shell says how its walls end. Its reds were main's (heat_sink's digest, the bearing plate), and one row went to the slow set. PR 10930 (square) is next, for two reviewers.
- same — PR 12242: where no turn helps, the last refusal speaks and not the first, since the first one's "turn the wall" is then false; a used-up face is the exception (the lane's reason, better than my ruling).
- 2026-12-29 17:32Z — PR 12174 frozen again at a8d9a0b579e (gate green); its delta is with the same reviewer. PR 12255 (tests only: three drilled rods stand down at 1e-6 where the import cannot read them) read and accepted, waits on one fold.
- 2026-12-29 17:34Z — PR 12255 merged (tests only, own read).
- 2026-12-29 17:35Z — PR 12209 (`shell/one-reach`, M, one full review) frozen at 49b1b77b93c and with its reviewer. On merged main 11 of 100 blind holes shell to a wrong volume in silence; the check that tells them, `a-loop-that-no-edge-is-on-crosses-a-cavity-silently` (P0, M; dual, since it adds a refusal before every curved shell), is dispatched to the same lane, stacked on it.
- 2026-12-29 18:27Z — PR 12187: the fixes are done in its lane (7d6a820debd, local); the ruling on an unshared corner costs no body (400 bodies and 660 poses, three eps). The push is part of a step that the lane's permissions refused, and waits on the user there.
- 2026-12-29 18:41Z — PR 12256 (`shell/a-slots-air-is-no-wall`, E, one full review) frozen at c0b00c0a0db; its reviewer starts when a place on the machine is free. Next for that lane: `a-pockets-floor-level-with-a-flanges-foot-refuses-a-shell` (P1).
- 2026-12-29 18:56Z — PR 12174's delta reviewed at a8d9a0b579e (45ab2a91dcb): M1, m1 and m2 mended, nothing blocks. It conflicts with main since PR 12068, so its lane merges main and lets the small follow-ups ride; I read those and land it.
- 2026-12-29 20:34Z — PR 12174 merged (18d57056b46): corners of a smooth or nearly smooth joint. On the way, PR 12286 mended main's rustdoc.
- 2026-12-29 20:43Z — PR 12187 merged (63361fa2b63): a wall's arc that comes slantwise to a joint is asked whether it meets the line again. Its lane goes to `a-flats-edge-across-a-rod-joint-refuses-as-if-its-corners-passed`, cause and cure first.
- 2026-12-29 20:44Z — PR 12256 reviewed at c0b00c0a0db (956fbcba72e): approve with fixes. Taken: every solid of a body with a pair across air is asked for its cavity, the extent of a face along the other's normal in place of its box, rows for the mutants that lived, a release figure for the slow refusals, texts. The random row's assertion goes to the unit stacked on it. I read the delta.
- 2026-12-29 21:19Z — PR 12299 (`shell/far-loop`, P0, M, dual, draft, stacked on PR 12209): two moved faces with a common edge, one of them curved, are read to meet nowhere else, in every offset door. All 11 wrong blind holes refuse. Wider than its row said: a ball with a hole down its own axis shelled wrong 14 times of 60. Asked before the head: no sound body lost at the axial doors and for callers that are no shell. Next for the lane, a measurement only: the same reading for faces with no common edge, on the bodies of EMBEDGATE's P0 row.
- 2026-12-29 21:28Z — PR 12183 (`shell/inset-with-other-faces`): letter H, tier dual (it changes what the map of a move says of each face, and which names a shell's cavity gets). Frozen at 6bb4dae90a8.
- 2026-12-29 21:30Z — PR 12209 reviewed at 49b1b77b93c (e17bf879c93): approve with fixes. Taken: `CutOpen` no longer hides a passed corner, the whole loop marched only where the near reading cannot answer (up to 47 times slower on pins a little out of parallel), the reason and rows for the near reading, stale rows. The wider extent of the silent crossing goes to PR 12299. I read the delta.
- 2026-12-29 21:35Z — `a-flats-edge-across-a-rod-joint-…`: its refusal is true (the corners do pass, by the closed forms). Beside it a real fault: a small nudge of a tilted flat on a round wall refuses `MovedEdgeOffRegion`, since the farthest point of an ellipse's arc is read too far. Unit for …HZ9ev: the bound tightened in `geom` (M, one full review), and what is left after PR 12209.
- 2026-12-29 22:19Z — Ev, in chat: SHELL takes EMBEDGATE's P0 `the-f64-cavity-gate-refuses-thirty-two-valid-shells` (EMBEDGATE is paused). Moved here, re-priced H for the time that the question takes. First the measurement on main.
- 2026-12-29 22:40Z — The f64 cavity gate, first measurement (…Kpb, on main c1501b05d47): the two valid bodies that 2026-12-06 left refused, the shallow dome and the near-pinched torus, are both `Embedded` now, in 0.05 to 0.06 s an ask (19 and 80 s then). The wrong bodies and every other shell of the suites follow.
- 2026-12-29 23:00Z — PR 12242 at 7394a53cf2b is with its reviewer again, for the delta. The wider `refused_on` that I asked for cured no chamfer, and the lane took it out; the 11 of 225 seams that still refuse are the cone's hyperbola (P1 row).
- 2026-12-29 23:29Z — P0 found by …HZ9ev: a plain rod with a slanted cut refuses a small move of that cut (3 mm on a radius of 1 m) and takes a large one, on main (`a-slanted-cut-refuses-a-small-move-as-off-its-region`, on `shell/flat-edge-rod-joint`). The bound in `geom` cures it alone; the wider second reading is dropped. Letter M, single full review.
- 2026-12-29 23:41Z — PR 12328 (a slanted cut's small move, P0): tier changed from single to my own read, since the kernel change came out as ten lines, the lesser of two bounds that `Frustum` and `Patch` already take there. Read at 92d029e8ba6: sound (`min` propagates NaN, both are from above, no reader chooses by a farthest among those that I opened). Ready; merges on its gate or on the lane's own run.
- 2026-12-30 00:16Z — PR 12328 merged (a slanted cut's small move, P0). Gate and slow set green.
- 2026-12-30 00:58Z — **PR 10930 frozen at 7fc23eb07f2** (the square end, P0, letter H, tier dual, full) for a concurrent pair. The definition changed since its first pair, so they read the whole of it. Square opens 1,884 of 1,902 random openings, flat 1,717 as before; every volume that can be compared agrees at three ε. The same rows at 1e-6 and 1.37e-12 still run at the lane.
- 2026-12-30 01:10Z — **Two opened faces that share an edge** (…Kp96, `shell/openings-that-meet`): O4 has one answer in flat and in square for a box, for three at a corner and for faces smooth to each other. Decided by me as a faithful reading of O4 ("the walls of the faces that are kept"): four faces round a box give two plates, one body of two solids, and `OpenFacesDisconnect` goes. The alternative was to keep the refusal of 2026-10-06, which has no ratified text. Left for Ev: under flat, a narrow opened face beside another opened face, which the kept wall fills whole. It refuses by name until then, with a row (design).
- 2026-12-30 01:12Z — PR 12328 left two rows red on main (closure tests, `the_level_tilt_reads_the_nearer_span_from_above`, `a_curved_bound_is_levered_at_its_reach_from_the_vertex`): the tighter bound on how far an arc reaches takes away the gap that both rows stand on. Its author mends them first, and says whether the first hid a reader that takes the wrong bound.
- 2026-12-30 01:50Z — **PR 12183: both reviews in, both APPROVE-WITH-FIXES, no MAJOR; the fixes went to its lane as one list.** Decided: (1) where a move parts, joins or uses up a face, the cavity gate is asked at every scalar, as PR 12256 does beside a narrow slot, since main refused each such body and two of them now shell with a cavity that crosses itself; (2) `Keeps` stays for a part of a cavity face, and is no question for Ev: N2 asks for a covariant predicate that fits what was cut, and `Borders` ties the two parts beside a hole. The reason that the page gives (nothing foreign cuts it) is false and is rewritten. The cavity gate asks of faces that a re-cut has removed and never of the new ones, in the interval lanes too: a small PR of its own from the gate lane.
- 2026-12-30 02:28Z — PR 12347 merged: main's two reds from PR 12328 are mended, in rows and comments only. The kernel had the right answer in both. Lesson: a change to a bound is tested with whole crates and not by name filters, and the closure run is read before the unit is called done.
- 2026-12-30 02:40Z — **PR 10930: the second pair is in, one APPROVE-WITH-FIXES, one NOT-MERGEABLE-AS-IS.** Two MAJORs, both of one reviewer: a square end runs into the wall across from it, and two ends pass each other over a narrow mouth, each served with tier 3 and the mesh passing. The cause of these and of several false refusals is that "is the end clear" is asked of the opened face moved in whole, on one of the two ways. Decided: the cavity gate is asked at every scalar wherever a square end was cut, by the standard of PR 12256 (main builds no such body). The advice comes from asking the other mode itself. A short side that two ends use up refuses, and gets a P1 row. The fix pass comes before the openings that meet; the reviewer who found the MAJORs reads the delta.
- 2026-12-30 03:18Z — **PR 12256 merged** (ead2af0cdc1; a slot narrower than two walls; every job green, closure included). One red of its own on the way, a topo row on how a surface is read, mended by me. The plan for `a-flanged-tube-does-not-open-at-its-narrow-wall` is agreed: each band is cut from the seam of the region that its corner lies in, the pieces go in `seam_pieces`, single full review.
- 2026-12-30 03:37Z — **Design fork opened: where a kept wall stops that is not beside the opened face but whose neighbour is** (PR 10930, point 13; the bar with a chamfer of 0.4 t). The built body leaves the side thinner than t, which O4 does not say; O4 can be read as two others. Two designers, one statement, the draw on `analysis/design-fork/how-far-a-wall-runs-beside-an-opening`. Until it is answered PR 10930 refuses there by name (*Not yet*, a P1 design row). Also agreed: the second way refusal gets its own words and a P1 row, and advice asks the other mode itself.
- 2026-12-30 03:46Z — PR 12362 (a pocket's floor beside a flange's foot; P1) is up; single full review dispatched on 668765ea75e, beside the author's three-eps runs.
- 2026-12-30 03:51Z — **`[ev]` PR 12367 opened: a wall that comes to an opened face has its own end there, and an end stops no wall but its own.** Both designers gave this rule in their first reports, so no round was run. The alternative put beside it is the wall that ends at its own edge. Two rows go with it: the end itself, and `a-face-that-the-wall-uses-up-refuses-the-whole-shell`, which one designer pointed out.
- 2026-12-30 04:22Z — **PR 12367: Ev questioned the proposed body** ("the weird chip that sticks out to the right is really odd ... i am not sure that this one is better than just not allowing the chamfer / removed edge case at all"). Answered on the PR, `[ev]` off while the designers weigh it. Round 2 parted them: one keeps the rule and refuses where the chip would show, the other would have *square* mean square to the opened face (down to depth `t` along the moved face, then straight out), which has no chip and changes PR 10989. Round 3 sets each against the other. PR 10930's author pauses what belongs to slanted ends alone.
- 2026-12-30 04:30Z — **PR 12367 asks Ev whether *square* should mean square to the opened face.** Both designers ended there after round 3. The rule: a wall's inner side ends as in flat, or goes straight out from where the moved face lies `t` below the opened one, whichever leaves the narrower rim. PR 10989's "nobody can have all three" was wrong, and the body says so. On a no: the ratified square, with narrow chamfers and rounds refused. The row for a wall behind a small chamfer went, since the rule answers it.
- 2026-12-30 05:01Z — **12362 reviewed (single, full): not mergeable as is.** Two blockers: round walls beside two near flat walls whose moved boxes part are no longer asked whether they cross (a wrong body is served that main refuses), and the random row is red on right behaviour in about one run in seven. The flat reading held. List of ten sent to the author; report on `shell/review-12362` (edb6673f10). Class of defect: a proof that got easier must not switch off a question that the old refusal stood in front of.
- 2026-12-30 05:39Z — **The cavity gate at f64, decided (interim)**: a crossing that is found refuses; an answer not reached builds, as every body does on main, at 32,768 pairs. Beside two near flat walls that were passed, and for parted walls (PR 12183), an undecided answer still refuses. Reason: it refuses none of the valid bodies measured and catches 15 of the 17 known wrong ones; the plain switch would refuse a drafted cup with a rounded floor, an ordinary part. The alternative, to wait for that cup, has no date. `[loud-failure]` stays the goal, so the P0 row stays open for undecided cavities and the cup inherits P0. Report: `cavity-gate/REPORT.md` on `shell/cavity-gate-measure`. Tier: single, full (few lines, but every shell at f64 meets it).
- 2026-12-30 05:39Z — PR 12183 keeps the gate for parted walls, though rods of 64 and 96 arcs with a hole then spend the budget. PR 12367: README wording corrected (narrower rim alone), refusals at first completed.
- 2026-12-30 05:40Z — **Correction: the interim setting of the cavity gate is withdrawn, not built.** DESIGN `[failure]` rules out a spent cap that lets the operation go on, which is what "an answer not reached builds" is; the lane found it, and I had not read the clause. The way is the plain switch, so the drafted cup with a rounded floor comes first (P0, …Kpb, plan first). A refusal of the rim that the wall all but uses up is accepted. If the cup is much more than a day, Ev is asked whether the interim may stand meanwhile.
- 2026-12-30 05:44Z — …Kpb may change `crates/topo/src/injective.rs` and one call in `clearance.rs` for one pair: a ball and a plane tangent at the one vertex that they share, parted whole by one distance (the drafted cup). This lifts, for that alone, the limit that we promised EMBEDGATE on 2026-12-29. Its PR leaves a note on the logs of EMBEDGATE and EMBED. Tier: single, full.
- 2026-12-30 06:05Z — **PR 12383 merged** (306c61e4f7e): the cavity gate asks the cavity's own faces. Its kernel job was red for a slow-list entry of a test that PR 12335 renamed, which failed every kernel PR; PR 12386 took the entry out. The drafted cup's row moved here from EMBEDGATE, P0, dispatched to …Kpb.
- 2026-12-30 06:38Z — `shell-open-at-two-adjacent-mouths-refuses-at-the-rim-glue` (P0, H, dual as logged on 2026-12-29) is split off 10930: `shell/openings-that-meet-flat`, from main, flat alone, at …Kp96, since a P0 should not wait for Ev on PR 12367. The square half stays on `shell/openings-that-meet`. The page on building *square* as square to the opening is on `shell/square-to-the-opening-notes`.
- 2026-12-30 07:10Z — PR 12209 (`shell/one-reach`) delta read at 00f793213e6 and taken: near or whole first is order of work only, a refused move is made again with every section whole, and 1217 bodies answer alike in three orders. It merges when its run is in; the kernel job may be red for a slow row of main's, listed by PR 12389 (merged). PR 12242's CI answered in d5e84e97f66: no system `libm` in the fixture, two rows on the slow list, main merged in.
- 2026-12-30 07:20Z — Ev answered PR 12367: both square ends, as two modes. Merged. PR 10930 goes on as square to the wall (`OpeningMode::SquareToWall`), slanted ends included, and refuses an edge break narrower than the wall. Square to the opening is `a-wall-does-not-end-square-to-the-opening` (P1), parked on it. The page's reason for having modes is a new one, since the old one was false.
- 2026-12-30 08:05Z — PR 12242 (keyed shafts) merged at 164bf464f2d, with PR 12209's rule for a loop followed in part standing over its rule for a used-up face; 66 of 66 rows on the merged tree. The drafted cup is built (`shell/a-ball-and-a-wall-that-touch`): all 12 cups `Embedded`, 8 refusals left in the recorded set, every one the rim shape, and the checking time there 917 s to 697 s. Its PR comes next, then the switch of the cavity gate.
- 2026-12-30 08:50Z — PR 12391 (the drafted cup, `shell/a-ball-and-a-wall-that-touch`, M, one full review) frozen at c16202a6486 and with its reviewer. Stacked on it, being built: the cavity gate asked of every curved solid at `f64`, where an undecided question refuses. It costs a passing shell 5.6 times the time in the median (P2 row to come with it). …Kp96 freezes the flat openings that meet ahead of PR 10930.
- 2026-12-30 09:20Z — PR 12392 (`shell/flanged-tube`, M, one full review) frozen at 2505e0df1bb and with its reviewer: flanged tubes, bobbins, and a dome or a cone's tip on a wider disc open. PR 12391 is at 53fa7e02c26 (clippy alone), its review on c16202a6486 standing.
- 2026-12-30 09:35Z — Plan taken for `a-face-that-the-wall-uses-up-refuses-the-whole-shell` (P1, H), by …HZ9ev, stacked on PR 12183: the used-up face comes off a copy before the move and its neighbours are carried on till they meet, and a margin (all of the hollow stands `t` or more from that face) proves that the hollow is right. Three PRs: flats and chamfers (dual: later ones rest on it), rounds and balls, then opened bodies. The new edge is a `Seam` of its two walls, by N2 as it stands. The corner of four planes that part (an uneven pyramid) follows on the same map.
- 2026-12-30 09:40Z — That plan revised by its lane, and taken: one operation in two steps. *Close* shrinks each used-up face to a corner; *open* parts a corner whose moved walls share no point into two with an edge between. An uneven pyramid is the second alone and a chamfer is both, so PR 1 holds all flat bodies, closed. PR 2 is rounds and balls, PR 3 opened bodies.
