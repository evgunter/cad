# MSOLVE log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/msolve/plan.md`.

## Opened (2026-09-04)

Opened by the FIX orchestrator on Ev's steer (in-chat, PR 1731 thread:
DOCM "feels somewhat different — it's ok to open a successor unit to
S-MATE if that's what makes sense").

The five items below were measured or ruled during FIX's run and have
no owner: S-MATE closed while they were in flight, and DOCM inherited
the FILES rather than this class of question. Re-homed here by header
edit and `git mv`, ids unchanged.

Two things this program starts with that most do not:

- **A live defect with characterization rows already on main.** PR 1773
  pins the transform-blind solve as a known-wrong answer, with a header
  saying the fix DELETES the rows rather than updating them. They go red
  when item (1) is fixed; that is the signal, not a regression.
- **A ruling already made.** Ev ruled item (2) in on PR 1731, and the
  sequencing — the gate first — with it.

The territory overlap with DOCM is announced on their orchestrator PR,
not assumed. Nothing has been taken from them.

## Ruled and cut (2026-09-05)

Orchestrator's first session. Ev's rulings, in chat:

- **The gate's fix shape.** The plan's "`derived_offset` sibling that
  walks the input chain" is well-defined only for a pattern head; a
  bare transform is invisible in a mate's data (N1: no segment, so a
  mate through a transform is byte-identical to a mate on the
  instance). Three shapes weighed: (a) a transform mints a segment —
  rejected, it changes what a name IS and renames every entity
  downstream of every transform, in persisted documents too, against
  what `emit_union` and the measure door were built on; (b) the mate
  stores the node each side is read at, the measurement reference's
  shape — **ruled in**; (c) refuse a mate whose instance has a placing
  consumer until (b) lands — not needed once (b) is the unit. Ev's
  framing that decided it: a transform is represented only as a DAG
  parent of the thing it transforms; the operand IS that, provided the
  edge is A12's reading kind, not consuming (A10's roots).
- **Territory:** touch whatever, resolve conflicts as they come.
- **The first `[ev]` question** was already answered by
  `ASSEMBLY.md`'s A11 (5); withdrawn, no PR.
- The `DanglingHead` catch-all ruled in by this program (S-MATE's
  successor) as `MSOLVE-3`; AQ8's SKIP half stays Ev's, a short `[ev]`
  PR to come.

Cut: `MSOLVE-1` (spec `docs/MSOLVE-1-SPEC.md`), `MSOLVE-2` parked on
it, `MSOLVE-3` open; the three issues they answer parked on them. Two
items re-homed here by the 2026-09-04 sweep read and placed on the
slate (the memo key: a unit after 1; the lever's extent: an `[ev]`
question). Next: dispatch MSOLVE-1 on `msolve/1-mate-operand`.

## AQ8's SKIP half homed (2026-09-05)

Not an `[ev]` after all: PR 592's addendum comment carries Ev's 👍
ratifying option (b). The clause joins the weld half in `ASSEMBLY.md`;
`aq8-skip-half-is-cited-as-ratified-and-is-not` closed. Orchestrator
PR 1913 (spec and cut) merged.

## MSOLVE-1 dispatched, landed, in review (2026-09-05)

Dispatched on `msolve/1-mate-operand` against `docs/MSOLVE-1-SPEC.md`.
The lane took the two item-7 measurements first: the blindness was
never class-dependent (a residual tree edge refuses `Under` before any
pose exists, with or without the transform; only a DETERMINING fold
showed it), and it covers rotation (an x-π/6 transform tilts the placed
block, `Opposed` broken in the product, nothing refused). PR 1929
green on the full matrix at `03d812228`; the reference type is
`SitedRef` (`EntityRef` was taken by N4's arena key); one row's
expectation changed by the PR 1731 ruling (pattern-of-transform now
places). Style review and correctness arm dispatched on that head.
Findings reported outside the fence, placed at state-sync: `Node::Part
{ Instance(i) }` is a third identity-transparent node the walk refuses
(MSOLVE-2's decision); `Frame::rotate_then_translate` normalizes with a
bare `.normalize()` (filed here).

## MSOLVE-1 reviews adjudicated, fix pass dispatched (2026-09-05)

Style review: twenty findings, Q1–Q8 all exercised. Correctness arm:
APPROVE-WITH-FIXES, C1–C6 confirmed on documents of its own (non-axis
rotations, a gauge-side chain, a placed gauge frame with transforms on
both sides, the viewer end to end). One MAJOR, the suite's own: the
acceptance fixture's seat was an interpenetration (`b`'s axis on the
wrong side of the cap), so the gate refused the control too and A5's
"inconsistent pair refuses" was vacuous; the claim itself is true on a
physical seat. Ruled in the fix pass: the split door refuses TYPED, in
both directions, when a mate and its operand land on opposite sides of
a cut (the reading-edge twin of D-2's `SeveredEdge`; the kept-mate
direction was silently keeping a stale operand, the cut-mate direction
was refusing in the input's vocabulary); `DanglingHead.head` names the
node the walk stopped at, not a live instance; the product oracle pins
frame origins (rotation about the seat normal was invisible); a
non-commuting chain row; the viewer row seats a moved instance after
commit; doc rot from the rename swept. Carried to MSOLVE-2: the
`Placer`/`copy` duplication, the triple walk, splitting
`mate/member.rs`. Filed: the gate's `Vanished` on a mate read below a
pattern (here); an instance under two placing roots refusing `Naming`
at the gather, and `Transform` refusing a pattern's `Instances`
(`work/issues/`, no obvious owner).

## MSOLVE-1 MERGED (2026-09-05, PR 1929)

Fix pass green on the full matrix at `550a9f2`; merged without a
fresh run on the state-sync commit (docs and tracker only). What the
fix pass added beyond the reviews' letter: `SplitError::
OperandSeveredFromMate` runs after the cluster precondition and exempts
the interface crossing (a kept at-mint mate whose name lies wholly in
the cut re-anchors through the minted instance); a non-exhaustive
Python `split_err` match the new variant exposed. Item closed, spec
deleted into the ledger, `mate-solve-is-transform-blind` closed;
MSOLVE-2 and MSOLVE-4 un-parked. Next: dispatch MSOLVE-4 (spec on
main), write MSOLVE-2's spec against the walk as landed.

## MSOLVE-4 landed, in review (2026-09-05)

PR 1960 green on the full matrix at `b4764ea`. The spec's premise
verified on the tree: the memo has one reuse site and it matches only
`NodeResult::Ok`, so the fault's content does not feed the key. One
CHROME row's PREMISE was rewritten (it asserted the memo hazard as
its precondition and said so); the guard in `tree.rs` is gone with no
row needing it. Style review and correctness arm dispatched on that
head.

## MSOLVE-4: reviews re-dispatched on the integrated head (2026-09-06)

The two reviews dispatched on `b4764ea` died at their first tool call
on a session limit, and a day passed. Main moved 369 commits meanwhile
(among them the escalations channel beside verdicts in `eval/mod.rs`),
so the lane merged main first — one adjacency conflict beside
`verb_content_tag`, both sides kept verbatim, the memo reuse site and
the key's format tag untouched by main — and re-greened PR 1960 at
`4ea542d` on the full matrix. Style review and correctness arm
re-dispatched on that head, reviewing the tree that will merge rather
than the one that would not.

## MSOLVE-4 reviews adjudicated, fix pass dispatched (2026-09-06)

Correctness arm MERGEABLE: C1–C4 confirmed on CHROME's bench through
the viewer's own doors (blame and row agree at every step, two
different faults in succession never stale, a stale prior still reused
right by content), keys measured bit-identical on the corpus before
and after, the merge's one adjacency intact. Style: no MAJOR. Ruled
for the fix pass: the key format tag BUMPS to v6 and the prose
exception goes (the block's own purpose is an honest input-set version
for a future persistence; the spec's bit-for-bit clause is withdrawn);
one solve answer read once and fed per arm; the redundant-bit and
`None` docs corrected; the viewer row's assertion tightened; a
per-mate reuse row; the correctness probes adopted; the resolver stub
hoisted into the shared fixture. Filed: two tag functions for
`ContactClass` in the content key, and the eleven resolver-stub copies
(`work/issues/`).

## MSOLVE-4 MERGED (2026-09-06, PR 1960)

Fix pass green on the full matrix at `e1ede48`; a merge of main on
the state-sync commit re-ran the matrix green at `9885443` before the
merge. Item
closed, spec deleted into the ledger, `mate-memo-key-does-not-carry-
the-solve` closed. Next: MSOLVE-2 dispatched on `msolve/2-member-chain`
against the spec on main; MSOLVE-3 after it.

## MSOLVE-2 dispatched (2026-09-06)

`msolve/2-member-chain` cut from main in the same lane clone against
`docs/MSOLVE-2-SPEC.md`: the member chain through `Part {
Instance(i) }`, sibling distinctness at every level, one walk per
reference, `mate/member.rs` split out. (The preceding merge commit on
this branch carried the log's conflict markers; this commit resolves
them — merge-only, nothing rewritten.)

## MSOLVE-2 landed, in review (2026-09-06)

The lane opened PR 2039 and was cut off by a session limit while
polling; the one red was the Python mirror of the new
`MateFault::PartSelectsAnotherCopy`, which it finished on resumption.
Green on the full matrix at `75d975d`. What the build measured: two
inner siblings under ONE outer pattern are unbuildable (a pattern takes
one body), so A2(a) holds the outer index across two chains; an
inconsistent loop is built by naming a sibling lifted clear, because
the gate verifies geometry, not the folded frames; the gate's
`Vanished` on a mate read below a pattern reproduces one level deeper,
pinned. The viewer cannot author a `Part` node at all (no `AddPart`
op) — CHROME's, to be filed. Style review and correctness arm
dispatched on that head.

## MSOLVE-2 reviews adjudicated, fix pass dispatched (2026-09-06)

Correctness arm APPROVE-WITH-FIXES: C1–C5 confirmed on documents of
its own (two and three levels deep, transforms between and above,
circular and linear rules at non-identity indices, the viewer's real
rays), with one MAJOR the spec itself placed wrong: the `Part`-index
check lived in the offset, which runs only for a tree edge's first
mate, so a DECLARING mate whose `Part` gathers a different copy than
its name names was silently green — and the gate did not catch it,
because it looks the NAMED copy up and finds it seated while the body
the `Part` gathers floats. Ruled: the per-reference checks that need
evaluation (the `Part`'s index against the name, the index against
the count) move to the solve's own walk site, for every reference of
every mate, refusing typed there; the offset keeps the arithmetic.
Style: no MAJOR; the loop rows never folded a non-identity outer map
(fixed with the reviewer's rows), two spellings of "which mates weld"
collapsed, the copied test helpers hoisted beside the shared oracle.

## MSOLVE-2 MERGED (2026-09-06, PR 2039)

Fix pass green on the full matrix at `ef8926c`. Item closed, spec
deleted into the ledger, `nested-pattern-mate-heads-refuse` closed —
the PR 1731 ruling is fully landed. One consequence the fix pass
stated: a mate the per-reference checks refuse still welds its
cluster (the partition is structural), so an instance no pair reaches
rides its cluster's recorded frame with the mate's row red, as a
dangling head already does. Next: MSOLVE-3 on
`msolve/3-placer-refused`.

## MSOLVE-3 dispatched (2026-09-06)

MSOLVE-2 merged (PR 2039, `6dff151`). `msolve/3-placer-refused` cut
from main in the same lane clone against `docs/MSOLVE-3-SPEC.md`,
which predates MSOLVE-2's move of the count check to
`check_reference`; the lane reads the tree as it is. Slate after it:
the gate's `Vanished` below a pattern, the lever's extent (`[ev]`),
the remap-inference record correction.

## MSOLVE-3 landed, in review (2026-09-06)

PR 2081 green on the full matrix at `885d257` (one red on the way: a
`rotate_then_translate` caller in `demos/tour`, outside the first
sweep's `crates/` scope — the repo's four workspaces have no local
script that builds them all, stated in the PR). What the build
measured: `check_reference` keeps `eval_count` for its two counts
because the whole-node door would refuse a mate onto copy 0 of a
broken pattern (a change to admission, out of scope); the carried
refusal is an `Arc`-newtype over `NodeErrorKind` because the fault
types derive `Clone`+`PartialEq` and the kernel error type cannot; the
rider reaches no viewer call site at all. Style review and
correctness arm dispatched on that head.

## MSOLVE-3 reviews adjudicated, fix pass dispatched (2026-09-06)

Correctness arm APPROVE-WITH-FIXES: C1–C5 confirmed with the carried
kinds byte-identical to the placer's own on eight probes; three
MINORs — the datum road attributed the datum's slot refusal to the
pattern (ruled: `placer` names the refusing node, the datum when its
slots refuse), a blanket `From<NodeErrorKind> for EditError` that
turned any node error into "the placement axis is unusable" (the
catch-all shape reopened one door over; ruled out), and no Python row
for the carried error. Style: no MAJOR; the `need_*` slot readers
copied into `mate/`, a hand-spelled `WrongOperand` payload the one
row that could catch it did not compare, the untested explicit-rule
arm, doc rot in `topo/src/query.rs` and the role lists. Filed: the
four-workspace build hazard (CIW) and the `names/{flush,select}.rs`
`map_err(|_| ..)` discards (SEAT), `work/issues/`.

## MSOLVE-3 MERGED (2026-09-06, PR 2081)

Fix pass green on the full matrix at `8a72887` (one red on the way:
the rider row's axis-length probes assumed the default band; they come
from the run's own band now). Item closed, spec deleted into the
ledger, the catch-all finding and the placement rider closed. The
slate that remains: the gate's `Vanished` on a mate read below a
pattern, the lever's extent (`[ev]`), the remap-inference record
correction.

## Remap-inference record correction closed (2026-09-06)

`mate1-sweep-inferred-a-remap-from-a-refuted-reachability` closed as
a record correction: the finding is the record, its (b)-SKIP premise
is ratified since PR 1914, and no code moves. Slate after MSOLVE-3
merges: the gate's `Vanished` below a pattern (next unit) and the
lever's extent (`[ev]`).

## MSOLVE-5 specified (2026-09-06)

The gate's `Vanished` below a pattern is a unit: `docs/MSOLVE-5-
SPEC.md`. Ruled as a change to what the refusal says, not to what is
admitted — the master-spelling pin in `mate1_member_vocab.rs` is
ratified and keeps refusing; the gate asks the operand's own table
first, so `Vanished` means vanished and a name spelled at a non-root
refuses `ReadBelowARoot { at }`. No consumer walk. The dead `NodeGone`
arm goes with it. Minting on copy 0 instead would reopen the pin and
is not asked. Dispatches from main once PR 2081 is in.

## MSOLVE-3 merged; MSOLVE-5 dispatched (2026-09-06)

PR 2081 merged at `4568d7d` on a full green matrix. The lane clone
cut `msolve/5-read-below-a-root` from main against `docs/MSOLVE-5-
SPEC.md` (read from this branch until it lands; the lane merges main
before its first push). The lever's extent is up on `[ev]` PR 2086.

## MSOLVE-5 stop clause hit and ruled (2026-09-06)

The lane (PR 2090, draft) reached the spec's third bullet with a real
document: a mate reference naming a root instance's BODY is admitted
at the door, placed by the walk, and at the gate the operand's table
answers, `at` is a root, and the product is silent — because
`carry_names` drops body rows. Ruled: the operand's entry decides its
kind before the root question is asked — a non-face entry refuses
`NotAFace { kind }` wherever it is read (the product's own answer for
a non-face row it holds; a body never mints), a face entry at a
non-root refuses `ReadBelowARoot { at }`, and a face entry at a root
with the product silent is unreachable by construction and says so
at the arm. Inside the fence; `NotAFace`'s meaning unchanged. The
lane un-drafts and drives CI.

## MSOLVE-5 landed, in review (2026-09-06)

PR 2090 green at job level on `bc8a1ab` (the first run on that head
was cancelled by the un-draft's concurrency rule; its `gate ok` reads
failure for that reason only). What the build measured: the operand's
table is read through the same door the interrogation functions use;
`NodeGone` had no constructing site; the arm is authorable from
Python through `placed_union(transform(...))`, so the Python row is
real. Style review and correctness arm dispatched on that head.

## MSOLVE-5 reviews adjudicated, fix pass dispatched (2026-09-06)

Correctness arm APPROVE-WITH-FIXES: C1, C3, C4 confirmed (the solve
and the product bit-identical to main on the issue's document — the
one differing line is the unminted row's `why`); C2 PARTIAL, one
MAJOR: a TIED non-face entry at the operand skips the kind question
and answers `ReadBelowARoot` where the ruling says `NotAFace`
(reachable through a split part's `TieRows`). Ruled: the kind comes
from `name.kind`, which the table enforces for every candidate. Style:
no MAJOR; the operand's table read by a hand match instead of
`interrogate::value_of`; `Vanished`'s sentence not moved with its
meaning; `ReadBelowARoot`'s sentence claiming a spelling the code
never computed (the correctness arm's empty-boolean and discarded-half
probes show the product may hold no trace at all); arm 4 and the
not-live arm held by sentence, the latter with the wrong reason (the
gather's Pass 1 refuses a poisoned root, not the solve); message
substrings copied four times. Probes adopted: P1, P4, P6, P9b. Filed
(`work/issues/`): the split root whose tie spans both halves refuses
the gather (`carry_names` `DuplicateName`), and the assembly door's
"only the head is raised" follow-up that lived in a comment.

## MSOLVE-5 MERGED (2026-09-06, PR 2090)

Fix pass green on the full matrix at `ae78e6e` (one run, no cancelled
twin). Item closed, spec deleted into the ledger, the gate issue
closed. Filed on the way: the tie-before-kind asymmetry between the
product's own rows and the operand's (`work/issues/`). The slate that
remains: the lever's extent, asked on `[ev]` PR 2086.

## The lever's extent asked (2026-09-06)

`mate-lever-needs-the-parts-extent` is next in line and is a schema
question before it is a unit, so it goes to Ev as an `[ev]` PR with
three shapes weighed — the extent authored beside the datum, the
extent resolved from the mated part's own body, or E3's amendment
revised to keep the session box at the mate site — and the second
recommended: `InstantiatePart` is a leaf whose body is
placement-independent, so its reach from the part-local origin is a
function of pinned content and reaches the solve without a
wire-format change. `needs_ev: true` on the item.

## The lever ruled; MSOLVE-6 specified and dispatched (2026-09-07)

Ev ruled option B on PR 2086 after a reminder of A11's context (the
five rules; "nothing in the walk is evaluated"; A11 never spoke of
the lever's source). `docs/MSOLVE-6-SPEC.md`: the lever is
`(R_a + ‖a.origin‖) + (R_b + ‖b.origin‖) + Σ|authored lengths|`, each
`R` the part body's reach from its own origin through the measure
site's `reach_of`, read through one trait the evaluation implements
lazily over the `PartCache`; the metre and the micron floor retire;
A11 gains one sentence. Stop clauses: a corpus part with a face no
bound can be stated for; a k-lint or decision-log row moved by
evaluating a part before the first node. Rides PR 2086 with the
ruling; the lane reads the spec from this branch until it lands.

## MSOLVE-6 stopped on the edit door's maintenance (2026-09-07)

The lane built the unit (PR 2116, draft: the reach module, the lever
formula, the retired constants, the doors, the docs) and stopped on
clause (iii): `reconcile`, the keying maintenance `edit::apply` runs,
solves the PRIOR document to preserve a split cluster's gauge pose,
and the edit door holds no resolver. Two `asm_r2a` rows measure it
(a re-minted frame at z = 4 instead of the solved z = 5). A design
fork — the edit door's purity, or the maintenance's home, or a
stamped extent beside the pin — so it goes to Ev as
`reconcile-solves-with-no-resolver` on an `[ev]` PR, with the edit
door taking a reach recommended. The lane holds on its branch.

## The edit door ruled; MSOLVE-6 resumes (2026-09-08)

Ev ruled (a) with the replay refinement on PR 2118, after three
questions: how it relates to 2086 (the same B, one solve site
further in), whether a stamped extent is a cache that drifts (it is
derived from content-addressed data and checked at evaluation, but
it is still a derived geometric fact in the recipe), and which is
cleaner ignoring churn (the edit door taking the reach, with the log
carrying the maintenance's frames so replay never solves — the
orchestrator's honest answer reversed its own (h) lean). The spec
gained its amendment section; the lane resumes on PR 2116.

## Announced from LIB (2026-09-09): a derive word on `MateSide`, `AxisSense` and `MateRole`

LIB-MIRROR (PR #2271) adds `Hash` to `MateSide` (`mate.rs:84`), `AxisSense` (`mate.rs:144`) and `MateRole` (`mate/solve.rs:43`) so the Python tag mirrors match their Rust derives under Ev's (A) ruling on `[ev]` #2265; no solver behaviour and no serde spelling changes.

## MSOLVE-6 landed, in review (2026-09-12)

The lane died twice on model limits (2026-09-08, 01:45Z and ~03:20Z)
after pushing the whole unit — the lever, the reach trait and door,
the edit door taking the reach, `LoggedEdit` and the replay doors,
the retired constants, ~400 call sites — and the orchestrator's
session idled until 2026-09-12. Resumed that day: main had moved 474
merged PRs, the lane merged it (2,420 commits) into
`msolve/6-part-extent`, and PR 2116 is job-level green at `21f5a65`
(39 checks; CI grew a corrupt-input job and a viewer montage lane in
the interval). What the build measured, beyond the spec: the bracket
read lives under `EvalScalar` in the eval adapter after the
bounds-allowlist gate refused a compound bound in `mate/` (ruled: no
allowlist entry); `split` and `inline` take a resolver rather than a
reach because the maintenance of a split's own rebinds levers on the
part the split is minting; the edit refuses only where the prior
solve reached NO verdict and records `Split { frame: None }` where it
decided there is no pose (deviation 2, argued in the PR). Style review
and correctness arm dispatched on that head. Five items were routed
onto this slate by EVAL and LIB in the interval (the `FromFace` mate
frame arm under Ev's ruling (F) on PR 2256; three levered clash
margins with their arm invisible; the flat-index `Part` over a nested
pattern at `check_reference`; `axis_datum`'s seat; the per-check
nominal environment) — triaged after this unit's review.

## The routed items triaged (2026-09-12)

Five items reached this slate from EVAL, LIB and FIX while the
orchestrator idled. Triaged into three units after MSOLVE-6, in
`plan.md`: MSOLVE-7 gathers the three `member.rs` findings (the
nested-pattern flat index at `check_reference`, `axis_datum`'s seat,
the per-check nominal environment); MSOLVE-8 is the three levered
clash margins with their arm invisible, with the radians-vs-pure-number
decision the item names; MSOLVE-9 is the `FromFace` mate-frame arm
under Ev's ruling (F) on PR 2256, last, on MSOLVE-6's reach road. The
exit walk moves behind them.

## MSOLVE-6 reviews adjudicated, fix pass dispatched (2026-09-12)

Correctness arm PASS with MINORs: C1 the lever bounds the true reach
on six fixture parts (exact on all-line bodies, 24 % loose on the
cylinder by the documented rim bound); C2 by construction plus the
113 pose-pinning rows (main not rebuilt — disk); C3 typed on every
road; C4 the census; C5 replay store-free and the reach asked only
when a gauge moves (4 asks on a 3-instance chain: two pairs, two
parts). Findings: a recorded maintenance row's frame is trusted
bytes at load (a reflection loads; `SetPlacement` of it refuses);
`unsolved_because`'s document-wide fallback could attribute another
cluster's fault and, for a decided kind, PROCEED — dead in practice,
ruled fixed by dropping the fallback and refusing `fault: None` as
the typed invariant-excluded report; no interval-lane row for the
bracket read (P2b adopted). Style: no MAJOR of its own; the
`Applied.maintenance` and README premises now false; nine spellings
of "a reach from a resolver"; the lever sum formed twice; five replay
loops; two knobs for three states in `apply_maintaining`; a
`PartialEq<DocEdit>` in `src` for a test; the archaeology in
`lever_arm`'s doc (ruled: discipline §4 over the spec's "keep the
story"); `PosesOfAnotherDocument` filed as decided (ruled: refuse).
Twenty-seven items to the lane.

## MSOLVE-6 lane resumed; six routed items triaged (2026-09-19)

The implementer lane died on a session limit on 2026-09-12 with the
whole 27-item fix pass committed locally (two commits over a merge
with main) and nothing pushed; PR 2116 sat at `21f5a65ec` for a week
while main moved 3506 commits and went `dirty`. Resumed 2026-09-19:
push first, merge main again (EDIT's typed mate head, PR 2799, lands
in the same files), the full verification as a fresh head, the PR
body's fix-pass section, green at job level, then the head to this
orchestrator for the item 1/2/4/8/10/11 spot-check and the merge.

Six items reached `work/msolve/` from other programs while the
orchestrator was idle. Two closed at triage as records (the stale
`tree.rs` citation in the closed memo-key row, and MSOLVE-5's three
kind rows that EDIT's typed head made unwritable — ruled: an ordering
over one question is empty, nothing replaces it). `MatePrimitive`'s
missing `deny_unknown_fields` joins MSOLVE-7's lane; `coset.rs`'s
unit-direction witness and the `MateFault` subject row join MSOLVE-8's
(ruled: no `subject()`, a sentence on the enum naming its two
consumers and the `Band`/`PosesOfAnotherDocument` asymmetry); the
clocking row splits — the static `FrameCoincidence`+clocking refusal
at `AddMate` is MSOLVE-10, the roll convention rides MSOLVE-9's spec.
`plan.md` items 13–16.
## MSOLVE-6 MERGED (2026-09-19, PR 2116)

The lever is the mated parts' own extent, and the edit door takes the
reach with the log recording the maintenance. Reviews on `21f5a65ec`
(correctness PASS with MINORs, style no MAJOR); the twenty-seven-item
fix pass landed after the lane's session limit reset, over two merges
with main (3506 commits, then 32: EDIT's typed mate head, DM7's mated
deletes, the drafts row) and one CI round for four callers main added
and the `deny_unknown_fields` census tally (two new sites in `edit.rs`,
one in `mate/solve.rs` — a re-baseline, the sibling row passing).
Orchestrator spot-check on the diff: the row-frame walk and the
`SetPlacement` door share `Frame::admission_fault`; `unsolved_because`
reads the gauge's own fault and `None` refuses; `PosesOfAnotherDocument`
refuses; one `PartReach::with_resolver` at every resolver-only door;
`mate_coset` takes the arm; one `replay_entry` behind five replays.
Spec into the ledger at the unit head. Closes the lever item and the
reconcile fork. Next: MSOLVE-7 (member.rs residue + the `MatePrimitive`
wire hole), then MSOLVE-8, -9, -10 per `plan.md`.

## MSOLVE-7 reviews adjudicated, fix pass dispatched (2026-09-19)

PR 2885, head `6e27dac6a`. Correctness arm: C1–C4 HOLD (the offset
is the document's nominal parameter bit for bit and follows a
`SetDocParamValue`; the dangling-transform seat is the transform on
both roads; 219 mate rows unchanged at three ε; the stray key refuses
at the load door and loaded before the attribute). One MINOR: a
transform over a DATUM as a circular pattern's axis is reachable
through `apply`, and there the derivation still seats `WrongOperand`
at the pattern while the evaluation seats it at the transform — the
unit's own "live transform" row asserts one road on a fixture the
evaluation refuses. Ruled: the unit's thesis is one seat, so that
shape is seated at the transform through the one classifier, not a
copied rule, with both roads on the row. Style: no MAJOR; the
evaluator builds its nominal environment and then calls the solve,
which builds a second (the class this unit closes, open at its own
boundary — ruled: a crate-private solve entry that takes the
evaluator's environment); the eight-parameter `solve_cluster` behind
a clippy allow (ruled: a per-solve context, which the spec's "no
cache that outlives the solve" never forbade); the seated pair spelled
three ways; `node_value_kind` taking an id and its node; the A1 scan
row's vacuous-green shapes; the environment sentence restated six
times beside its new home; debug-string asserts; a stale
`PlacerRefused::placer` doc. Thirteen items to the lane; two rows to
file (the maintenance half of `solve.rs`, the `null` spelling of a
unit variant).
## MSOLVE-7 MERGED (2026-09-19, PR 2885)

The member walk's residue: one nominal environment per solve, handed
in by the evaluator; the axis operand's refusals seated where the
evaluation seats them through one classifier; the flat index's
account closed by citation; the mate wire's one `deny_unknown_fields`
hole closed. Reviews on `6e27dac6a` (correctness PASS with one MINOR,
style no MAJOR); the thirteen-item fix pass landed in one push over
one merge with main. Orchestrator spot-check on the diff: `evaluate`
→ `solve_with_env`; the `Solve` context; `node_value_kind` by id
tracking the placer; seven both-roads seat rows; the A1 pin naming
its functions. Spec into the ledger at the unit head. Closes the four
items; four rows filed (three here, one on WIRE). Next: MSOLVE-8
(`docs/MSOLVE-8-SPEC.md`, on the orchestrator branch), then -9, -10.

## MSOLVE-8 dispatched; MSOLVE-9 spec and A11 sentence to Ev (2026-09-19)

MSOLVE-8's lane launched from main after PR 2894 landed its spec.
MSOLVE-9 — Ev's (F) on PR 2256 — drafted as a design unit: the arm
resolves on MSOLVE-6's reach road (a cached part is its own product
and name table in part coordinates, so `MateReach` grows `face_pose`
and no placement pull-back is needed), the part-local name and the
`reference` rule stated, the memo key carries the part's pin. A11
rule 5's inputs sentence is the one ratified text that moves; DESIGN.md
carries no A11 sentence (measured). Both on an `[ev]` PR, waiting for
Ev's word; the unit dispatches after that merge and after MSOLVE-8.

## MSOLVE-8 reviews adjudicated, fix pass dispatched (2026-09-20)

PR 2896, head `f3896c554`. Correctness arm: C1, C3, C4 HOLD (the
three residuals re-derived from the frames bit for bit; 266 mate rows
unchanged at three ε; `Band` reaches every row and
`PosesOfAnotherDocument` none, measured). C2 PARTIAL with one MAJOR:
the planar-pair line is minted under a second decision
(`‖(n1×n2)·arm‖`) that differs from `parallel`'s (`‖n1×n2‖·arm`) by
up to two ulps, so at the escalate boundary ten door-built two-rest
documents that were UNDER on main now refuse `Indeterminate` — a
verdict move, which the spec calls a finding. Ruled: one decision —
`parallel` decides the levered cross product's length through the
normalizing constructor under its own name and returns the witness
it minted, so the planar-pair site takes the direction the predicate
decided and `mate_planar_pair_line` retires. MINOR: the aim is
decided three times per mate where main decided twice, under one
funnel name, because the lane's deviation 1 re-mints the axis under
`point_at`'s name instead of taking the frame witness — and the spec's
stop clause named that condition; the lane argued past it (recorded
as a process lapse). Ruled: the door goes in geom-core after all — a
`point_at` sibling returning the `OrthoFrame` it already builds, with
`point_at` its `to_affine`, announced on SCALAR's tracker (the row
the lane filed closes as done by this unit); `MateFrame::frame` takes
it, the copied refusal projection, the dead side-A map and the third
band build go. Style: `Contradictory`'s `clash` stored beside the
lever's halves (ruled: one closed `Clash { Structural, Length,
Levered(Lever) }`, the string compare on `MATE_MEMBER_EMPTY` with it);
`derived_direction` mapping a decided zero to the in-band escalation
(ruled: the frame ladder's own vocabulary under `MateFault::Frame`);
two raising sites bypassing the one home for a levered margin; a
second copy of the no-mate asymmetry on the enum; a hand-kept caller
list; "thirty-two" counting nothing; rows that cannot go red. The
Roll/Residual arms print different levers (the mate's own vs the
fold's) — ruled honest, each the arm its predicate was decided over,
stated at the type. Twenty-two items to the lane; one row to file
(`LeverRefusal` mirroring `ReachRefusal`).
## MSOLVE-8 MERGED (2026-09-20, PR 2896)

The typed lever and the closed `Clash`; the coset's directions as
`UnitVec3` with `parallel` deciding once and returning its witness;
`MateFrame::frame` over geom-core's new `point_at_frame` (the fence
widened by that one door, announced on SCALAR's tracker); the
`MateFault` consumer sentence. Reviews on `f3896c554` (correctness
one MAJOR — the planar-pair line's second decision refused under its own name at
the boundary — and one MINOR, the aim decided three times per mate;
style no MAJOR); the twenty-two-item fix pass landed in one push,
the lane's argued-past stop clause reversed by ruling. Orchestrator
spot-check on the diff: `parallel`'s one decision, `mate_planar_pair_
line` gone; `point_at` = `point_at_frame(..).to_affine()`; `Clash`
without the string compare; the aim-count row at two per mate. Spec
into the ledger at the unit head. Closes the three items; two rows
filed here. Next: MSOLVE-9 waits on Ev's word on PR 2895; MSOLVE-10
(the static clocking refusal at `AddMate`) specs next.
## MSOLVE-10 reviews adjudicated; fix pass to the lane (2026-09-20)

Lane's head `7534c8854` on PR 2913, CI green. Style review (nineteen
findings, six MAJOR) and a correctness arm whose probe rows the
orchestrator ran after the arm hung on its own cargo call: C1 the
door's fault equals the solve's on a bypass road to the bit (arm
`0x400b988e1409212e`), C4 a rider asks the reach once per part in
document order and every other row asks nothing, the band's edges
agree at mid-band, zero and escalate, `Rebind` onto a non-member is
admitted and the solve refuses `DanglingHead` after it (N5, as the
PR said). Rulings. (1) "Never enters the document" is retired: the
load door's snapshot walk asks only the non-finite predicate, and it
stays that way — THE DOORS DECIDE EDITS AND THE SOLVE DECIDES STATES;
a state that comes to hold a per-mate fault (a rebind-stranded head,
a shrunk pattern, a doctored snapshot) is the solve's at evaluation,
and a `save` that refused states the doors produced would be a trap.
Every sentence becomes "refused at the insert door", the A11 clause
with it (so worded it elaborates and lands with the unit), one row
pins the snapshot road, the lane's Band finding is re-premised.
(2) The pair the fold never reads — two members over one instance,
the copies pair — carries a datum the solve never decides and the
door now refuses; ruled the door's (which pairs the fold reads is a
cluster fact), not the stop clause, disclosed in the corpus row and
the claim text. A loop-closing mate IS read (measured: door equals
solve). (3) The viewer's second match over the table's static gaps
goes; one `table_gap` beside `class_admission` in `mate.rs`, read by
`mate_coset` and the tool — the fence widened by that one pub fn.
(4) `admit_mate` restated the solve's first loop and `admit_pair`'s
self-mate arm was dead at the fold — one shared per-reference prefix.
(5) Three comments called `Maintain::Never` the re-apply arm; it
refuses at the maintenance and `Recorded` re-applies — the two replay
rules stated together, the lever's answer a named type. Nine MINOR.
## MSOLVE-9 ratified by Ev (2026-09-20, PR 2895)

Ev's word on the `[ev]` PR ("lgtm"): A11 rule 5's inputs sentence —
the solve's inputs are the document plus its mated parts'
evaluations, two answers crossing one door asked lazily per pair, the
extent as the lever and a `FromFace` frame as the face's canonical
pose in part coordinates, nothing stored twice — and
`docs/MSOLVE-9-SPEC.md` are on main at `5530c0633`. The unit
dispatches from main once MSOLVE-10 merges (PR 2913 in its fix-pass
CI), since both rewrite `mate/solve.rs`. LIB's
`no-door-mints-mate-frame-from-face` follows by announcement.

## MSOLVE-10 MERGED (2026-09-20, PR 2913)

The insert door asks the solve's own per-mate admission
(`admit_mate`) and refuses `EditError::MateRefused` with the solve's
fault unaltered; the table's static gaps have one home
(`mate::table_gap`, the fence widened by that one pub fn); one
per-reference prefix (`check_references`) for the solve's first loop
and the door; the lever a named `LeverArm`; `Maintain::reach` states
the two replay rules once; `DocEdit::writes_a_mates_datum` pins that
the mate insert is the one edit writing a datum. Reviews on
`7534c8854` (style six MAJOR, the correctness arm's probes run by the
orchestrator after the arm hung: door equals solve to the bit, the
reach asked once per part, the band's edges agreeing); the fix pass
landed in one push plus the census disposition of `table_gap` and a
merge of main after PR 2895 conflicted `ASSEMBLY.md`. Orchestrator
spot-check on the diff: the five rulings as ruled; one residue (a
copied gap string as a fallback) fixed in the census push. Principle
settled and written into A11 rule 1 as an elaboration: the doors
decide edits, the solve decides states. Spec into the ledger at the
unit head. Closes `mate-clocking-has-no-gui-path` (both halves
recorded); files `mate-band-fault-unreachable-on-a-mate`. Next:
MSOLVE-9 dispatches from main; the exit walk's rows 10–11 close.


## MSOLVE-9 dispatched (2026-09-20)

Lane on `msolve/9-from-face` from main at `354ba67f6` (MSOLVE-10
in), spec as ratified on PR 2895, with the orchestrator's notes on
what MSOLVE-10 changed under it: a `FromFace` side is resolved at the
insert door through the reach the door holds before `mate_coset`
reads the frame and before the lever is formed, and DECLINED on
replay exactly as the rider's lever is (the datum alone decided, the
next solve decides the face); a face that moves or vanishes after
insert is the solve's at evaluation (the doors decide edits, the
solve decides states). Exit walk: row 11 MET on PR 2913, row 10 in
flight. The walk goes to Ev as PROPOSED when MSOLVE-9 merges.

## Announced seam from DOOR (2026-09-21) — PR 2984

**`crates/editor-core/src/mate/member.rs`, one line.** DOOR's
`the-third-datum-axis-phrase-lives-in-mate-member`: `axis_datum`'s
`expected:` was the literal `"datum axis"` and is now
`crate::eval::phrase::DATUM_AXIS`, the const composed at compile time
from the family word so the phrase and the `found:` word beside it
cannot drift. WIRE retired its two copies onto it earlier; **this was
the third and last in the tree**, re-derived as a measurement rather
than inherited from the row.

**No refusal text moves.** The const expands to exactly `"datum axis"`,
verified through `concat!(family_word!(datum), " axis")` before the
change landed, so every assertion on that sentence stays green by
construction — including your `msolve3_placer_refused` rows.

**One thing to know about your unit tests in that module.** Four of
`member.rs`'s eight rows build their expectation from the const while
the source held a literal, so they were discriminating the gap between
the two — proved by mutation: drifting the literal turned exactly those
four red. **That gap is now closed, so those four no longer discriminate
the phrase's value**; both sides are the same const. This is correct and
is the point of one home, but it means the only things in the tree still
pinning the user-visible sentence are two literals in
`crates/editor-core/tests/` (`lib_tube_node.rs`'s `expected: "datum
axis"` pattern and `msolve3_placer_refused.rs`'s `contains` check).
**Those must stay literals** — a test naming the const could never catch
a change to the const's expansion. The `phrase` module's rule is about
construction sites and does not reach test assertions.

`found:` is untouched and was already right — it comes from
`crate::eval::node_value_kind`. The row explicitly fenced off the
`node_operand`/`axis_datum` refactor, and the lane did not widen into
it; the residue is filed on WIRE's slate as
`node-operand-has-one-consumer-where-axis-datum-is-the-same-door`, where
it records that the two doors **disagree about the seat** —
`node_operand` drops what `node_value_kind` answers with, `axis_datum`
carries it per MSOLVE-7. Worth your read, since half of it is your file.

Signed (DOOR orchestrator).

## 2026-09-24 — seam note from CHROME (`chrome/subset-policy`)

That branch adds no conflict with #2934 (`msolve/9-from-face`) beyond
the four it already has against main. `MateFault::FaceUnresolved` lands
in `tree.rs`'s `blamed_mates`/`repaired_at`, which were exhaustive
before and to which #2934 already adds the arm. The CHROME branch adds
no `MateFault` match. It does rewrite `MateTool::proposal`'s class door
as a `match` over `ClassAdmission`, a few lines below #2934's signature
change. It merges cleanly, but the merged `proposal` wants a compile.

(CHROME implementer lane, chrome/subset-policy)
## MSOLVE-9 resumed on Opus; the wire amended; review tier DUAL (2026-09-24)

The MSOLVE-9 lane stopped on a usage limit on 2026-09-20 with PR 2934
open at `24643410b` and its run red four ways, all the unit's: the
tour's `FromFace` insert through a refusing reach, an unswept
`lever_arm()` caller behind `interval`, the float-lint gate on
`mate.rs`, one ruff error. The branch also conflicts with main in
`mate/solve.rs` and the MSOLVE-10 rows. A fresh lane carries it on
Opus (Ev, 2026-09-23: every phase runs on Opus), from the pushed head
and the PR body.

**The spec's wire sentence is amended on the unit branch**
(`bc3b8c55a`): `MateFrame` is externally tagged, no reader accepts the
pre-arm bare frame, and the tracked documents that carry a mate are
regenerated. The untagged read the spec cited as precedent was retired
by Ev's ruling on PR 3123 (backward compatibility with older files is
a reason to remove code), and PR 2702's `persist-no-backtracking` gate
refuses the attribute under `editor-core`. PORT filed it here;
it rides with MSOLVE-9. The spec is this program's, not text Ev
signed: #2895 ratified A11 rule 5's sentence, and said the spec rode
along for reading.

**Review tier: DUAL** (`memories/orchestration-model.md`, protocol
`docs/DUAL-REVIEW-PROTOCOL.md`). The unit changes a public type, the
save format of every document that holds a mate, and the memo key's
format; that is broad and hard to undo.

Triage of three rows routed here while the orchestrator was idle:
the untagged-wire row rides with MSOLVE-9; PROPS's escalation row and
CHROME's `PlacerRefused` siting row become MSOLVE-11, specced after
MSOLVE-9 merges (`plan.md` items 17–18). DOOR's note on
`mate/member.rs` read: no refusal text moved, and the two literal
assertions it names stay literals.

The exit walk's draft leaves the orchestrator branch before this
state-sync merges, since a draft walk on main would carry the status
line Ev ruled out of diffs (2026-09-21). It stands at `b9e6ca0ebf8bf62eed493ab65f25584ca86486b1`
(rows 1–9 and 11 MET, row 10 in flight) and returns in the `[ev]`
PR that asks for its ratification once MSOLVE-9 and MSOLVE-11 merge.

## MSOLVE-11 specced (2026-09-24)

`docs/MSOLVE-11-SPEC.md`, written while the MSOLVE-9 lane works. Two
measurements shaped it. `k_stats::Detached` is deliberately not
`Clone`, so each solve decision gets exactly one home: the mate whose
answer it decided. The fold's additions go to the added mate, and a
pair's own verdicts go to the mate `Under` already names. And
`coset::parallel`'s hand-minted escalation is reached only by a
non-finite lever arm, since `|u × v · arm| ≤ arm` for unit witnesses.
That arm skews every levered predicate silently, so the fix is a
finite arm by construction at its one formation door, and the minted
`Indeterminate` becomes unreachable rather than re-routed. Review
tier: single, full.

## MSOLVE-9 dual review adjudicated; fix pass to the lane (2026-09-24)

PR 2934 frozen at `7cf04d8ee` (run 35955846813 green, the full
matrix). Dual review under `docs/DUAL-REVIEW-PROTOCOL.md`, run
sequentially under its late-trigger fallback: about 4.7 GB free holds
one build at a time, and one worktree shared by two concurrent
reviewers would let one's broken probe break the other's build. Same
frozen head, identical briefs. Both returned APPROVE-WITH-FIXES; both
executed C1, C2, C3 and notes (a) and (b) as holding. The one MAJOR
(R1) was raised by R2 at NOTE: a face frame refuses `Unpinned` on
every analysis lane while the viewer now authors only face frames.
Ruled honest — the pose follows the part's parameters and the solve
decides at nominal, so a Dual's real part would drop the pose's
sensitivity and a pinned Interval would certify a face that moves —
and owed disclosure at every door plus a P1 row. Bilateral MINORs:
the memo key's "iff" is an over-approximation (sound; the claims
re-worded, a row pins it); `FaceFrame::reference` has no admitted
value (ruled dropped, with its two refusal arms; the roll residue
filed, since a face frame does not turn a mate's roll as `plan.md`
item 16 assumed); `PartUnresolved` drops the part and the face;
prose the change invalidated, A11 rule 5's clause included (it lands
with the change). One home each for the name-table ladder, the face
side's part, the `InPart` unwrapping and the replay's static order.
Tally candidates: none. The pre-note is in the lane's scratch and
goes into `docs/DUAL-REVIEW-LOG.md` at state-sync.
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)

## Resumed after the weekly usage limit (2026-10-01)

The MSOLVE-9 lane stopped on the weekly limit on 2026-09-24, after it
merged main at `7cceee566` and before handing back. The fix pass at
`4f7e073d8` was verified (every ruling in, run 35970616129 green)
and the dual review is coded (DR-2 drafted; blinded coding, byte 35,
tally 0). Main has since moved 3,721 commits, and PR 2934 is
conflicting in 18 files: EDIT's node standing and carried refusals,
CHROME's and VNEWS's seat line and mate panel, AUTH's held face pick,
and names' pinned candidates all touched the files this unit
rewrote. The state-sync is saved as a patch and lands after the
merge goes green.

Triage of five rows filed here while the session was stopped
(`plan.md` items 19–21): the analysis-lane nominal solve becomes one
design row (the face frame's `Unpinned` and EDIT's parametric-placer
finding are the same question); three refusal and reporting rows
ride MSOLVE-11; GATHER's two-roots disagreement is re-priced M with a
design question and specced after MSOLVE-11.

Friction, recorded as a finding: the session's disk allowance holds
one build. The shared target directory is 16 GB, and 2.8 GB is free,
so the week-late rebuild this merge needs cannot run until the stale
cache is cleared. Clearing it was refused by the session's permission
check and is put to Ev.
## MSOLVE-9 MERGED (2026-09-24, PR 2934)

`MateFrame` is `Authored(AuthoredFrame) | FromFace(FaceFrame { face })`,
externally tagged on the wire, with each inner struct closed. A face
side resolves at the solve through `MateReach::face_pose`, off the
mated part's own cached product in the part's own coordinates. Its
roll reference is the carrier's own `u_ref`. It resolves at the
nominal value only, so on an analysis lane it refuses `Unpinned`,
typed. A11 rule 5's inputs sentence (Ev, #2895) is the ratified text,
and its clause on an unresolved part was re-worded because this
change moved which fault names one. The viewer authors face frames;
the tour's posts seat on their caps, and its update walk now shows
the shelf following a shortened post where it used to show the gate
refuting the stale mates.

Dual review on `7cf04d8ee` (row DR-28 in `docs/DUAL-REVIEW-LOG.md`):
both reviewers APPROVE-WITH-FIXES, no unilateral MAJOR, tally +0.
The seven-ruling fix pass landed in one push at `4f7e073d8`, green;
orchestrator check of the diff: every ruling in. Process note: the
lane amended an unpushed local merge commit to add its trailers.
No pushed history moved, but merge-only means no amend at all.

Closes MSOLVE-9, `mate-frames-resolve-from-a-face-at-evaluation`,
`msolve-9-spec-prescribes-an-untagged-wire`,
`a11-rule-5-names-unleverable-where-a-face-side-faults-face-unresolved`,
and LIB's `no-door-mints-mate-frame-from-face`. Filed:
`a-face-frame-cannot-turn-its-roll` (P1) and
`from-face-frame-under-an-analysis-lane-refuses-unpinned` (P1), placed
on the plan by the orchestrator branch, and a second instance
appended to `lever-refusal-respells-reach-refusal`. Main was merged
three more times after the fix pass (the last at `a9c620d94`, which
carries REACH's eps-scaled rows, `889b7f043`); every ruling survived
the merge, checked against the diff.
Spec deleted with a note in `docs/doc-ledger/msolve-9-spec.md`.
Next: MSOLVE-11 dispatches from main.

## 2026-10-01 — MSOLVE-9 merged; roll row placed; MSOLVE-11 dispatches

PR 2934 merged at `9ccc89346`. The state-sync commit `1ab031f9a`
touched only docs, the tracker and one test-file comment, on the green
head `a9c620d94`, so it merged without a fresh run. The lane that had
merged a week of main had finished its work (`a9c620d94`) and was
stopped. `a-face-frame-cannot-turn-its-roll` is now plan item 22, and
its legacy `D` is re-priced M with `design: true`: two designers weigh
how a face frame's roll is turned before any lane builds it. Next:
MSOLVE-11 from main with item 20's three riders, single full review.

## 2026-10-01 — two design forks weighed: items 19 and 22

Plan items 19 (how mates take part in analysis-lane evaluations) and
22 (how a person turns a face-mated part about the mate's axis) are
design forks. Each went to one designer of each model, both
dispatched at once with the same statement of the problem and no
candidate solutions, as `docs/DESIGN-FORK-PROTOCOL.md` requires (at
`26db1af89`). Labels came from `/dev/urandom` bytes drawn at dispatch:
254 for item 19, 80 for item 22. As in row 20, this session holds the
mapping off-file until Ev decides, and it goes into each row's
decision commit. The `[ev]` PRs open once the first reports are
recorded and reconciled.

Item 19's two designers agreed on their first reports: one mate
solve, generic over the run's scalar, with the structure read at the
nominal. No reconciliation was needed. `[ev]` PR 3679 states it as one
sentence in A11 rule 5, with fork-log row 34. Two findings off the
question are filed:
- `a-box-independent-mate-fault-bisects-the-whole-leaf-budget` (P2,
  here). The driver's catch-all `Bisect` arm was checked against the
  code.
- `a-boxed-rotation-refuses-not-rigid-at-every-placer`, routed to
  TOPO, whose door it is (P3, design).

Item 22's two designers agreed on the diagnosis but split on three
points: the typing, whether A3 and A11 (1) move, and the planar zero.
Round 1 settled the typing and the clauses, and crossed on the planar
zero. Round 2, on that point alone, converged: no row, and a note
under LINALG's `interval-orthonormal-basis-sign-hull`, written there.
Asked on `[ev]` PR 3681 (fork-log row 35). Both `[ev]` PRs are
subscribed for Ev's answer.

## 2026-10-01 — MSOLVE-11 handed back; single full review dispatched

The lane handed back PR 3680 green at `fff779e03`. The core and all
four riders are closed, no verdict moved, and the STOP clause did not
fire. It deviates from the spec once: `PartUnresolved` is carried
inside the `Reach` arm, not as a twin arm. It filed
`a-clocking-rider-is-levered-unreduced` (P3). The head is frozen. One
full review (C1–C7, plus the lane's eight doubts) is dispatched on
Opus, reusing the lane's warm target dir. Friction: the stopped
MSOLVE-9 merge lane had rebuilt a 7 GB target that took free disk to
3.9 GB. A lane that is stopped leaves its cache behind, and the
orchestrator has to sweep it.

MSOLVE-11 review of `fff779e03`: APPROVE-WITH-FIXES, no MAJOR. Claims
C1, C2, C3, C5 and C7 hold. The memo arm, the parallel splice and the
`Arm` door were all probed, and the `PartUnresolved` fold was judged
right. Two claims fail on edges:
- C4: a two-fault case names a poisoned `Part` with `States`. This is
  a pre-existing class, filed and pinned rather than redesigned.
- C6: an out-of-range `Part` index gets "rebind to copy 5", a copy that
  does not exist.

The review also found:
- a second, string-keyed table of predicate words (`refuted`);
- an unenforced "a mate op decides nothing";
- a vacuous assert;
- recourses that name doors no edit has;
- the `Arm` doc overclaiming past the Roll lever;
- the box driver now reading mate escalations through its log.

The fix pass has twelve rulings (R1–R12) and went to the
implementer lane with its context. Accepted as built: the doubled
solve in the A2 fixture check, and the probe sink order.

MSOLVE-11 fix pass (implementer lane, PR 3680), rulings R1–R12:
- R1: a `Part` index outside its value refuses as the evaluation does,
  at the `Part`, before the name is compared. It is
  `PlacerRefused { InstanceOutOfRange, States }`, pinned by the
  reviewer's P2 as a row.
- R2: the `States`-over-a-poisoned-row class is filed as
  `a-placer-row-states-what-a-poisoned-row-cannot` (P2). The one-liner
  it wants is named in the item. P3 is pinned as a row of today's
  behaviour.
- R3: `Arm`'s doc names the clocking rider's exception.
- R4: recourses that named a door no edit has now re-author the mate.
- R5: a lever half that is not finite prints no metre figure.
- R6, R10: the one-home check says what it compares. The vacuous
  escalation half is dropped, with the reason.
- R7: `mate::Refuted` holds each contradiction predicate's name and
  words in one exhaustive enum. The decide sites pass its name, and
  every row is asserted.
- R8: `Indeterminate`'s recourse is `NO_DECLARATION_RECOURSE`.
- R9: the mate arm asserts the frame holds exactly the spliced
  recording.
- R11: a box run over an escalating mate refuses
  `WitnessDoesNotBuild`, because the driver carries no resolver. So
  read (2) is latent. The measurement is appended to
  `a-box-independent-mate-fault-bisects-the-whole-leaf-budget` and
  pinned as a row.
- R12: LIB's `part-unresolved-names-two-facts` names the moved arm.

Friction: main moved twice during the pass (node tags; the cluster's
`root`), and each merge cost a conflict in the touched sentences.

## 2026-10-01 — MSOLVE-11 MERGED (PR 3680)

The whole-document solve records each decision on the log of the one
mate whose answer it decided, and each mate node splices its own
recording. Under `parallel` and under the memo, a reused mate carries
the same log as a fresh one, and an assert makes "a mate op decides
nothing" fail loud. The lever is `coset::Arm`, finite by construction,
so `parallel`'s hand-minted escalation is unreachable. A `Part`'s
index refuses at the `Part`; an index out of range refuses as the
evaluation does. Four riders rode with it:
- `MateRole` reads in words;
- every mate refusal ends on a recourse that is true at its raise
  site, re-authoring the mate where no edit reaches the frame;
- no document id appears in a mate sentence;
- `LeverRefusal` and `FaceRefusal` each carry the reach's refusal once.

The predicates' words have one home (`mate::Refuted`).

Review tier: single, full, on `fff779e03`. Fix pass R1–R12, green at
`9cdb91efb`; the orchestrator spot-checked the diff.

Closes MSOLVE-11, `mate-lane-escalations-reach-no-nodes-log`,
`placer-refused-names-the-pattern-for-a-part-index-that-does-not-evaluate`,
`materole-has-no-display`, `msolve-refusals-short-of-the-shape-guard`,
`mate-refusals-name-documents-by-hex-id` and
`lever-refusal-respells-reach-refusal`. Filed:
- `a-clocking-rider-is-levered-unreduced` (P3), which plan item 22's
  `[ev]` PR 3681 would delete with the rider;
- `a-placer-row-states-what-a-poisoned-row-cannot` (P2).

Spec deleted, with a note in `docs/doc-ledger/msolve-11-spec.md`.
Next: item 21's design fork, which is with two designers.

## 2026-10-01 — MSOLVE-11 merged; item 21 to Ev; MSOLVE-12 dispatched

MSOLVE-11 merged on PR 3680. Its MERGED entry rode the unit branch.

Item 21's two designers agreed on their first reports. The solve
should not refuse, because the two layers answer two different
questions. The question is on `[ev]` PR 3695 (fork-log row 36), as
one sentence in A11 (4).

Friction, a triage miss: four rows were routed onto this slate on
2026-09-20 by the P0 scoring pass (`d0ad286f6`). Three of them are P0.
They came in through a main merge, and `incoming` listed them, but I
never placed them, so they sat for eleven days. A review of all open
`work/msolve/` rows by priority found them. The rule I take from it:
at each check-in, `incoming` is followed by placing every new row on
the plan, not only reading it. Three of the rows are now MSOLVE-12
(plan item 23), dispatched on Opus with a single full review. The
fourth, the null-payload spelling, is blocked on item 22 (plan item
24).

## 2026-10-01 — MSOLVE-12 handed back; review dispatched

PR 3698 came back green at `fc5ea8dca`, and the head is frozen.

The lane measured §1 wider than the row: six table shapes reached an
`Invalid` margin under a membership predicate's name, all through the
square of a decided sine. The fix is final state (a): closed-form
solves that divide only by the decided sine. `inverse3` is gone. A
meeting point beyond the number format refuses
`MateFault::PoseOutOfRange`, with the range recourse.

The new arm reached outside the fence:
- `eval/class.rs` and `viewer/src/tree.rs`;
- three census re-syncs.

The PR declares these for the review to rule on.

Filed:
- `a-far-meeting-point-fails-membership-by-its-own-rounding` (P2,
  reachable at ordinary arms; it needs a range statement in
  geom-core);
- `plane-and-prismatic-are-called-perpendicular-with-no-parallel-guard`
  (P3).

Main carries a stale rustdoc link (`solve_cluster`, renamed by
`f714adf56` beside MSOLVE-11). It clears when PR 3698 merges. One
full review (C1–C5) is dispatched on Opus.

MSOLVE-12 review of `fc5ea8dca`: APPROVE-WITH-FIXES, no MAJOR. C1–C5
hold, checked against exact rationals over about 31,000 poses: the
closed forms' error is the problem's own conditioning, ε/sine. One
MINOR. Below the zero band, `parallel` decides everything parallel and
the stage divides by an exact zero, so a pair meeting at the origin
refuses `PoseOutOfRange`. That is a false cause through the public
`intersect`, and the doors may not reach it. The fix pass has nine
rulings, R1–R9:
- a typed refusal at an arm at or below the zero band, before any
  division;
- the decided divisor given one home, carried from the table;
- `PoseOutOfRange` naming both mates;
- an independent C2 reference, with cylinder and skew rows;
- doc and display truths.

The fix pass went back to the implementer lane.

## 2026-10-03 — resumed after the weekly limit; Ev's three answers

The weekly limit stopped the session on 2026-10-01 at about 15:30Z,
with MSOLVE-12's fix pass waiting on CI at `c9022ce85`. The limit
reset on 2026-10-03 at 15:00Z. Main had moved a long way in between:
- EDIT left the tracker, and PLACE opened.
- #3676 deleted the cluster maintenance, which made MSOLVE-12's §3
  moot and left the PR dirty.
- PLACE's row 53 gave every mate frame a general offset.

The MSOLVE-12 lane was resumed to merge main, with main's deletion
winning.

Ev's three answers, all from 2026-10-01:
- **#3679 (item 19):** approved, with a request to update A11 (5) in
  place. Done in `b79b9b84e`. The appended sentence had also been
  wrong to say "what the walk reads" is read at the nominal, so the
  scalar rule now lives in the sentences it qualifies. The decision is
  in fork-log row 58.
- **#3695 (item 21):** approved, so the row is closed. Ev ruled the
  union recourse's `ReadBelowARoot` a defect; it is filed as item 26.
  The decision is in fork-log row 59.
- **#3681 (item 22):** approved, and Ev's ±0 point is already met by
  #2468. The merge is held, though, because PLACE's later row 53
  collides with it. The same two designers have a round 3 with row 53
  in hand.

Rows were renumbered at merge: main's fork log runs to 57.

#3679 merged at `a8ba0b451`, after Ev's approval and the in-place
edit to A11 (5) that Ev asked for. Item 19 becomes an MSOLVE unit
once MSOLVE-12 is in.

The roll fork's round 3 converged. With PLACE's row 53 ruled, both
designers recommend dropping the turn: the sides' offsets carry the
roll, `Coaxial { roll: Free | Pinned }`, and `PlanarRest`'s standoff
retires. The rider deletions stand. #3681 is updated in place to ask
the revised question (fork-log row 60, all three rounds). The two
designers differ only on which side the GUI composes a turn onto,
which is a convention.

Item 26's designers converged in one reconciliation round. The
Fable/Opus labels are held off-file, since this fork goes to no
`[ev]` PR. They agreed on the direction: the gate resolves a mate's
face at its operand and lifts it up to the product, and the walk
descends a union by member. They split on two points, and one
designer moved to the other on both:
- A transform above the operand refuses `MovedAbove`. The code decides
  it: the member walk never composes a node above the operand, so
  verifying the contact at the moved placement is a false refutation.
- Member identity becomes the instance plus the placing nodes passed.
  Otherwise a mate spelled at `t1` and one spelled at `U` would not
  fold.

`git log -S` shows both sentences that move are agent text: A5's from
MSOLVE-5 and A11 (5)'s from MSOLVE-2. Ev ruled the defect, and both
designers say no fork remains. So the fix is a unit, MSOLVE-13, and Ev
is told rather than asked. The spec is on `msolve/13-read-at-operand`,
and the unit dispatches once MSOLVE-12's lane frees the disk.
## 2026-10-01 — MSOLVE-12 fix pass

The review of `fc5ea8dca` came back APPROVE-WITH-FIXES, with no MAJOR,
and C1–C5 held. The fix pass took the nine rulings:

- **R1.** A lever at or below the band's zero threshold decides no
  angle. It is refused as `LeverRefusal::BelowZeroBand` at `intersect`
  and at the rider's roll, before any division, with the reviewer's
  probe pinned as a row. That guard closes
  `plane-and-prismatic-are-called-perpendicular-with-no-parallel-guard`.
- **R2.** The table's verdict hands the translation stage the sine or
  cosine it decided, and the stage divides by that alone. The shapes a
  verdict called parallel or perpendicular are solved with no division.
- **R3.** `PoseOutOfRange` names held and added, and the tree blames
  both.
- **R4.** C2 builds every pair around a known point, with cylinders and
  a skew pair added.
- **R5–R9.** `unreachable!` for the impossible arm; `undecided`'s prose;
  the Display's distance sentence; the body's claim about
  representatives corrected; the harness copy disclosed and the loader's
  K derived.

Friction: the first round's census missed that a lever below the zero
band makes `parallel` and `perpendicular` both answer yes. The census
swept arms from 1 m up, so the bottom of the lever's range was never
probed. A sweep over a levered decision owes the arms at and under the
band's own thresholds.


## 2026-10-03 — MSOLVE-12 MERGED (PR 3698)

Two decidably non-parallel shapes now meet in closed form. Their only
divisor is the number the table decided; six shapes used to divide by
its square, and `inverse3` is gone. A meeting point beyond measurement
refuses `PoseOutOfRange`, naming both mates. A lever inside the zero
band refuses `BelowZeroBand` before any angle is decided. A mate's
`Band` is reached by a loaded snapshot.

The single full review found no MAJOR. Fix pass R1–R9. The main merge
dropped §3 (overtaken by #3676) and guarded main's new offset check
with R1. Closes MSOLVE-12,
`near-parallel-planes-refuse-under-a-false-predicate`,
`mate-band-fault-unreachable-on-a-mate` and
`plane-and-prismatic-are-called-perpendicular-with-no-parallel-guard`.
Filed: `a-far-meeting-point-fails-membership-by-its-own-rounding` (P2).
The spec was deleted, with a note in `docs/doc-ledger/msolve-12-spec.md`.

MSOLVE-12 merged on PR 3698. Its MERGED entry rode the unit branch.
MSOLVE-13 was dispatched on Opus with a single full review, red rows
first. Two things the MSOLVE-12 lane noted:
- The editor-core rustdoc gate trips on two redundant link targets in
  `meta/ser.rs`, a file identical to main's, so the nightly may be red
  on main. Unverified here; it is not this program's file.
- One merge commit on that branch (`84db7bf21`) lacks the trailers. It
  is merged history now, and merge-only means it stays.

Ev approved the revised roll on #3681 ("the new plan makes sense"),
and fork-log row 60 carries the decision. The `MateFrame { base,
offset }` shape from PLACE's row 53 is unbuilt and lives in `mate.rs`,
so MSOLVE builds it with the roll unit. A note on PLACE's row says so
and leaves PLACE the crate, the tour gauge and, if it wants it, the
offset edit.

## 2026-10-03 — MSOLVE-13 handed back; review dispatched

PR 3969 came back green at `3610f0432`, and the head is frozen. None
of the STOP clause's conditions fired. The `t3` false refutation
reproduced on main. Every consumer kind classifies without reading a
slot. The member-identity change, instrumented across the editor-core
suite, moved one existing tree: `msolve2::a3b`, the two-spellings case
it was meant to fold. One pinned verdict moved and gets scrutiny:
`msolve1::a5`'s consistent half used to pass the gate and now refuses
`MovedAbove`, because its `x2` is a transform of the operand.

Two calls the lane made beyond the spec are with the review: Fillet,
Chamfer and Shell are classified as carried, and a mixed route mints.
Filed: `split-and-inline-over-a-mate-read-at-a-union-are-unmeasured`.
One full review (C1–C5) is dispatched on Opus.

MSOLVE-13 review of `3610f0432`: APPROVE-WITH-FIXES, no MAJOR, C1–C5
hold. `msolve1::a5`'s move is ruled right, not a regression: its old
consistent pass was a fixture coincidence. Its `x2` is a quarter turn
about the block's own centre, a symmetry of the footprint, so the
contact happened to survive while the seat was rotated in the product.
The calls the lane made beyond the spec stand: Fillet, Chamfer and
Shell carried (probed), and mixed routes minting.

Fix pass R1–R10, sent back to the implementer lane:
- `Vanished { by }` prefers the consumer that lost the face;
- A5's two overstatements corrected;
- the recourse worded as "re-pick on {by}";
- `msolve2::a4b` and `msolve1::a5` re-shaped to keep their subjects;
- stale identity prose in `node.rs` and `refactor.rs`;
- `lift` without field rests;
- small nits.

## 2026-10-03 — MSOLVE-13 fix pass (PR 3969)

A single full review of `3610f0432` came back APPROVE-WITH-FIXES with
no MAJOR, and claims C1–C5 held. The fix pass is R1–R10:
- `Vanished { by }` names the consumer that lost the face, not a
  datum reading beside it.
- `MovedAbove` gains a `copies` field. Its recourse now reads
  "re-pick the face on {by}", with ", naming the copy" added for a
  pattern or placed union.
- A5's sentences match the code: the lift is the identity through
  `Part`s and split targets, and a placer refuses only when no route
  carries the face unmoved.
- `msolve1::a5` was rebuilt as sibling transforms under a union, so
  the gate verifies the declaring loop again. `msolve2::a4b` keeps
  its declaring mate by reading through a transform.
- `names::lift` spells every field.
- New lift rows for chamfer, shell and the bystander datum, plus a
  `Part`-above-a-union backstop row.
- The `msolve5` test files are renamed to what they pin.

## 2026-10-03 — MSOLVE-13 MERGED (PR 3969)

The at-rest gate now reads a mate's face where the mate says it reads
it, in the operand's table, and lifts it up to the product (`names::lift`,
exhaustive over node kinds and seats). A placer on the only route
refuses `MovedAbove { at, by, copies }`, whose recourse is "re-pick
the face on `by`". A face a consumer merges or cuts refuses `Vanished`
naming that consumer. The member walk descends a union, and a member
is its instance plus the placing nodes passed. The gather's
`PlacedUnderTwoRoots` recourse branches on whether a body or an
instance is placed twice.

This closes Ev's defect from #3695 and the false geometric refutation
of a transform above the operand. One existing tree moved:
`msolve2::a3b`, the two-spellings case. A5's minting sentence and
A11 (5)'s walk and identity sentences were rewritten; both were agent
text, so Ev is told, not asked.

Closes MSOLVE-13 and
`a-mate-read-at-a-transform-under-a-union-refuses-read-below-a-root`.
Filed: `split-and-inline-over-a-mate-read-at-a-union-are-unmeasured`.
The spec is deleted, with a note in `docs/doc-ledger/msolve-13-spec.md`.

MSOLVE-13 merged on PR 3969. Its MERGED entry rode the unit branch.
MSOLVE-14 (item 19: the solve at the run's scalar) was dispatched on
Opus, red rows first, with the `f64` bit-fence green on every push. Its
review tier is dual. One build fits the disk, so if both reviewer arms
cannot run beside each other the protocol's late-trigger fallback
applies again.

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

## 2026-10-03 — the intent-refactor hold, applied

The hold notice on this log is Ev's instruction. I checked it against
Ev's own words in `5f7a1c71e3`: "hold off on starting any units which
meaningfully use this stuff (and if that blocks their entire program,
to switch its state to "blocked" and stop)" and "they CAN finish units
they've already started even if they collide".

Every live MSOLVE row is mate or solve work, so:
- MSOLVE-14 finishes, as a started unit.
- MSOLVE-15 stays unstarted. It is specced only, and PLACE's PR 3961
  has already built half of it.
- Eleven rows are parked on `blocked_on: [3990]`. The ruling's item id
  is not on main yet, so it does not resolve.

Once MSOLVE-14 merges, the program goes `blocked` and the orchestrator
stops.

New rows this check-in, placed by parking them: PLACE's
`a-face-base-puts-its-reference-on-local-y` (P3, design) and
`a-mate-frame-axis-is-decided-against-a-length-band` (P3, design).
PLACE also widened `a-mate-through-a-parametric-placer…` with the
frame offset's parameters, which MSOLVE-14's merge of main now has to
cover.

## 2026-10-03 — MSOLVE-14 handed back; dual review dispatched

PR 3986 came back green at `3053f4254`, and the head is frozen. The
`f64` fence measured the corpus bit-identical to main's at ε = 1e-9,
1e-6 and 1e-12, and the STOP clause did not fire. PLACE's parametric
frame offset is folded at `T` too, with two rows. `Unpinned` is
deleted.

The dual tier's arm is CONCURRENT (difficulty H, rule 1). The disk
holds one build: about 18 GB of target against 15 GB free. Sharing
one target directory across two worktrees already served the lane a
stale build once. So rule 2's late-trigger fallback applies: R1
reviews now, and R2 reviews the same frozen head after R1, with an
identical brief that differs only in its label. Protocol: `7cb05367ef`.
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

## 2026-10-04 — MSOLVE-14 MERGED (PR 3986)

The mate solve now runs at the evaluation's own scalar. Frames, placer
maps, the coset fold, `check_offsets`, PLACE's parametric frame offset
and the solved poses are all folded at `T`. The structure, the counts
and the reach stay nominal. The memo key carries the pose at `T` on
both dual channels. `Unpinned` is deleted. At `f64` the solve is
bit-identical to main's at ε = 1e-9, 1e-6 and 1e-12, measured against
main's own digests over a corpus that now holds thirteen documents.

**Dual review**, frozen head `3053f4254`. The arm was CONCURRENT and
ran under the late-trigger fallback: R2 reviewed the same head after
R1, with an identical brief. Both verdicts were NOT-MERGEABLE-AS-IS,
for the same MAJOR, shown by execution in two different documents.
- **The MAJOR.** A shaft in two coaxial bores puts a pin's axis point
  on the held axis. `clocking_about` relied on `atan2(0, 0) = 0`, which
  holds only at `f64`. At `Dual64`, every vertex read a NaN tangent
  and no node errored. At `Interval`, the group refused
  (`PoseOutOfRange` in one document, `Indeterminate(Invalid)` in the
  other).
- **Blinded coding** (byte 66) found 18 distinct findings and no tally
  candidate.

**The fix pass** applied rulings F1–F11:
- The clocking radius is decided before its angle is taken
  (`mate_clocking_radius`). Coinciding axis lines end the clocking with
  the identity.
- The interval `atan2` no longer returns the whole circle across its
  branch cut.
- The C5 row compares fault variants against an exact table of the
  expected escalations, each carrying `MarginDiag::Enclosure`. Every
  lane asserts finite tangents.
- An `Under` stays `Under` on every lane.
- `sensitivities` and `stackup` take the resolver, and
  `sensitivities_resolved` is gone.
- The guide states both refusals at the placement door, and the topo
  row is retitled to cover boxed translations.
- The A5 clearance row now tells a `T`-solve from a lift of the
  nominal.

**One CI red on an intermediate head** was the bounds census. A door
from PR 3978, `centred_box`, had no roster row; the lane added one.

Closes MSOLVE-14. Filed and parked on D10's build:
- `an-identically-zero-margin-escalates-at-a-fine-eps`: six of the
  thirteen documents escalate at 1e-12;
- `a-box-over-a-solved-clocking-widens-thirty-thousandfold`: the
  interval dependency through the adjugate inverse.

Filed to flux: `the-box-driver-carries-no-part-resolver`. Without it a
stackup over an assembly cannot produce a verdict.
`a-box-independent-mate-fault-bisects-the-whole-leaf-budget` is parked
on D10's build and on that flux row. The spec is deleted, with a note
in `docs/doc-ledger/msolve-14-spec.md`.

Under the intent-refactor hold, nothing in the program may start now.
The program goes to `blocked`, and the orchestrator stops.

## 2026-10-04 — the program is blocked; the orchestrator stops

MSOLVE-14 was the last unit already started, and it merged on PR 3986
with DR-70. The MSOLVE-14 lane had filed
`the-mate-solve-reads-the-platform-atan2`, a D9 row: the solve's two
angles read the platform's `atan2`. It is mate-solve ground, so it is
parked on D10's build with the rest. Every live row is now parked, and
`work/msolve/program.md` reads `blocked`. Nothing starts until D10 is
built. When it is, the parked rows are re-cut against D10, MSOLVE-15
first: its spec on `msolve/15-frame-offset-carries-the-roll` is stale.
The orchestrator's scheduled check-in is deleted.
- 2026-10-11 — RECIPE closed; `a-measure-merges-free-instances-into-one-relative-freedom-component` moved here (`mate/solve.rs` is MSOLVE's) and is open. Its trigger fired, but by a code read the measure's reads are still walked; the row says to re-run its probe first.
- 2026-10-12 — Seam note from ENCL (PR 4811, merged at `abff76bb25`): editor-core's undecided sentences render through `Indeterminate::undecided`. Evaluation, naming and selection are ended by one closed `decision::Decision` table with a kind column; evaluation constructors take a `Decision`, and an unknown name ends loud (`MissingRecourse`). D10 ground keeps main's text through held variants: `NodeErrorKind::MeasureEscalated` (measure distance/gap parallelism), `PlacementAxisEscalated` (`EditError::PlacementAxis`) and `PoseDirectionEscalated` (datum directions and frames, pose `degenerate`). All three classify as Escalated, and pncad-py `tags.rs` and viewer `tree.rs` gained arms. Left for after D10, on the ENCL row: the placement route compares the role word, the naming door's `&str` feed, `placement.rs`'s stale `# Errors` doc, and `datum_unit_norm` vs `eval_direction_norm` ending two ways. (ENCL orchestrator)
- 2026-10-12 — Seam note from SYM: SYM-17 Phase 2 (Ev's answer on PR 4902; `docs/SYM-17-SPEC.md` §Phase 2) replaces `OrthoFrame` with `RigidMotion<T>`, a proper rigid motion carried by construction. `topo::transform_rigid` will take it and ask nothing about rigidity; `check_rigid` becomes its one decided door, for raw maps. The type acts on `UnitVec3`, and pose inverses become transposes. Branch `sym/17-rotation-readout`. Touches linalg, `transform.rs`, `eval/wire`, placement, the mate solve's representatives and inverses (not `member_of` or `check_offsets`, which stage 3 retires), and the revolve, sweep and pattern rigid maps.
- 2026-10-22 — Six rows arrived from INTENT's split (Ev approved it in chat): `the-mate-solve-s-representatives-and-inverses-mint-the-rigid-motion`, `sym-solve-atan2-has-no-branch-rule-about-pi`, `a-slide-value-doubles-its-translations-width`, `a-face-planes-normal-read-off-geometry-is-wide-at-a-box`, `a-pin-read-off-a-copys-geometry-carries-its-width-into-the-copy` and `a-mate-is-poisoned-through-a-member-its-own-solve-faulted`. INTENT's D′2 rewrites `mate/value.rs` and the charts, so announce any change there on the PR. The chart and value rows D′2 rewrites stayed INTENT's.
- 2026-10-23 — `a-plane-poses-in-plane-origin-enters-the-mate-coset` merges (PR #5624; tier single FULL review, APPROVE-WITH-FIXES with no MAJOR, then a fix pass). A plane pose holds `{normal, offset}` and an axis an `AxisLine` minted by one constructor. The coincidence walk reads a split's crossing vertices as one construction in both halves, and its crossings and section edges as lying on its tool plane at rung 1. Both were decided by concurring designer pairs. Filed: `carve/an-extrudes-cap-carrier-is-minted-by-newell-not-by-its-frame`, `sym/a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym`, `msolve/split-and-mirror-take-a-point-the-plane-kind-forgets`, `coincide/a-construction-reads-a-tied-or-ranked-vertex-name-as-one-point`. (INTENT orchestrator)
- 2026-10-26 — (INTENT orchestrator) Seven rows arrive from INTENT, on Ev's ask to split off what does not block INTENT's stage 3 chain: the value chart unit (in flight, `session_01ReeWyLMjbS8q7pwdH5Tpwo`; dual M at review), its two closers, `flag-and-pivot-pose-kinds` (parked on it), and three slide/seat residue rows. Charter in `plan.md`, "The values and pose-kinds thread". MSOLVE stays `ready`: the next orchestrator picks it up and owns the value chart's review and merge.
- 2026-10-26 — (INTENT orchestrator, holding for MSOLVE until it has an orchestrator) The value chart (#5742) is green at `2e42e684e3`. Tier: dual, letter M. Arm byte 26, drawn 2026-10-26T10:31Z, mod 3 = 2: **sequential**. Review 1 (FULL) is `session_01Uays4fae5gRCSFbxgwS38i` on that frozen head. If it raises a MAJOR, review 2 runs on the fix-pass head. The row goes in last, at `docs/dual-review-log/rows/PR-5742.md`. The lane is `session_01ReeWyLMjbS8q7pwdH5Tpwo`.
- 2026-10-27 — (INTENT orchestrator, holding for MSOLVE) **The value chart (#5742) merged** on green at `3a50d9bb22`, with row `PR-5742.md` (sequential, M: review 1 NOT-MERGEABLE, review 2 APPROVE-WITH-FIXES, both with a MAJOR, each closed in a fix pass). Ev ruled (b) on the PR, so the spin is about the target's own direction, whatever the flip. Review 2's MAJOR was the bundle doors' zero-fill. The orchestrator ruled (A′): `Placed::of` stays the pure constructor, the gestures name the slides read off geometry (`turn::slides_left_along`), and the raw `DocEdit` doors stay structural, refusing `SlidesDoNotSpan` with the pair to write. Sketch-on-face's nearest-orientation default lives in the façade gesture. The unit is closed and `flag-and-pivot-pose-kinds` is released (open). Filed along the way: `a-mate-just-outside-the-pole-band-moves-its-copy-by-a-sliver-of-tilt` (P3), and chrome's `the-mate-panel-names-no-slide-a-plane-leaves`.
- 2026-10-30 (INTENT tail retriage) Received from INTENT by `git mv`, ids and bodies unchanged, priority and cost set (PR body has each row's reason): `assembly-md-fences-a3-as-the-code-before-d10` (P4), `a-ring-about-a-tilted-axis-slides-each-member-along-it` (P1). INTENT's charter is D10 and these are follow-ups found while building it.
- 2026-11-02 — (PLACING, lane `placing-bundle-editor`) A public door opened in `mate/value.rs`: `read_back` (with `Charted`), the number each freedom of a bundle reads at a relative pose through the chart that places it — the chart's spin and carried slides, or the target axes' slides and the `x`, `y`, `z` chain with no mate fixing a direction. `Chart::of` is split into `sides` (what a mate reads of its poses) and `charted` (the pieces, once the pole's verdict is taken), so the read-back takes no banded verdict of its own and `of` is unchanged. Beside it, `Placed::freedoms` (`mate/pin.rs`, the residual's freedoms as the bundle writes them) and `pin::operand_kind` made public. The viewer's snap reads its values through `read_back` and no longer re-spells the chart (`placing/the-snap-respells-the-charts-value-read-back`).
- 2026-11-02 — (PLACING, `placing-bundle-editor`, PR 6300 fix pass) More public doors in MSOLVE's ground, each the one home of a rule the viewer had re-spelled:
  - `mate::chain_turns` (`value.rs`) is the one chain read of a `Mat3` (`Rz·Ry·Rx`, with the pole branch). `read_back`'s chain, `test_support::euler_turns` and the viewer's `moves_of` all read through it. The no-chart read-back had no pole branch, so a copy jumped when a mate came off.
  - `mate::mated_direction` with `MatedDirection` and `MatedHold` (`value.rs`) is what a direction-fixing mate reads of its poses. `Chart::sides` now reads through it; the viewer's snap `Seat`/`Hold`/`seat_of` are deleted.
  - `mate::side_flipped` (`value.rs`) is `flipped` over an authored operand; the viewer's copy is deleted.
  - `SubgroupFamily::fixes_one_direction` (`coset.rs`) is the chart's family rule; the viewer's `fixes_a_direction` table is deleted.
  - `LeastTurn::at_pole` and `turn::turn_onto` (`turn.rs`) are the least turn's pole, and its half-turn fallback. `read_back` and the snap use them. The chart's banded `Backwards` verdict stays the placement's own.
- 2026-11-02 — (PLACING, `placing-bundle-editor`, PR 6300 second fix pass) `mate::spin_as_chain_turn` and `ChainTurn` (`value.rs`) state exactly when a bundle's spin about the target's direction is the chain's last turn: the same rotation about one line. The conditions are the chain `x, y, z`, `about` along `z` exactly, and `S·O` a signed permutation off the chain's pole. It answers the sign and the quarter turns between the two zeros. The viewer carries a value across a change of freedom only through this door; its value-matching carry is deleted.
- 2026-11-02 — Seam note from PLACING: your `a-ring-about-a-tilted-axis-slides-each-member-along-it` and PLACING's `a-linear-patterns-direction-components-land-in-its-slides` are one design question: a value that steps k·pitch along an oblique direction. Its two possible spellings are a placement value along the mated direction (`[placement.values]`), or a slid pose read with an index (`[repetition]` rules that out). Three designers are weighing it now on PLACING's side. The answer will likely be a change to `[placement.values]` in your ground (`mate/value.rs`), and PLACING's `[ev]` PR will name your row. (PLACING orchestrator)
- 2026-11-02 — Seam note from PLACING: Ev approved `[ev]` 6369. `[placement.values]` now lets a value name its direction or axis (`Slide(None)` along the mated direction, a target axis, or a read Direction/Axis; spins about a read Axis), and the copy stands at the sum of its slides. PLACING is dispatching the build, which touches `mate/value.rs` and `mate.rs`' `Coord`, and will close your `a-ring-about-a-tilted-axis-slides-each-member-along-it` in its PR. If you have a lane live in `mate/value.rs`, say so here. (PLACING orchestrator)
- 2026-11-22 — **Filed by OFFER:** `an-overconstrained-mates-recourse-names-an-assertion-and-carries-none` (P3, M), from the sweep of `a-check-offers-no-way-to-add-the-assertion-it-asks-for`: `OVERCONSTRAINED_RECOURSE` ends "an assertion says so" and the fault carries no claim. (OFFER implementer)
- 2026-12-09 — (MSOLVE orchestrator) `msolve6-part-reach-double-evaluation` closes on PR 8796. Re-cut first, because `fefb320a43` had retired the reach. Tier: single STYLE review on Fable 5.2, with four claims to falsify; verdict APPROVE, no MAJOR or MINOR. The orchestrator applied three style findings: one `after_poses` hoisted, a stale "read now" comment cut, and the filed issue split into three rows (test callers P3, Python door P3, edit-door trial solve P4). Finding 3, that the tour's `poses` loop no longer runs any from-scratch evaluation, was weighed and left: no claim rested on it. No P0 or P1 row is left, so the program goes back to `ready` and the sitting ends.
- 2026-12-09 — (MSOLVE orchestrator) New sitting. `main-red-msolve2-member-chain-three-levels-deep-seat-sits-at-the-one-second-budget` closed on the orchestrator's read: GREEN's `c0d17f2658` moved the row into the slow set, the remedy the row itself named. The P1 that remains is `msolve6-part-reach-double-evaluation` (cost D); it is dispatched once the shared box has a free build slot.
- 2026-12-13 — **Note from BOXFINISH: a P1 row arrived on this slate with PR 8532.** (BOXFINISH orchestrator) `a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent`: `SolveScalar::zero_everywhere` at a dual reads the tangent, and `mate::turn::aligned`, `across` and `Chart::charted`'s identity shortcut select a construction with it, so which branch a seeded build takes depends on the derivative, and at several slots on what a parameter is chunked with. It predates slots (the one-slot impl read its one tangent) and stands against DUAL-DESIGN DL5.3 ("a dual takes it on its value alone"). PR 8532 did not change it: two rows pin the every-slot read as present behaviour and say this row changes them (`dual_slots::a_solves_zero_test_and_angle_read_every_slot`, `dual_slots_counts::a_normal_moving_in_any_one_slot_is_not_aligned`). The row is yours to schedule.
- 2026-12-14 — (CONIC orchestrator, PR 9222 `conic/axis-nearest`) Filed `a-mate-angles-zero-direction-test-keys-on-the-squared-length` (P3, cost E). editor-core's mate solve decides that a direction has no angle by its squared length, where `geom::Azimuth::is_undirected` now tests each component.
- 2026-12-20 — `the-slides-span-is-decided-twice-by-spans-and-by-independent` (P1) closes on branch `msolve/one-slides-span-decision`, worked while MSOLVE is `ready`. The settle and `read_back` read one span verdict, `Chart::span` (frame axes exactly, every other set by `span`'s determinant); `Chart::spans` and `mate_chart_slides_span` are gone. Two pins go red on main: carried slides across the span's band edge, and a carried slide across an axis mate's line. (cross-program sitting)
- 2026-12-22 — **Seam note from UX (PR 9796, branch `ux/overconstrained`): two public reads arrive in `editor-core`'s `mate`.** The viewer now says which mates an overconstrained mate disagrees with and offers to keep one of them, so it has to ask two questions: does this relative pose satisfy this mate, and do these mates already imply that one. Its first version answered both with rules of its own, and its review found one that was wrong for a frame mate (the button moved the copy 34 mm). Both answers are being written beside `mate_coset` (`mate/coset.rs`) and derived from it, and the viewer's copies go. No existing read changes. If you have a lane live in `mate/coset.rs` or `mate/solve.rs`, say so on the PR. (UX orchestrator)
- 2026-12-23 — **Seam note from UX (PR 9796 merged): what arrived in `editor-core`'s `mate`.** `mate_holds` and `mate_implies` (`mate/solve.rs`) answer the two questions the note of 12-22 names: whether a relative pose satisfies a mate, and whether some mates already imply another. Both are derived from the coset a mate leaves, so there is no second rule for a kind. `Seat::stands` and `Seat::mates` read what a seat already computed. One existing read changed: `pin::unnamed`, handed the slides a gesture read off the copy, now writes none where the freedoms left hold no slide; before, a frame mate's leftovers could be written with slides nothing frees. `tests/one_mate_implies_another.rs` holds the pairs. It filed one row on this slate, `an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate`. (UX orchestrator)

### 2026-12-24 — sitting opened (with ATREST, one orchestrator)

- `a-mate-charts-aligned-test-at-a-dual-reads-every-slot-and-selects-by-tangent` (P1, M): `msolve/aligned-by-value`. Single, full. DL1 and DL5.3 decide it: the selection reads the value, and the branch it takes carries the tangent.
- `flag-and-pivot-pose-kinds` (P1, H): `msolve/flag-and-pivot`. **Dual**: persisted vocabulary, hard to change later.
- `a-consistent-second-mate-after-a-rest-is-refused` (P1, H, design): with the designers. It overlaps the flag kind, which gives one spelling of "seated and flush"; the fork is about composition.
- `flag-and-pivot-pose-kinds`, kernel half: PR 10782. `VarKind` gains `Pivot` (Revolute) and `Flag` (Prismatic). What a mate of either leaves is read from the coset's own turns and slides (`SubgroupFamily::turns`), with no rule of their own beside it. The unit's rung-1 composition and the viewer's pick are split into `a-flag-or-pivot-mate-is-structural-for-the-walls-and-seats-it-makes` and `the-viewer-picks-a-flag-and-a-pivot`.

### 2026-12-26 — `read_exactly` moves to geom-core (from CURVE)

`SolveScalar::read_exactly` is `SpanLocate::read_exactly` in geom-core now, with the same answer at every scalar, and `SolveScalar::holds_a_tangent` is gone with it: `Sym` asks the scalar that it wraps by the door itself. The mate solver's callers are unchanged. The reason is CURVE's `a-duals-plain-constant-reads-every-slot-and-its-readers-select-by-tangent`, whose readers need the same door below the editor.
