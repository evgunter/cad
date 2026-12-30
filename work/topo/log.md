# TOPO log

Newest entries at the bottom; the tail is the program's live status.
Plan: `work/topo/plan.md`. A/B band 2700–2799
(`docs/MODEL-AB-LOG.md` owns every live experiment number).

## Opened (2026-09-04)

Opened on Ev's direction (in-chat, 2026-09-04) after a re-read of
`work/issues/` and the code-quality K–X partition against every open
program's `paths`. The measurement that produced this program:

- **55 of the 102 `.rs` files under `crates/topo/src/` are in no open
  program's `paths`** (re-derived 2026-09-05; the opening commit said
  47, off by the two subdirectories a directory-grouped scan dropped) —
  the largest unowned kernel territory in the tree, and the one
  `docs/WORK-TRACKS-2026-09.md` named ("37 `crates/topo/src` files")
  and then cut eleven tracks around without closing.
- **code-quality Track P has never had a lane.** Fourteen open rows,
  fence `euler*.rs`/`validate.rs`/`live.rs`/`seqgen.rs`/`merge_faces.rs`
  and the review-and-fixture readers, listed as claimed by code-quality
  itself; `git branch -r` shows `smell/k-*`, `smell/x-*` and
  `smell/t-*` lanes and no `smell/p-*` ever. The rows were waiting on
  an owner, not on a ruling.
- Two `work/issues/` files name this ground as unowned **in their own
  `## Home` sections** — `validate-tier3-curved-boundary-containment`
  ("`crates/topo/src/validate.rs` is in no open program's `paths`") and
  `no-public-census-or-genus-query` ("beside `euler.rs`/`fixtures.rs`/
  `seqgen.rs`, which no open program's `paths` covers").

Seventeen items at opening: three issues, re-homed by header edit and
`git mv` with ids unchanged, and Track P's fourteen rows, which keep
their ids and their `track: P` letter per `work/code-quality/program.md`
("a row leaves the moment a program claims it, by moving into that
program's directory keeping its id, `track:` letter and body").

**The fence is an enumeration, not a glob**, and the reason is on file:
`crates/topo/src/*` would double-claim five programs' ground, and
`scripts/work.py territory` is blind to a double claim
(`work/meta/territory-cannot-see-a-path-two-programs-both-claim`, the
FIX/SHELL collision on `transform.rs`). The 35 remaining `topo/src`
files are recorded as unowned-and-not-finished rather than swept in.

No unit is cut and no branch exists yet. The first dispatch is `S331`
(the vacuous green through `validate_pcurves`) and claims its ordinal
from the band above, recorded in `docs/MODEL-AB-LOG.md`.

**One seam to announce before it is crossed**: `face-kind-read-has-two-homes`
is on this slate because `readback.rs` is this program's, but its other
door is `query.rs`, which is **SEAT's**. The ruling can be made here;
the edit on SEAT's side is announced on SEAT's board and agreed there
before it lands. Nothing has been taken from SEAT.

## Orchestration opens (2026-09-05)

Picked up on Ev's direction (in-chat, 2026-09-05: "look at work/topo
and see if it's ready to orchestrate; if so, get started"). Single-
orchestrator remote box, no away-channel, no `gh`: GitHub goes through
the MCP tools, lanes are Agent-tool worktrees with private
`CARGO_TARGET_DIR`s seeded from one warm `topo` test build, at most two
heavy lanes at once (four cores). The orchestrator branch is the
session's designated `claude/work-topo-orchestration-mm0itt` rather
than `topo/orchestrator`; unit branches keep the plan's `topo/` prefix.

Decisions taken unilaterally at opening:

- **The opener is `S330`, not `S331`.** The plan cut `S331` first on
  the belief it sits in `validate.rs`; it does not. `validate_pcurves`
  is `crates/topo/src/pcurves.rs:1602`, which `program.md`'s `keep_out`
  and TRIM's `paths` both give to TRIM, and the mechanism the row asks
  about (`mint_pcurves` swallowing `UnsupportedCarrier` and clearing
  the face, `pcurves.rs:1261-1267`) is next to TRIM's own `D36`. So
  `S331` is a question TOPO holds — what at-rest validation may claim —
  whose edit, if any, lands on TRIM's file by announced seam. TRIM's
  board carries the heads-up (`work/trim/log.md`, this date); the
  proposal comes after `S330` lands and before any edit. `S330` is the
  same silence class in the file this program actually owns.
- **Review posture, settled for now** (the plan left it open): one
  style review per unit; a full v6 dual only where a unit moves a
  kernel answer. `S330` moves one (a refusal check 1 does not make
  today) and draws the band's first ordinal at its review dispatch.
  The reader collapse (`D261`+`D264`) and the `live.rs` pair
  (`D260`+`D50`) run outside the experiment with one style review each
  and record no row, S-TCOST's and FILLET's precedent for non-dual
  units. `work/meta/ab-log-v6-stream-is-past-its-stopping-rule-unadjudicated`
  is read: until Ev rules, duals continue and each records "+N
  candidate" per the H4 precedent.
- **`S94` rides with `S330`.** The code-quality plan folds the two
  `VARIANTS` ladders into the first lane that opens `validate.rs`;
  that is this one, and the fold is bounded in the spec (compiler-
  derived count and index, one spelling for both files).
- **Block TOPO-B1 drawn** (three slots, {opus, opus, fable}; the
  record is branch-side on `topo/b1-block` until the block concludes,
  so no unstarted slot reaches a surface reviewers read). Disclosed:
  the byte was drawn a few minutes BEFORE `S330`'s difficulty was
  written down, so the S/M guess on that one row was made knowing the
  slot's arm. The guess follows from the diff's shape (one arm, one
  public method, one test row, a rider that swaps a count for a
  derive) and is recorded as contaminated for the covariate anyway.
- **One seam announced on S-CERT's board** (`work/cert/log.md`): the
  poison predicate the arm needs is `pub(crate)` in
  `crates/geom/src/net.rs`, S-CERT's ground; the unit adds one public
  method on `NurbsSurface` delegating to it and nothing else in `geom`.

Spec: `docs/TOPO-S330-SPEC.md`. `S330` dispatched on
`topo/s330-described-nurbs-arm`.

## Second lane out: the reader collapse (2026-09-05)

`D261` (+`D264` riding) dispatched on `topo/d261-reader-collapse`, the
brief in the item file. Outside the experiment (single style review,
no row). Two seams announced: S-TCOST's board for the census entries
and the ceiling re-derivation, S-BOOL's for the one call-site re-point
in `face_normal.rs` that deleting `fixtures::code_only` forces. Noted
while reading `live.rs` for the third lane: its header no longer names
`D50` by row (main reads "a source-level guard can, and is owed"), so
`D260`'s premise is already false; `D260` closes with `D50`'s guard, as
one sentence, and is not a unit on its own.

## S331 to TRIM; opening PR merged (2026-09-05)

PR 1915 merged (the spec is on main). `S331` moved to `work/trim/` with
Ev's in-chat concurrence — its mechanism and its sibling `D36` are
TRIM's; the direction TOPO would have argued (a refused mint leaves a
typed trace or refuses; never a silent clear) is recorded on the item.
Sixteen items remain on this slate.

## D261 delivered; style review out (2026-09-05)

`topo/d261-reader-collapse` delivered as PR 1919, head `3f41f605`,
full matrix green (run 33943083355: twelve test jobs, five k-lint
rows). Four conversions, all deletions or re-points; one planted
mutant per converted guard in the PR body; `UNCONVERTED_TODAY` 9 → 5,
re-derived on the merged tree. Five deviations disclosed, the one that
matters being that the brief was wrong about the census: a file that
still trips the reader detector cannot have its line deleted, so three
entries moved to `Shared` instead. One residue filed inside the fence
(`probe-message-carve`). Three findings outside the fence relayed to
S-BOOL's board (`boxes.rs`'s stale "two readers" doc; the two raw-text
guards in `face_normal.rs` and `sector_shape.rs`). Single style review
dispatched on the frozen head, claims C1–C6 in the brief.

## D261 adjudicated (2026-09-05)

Style review (single, Fable) on frozen `3f41f605`: MERGEABLE-AFTER-
FIXES. All six claims held under execution — eighteen planted mutants
across the four guards, block-comment, raw-string and `'"'` shapes
included, every one red; the collapse is a deletion; the census count
is right; the doc gate is real and catches the planted link. What it
found is prose rot in the unit's own header (three sentences still
describing the deleted lexer), one class — the item-body carve is
hand-rolled five times across four crates and the shared home has no
op for it — and the census's `Shared` check being satisfiable by any
mention of the crate. Fix pass dispatched to the same lane (seven
items; the shared op is a one-function widening of the S-TCOST seam,
announced); the class and the census weakness filed on S-TCOST's slate
with the reviewer's stricter row embedded; D287's two stale premises
relayed to S-BOOL. Two reviewer probes handed to the fix pass.

## S330 delivered; dual out at ordinal 2700 (2026-09-05)

`topo/s330-described-nurbs-arm` delivered as PR 1923, head `55931a3e`,
full matrix green (run 33944671747). Phase 1 corrected the spec: the
fixture named there (`ops_cube`) is not tier-3-clean — every face
carries the placeholder — so the unit built on `coplanar_pillow`; and
the measurement is stronger than the row claimed: the finite and the
poisoned described net draw IDENTICAL check-2 lists, so before this
unit nothing in tier 3 could tell corrupt described geometry from
honest — now a committed assertion. The arm, a new variant, named
no-op arms for every `Surface` variant, the interval row, and the S94
rider (both ladders replaced by a test-only `strum` derive) landed.
Five deviations disclosed; one forced outside the fence
(`editor-core/src/assembly.rs:913`, a wildcard-free classify that does
not compile until the variant is placed). One residue filed
(`quadric-datums-unchecked-at-rest`). One inherited red on main
(FILLET-ATTR merged under a cancelled gate; the roster line here is
the port; FILLET's board told). Outside-fence findings held for the
adjudication: `n2r1_probes.rs`'s prose is now false, `BooleanErrorKind`
is a hand-written discriminant companion (S-BOOL). Dual dispatched on
the frozen head: ordinal 2700 claimed, parity byte 119 ⇒ R1 FABLE,
R2 OPUS; briefs stored with sha256 privately.

## S330 adjudicated; fix pass out (2026-09-05)

Both blinded reviews delivered on frozen `55931a3e`. R1: MERGEABLE,
0/3/6, rubric 4/4/4. R2: MERGEABLE-AFTER-FIXES, 1/4/5, rubric 4/4/2.
Every behavioural claim held under execution in both lanes — the
state ladder, the arm removal, the interval row, the derive-backed
coverage, the reproduction of the inherited red on main's own tree.
R2's MAJOR is unilateral and executed: the `Plane` no-op arm's
justification is false (a zero or poisoned frame describes no locus,
check 1 says nothing, and escalations elsewhere refuse it — the very
shape this unit closed for NURBS), and the quadric arms' "no check
reads them" is loose the same way. Adjudicated as a claim-class
finding on a comment plus a residue-scope gap, not shipped behaviour:
recorded as a tally candidate under 3(b)'s doc exclusion for the
blinded adjudication, per the H4 precedent. Convergent style finding
from both arms, taken: the three-state read becomes a type
(`NetState`), the S-CERT seam widened by that enum and announced.
Union fix pass of eight items dispatched to the same lane, both
reviewers' probes handed over (one state-ladder row adopted). Filed:
FILLET's roster debt as `work/fillet/anchor-span-sole-bracket-bound-unrostered`
(the roster line now cites it), the thirteen sibling two-state reads
as a class in `work/issues/` with the `NetState` door as the tool.
`program.md`'s `keep_out` now says how this program treats
`crates/topo/tests/*` (S-TCOST's glob): rows added as ordinary tests,
said in the PR, no second fence.

## D261 merged (2026-09-05)

PR 1919 merged at `da6f159e` (green run 33947129437 on `aed0b564`,
full matrix). `D261` and `D264` closed; `probe-message-carve` open on
this slate. The unit's own account is the PR body. Two operations
notes for the record: the lane re-rolled a seed-dependent `mesh` gate
failure with an EMPTY commit, which the lane rules forbid (the run did
classify code-tier that time; the reliable re-roll is a real commit —
stated here so the next brief says it); and the branch went
conflicting twice against a main that moved under it (S-CERT's log,
then FILLET's own roster line for the inherited red), both resolved by
the orchestrator in a throwaway worktree and pushed by ref, the
second by taking main's line outright. The seeded floor is filed on
S-MESH's slate (`cert10-strict-gap-floor-gates-on-a-varying-seed`).

## S330 merged; block TOPO-B1 slot 0 concluded (2026-09-05)

PR 1923 merged at `d9b7b26d` (green run 33947772289 on `c90a6752`,
full matrix). `S330` and `S94` closed; `quadric-datums-unchecked-at-rest`
open on this slate, widened at review to the poison case and the
`Plane` frame. The A/B row is recorded at merge (ordinal 2700, sample
#138) in `docs/MODEL-AB-LOG.md`'s TOPO section; block TOPO-B1's record
on `topo/b1-block` marks slot 0 concluded, slots 1–2 banked. Sixteen
items on the slate, two closed today (`D261`, `D264`) plus these two.
Next: the `live.rs` pair — `D50`'s source-level guard on the shared
lexer now that `D261` has landed it, `D260` as one sentence in the
same PR, single style review, no row.

## Third lane out: the live.rs pair (2026-09-05)

`D50` (+`D260` riding) dispatched on `topo/d50-live-guard`, the brief
in the item file. Outside the experiment (single style review, no row).
The survey corrected the row's premise: the compiler already makes
`Live` unforgeable from outside `live.rs` (private field, private
`new`); what nothing guards is the header's real claim — that every
door INSIDE the file looks up before it hands a token out — and that
is what the row builds, on the shared lexer and item carve `D261`
landed.

## The two-homes ruling goes to Ev (2026-09-05)

`face-kind-read-has-two-homes`: recommendation (a) — the predicate
seat reads through the typed readback door and flattens; the
readback header's "one reading, not two" is the ratified rule this
elaborates. Three viable answers on paper, one dominant argument, so
it goes out as an `[ev]` PR rather than self-merging, per the
"when unsure, treat it as a fork" rule; `needs_ev: true` on the item,
the seam announced on SEAT's board as a heads-up.

## Two-homes ruled (2026-09-05)

PR 1948: Ev asked whether SEAT's PR 1902 had just ruled the same
question the other way; it had not (a decide site under two funnel
names versus a tag read, and #1902's "one kernel door, callers keep
their names" is this item's (a)). Ratified (a). The item is a unit,
dispatched on `topo/two-homes-face-kind` as a one-door seam on SEAT's
`query.rs`, announced; single style review, no row.

## D50 delivered; style review out (2026-09-05)

`topo/d50-live-guard` delivered as PR 1949, head `e69760e1`, full
matrix green (run 33950634858). The guard is one row in `live.rs` over
the shared `code_only` view: the declaration and `new` carry no
visibility, every door reaches a closed lookup vocabulary before its
first construction, and the doors and sites are pinned to the header's
list plus the crate-wide "no other file builds one". Three mutants red
by name. `D260` is one sentence. Two deviations: `source_walk.rs`'s
item scan widened from `pub fn` to every named `fn` (the doors are
`pub(crate)`), with its own row; and one `Shared` line in the reader
census, forced by the census's own detector (S-TCOST's file — noted on
its board at adjudication). One residue filed: the guard proves
ordering, not that the key looked up is the key wrapped. Single style
review dispatched on the frozen head.

## D50 adjudicated (2026-09-06)

Style review (single, Fable; the first attempt died on the account's
usage limit and was relaunched fresh): MERGEABLE-AFTER-FIXES. Every
planted mutant redded naming its door — the guard is real. Findings:
D260's sentence claims the header names the doors (it does not); the
PR body claims a cross-file check with `euler.rs`'s door list that the
row does not make; one of the new scan rows cannot fail on the mutant
it was written for; the residue's reason for declining the cheap
argument-spelling partial was falsified by execution (green on the
tree, red on the residue's own example) — so the partial is taken and
the residue narrowed to the two gaps that remain (arena-blind `.get(`,
nested items unscanned); a stale measured door count; two vocabulary
spellings no door uses. Ten-item fix pass to the same lane. The item
scan's missing shared home and two smaller siblings appended to the
S-TCOST issue filed from D261's review.

## Two-homes unit delivered; orchestrator meta-review (2026-09-06)

PR 1959, head `c1539db5`, full matrix green: two function bodies in
SEAT's `query.rs`, the mutant receipt showing the delegation is real
(the door made to refuse → one `topo` row and one `sweep` row red).
Deliberate deviation from the per-unit style-review posture, recorded:
for a six-line delegation with an executed receipt, the orchestrator's
own read is the review — a lane would re-derive the two disclosed
questions and nothing else. Both questions got files: the missing
positive row on SEAT's slate (`face-surface-kind-has-no-positive-row-in-topo`),
the edge side's absent readback door on this one
(`edge-carrier-kind-has-no-readback-door`). The lane's one-word
question in `readback.rs` ("twin" → "flattening") taken
orchestrator-direct on the branch; merges on green.

## Two-homes merged (2026-09-06)

PR 1959 merged at `332bc981` (green run 34014916153 on `bf42c02a`,
full matrix). `face-kind-read-has-two-homes` closed: the predicate
seat reads the face kind through the typed readback door and flattens;
`readback.rs`'s doc names the query seat as its flattening. SEAT's
`query.rs` edited by announced seam, two function bodies. Fifteen
items remain on the slate; six closed since opening (`S330`, `S94`,
`D261`, `D264`, this one, and `D50`/`D260` in fix pass).

## D50 merged (2026-09-06)

PR 1949 merged at `368089da` (green run 34015295339 on `57244699`,
full matrix). `D50` and `D260` closed; the residue
`live-guard-proves-ordering-not-identity` narrowed at the fix pass to
the two gaps that survive the argument check. The ten-item fix pass
landed whole, the cheap argument-spelling partial included; the
reviewer's `-> Self`-in-`impl Body` mutant is now correctly green
because the `Self` check is scoped to the `impl Live` block. One
census line noted on S-TCOST's board. Two notes for the next briefs:
a reviewer's probe script that ends in `git checkout --` against a
hard-coded worktree path discarded a lane's uncommitted fix edits
when re-run there (lanes commit before running foreign probes;
reviewer probes must not reset files); and the lane found a stale
count in prose ("two `macro_rules!`", it was three) — the prose now
carries the claim without the number. Slate: thirteen open items.
The liveness-and-generator sub-lane is empty except `D20` (queues on
the lane budget); the reader sub-lane is `D107` only; the Euler
sub-lane holds `S93`, `D265`, `D262`, `D263`, `S69`, the H item, the
census door, and two residues.

## Wave 3 out: D265 and S69 (2026-09-06)

`D265` dispatched on `topo/d265-door-corruption-class`, spec
`docs/TOPO-D265-SPEC.md`: the merge door's arena-fault class asks the
enum a question ("torn?") that is not the door's ("contradicts a fact
I established?"); two homes, the door enumerates its own. Moves a
kernel answer (an inventory skip becomes an escape for the (C)
variants) → block TOPO-B1 slot 1, dual at review. `S69` dispatched on
`topo/s69-kfmrh-fusion-form`, brief in the item: the fusion branch
generated, the ledger counting shells, the postcondition handed the
plan's constant. Outside the experiment (generator, ledger, debug
postcondition). Both briefs pre-log difficulty M; the D265 arm was
known when its guess was written (block drawn 2026-09-05), disclosed
in the spec.

## The census door goes to Ev (2026-09-06)

`no-public-census-or-genus-query`: recommendation (A) — a typed
whole-body read in `readback` (`euler_counts` + `genus() -> Result`),
shells as the shell term, parity refusing typed. Three viable shapes
on paper; the API shape is a design question by the item's own words,
so it goes out as an `[ev]` PR. Re-measured at 26 sites in 22 files,
and the ledger's solids-for-shells slip (`S69`'s lane) is the row's
cost already realised.

## Census door ruled (2026-09-06)

PR 2010: Ev ratified (A). `no-public-census-or-genus-query` is a unit
in `spec`, branch `topo/census-door`, queued behind the two running
lanes; it draws block TOPO-B1 slot 2 (a new public answer). Seams
announced: S-TCOST for the fourteen test files; the demos' owner at
dispatch once `paths` say who that is.

## D265 delivered; dual out at ordinal 2701 (2026-09-06)

`topo/d265-door-corruption-class` delivered as PR 2013, head
`4dc616d0`, full matrix green (run 34017473814). Phase 1 found
`merge_group` raising from eight sites, not the spec's two; fifteen
variants can arrive — eight torn, seven contradicting a fact the door
established, and NONE reachable on a valid body, so the door was
recording seven kinds of kernel bug as inventory skips. Executed:
`kef → FaceHasRings` through the public door recorded as a skip on the
merge base, escapes at the head. `OpPlacement` is the door's own
exhaustive classification; `Torn` delegates its verdict to the enum.
`euler.rs` untouched; `D262`'s helpers untouched. D263 gained a
sharper witness (the whole placeholder cube grouped as one curved
group), recorded on its file. Dual dispatched on the frozen head:
ordinal 2701, parity byte 229 ⇒ R1 FABLE, R2 OPUS; briefs stored with
sha256 privately.

## D265 adjudicated (2026-09-06)

Both blinded reviews on frozen `4dc616d0`. R1: MERGEABLE-AFTER-FIXES,
0/5/5, rubric 4/3/3 — re-derived all 27 variants across nine sites
and executed six of the seven contradicted cases under both regimes.
R2: NOT-MERGEABLE-AS-IS, 1/6/4, rubric 3/2/2 — **one unilateral
executed MAJOR**: `kef → SameFace` is reachable on a valid body
because the door's OWN ring drain re-homes the dying loop between the
establishing scan and the `kef` call, so the head turns a legal
recorded skip into a refused call (built by legal Euler operators,
run through the public door, `Ok` on the base and `Err` at the head).
Code class, executed, R1 never mentioned it: a tally candidate, and
the strongest this program has produced. The lesson generalises and
the fix pass applies it to every arm: a fact the door established is
a fact only until the door's next mutation, so each surviving
contradiction arm gets a re-check immediately before the operator
call, and the classification rests on execution rather than a
hand-derived reachability table. Convergent findings taken: the
torn/not-raised split collapsed (void, unpinnable), the fact string
becomes an enum, the ninth raising site, the regime asserted on a
regime-independent fixture, the stale "no test can do this"
sentences, the copied sample array shared from `euler.rs`, an RAII
guard on the tear flag, the six statements of one rule reduced to a
home. Twelve-item fix pass to the same lane; both reviewers' probes
handed over. CURVED's spec cite relayed to its board.

## S69 delivered; style review out (2026-09-06)

`topo/s69-kfmrh-fusion-form` delivered as PR 2014, head `a137b800`,
full matrix green (run 34018946634). The three defects closed: the
fusion form enters the catalog as `OpChoice::KfmrhFuse`; the ledger's
`s` counts shells; `kfmrh`'s postcondition takes the plan phase's
constant. The brief's premise was wrong and the lane said so: `mfkrh`
mints no shell ENTITY (it splits a surface), so multi-shell solids come
only from `mvfs` and `movefac`, and `movefac` had to enter the catalog
too for the fusion row to be drawn at all. A real finding along the
way: the fusion form's Euler vector is `Δh = 0, Δs = −1`, not the
same-shell form's `Δh = +1` the operator's doc asserted for both.
Three deviations declared, three residues filed inside the fence, the
fuzz row put on the effort dial. Single style review dispatched on
the frozen head.

## S69 adjudicated (2026-09-06)

Style review (single, Fable) on frozen `a137b800`: MERGEABLE, 0/1/4.
Every claim reproduced — the fusion vector derived by hand and by
counts, both ledger mutants, both halves of the postcondition mutant,
the rows drawn at the reviewer's own seeds, the re-pinned hash
recomputed, the coverage row red without the fusion row, sixteen
postcondition sites re-swept. Findings: the proptest residue names the
wrong regression path and the tracked corpus is orphaned
(pre-existing); an over-broad "only doors that mint a shell" premise
in three places; stale "two kill sites" prose in six; the two new
enumerators run every step where the probe slot exists for exactly
that shape (measured +40%); a third copy of the glue relation in test
support. Eight-item fix pass to the same lane; `fuzz::replay()`'s
wrong seed under `pinned()` relayed to S-TCOST.

## D265 merged; block TOPO-B1 slot 1 concluded (2026-09-07)

PR 2013 merged at `56af92aa` (green run 34167918624 on `dc2e996e`,
full matrix). `D265` closed; no residue rides. The A/B row is recorded
at merge (ordinal 2701, sample #155) in `docs/MODEL-AB-LOG.md`'s TOPO
section, with R2's unilateral executed MAJOR as the program's second
tally candidate — and the first of code class. Block TOPO-B1's record
on `topo/b1-block` marks slot 1 concluded; slot 2 (FABLE) is banked for
the census door. `S69`'s fix pass, resumed after the second usage-limit
cut, is the only lane running. Twelve items open on the slate.

## S69 merged; the census door dispatched (2026-09-08)

PR 2014 merged at `242e8375` (green run 34170947394, full matrix).
`S69` closed as a unit; five residues filed on this slate across the
unit and its fix pass (`fused-two-shell-body-doc-predates-movefac`,
`seqgen-proptest-row-logs-no-seed`,
`movefac-row-skips-three-component-shells`,
`orphaned-proptest-corpus-for-seqgen`,
`shell-glue-relation-has-three-implementations`). The fix pass
measured the reviewer's +40% down to ~7.4% on a deterministic walk
and recovered ~40% of that with probes; the suggested shell-count gate
was right for one row and fatal to the other, and the lane said so.
Two discipline gates fired on the merge with main and both were the
diff's own; the postcondition restructured to `movefac`'s
`cfg(debug_assertions)` idiom with the mutant re-run identically red.

`no-public-census-or-genus-query` dispatched on `topo/census-door`
(block TOPO-B1 slot 2; dual at review): the ratified (A) shape, the
door and rows in `readback.rs`, `topo`'s own sites converted,
`topo/tests/*` and `sweep/tests/*` by the announced S-TCOST seam, the
demo sources (in no program's `paths`) in the same PR under the
demo-purpose rule. Difficulty pre-logged M, task class STRUCTURAL —
again written knowing the slot's arm; disclosed.

## Census door delivered; dual out at ordinal 2702 (2026-09-08)

`topo/census-door` delivered as PR 2131, head `11257506c`, full
matrix green (run 34174452199). The door is the ratified (A) shape:
`readback::euler_counts` returning five `i64` counts with `s` =
shells, `EulerCounts::genus` refusing typed on odd parity before the
halving, `EulerParityError` its own type (every `ReadbackError` arm
is about one entity from a door that takes its key; this one is about
the whole store from a value already read). Rows: the cube, the holed
box, a two-shell body re-homed into one solid by raw write (pins `s`
= shells), the red-first torn store. The class receipt widened the
ruling's sweep from 26 sites to 42 converted plus one listed with its
owner (`review_m1_pr4`'s per-component `ShellComponent::genus`, shape
(C)'s consumer when one arrives); the ring-less spellings were the
sites the ruling's pattern could not see. Deviations disclosed: test
helpers in `sweep/tests` and `tour/tests` keep their names as one-line
delegates rather than rewriting seventy call sites; two test rows
changed type to the door's `i64`; three ring-less sites and
`assembly.rs`'s structural census converted. The demos call the door
directly and print the same narration. S79's disposition is the
orchestrator's: the door retires its #758 third only, #757 and #759
stay open elsewhere. Dual dispatched on the frozen head: ordinal 2702,
parity byte 70 ⇒ R1 OPUS, R2 FABLE; briefs stored with sha256
privately. The claim entry on main wrote the difficulty as S/M where
the dispatch entry above pre-logged M; the pre-logged value is the
record and the row will carry M with this line as its disclosure.

## Announced seam from SHELL (2026-09-08): an ownership re-partition op beside `movefac`

SHELL-5 (`shell/5-hollow-operand`, `docs/SHELL-5-SPEC.md`) — shell of
a hollow operand thickens every boundary, one thin solid per operand
shell — needs to move an operand void and its dilated twin out of the
operand's solid into a new solid. That is a re-partition of ownership
in `movefac`'s shape one level up (mints a solid, rewrites the moved
shells' `solid` back-pointers, asserts `ArenaDelta { solids: 1, .. }`),
so it lands beside `movefac` in `crates/topo/src/movefac.rs` with one
provenance variant in `crates/topo/src/provenance.rs` — both TOPO's
files. Additive; no existing op changes. The unit also measures whether
tier 3 sees a wrong shell-to-solid grouping (it does not check solid
membership today) and reports the answer for TOPO rather than adding a
check. Signed (SHELL orchestrator).

## Announced seam from SHELL (2026-09-08): two doc lines in `pcurves.rs` with SHELL-9

SHELL-9 (PR #2223) adds `shell`'s closing pcurve mint — the producer's
half of the `insert_voids` `Transfers` contract the posture table
states. The unit edits two DOC lines in `crates/topo/src/pcurves.rs`
and nothing else there: the `insert_voids` posture row ("both
producers' final mint passes" → every producer's, naming the
boolean's, the revolve's and `shell`'s) and the Maintains bucket's
producer list, which omitted the revolve/tube and `shell` (one list,
two homes — both now agree). No action asked. The class behind it —
the closing mint is a prose convention with thirteen copies, and it
launders a stale operand row — is filed for TOPO as
`producer-closing-mint-is-a-convention-with-thirteen-copies`, with
`revert-does-not-mirror-plane-chart-images` beside it from the same
diagnosis. Signed (SHELL orchestrator).

## Announced seam from SHELL (2026-09-08): `mint_pcurves_of` and two registry rows with SHELL-10

SHELL-10 (PR #2229) narrows the two simultaneous offset doors to
their scope. In TOPO's files it adds `pcurves::mint_pcurves_of(body,
faces, tol)` — the whole-body pass restricted to the named faces,
sharing a private `mint_faces` with `mint_pcurves` (which keeps its
opening `clear()`, the only thing that drops rows on dead half-edge
keys; the subset pass does not, stated in its doc and pinned by both
reviewers' rows) — a `staleness_posture::DECLARED` row for it with
the guard's needle reading either spelling, and a
`review_m1_pr5_internal::ALLOWED` tier-1 row; `lib.rs` exports the
new door. No action asked. Two findings for TOPO from the same unit:
`attach-postconditions-validate-the-whole-body-and-panic` (the
setters' whole-body postcondition, a panic under the release
profile — both reviewers' by execution) and, from the unit's own §3
STOP, that tier 1 has no per-shell entry (five of thirteen passes are
arena-global by construction), kept on SHELL's
`doors-still-read-the-whole-body-for-tier1` as a closure-check
limitation rather than filed here. Signed (SHELL orchestrator).

## The dual died at dispatch; four days idle; re-run on a merged-forward head (2026-09-12)

Both blinded reviewers dispatched on the census door's frozen head
`11257506c` (ordinal 2702) were killed by the account's usage limit
within minutes of launch, before either had read past its brief — no
report, no probe, no scratch file beyond the stored brief. The session
then sat idle from 2026-09-08 01:15 UTC until Ev reset the limit on
2026-09-12. Main moved by some 2,400 commits in between (SHELL's units
5–10, the code-quality register leaving the tracker, PERF opening, the
discipline documents rewritten) and `topo/census-door` now conflicts
with it in four converted files (`verbs_shell.rs`,
`verbs_shell_r2_probes.rs`, `demos/tour/src/main.rs`, `teapot.rs`),
with 285 commits on the sweep's ground since its merge base.

Decision: the implementer lane merges main forward FIRST — resolves
the conflicts, re-derives the class receipt at the new merge base,
files its two outside-the-fence findings per the rewritten
`implementer-discipline.md` §6 (a lane files on the owner's slate in
its own PR now; the census brief predated that rule), and rewrites its
citations by name per the new §7 — then the dual runs on that head.
Reviewing the stale head and merging forward afterwards would have
put the conflict resolution and any new sites outside both reviews.
Ordinal 2702 stays; the claim entry on main names `11257506c` as the
frozen head and the row will carry the superseding SHA with this entry
as its disclosure. Parity byte 70 stands (R1 OPUS, R2 FABLE); the
briefs are regenerated from the merged PR body and re-hashed before
dispatch. The dead reviewers' worktrees were removed; their scratch
dirs held nothing but the brief.

Rules that changed on main and bind this program's briefs from here:
findings outside the fence are filed by the lane on the owner's slate
(`work/README.md`, discipline §6); citations by name (§7); the style
lane checks whether a structural fix mints a fresh instance of the
defect it closes (`reviewer-style-lane.md`); PRs touching
`docs/prompts/` or an already-ratified decision wait for Ev
(`CLAUDE.md`). `S79` moved to `work/pipe/`; the nine-copies row to
`work/suite/`. Ten rows were placed on this slate by other programs
while the session was idle (SHELL's diagnoses on `revert`,
`split_edge`, `move_shells_to_new_solid`, the attach postconditions,
tier 3's shell roles and ring nesting; `D360`'s sweep rule;
`geom-source-absence-conflates-four-origins`; the stale D107 citation)
— read before the next unit is cut, not acted on here.

## Census door merged forward; dual re-dispatched on `b5ead3c9f` (2026-09-12)

The lane merged main (`0312083aa`) by merge commit, took main's side
in the four conflicts with the door conversions on top (main had
rewritten the teapot scene's `describe` and moved `band()` into the
sweep tests' `common::approx`), re-derived the receipt at the new
base — 49 converted, 1 listed with its owner, three sites new on main
(`shell5_r1_probes`, the tour's `skinned` scene, editor-core's
`lib_g17_shell_node`) — and filed per §6: the nine-copies row on
`work/suite/` closed with every copy named, a new
`work/tcost/census-tuple-rows-assert-chi-not-genus` for the rows whose
`counts()` tuple carries no `s`. Citations rewritten by name. Full
matrix green (run 34716391723). Nothing on main moved the door's
premises. Correction to the entry above: the dead reviewers' scratch
dirs were NOT empty — both had run differential tour builds and probes
before the limit killed them; that material is archived privately and
the dirs were cleared to the brief before re-dispatch, so the new
reviews start cold. Briefs regenerated for the new head and re-hashed;
ordinal 2702, byte 70 (R1 OPUS, R2 FABLE), concurrent on frozen
`b5ead3c9f`.

## Census door adjudicated (2026-09-12)

Both blinded reviews on frozen `b5ead3c9f`, both MERGEABLE-AFTER-FIXES,
both executed the same two mutants and converged on both MAJORs. The
row the PR names as the pin for `s` = shells cannot fail for that
reason: with the door's `s` read off the solid arena every one of the
door's own rows and both doctests stay green, because the row keeps
the emptied solid alive and solids = shells = 2 throughout; only S69's
own instruments (`seqgen`'s property row, `review_m3_pr1`'s connected
sum) go red. Both reviewers built the public-operator route the brief
asked for — pillow + planted ring → `mfkrh_plug` → `movefac` — and
both probes red the mutant. The class receipt is short: two
`m9_3_zip` rows (one deriving `r` as loops − faces, a second spelling
of the ring count no `rings.len()` pattern can see) converged; R1 adds
`blend4_concave_fillet`'s vent-mouth row, the declared twin of a row
the PR did convert, and `cube_by_hand`'s identity over constants.
Converged MINORs: `r` not pinned as a sum (no door row has two rings on
one face); the ring-less conversions changed their rows' claims and
the PR body says otherwise; eleven same-named delegates with identical
docs are a fresh instance of the closed duplication (the style lane's
new trap check, raised by both); the `s` paragraph narrates S69;
`contains("torn")` pins prose; `assembly.rs`'s doc says solids over
the door's `s`. Unilateral, taken: the raw-write row's doc re-asserts
the "reachable only by raw write" sentence this slate already holds
false (R1); the tcost residue row names two of five instances (R2);
`#759`'s item is closed so the PR body's S79 sentence is false and
S79 waits on `#757` alone (R1); three review-module headers forbid
the simplification the ruling ordered, undisclosed (R1 — disclose,
headers untouched); `EulerCounts`, the validator's `ComponentCounts`
and `ShellComponent` are three carriers of one characteristic (R1 —
filed as a residue here). Both established that an odd census is
unreachable from outside the crate (every arena writer `pub(crate)`)
and that the demos print byte-identical narration across the change
(78 topology lines, not the brief's 72). No unilateral executed
MAJOR: no tally candidate. Nine-item fix pass to the same lane.

## Census door merged; block TOPO-B1 concluded (2026-09-12)

PR 2131 merged at `1072c130a` (green run 34721329369 on `39098c046`,
full matrix, verified job by job). `no-public-census-or-genus-query`
closed. The fix pass took every item: the `s` pin now runs through
`mfkrh_plug` → `movefac` and is the only row red under the solids
mutant; a `ring_move` row pins `r` as a sum (the lane measured that
`ops_genus2` cannot — four rings on four faces — and said so); the
receipt re-measured at 53 converted / 1 listed with the
identifier-level patterns stated; the eleven delegates became one
helper pair per cargo root, each re-raising the typed refusal; the
suite row's closing restated truthfully; the tcost row widened to its
class; `euler-characteristic-has-three-carriers` filed here. The A/B
row is recorded at merge (ordinal 2702, sample #173) in
`docs/MODEL-AB-LOG.md`'s TOPO section — no tally candidate — with the
block TOPO-B1 CONCLUDED record published beneath it. `S79` on PIPE's
slate edited to wait on `#757` alone, announced on `work/pipe/log.md`.
The next kernel-answer unit draws block TOPO-B2. Twenty-seven items
open; nothing dispatched.

## Block TOPO-B2 cut; pre-draw fields logged BEFORE the byte (2026-09-12)

Three of SHELL's six placed rows are kernel answers on this program's
own files with no other program's decision ahead of them; they form
block TOPO-B2 in the order the plan fixes. Pre-draw fields, written
and committed before any byte is drawn this time (B1's three slots
were all disclosed as contaminated):

- slot 0 `tier3-accepts-a-ring-outside-its-outer-loop` — difficulty
  **M**, task class **STRUCTURAL-GEOMETRIC** (a decide added to a
  tier-3 check; one helper hoisted from `shell.rs`).
- slot 1 `split-edge-children-lack-pcurve-rows-on-curved-charts` —
  difficulty **S/M**, task class **STRUCTURAL-NUMERIC** (a mint inside
  an existing operator from a cached pcurve, or a stated caveat).
- slot 2 `revert-does-not-mirror-plane-chart-images` — difficulty
  **M**, task class **NUMERIC** (an image transform under a frame
  reversal, certified after).

The other three placed rows are not units: the chart-spans-solids
question is an `[ev]` ruling the orchestrator writes, the shell-roles
check waits on S-BOOL's hollow-operand row, and the attach
postcondition's cost half is already PERF-4's (its panic half is D1's
question and rides with the chart ruling). Block TOPO-B2 draws after
this entry is committed; the record goes branch-side on
`topo/b2-block`.

## Block TOPO-B2 drawn; slots 0 and 1 dispatched (2026-09-13)

The byte was drawn after the pre-draw entry above was committed
(`41edc9d2a`): 215 ⇒ 215 mod 3 = 2 ⇒ fable at slot 2. Record
branch-side on `topo/b2-block`. Slot 0
(`tier3-accepts-a-ring-outside-its-outer-loop`, branch
`topo/tier3-ring-nesting`) and slot 1
(`split-edge-children-lack-pcurve-rows-on-curved-charts`, branch
`topo/split-edge-pcurve-rows`) dispatched together on the box's two
lanes with brief sections in their item files; slot 2 (`revert`)
dispatches when one frees. Seams announced: SHELL (one comment in
`shell.rs`; the glue's second precondition is SHELL's call), TRIM
(`pcurves.rs` read, at most one helper by seam), S-BOOL (the
shell-roles check waits on the hollow-operand row). The briefs mark
their instruments as hypotheses — `ray_parity.rs` for the nesting
decide, the parameter split of a cached pcurve for the mint — for
phase 1 to verify; the usage-limit cut of 2026-09-12 23:00 to
2026-09-13 21:45 sat between the draw and the dispatch, with nothing
running.

## Both slots delivered; the split-edge dual out at ordinal 2703 (2026-09-13)

Slot 1 `topo/split-edge-pcurve-rows` delivered as PR 2531, head
`880654600`, full matrix green (run 34787766875). Phase 1 chose
closing (a): a `Pcurve` is a function of the carrier parameter with
no interval of its own, so each child's chart image is the parent's
restricted to its sub-interval; `PcurveCache::certify` needs only
`T: Decide`, so the op carries its rows in the plan phase with no
caller's bound moved. Phase 1 also found the parent halves' rows going
stale in CONTENT on the merge base with `validate_pcurves` skipping
any face it finds incomplete — filed on TRIM's slate — and that the
half-edge-minting Euler operators leave a minted curved face
incomplete (filed here, with the `Fitted`/`General` residue). SHELL-7's
`p4` probe row re-baselined from pinning the defect to pinning the
fix. Dual dispatched on the frozen head: ordinal 2703, parity byte 20
⇒ R1 OPUS, R2 FABLE; briefs stored with sha256 privately.

Slot 0 `topo/tier3-ring-nesting` delivered as PR 2529, head
`a8703bdc9`, full matrix green (run 34787728506). Phase 1 corrected
the brief's instrument — `ray_parity.rs` directly would have minted a
second home for the 3-D frame; the entry is
`splitting::containment::point_in_loop` — and showed `shell.rs`'s
`encloses` unsound at rest (a 10×0.2 plate with an end hole reads
un-nested: a false refusal), and the `shell.rs` comment already
repaired on main before the lane. Check 9 gains its nesting half on
planar faces whose outer loop is a polygon of line carriers; the
arc-bounded and curved cases are the enumerated residue, filed. Its
dual (byte 0 ⇒ R1 OPUS, R2 FABLE; briefs stored) dispatches when the
split-edge pair frees the box — two reviewer pairs at once would
starve four cores. The claim entry for its ordinal goes to main at
that dispatch.

## Split-edge adjudicated (2026-09-13)

Both blinded reviews on frozen `880654600`, both
MERGEABLE-AFTER-FIXES. R1: 1/4/2, rubric 3/3/3 — MAJOR: the carry's
mint-identity claim is false on spline charts (loft prisms' `IsoLine`
walls and `IsoArc` rims: the carry is exact and tier 3 reads `Ok`, but
`mint_pcurves`, the named recovery step, still refuses — a
pre-existing refusal now reached silently), unfiled. R2: 0/3/3, rubric
4/4/3 — the same fact executed on the bulged loft, filed as MINOR
("cylinder-only"). CONVERGED on the fact, DIVERGENT on severity: no
unilateral executed MAJOR, no tally candidate. Converged also: the
class receipt's re-parenting rows are wrong (`kfmrh` onto a plane
keeps four cylinder rows under a planar face with tier 3 silent — R2
executed; `ring_move` the same mechanism — R1 read), the
mint-identity rows compare intervals not bytes, `split_cache`'s window
hull is a third spelling of `validate_pcurves`' (the trap check, both),
the one-use alias, `Posture::Carries` a comment wearing an enum, and
four statements of one bound argument. Unilateral, taken: `IsoArc::
chart_box`'s premise sentence in geom-brep invalidated (R1); a
`Corrupt` swallowed into `Ok(None)` (R1); the residue row's caller
list short by `mesh` (R1); `split_cache` reads the carrier's interval,
not the row's (R2). Both reproduced the merge-base readings and the
plan-phase contract under two mutants. Seven-item fix pass to a fresh
lane on the inherited branch (the implementer's worktree was gone);
both reviewers' probes handed over. The ring-nesting dual dispatches
now beside it: claim for ordinal 2704 to main.

## Ring-nesting dual out at ordinal 2704 (2026-09-13)

Claim merged to main; both reviewers dispatched concurrently on frozen
`a8703bdc9` beside the split-edge fix pass: byte 0 ⇒ R1 OPUS, R2
FABLE; briefs stored with sha256 privately at the unit's delivery,
re-verified identical modulo lane paths at dispatch.

## Ring nesting adjudicated (2026-09-14)

Both blinded reviews on frozen `a8703bdc9`, both
MERGEABLE-AFTER-FIXES, neither with a MAJOR. R1: 0/9/4, rubric 3/4/2;
R2: 0/4/7, rubric 4/3/3. Both executed the arm through every honest
fixture they built and every inverted glue on a polygonal outer,
`Body::revert` on both orientations, an escalation plant (never read
as nested) and the classify obligations (each deletion reds by name).
CONVERGED: the seam sentence written into `shell.rs` claims check 9
refuses the inverted pick at the verb's closing validate, and both
found the SHELL-5 mutant dies earlier at `Corrupt` in the naming
record's walk — the arm is never reached through `shell_open`; the
polygon gate is a second, narrower spelling of `boolean::contain`'s
`loop_shape` (which admits arc-bearing loops over three vertices —
R1 executed the divergence; R2 measured a round-holed square inverted
and silent); the control row stays green with the gate forced shut
(R2 executed); `Inside` carries two meanings against the code; the
gate is computed for ring-free faces; the residue "every vertex on
the boundary while contact reads disjoint" is unreachable; the
red-first row's comment contradicts its assertion; the H item
understates tier 3's coverage. Unilateral, taken: the PR body's
`encloses` counterexample does not compute — R1 re-did the arithmetic
(outer mean 5.0, ring 2.0, nested) and built a cross fixture that
genuinely false-refuses; an empty `kemr` ring reads `Inside` (R1
planted one outside the square); `KERNEL-VERBS.md` and a second
`shell.rs` comment still state check 9 as contact-only (R1); the K
roster has no mechanical guard (both noted; filed on INSTR). No
tally candidate. Ten-item fix pass to a fresh lane on the inherited
branch: the gate reaches `loop_shape` by announced seam to S-BOOL
(one visibility change), which widens the decide to the loops the
walk is measured correct on and retires the copy; a valid body the
widened arm refuses falls back to the line-only gate, stated.

## Split-edge merged; block TOPO-B2 slot 1 concluded (2026-09-14)

PR 2531 merged at `dffd2bf34` (green run 34793938681 on `8ae4e0ec8`,
full matrix, verified job by job). The unit closed. The fix pass took
every item; its one disagreement was with the brief's "pre-existing,
no regression" framing — the unsplit loft controls show the pass is
fine with spline charts and the honest statement is that the iso
arms cannot re-derive a SUB-edge, which is how the TRIM row now reads.
Row recorded at merge (ordinal 2703, sample #186), no tally candidate;
slot 1 marked concluded on `topo/b2-block`. Three rows filed by the
fix pass (one on TRIM, two here); `split_edge` now declares
`Transfers` in the posture table. The ring-nesting fix pass is the one
lane running; slot 2 (`revert`, FABLE) dispatches when it frees.

## Slot 2 dispatched: `revert` mirrors the plane chart's images (2026-09-14)

Block TOPO-B2's last slot (FABLE) dispatched on
`topo/revert-mirrors-chart-images` with a brief section in the item:
the transform hypothesis `(u, v) ↦ (u, −v)` on every `Chart` image
and pcurve row of a reverted plane's faces, per image kind, with the
bitwise involution and SHELL's drum as the red-first rows; seam to
TRIM announced for the row transform; `chart.rs`/`chart_iso.rs` are
unowned ground where the PR draws the fence. Beside it, the
ring-nesting fix pass is the other lane.

## Revert delivered; dual out at ordinal 2705 (2026-09-14)

Slot 2 `topo/revert-mirrors-chart-images` delivered as PR 2542, head
`f8ced386b`, full matrix green (run 34798088825; a new advisory
`render drift (gui)` job sits neutral in the matrix). Phase 1
confirmed the frame derivation and found the transform exact in all
five image kinds — a sign flip on the `v` components, bitwise
involution — so nothing is re-minted; the geom-brep chart certifier
was right to refuse and is not edited; plane faces mint no pcurve
rows, so the row arm is reachable only through `attach_pcurve`.
Certificates travel verbatim through three new geom-brep doors. Four
red-first rows red on the merge base (the drum's reverted cavity now
tier 3 `[NegativeVolume]` only, `insert_voids` accepts it); three
SHELL probe rows flipped from pinning the refusal to pinning the fix.
Four deviations disclosed, two of them the ones to weigh (`revert`
cannot enter the posture guard's table — it walks `&mut self` doors
only; dead-key rows travel as found). Two rows filed (the periodic
chart's loop wrap under `revert`, here; a bug-proof drum row, SHELL).
Dual dispatched on the frozen head beside the ring-nesting fix pass:
ordinal 2705, byte 83 ⇒ R1 FABLE, R2 OPUS; briefs stored with sha256
privately.

## Ring nesting merged; block TOPO-B2 slots 0 and 1 concluded (2026-09-14)

PR 2529 merged at `dc868f1f9` (green run 34796525445 on `7e56ec2f9`,
full matrix, verified job by job). The unit closed. The fix pass's one
finding of its own is the important one: gating the arm on
`loop_shape`'s arc-parity class REFUSED a valid body (a bored D-rod
whose cap's major arc dips past its chord, the bore in the lune the
polygon excludes), so the gate fell back to the no-arc class with the
reason stated, and `LoopShape::Parity` split into `Polygon`/`ArcParity`
in S-BOOL's `contain.rs` (bit-identical for `contfp`; announced on
S-BOOL's and CURVED's boards). The round-hole-in-square inversion
therefore stays silent (the disc class, `disc_side`'s), which the
residue row now says exactly. Fourteen reviewer rows adopted. Row
recorded at merge (ordinal 2704, sample #187), no tally candidate; the
block's CONCLUDED record published beneath it with slot 2's row to
follow at its merge. The revert dual is the only work running.

## Revert adjudicated (2026-09-14)

Both blinded reviews on frozen `f8ced386b`, both
MERGEABLE-AFTER-FIXES. R1: 0/4/3, rubric 3/3/3. R2: 2/8/3, rubric
3/4/3. Both executed the transform in all five image kinds (exact,
bitwise involution), the certificate-verbatim pin under a certificate
mutant (live, not decorative), the four red-first rows and the four
flipped rows on a merge-base emulation, and the class receipt's frame
readers. CONVERGED on the facts, DIVERGENT on severity: R2's two
MAJORs — `mirror_v` re-implements `NurbsCurve2::map_points` and so
mints two `RevertError` variants nothing can produce (R2 executed the
equivalence on a rational net; R1 read `validate_counts` and filed it
MINOR), and the header contract still says "every certification
survives" where the lane's own filed row says the sphere's cavity
falsifies it (R1 MINOR) — so no unilateral executed MAJOR and no tally
candidate. Converged also: the `shell.rs` sentence saying reverted
rows go stale; four of five mirror arms untested (R2's `None`-on-every-
arm mutant left every suite green); the guard's blindness to
`&self -> Self` producers owes a TRIM row. Unilateral, taken: "three
postures exist" falsified in the same doc comment, an invented
certificate field in the load-bearing paragraph, the dead-key
exception absent from the posture's home, `MIRROR-DESIGN.md`'s recipe
for the future mirror unit now incomplete, the `Pcurve` type's own
variant miscount, the receipt's extent short by seven `.dv` consumers
(all invariant) (R2); `revert_plane_charts.rs` re-deriving the drum
fixtures and the graft meter a third time, the `is_err()` refusal
unpinned (R1). Both corrected the brief: `with_chart_v_mirrored` lives
in `certify.rs`; only `mirror_v` matches per kind; `attach_pcurve` is
the only origin of a plane-face row. Five-item fix pass to a fresh
lane on the inherited branch: one `map_points`-shaped door for the
image map, `shift_branch` swept onto it, the variants deleted, both
reviewers' rows adopted, fixtures shared.

## Revert merged; block TOPO-B2 concluded (2026-09-14)

PR 2542 merged at `7aaeb095d` (green run 34803151950 on `8e4d5a4e9`,
full matrix, verified job by job). The unit closed; row recorded at
merge (ordinal 2705, sample #188), no tally candidate; slot 2 marked
concluded on `topo/b2-block` and in the published record. The fix
pass's one disagreement was right: the affine door takes the
point-action and the linear part as two closures because deriving one
from the other is not bit-exact under translation — `shift_branch`'s
pin would have moved. Block TOPO-B2 closes with three duals and no
tally candidate; every pre-draw field was logged before the byte. No
lane is running. The next kernel-answer unit draws TOPO-B3.

## Block TOPO-B3 cut; pre-draw fields logged BEFORE the byte (2026-09-14)

Three kernel answers on this program's files, slot order fixed here
and the byte drawn only after this entry is committed:

- slot 0 `loop-reparenting-euler-ops-leave-rows-certified-against-the-wrong-chart`
  — difficulty **S/M**, task class **STRUCTURAL** (two Euler doors
  made honest about the rows of the loop they move; the loud pass
  already exists).
- slot 1 `D263` — difficulty **M**, task class **STRUCTURAL-GEOMETRIC**
  (the regime classification gains the placeholder arm; the door's
  grouping changes on the placeholder cube).
- slot 2 `S93` — difficulty **S**, task class **STRUCTURAL** (two
  prose-held obligations become checked preconditions).

Held: the periodic-chart wrap under `revert` and the half-edge-minting
ops' pcurve posture (the bound ripple is Ev's question, added to the
open `[ev]` PR's scope at its next revision).

## Block TOPO-B3 drawn; slots 0 and 1 dispatched (2026-09-14)

Byte drawn after the pre-draw entry was committed (`daa30ee99`): 19
⇒ 19 mod 3 = 1 ⇒ fable at slot 1. Record branch-side on
`topo/b3-block`. Slot 0 (`loop-reparenting-…`, `topo/loop-reparenting-rows`)
and slot 1 (`D263`, `topo/d263-placeholder-regime`) dispatched
together with brief sections in their items; slot 2 (`S93`)
dispatches when one frees. Seam announced to TRIM (two posture notes).

## D263 delivered; dual out at ordinal 2706 (2026-09-14)

Slot 1 `topo/d263-placeholder-regime` delivered as PR 2548, head
`a46911a20`, full matrix green (run 34806202964). The regime's
two-way question is three-way: `MergeKind { Plane, Curved,
Placeholder }` read through the two-homes door and S330's
`net_state()`; a placeholder run forms no group and the outcome names
every placeholder face; a source stamp joining a placeholder to a
described face refuses typed (`GroupKindSplit` with both kinds
named), because the boolean reads a `SkippedMerge` as a glue it
anticipated. Phase 1 corrected the brief: the D265 control row it
named does not exist; the direct red-first row is the witness (merge
base: one curved run over six placeholder faces with a
`PeriodClosure` skip). The rungs stay kind-agnostic; `merge_group`
takes `curved` from the contract and its `OpPlacement` table is eight
sites. Dual dispatched on the frozen head beside the loop-re-parenting
lane: ordinal 2706, byte 194 ⇒ R1 OPUS, R2 FABLE; briefs stored with
sha256 privately.

## D263 adjudicated (2026-09-14)

Both blinded reviews on frozen `a46911a20`, both MERGEABLE-AFTER-FIXES,
neither with a MAJOR. R1: 0/4/5, rubric 3/3/2. R2: 0/4/2, rubric
4/3/3. Both executed the red-first row on the merge base, the
`Curved`-for-placeholder mutant (seven rows red), the mixed case
through the public door (a source stamp joining a placeholder to a
cylinder refuses with both kinds named; key-sharing is unspellable by
type), every `Ok` path's census, the `OpPlacement` table after the
parameter change, and the no-live-producer claim through revolve and
the boolean. CONVERGED: the `unreachable!` in the role pass cites a
gate this diff deleted (R1 traced the real proof to `kemr`'s
`require_key`; R2 planted a dead survivor and `kef`'s postcondition
caught it first); the brief's named control row does not exist; the
placeholder decision is written five times; the poisoned-net arm lets
the door commit surgery over a description tier 3 refuses (both, as a
NOTE). Unilateral, taken: `merge_group` believes the contract's
`curved` bool with nothing re-checking it — the lie mutant leaves the
whole `topo` suite green and silently merges a curved cube (R1,
executed; the defence D265 gave every other established fact); the
`OpPlacement` prose's "remaining twelve variants" is wrong by six and
`StaleGeometry` is still raised (R1); the render appends the
placeholder recourse to every kind split (R2); `CURVED-MERGEDOOR-SPEC`
cites moved symbols and its plan needs `MergeKind` (R2); the module
header describes a two-kind world and `merged_outline_ring`'s comment
reaches its answer by accident (R1); two spellings of the placeholder
question across `topo` (R2, filed). No tally candidate. Seven-item fix
pass to a fresh lane on the inherited branch; a poisoned face refuses
typed unless the lane reads `NetState`'s rule otherwise and says so.

## Loop re-parenting delivered; dual out at ordinal 2707 (2026-09-14)

Slot 0 `topo/loop-reparenting-rows` delivered as PR 2549, head
`d57e8ba53`, full matrix green (run 34808121136). Phase 1 found a
third door (`mfkrh`/`mfkrh_plug` promote a ring onto a caller-named
surface and were silent the same way), a fourth direction the item
lacked, and the item's `kfmrh` citation wrong (`euler_ring.rs`, not
`euler_kill.rs`). Shape: carry on one surface key, drop on another —
re-stating is a derivation and every derivation door carries the
fitted-lane bound; refusing is ruled out by the producers reaching
`kfmrh` mid-pipeline. Thirteen rows, four red on the merge base; the
`mef`/`kef` half-edge-run siblings measured and filed; a second seam
into GUARD's discard register found by CI. Dual dispatched on the
frozen head beside D263's fix pass: ordinal 2707, byte 158 ⇒ R1 OPUS,
R2 FABLE; briefs stored with sha256 privately. `S93` (slot 2) waits
for the D263 fix pass to free its lane.

## Loop re-parenting adjudicated (2026-09-14)

Both blinded reviews on frozen `d57e8ba53`, both
MERGEABLE-AFTER-FIXES. R1: 1/5/4, rubric 4/3/3. R2: 0/3/6, rubric
4/3/4. Both reproduced the four red-first rows on the merge base and
the byte-for-byte carry, both ran the never-drop and
compare-by-surface mutants, both executed the empty-ring and
broken-cycle plants and the discard gate. CONVERGED on the central
fact at DIVERGENT severity: the helper drops on a KEY change where its
name and the item say CHART — a ring promoted onto a second key
holding the identical cylinder was complete and correct on the merge
base and is silently unminted at the head, and the compare-by-surface
mutant leaves every one of the 1,217 `topo` rows green (R1 MAJOR, R2
MINOR with the same measurement inside its class finding). No
unilateral executed MAJOR: no tally candidate. Converged also: the
loud-to-silent trade is a class (every rowless curved target, all
three doors) where the PR says "once" — the brief's own C3 premise
was wrong; `Transfers` now names a door that moves no row; the helper
is a fresh copy of the one-loop-cycle walk; the `mfkrh_plug` rule is
attributed to the placeholder instead of the fresh-key mint; three
header sentences the change invalidated stand. Unilateral, taken: the
`set_face_surface` blind spot is this unit's mechanism, mis-filed to
two rows that do not cover it (R1); the fixture is tier-3-invalid by
the structural battery while a row's name says clean (R1); the merge
door also moves runs through `kef` (R1); the loop-walk census row's
floor is 33 not 34 (R1); the item's `kfmrh` citation (R2). Seven-item
fix pass to a fresh lane on the inherited branch: the predicate
becomes surface equality with both mutants pinned, the trade scoped
truthfully with a TRIM row filed, one home for the loop's rows walk.

## D263 merged; block TOPO-B3 slot 1 concluded; S93 dispatched (2026-09-14)

PR 2548 merged at `4628d4e6a` (green run 34811005145 on `9584efdcc`,
full matrix, verified job by job). `D263` closed. The fix pass took
every item and decided the poisoned-net question the reviewers had
only noted: a poisoned description refuses before any surgery, under
`NetState`'s "must fail at every consumer's described arm". Row
recorded at merge (ordinal 2706, sample #189), no tally candidate;
slot 1 marked concluded on `topo/b3-block`. `S93` (slot 2, OPUS)
dispatched on `topo/s93-rebased-carriers` with a brief section in
its item, beside the loop-re-parenting fix pass.

## Loop re-parenting merged; block TOPO-B3 slot 0 concluded (2026-09-14)

PR 2549 merged at `7f249e2dd` (green run 34815095925 on `59e956b0d`,
full matrix, verified job by job). The unit closed. The fix pass's
disagreement was the substantive one: the reviewers' bit-structural
surface equality needs `Bounds`, and the bound ripples through forty
signatures in four crates without converging — so the predicate is
key-or-provenance, with the provenance-free two-keys-one-surface
case pinned and filed rather than silently regressed. Row recorded at
merge (ordinal 2707, sample #190), no tally candidate; slot 0
concluded on `topo/b3-block`. `S93` (slot 2) is the one lane running;
the box was reclaimed to twelve gigabytes free after the two fix
passes' targets went.

## S93 delivered; dual out at ordinal 2708 (2026-09-14)

Slot 2 `topo/s93-rebased-carriers` delivered as PR 2562, head
`cb400cfe1`, full matrix green (run 34821959531). `mev`'s fan site
re-certifies every re-based edge's carrier exactly in its plan phase
(one `EdgeCurve::recertify` per edge, no re-fit for any kind, no bound
moved) and refuses typed with the body untouched; `mev_null` carries
because its point is bitwise the run's old point, and no kernel code
reaches the fan-with-run site otherwise. The `kev` half did NOT land:
the lane wired the same gate and measured 129 of 1,394 `sweep` rows
red at the blend verb's two closure kills, which kill mid-surgery and
re-describe at the door's end — a precondition cannot see a promise
the caller keeps later — so `kev`'s paragraph now states the defect
and a row (`kevs-fan-merge-needs-a-re-describing-kill-door`) carries
the measurement and the door shape that would close it. Nine rows
re-baselined onto `mev_null`; `roundtrip`'s `Kev` arm skips every fan
merge; a seqgen stream pin re-pinned. Dual dispatched on the frozen
head with the deviation at its centre: ordinal 2708, byte 160 ⇒ R1
OPUS, R2 FABLE; briefs stored with sha256 privately. No other lane.

## S93 adjudicated; one tally candidate, doc class (2026-09-14)

Both blinded reviews on frozen `cb400cfe1`, both
MERGEABLE-AFTER-FIXES. R1: 1/6/5, rubric 4/3/3. R2: 2/4/4, rubric
4/3/2. Both reproduced the red-first row, the sweep measurement (129
of 1,394, at the blend's two closure kills, to the row), the last-edge
mutant, the `Kev` skip census on the pinned streams (136 selections,
39 executing, 69 newly skipped) and the seqgen filter still biting.
CONVERGED, severity divergent: the rewritten `kev` paragraph is the
prose-held obligation in a new coat — the trap the style lane names,
fired on schedule (R2 MAJOR, R1 NOTE plus its Q1); "a certified `mev`
cannot reach a run-moving fan site" is false — a self-loop closed
carrier reaches the splice through the certified door (R1 MAJOR, R2
MINOR, both executed); the advertised control pins `mev_null`'s
bypass, not the gate; the coverage trade disclosed but unmeasured;
the iso route row's name and comment false; the kill∘make taxonomy
stale. UNILATERAL and executed, R2: **the filed row's central
measurement is false** — "`cargo test -p topo` was green with the
gate on `kev`" — R2 wired the gate and got fourteen of the tree's own
rows red (the generator's walk and teardown among them), and found
the branch commit that claims the measurement does not compile its
tests. R1 reproduced the sweep half and did not test the `topo` half.
A false measurement in a tracker row and the PR body, on which the
follow-up's design rests: **tally candidate +1, doc class**, coded at
the blinded adjudication (S330's precedent; the code-class exclusion
noted in the row). Unilateral, taken: the receipt's blind-spot
sentence false and its sweep count stale (R1); the enumerator
narrowed where it could have asserted the refusal under fuzz (R1);
four `kev` fixtures re-baselined onto tier-2-invalid scaffold bodies
undisclosed (R1); the gate's coincident-point sentence false for the
M7-8 class and for pre-stale runs (R2). Both reviewers found a landing
shape the filed row does not name — the surgery-scope switch (R2, Ev's
PR-2305 shape) and a tier-3 postcondition at the blend door (R1) —
recorded in the row for the unit that lands `kev`'s half; `S93` stays
open with the `mev` half landed. Nine-item fix pass to a fresh lane
on the inherited branch; a bitwise coincident-point short-circuit
taken so the gate carries where nothing moved.

## S93 merged; block TOPO-B3 concluded (2026-09-14)

PR 2562 merged at `21a0de4ce` (green run 34831213029 on `8fc3a1e6a`,
full matrix, verified job by job). `S93` stays OPEN: the `mev` half
landed, the `kev` half is the filed row with three landing shapes
and the generator's dependence measured honestly (fourteen `topo`
rows at four coordinates, not "green"). The fix pass's divergence was
right: a bitwise coincident-point short-circuit is not buildable at
`T: Real`, so the gate re-asks against current endpoints instead.
Row recorded at merge (ordinal 2708, sample #191) with the program's
third tally candidate (doc class); slot 2 concluded on `topo/b3-block`
and the block's CONCLUDED record published. Block TOPO-B3 closes with
three duals and one doc-class candidate. No lane is running.

## Block TOPO-B4 cut; pre-draw fields logged BEFORE the byte (2026-09-14)

Three kernel answers on this program's files, slot order fixed here,
the byte drawn only after this entry is committed:

- slot 0 `geom-source-absence-conflates-four-origins` — difficulty
  **M**, task class **STRUCTURAL** (a typed absence on the identity
  channel; consumers in the recipe layer read it).
- slot 1 `revert-leaves-a-periodic-charts-loop-wrap-mid-chain` —
  difficulty **M**, task class **NUMERIC** (a branch re-park under a
  frame reversal, pinned by the involution).
- slot 2 `edge-carrier-kind-has-no-readback-door` — difficulty **S**,
  task class **STRUCTURAL** (a readback twin in the ratified shape).

Non-dual beside it: `D107` (test support; one style review). To Ev on
the open `[ev]` PR: the `kev` half's landing shape and the
half-edge-minting operators' pcurve posture.

## Block TOPO-B4 drawn; slots 0 and 1 and D107 dispatched (2026-09-14)

Byte drawn after the pre-draw entry was committed (`4b813113a`): 223
⇒ 223 mod 3 = 1 ⇒ fable at slot 1. Record branch-side on
`topo/b4-block`. Slot 0 (`geom-source-absence-…`,
`topo/geom-source-typed-absence`, OPUS) and slot 1 (`revert-leaves-…`,
`topo/revert-reparks-the-wrap`, FABLE) dispatched with brief sections;
`D107` (`topo/d107-kemr-hammer-fixture`, non-dual, OPUS — no row)
beside them as the third lane, test support only. Seams announced to
WIRE (the stamping call) and TRIM (a reverse-parking helper). Slot 2
(`edge-carrier-kind-has-no-readback-door`) dispatches when a lane
frees.

## Container restart killed all three B4 lanes; WIP recovered, lanes relaunched (2026-09-14)

A container restart (~10:40 UTC) killed the three live lanes about ten
minutes in. Their worktrees survived with uncommitted edits; each was
committed as-is as one `wip: uncommitted work recovered after a
container restart…` commit on its branch and pushed
(`topo/geom-source-typed-absence` 3b2d9fd49,
`topo/revert-reparks-the-wrap` 73b66589e,
`topo/d107-kemr-hammer-fixture` bebf5dc46), the worktrees unlocked and
removed, and fresh lanes launched on the pushed branches with the same
briefs plus a preamble: read the WIP, keep what is right, redo what is
not, say in the PR body that the branch starts from a recovered WIP.
Model assignment unchanged (slot 0 OPUS, slot 1 FABLE, D107 OPUS); the
draw is not re-rolled by a restart. Lanes are now told to push early
and often, since only pushed commits survive a restart. Not a review
event, so nothing in the block record moves.

## D107 delivered (PR 2575, green); style review dispatched (2026-09-14)

The relaunched D107 lane delivered on head `d695dffd0`, run
34837521903 green (twelve `test`, five `k-lint`, the release-profile
corruption job that runs the hammer rows). Phase 1 found `kemr`
blocked twice over: no fixture presents an edge whose two halves sit
in one loop, and the hammer never enumerated an edge's own mate pair
— each alone keeps `kemr` at zero while the aggregate floor stays
green (the anti-vacuity class, evidence added to S-TINT's existing
row rather than a duplicate). `ops_ring_bridge` (a holed box with one
`mekr_chord` bridge) plus the mate-pair enumeration takes `kemr` to
2 on the spent graft and ~45 under sampling; the exposure table is
now asserted, not printed, on all twelve test jobs. The module doc's
"every operator that reaches `link_half_edges`" claim was false both
ways (`mfkrh_plug` reaches it nowhere; `mekr` reaches it at twelve
splices and was never driven) — narrowed, with `mekr` filed on this
slate (`review-d18-drives-no-mekr-though-it-reaches-link-half-edges`).
The citation fix lands as briefed; the `--nocapture` question is
moot. Both items closed on the PR. Non-dual: one style review
dispatched on the frozen head (brief at
`/home/user/topo-d107r-scratch/brief.md`, sha256 e4096369…); merge
after its fixes ride.

## Slot 1 delivered (PR 2573); dual dispatched, ordinal 2709 (2026-09-14)

The relaunched slot 1 lane delivered `revert-leaves-a-periodic-charts-loop-wrap-mid-chain`
on head `725d3c204`, run green (twelve `test`, five `k-lint`). Phase 1
measured the finding at the source's `prev(first)` and found the
brief's mechanism unsound as a rule: a `shift_branch` per row
round-trips only where the addition is exact, so the lane moved each
curved loop's `Cycle::first` to its source predecessor instead — no
row touched, the involution proved by the prev/next swap. The torus
hypothesis is false (no azimuth-free joint; both tori are controls).
One golden moved (`voided_rod`'s census verdict hash — same multiset
claimed, different order), two `shell9_probe` rows re-baselined from
pinning the defect to pinning the fix, one discard registered. Ordinal
**2709** claimed on main (PR opened from `topo/claim-2709`); parity
byte 12 ⇒ R1 OPUS, R2 FABLE; briefs stored with sha256 in
`/home/user/topo-orch/brief-hashes.txt` (template ebc58bf6…, R1
27d51383…, R2 a52dd601…; diff 4 lines), both reviewers dispatched
concurrently on the frozen head. The brief's correctness lane leans
on the golden re-cut (verdicts diffed as multisets), the receipt of
`first` as an ORDER (exports, mesh, census, naming) rather than only
as branch parking, and the fresh-instance check.

## Slot 0 delivered (PR 2576); dual queued behind lane capacity (2026-09-14)

The relaunched slot 0 lane delivered `geom-source-absence-conflates-four-origins`
on head `52c1868e8`, run green. Shape: `GeomOrigin<'a>` (`Recipe`,
`Imported`, `KernelDirect`, `Cleared`) in three side maps beside the
N6 maps, holding only origins a description carries while it holds no
`GeomSource`; `revert.rs` and `transform.rs` unedited, so N6 decides
nothing differently. Two disclosed deviations: `Constructed`/`Derived`
collapse to `KernelDirect` (the arena doors carry no caller identity;
filed on this slate) and `Cleared` carries no `by` (one caller). The
dual dispatches (ordinal 2710, byte drawn then) when the D107 style
review frees its lane; three heavy lanes is the box's ceiling.

## D107 style review adjudicated; fix pass dispatched (2026-09-14)

Verdict MERGEABLE-AFTER-FIXES, fourteen findings, every PR claim
reproduced (exposure table exact both columns, four mutants behave as
stated, the release job's exact selection green). Adjudicated: two
fresh instances of the closed defect are the substance — the new
`FIXTURES` const is an enumerated dimension with no floor (dropping
`ops_cube` passes green; S5, sure) and the sampling row's aggregate
`require_nonzero_among(LINK_OPS, n-1)` keeps five operators under the
slack `kemr` sat under (S6, half-fix) — both go to the fix pass with
`require_each` as the shape. Three stale prose counts in the file
whose subject is unheld counts (S1–S3), an assertion narrower than
its comment (S7), the one-splice `kemr` strut undriven (S8), the
`NotSameLoop` sentence witnessed for one fixture of three (S10), an
unreachable guard (S9), two PR-body overpromises (S4 gating, S11
territory's globs not covering `work/`), one filed-row cost estimate
(S12). Fix pass dispatched as a fresh lane on the inherited branch;
merge and close when its run is green. The review's report is
archived at `/home/user/topo-orch/d107-style-report.md`.

## Revert-wrap dual concluded (ordinal 2709); fix pass dispatched (2026-09-14)

Both reviews MERGEABLE-AFTER-FIXES on `725d3c204`, converging. The
mechanism held under every mutant either side planted (`next` for
`prev`, anchor write dropped, graft carrying `next`): the anchor move
is exactly `prev(first)`, the involution bitwise, the rows untouched.
The substance: (1) the golden re-cut's account is false — both
reviewers dumped `voided_rod`'s forty verdicts and diffed them as
multisets: `props_rim_side` and `props_rim_dir_group` changed SIGN
(two each), the readings compensated downstream; the PR said "same
multiset, same answers"; (2) the anchor's new meaning lives only in
`revert.rs` while `LoopBoundary::Cycle::first` still says it carries
no meaning and `transform.rs`'s reversal tripwire lists only `sense`
— the fresh-instance shape; (3) the plane/curved partition is two
rules where one would do — R1 re-anchored every loop and the planar
battery and census stayed green, so nothing but the lane's own
assertion observes it; ruled: uniform rule, re-baseline what moves.
Also: an unresolved `.prev` in the plan phase (no typed `Corrupt`),
the receipt scoped to branch parking rather than `first` as an order
(R2 derived the order readers and exported the STEP corpus
byte-identical; R1 found `chart_boundary`'s torus lever unpinned),
stale sibling prose (`shell7_seam_corner.rs`, DESIGN's revert
clause), two duplicated fixtures, a `1e-9` literal in a test reader,
and the characterisation "only azimuth-free joints wrap" measured
sufficient, not necessary. Brief corrections: C4's "controls green on
the merge base" was wrong (all seven red on the anchor assertion);
the skipped `.next =` sweep is clean (both ran it). Fix pass
dispatched as a fresh lane on the inherited branch, same arm as the
implementer; reports archived at `/home/user/topo-orch/wrap-r{1,2}-report.md`.
Row recorded at merge.

## Typed-absence dual prepared, ordinal 2710 claimed; dispatch waits on lane capacity (2026-09-14)

Parity byte 219 ⇒ R1 FABLE, R2 OPUS. Briefs stored with sha256 in
`/home/user/topo-orch/brief-hashes.txt` (template c9deb907…, R1
b8f56a7d…, R2 811ec39b…; diff 4 lines); claim PR opened from
`topo/claim-2710`. The correctness lane leans on the fresh-instance
check (`KernelDirect` is "the state no door marked" — an absence read
as a positive claim, the closed defect one level down?), the
storage shape the brief did not name (one enum-valued map per kind
with the `Recipe` arm projected, exclusion by type, against six
discharge sites and a `debug_assert!`), the deviations' honesty, and
the import/graft path. Both arms dispatch together when the D107 fix
pass frees the box's third lane; the wait is disclosed in the claim
entry.

## Typed-absence dual dispatched (ordinal 2710) with two fix passes live (2026-09-14)

Claim merged on main. The wait for the D107 fix pass to free a lane
was cut short: the box's load was 1.5 on four cores with both fix
passes in their reading phase, so R1 (FABLE) and R2 (OPUS) dispatched
together on the frozen head `52c1868e8` with two fix-pass lanes live
— the condition the claim entry's shared-box note records, applying
to both arms equally.

## Typed-absence dual concluded (ordinal 2710); fix pass dispatched (2026-09-14)

Both reviews MERGEABLE-AFTER-FIXES on `52c1868e8`, converging. Every
PR claim either side could execute held (H1 reproduced at the merge
base by R1 and at the head by R2; the red-first row reds under the
merge base's `clear()`; the receipt and sweep re-derived exact; the
gate green on the SHA). The substance, found by both independently:
(1) the storage shape is the trap the brief did not name — three
`OriginMark` maps beside three `GeomSource` maps, exclusion held by
twelve to sixteen mirror sites and a `debug_assert!`, where one
enum-valued map per kind (`Recipe(GeomSource) | Imported | Cleared`,
the `Recipe` arm projected for every existing reader) makes the
exclusion a type; the PR's H2 argued against a shape nobody proposed;
(2) `KernelDirect` is "the state no door marked" — an absence read as
a positive claim, the closed defect one level down: R1's mutant
dropping every mark in `revert` and R2's deleting two of three graft
carries left the whole topo suite green. Ruled: one map per kind, and
`KernelDirect` written positively at the three mint doors so the map
is total over live keys and a forgotten carry or mark is loud (D9 row
4). Also: `mark_imported` overwrites the `Cleared` defect arm (R2,
sure); the "both channels" revert row and the re-stamp row run on
fully stamped bodies and pin nothing about the origin arms (both);
point/curve graft carries and the removals unpinned; a recipe stamp
over `Imported` lossy and undocumented; `carve`'s point/curve orphan
loops reach no side table (pre-existing); the stale-key row leans on
foreignness; the `source.rs` header says four origins are separated
where three are; `body.rs`'s header lists half its fields. R2 noted
the workspace's release profile keeps debug assertions on, so the
`debug_assert!` fires in both profiles today — moot once the type
holds the exclusion. Fix pass dispatched as a fresh lane on the
inherited branch, same arm as the implementer; reports archived at
`/home/user/topo-orch/geom-r{1,2}-report.md`. Row recorded at merge.

## D107 merged (PR 2575); slot 2 dispatched (2026-09-14)

The D107 fix pass worked all eleven items on head `0abfd3d91`, run
34845056772 green. `FIXTURES` is now floored per body with the exact
call count pinned beside it (a derived floor list cannot see an entry
deleted from the enumeration it derives from — the exact count can);
six seeds put every link operator's minimum far above one, so the
aggregate with slack became `require_each` and the "deliberate slack"
comment went; every hard-coded count in the file is now held or gone;
both `kemr` splices witnessed by the neighbours read before the call;
the one-splice strut arm driven by a new `ops_strut_cube` and counted
apart; the `NotSameLoop` converse over all three closed fixtures; the
unreachable guard gone behind one `mate_halves`. Merged; both items
closed; no A/B row (non-dual). Slot 2
(`edge-carrier-kind-has-no-readback-door`, OPUS,
`topo/edge-carrier-kind-readback-door`) dispatched on the freed lane
with the D107 lane's target retired and the typed-absence R2 target
re-seeded as its own. Live: the revert-wrap fix pass, the
typed-absence fix pass, slot 2.

## Revert-wrap merged (PR 2573); row 2709 recorded, sample #194; slot 1 concluded (2026-09-14)

The fix pass took all nine items on head `0b5000154`, run 34844909382
green: the golden account rewritten to what moved (four verdict
signs, flux-compensated) with a sorted-multiset row beside the census
golden; the anchor invariant stated at `LoopBoundary::Cycle` and in
the reversal tripwire; the uniform rule adopted — every loop's
`first` moves — and the two STEP fixtures it moved (`die`,
`kiss_assembly`) regenerated with entity and line counts and
id-stripped line multisets identical; `RevertError::Corrupt` now
carries a closed `RevertLink` and refuses a dead `prev` typed; the
receipt widened to `first` as an order with a `chart_boundary`
result-kind row across the reversal; two fixtures shared, the `1e-9`
literal replaced by an exact whole-period test; DESIGN's D1 revert
clause re-worded by code (its `git log -S` names only an editing
pass). Two rows filed: TINT's ordered-FNV verdict channel is
anchor-sensitive; PROPS' `props_rim_side`/`props_rim_dir_group` signs
are facts about cycle order. Merged at `cbf5d1a49`; the row (ordinal
2709, sample #194, no tally candidate — the converged golden finding
is doc-class) and the unit's closure are on a docs PR from
`topo/row-2709`; slot 1 concluded on `topo/b4-block`. The
implementer's target retired (20 GB free). Live: the typed-absence
fix pass and slot 2.

## Typed-absence merged (PR 2576); row 2710 recorded, sample #195; slot 0 concluded (2026-09-14)

The fix pass took all seven items on head `5fdba8217`, run
34852906131 green: one `GeomOrigin` map per kind with the `Recipe`
arm projected (write sites 30 → 23, maps 6 → 3, mirror pairs 16 → 0,
the `debug_assert!` and the stored/borrowed enum pair gone);
`KernelDirect` written at the three mint doors so the map is total
over live keys — R1's graft mutant now reds 21 rows and R2's revert
mutant 69, where each reddened one or none; `mark_imported` leaves
`Cleared` and `Recipe` alone, documented; the revert and re-stamp rows
rebuilt on a mixed fixture; `carve` removes the row in all three
orphan loops; the stale-key row minted-then-removed in one body; the
`verbs` README's stale table name re-worded. Merged at `1adddd884`.
Row (ordinal 2710, sample #195) recorded with one code-class tally
candidate: R2's unilateral executed MAJOR that `mark_imported`
overwrote the `Cleared` defect arm — a public door's contract, latent
today, never mentioned by R1. Tally: candidates +4 (code class D265
and this; doc class S330 and S93). Unit closed on the row PR from
`topo/row-2710`; slot 0 concluded on `topo/b4-block`. Slot 2 is the
block's last open slot. Targets retired; 17 GB free.

## Step 1's closure fired WIRE's park; re-parked, step 3 filed (2026-09-14)

Closing `geom-source-absence-conflates-four-origins` made WIRE's
`axis-shaped-identity-channel` (parked on it as step 1 of the ratified
axis-channel cut) fail lint — a fired trigger is not a blocker. The
cut names steps 2 and 3 as the next movers, so the row is re-parked on
EXCH's `step-import-discards-the-entity-ids-that-are-its-identity-channel`
and on step 3, which had no row: filed on this slate as
`axis-per-component-source-beside-geom-source` (the per-component
source beside `GeomSource`, TOPO's ground per the cut). Not yet cut
into a block; the program decides its slot when it takes it. Both
changes ride the row-2710 PR.

## Slot 2 delivered (PR 2587); dual dispatched, ordinal 2711 (2026-09-14)

The slot 2 lane delivered `edge-carrier-kind-has-no-readback-door` on
head `36d4b9e76`, run 34853345271 green. Phase 1: one walk
(`readback::certified_carrier`) shared by `edge_pose` and the new
`readback::edge_carrier_kind`; `CurveKind` stays in `query.rs` on the
ground that `crates/verbs/README.md` §1 S1 is ratified text (the
reviewers are asked to run CLAUDE.md's `git log -S` check on that
claim); the chain stops before Python, with the twin filed on LIB's
slate and a `B-EDGE-KIND` gap family added to the binding census.
Two rows filed (LIB: the Python twin; TOPO: the program's `keep_out`
names SEAT, which left the tracker). Ordinal **2711** claimed on main
(PR opened from `topo/claim-2711`); parity byte 127 ⇒ R1 FABLE, R2
OPUS; briefs stored with sha256 (template c8a19edc…, R1 1b741b52…, R2
da904e08…; diff 4 lines); both reviewers dispatched concurrently on
the frozen head. The correctness lane leans on the fresh-instance
check (any other edge → carrier walk left outside the one door), the
ratification claim, the census gap family's honesty, and the
delegation witness the query seat's own rows cannot give.

## Edge-door dual concluded (ordinal 2711); fix pass dispatched; the stale SEAT fence retired (2026-09-14)

Both reviews MERGEABLE-AFTER-FIXES on `36d4b9e76`, converging; no
unilateral MAJOR. The code held under every mutant either side
planted (the shared walk's arms swapped, a live NURBS reported
`NoCarrier`, the refusals collapsed, `CurveKind::of` one arm at a
time — each reds exactly the row whose name says why; `edge_pose`
bit-identical to the merge base). The substance: (1) the PR's
load-bearing reason for keeping `CurveKind` in `query.rs` — that
`crates/verbs/README.md` §1 S1 is ratified text — is false by
CLAUDE.md's own check, run by both: the sentence was agent-authored at
SEAT-2 and reached the README in the closing sweep; what Ev ratified
at #1388 says "`CurveKind` moves down beside `Curve3`" (R2 MAJOR, R1
MINOR); (2) the document twin's row is green under a constant-return
mutant — the box fixture's edges are all lines (R2 MAJOR, R1 MINOR;
both wrote the washer probe); (3) the walk's third refusal
`Dangling { Geometry(Curve) }` is pinned nowhere and IS plantable from
a crate-internal test (both); (4) the delegation is unwitnessed —
restoring the merge-base arena walk in the query seat leaves every
row green (both; R2 names `test_utils::source`'s built-in-one-place
instrument); (5) the same walk is open-coded on the face side of the
same file (`face_pose`/`face_carrier_kind`, no `certified_surface`)
and across the crate with its own vocabularies (`rim_of` flattening
the very pair the door tells apart, `attach.rs`, `coherence.rs`,
`props.rs`, `split.rs`, `revert.rs`, `euler_kill.rs`) — the
fresh-instance shape (R2 MINOR, R1 NOTE); (6) the §5 blind-spot
sentence is false for four tag-only `matches!` sites (R2); (7) the
interrogate ladder's fifth copy (both, Q1); (8) `edge_pose`'s rows
pin only the line success path (both). R2: the PR is dirty against
main (`work/wire/log.md`). Ruled: `CurveKind` stays in `query.rs` on
its true reasons (both readers in `topo`; the door imports its answer
type as it does `SurfaceKind`), the PR body corrected, and the
divergence between the ratified VERB-SEAT sentence and the code filed
on this slate for Ev rather than re-decided by a lane. TOPO's own
`keep_out` clause sending `query.rs` seams to SEAT's closed board
(R2 MINOR-8; the lane's filed row) is retired here in `program.md`;
the row closes on the fix pass. Fix pass dispatched as a fresh lane
on the inherited branch, same arm as the implementer; reports
archived at `/home/user/topo-orch/edge-r{1,2}-report.md`. Row
recorded at merge.

## Block TOPO-B5 cut; pre-draw fields logged BEFORE the byte (2026-09-14)

Cut while B4's last slot is in its fix pass (lane capacity allows one
implementer now, the rest when the fix pass frees). Three kernel
answers on this program's files, slot order fixed here, the byte
drawn only after this entry is committed:

- slot 0 `set-face-surface-leaves-a-complete-face-certified-against-the-chart-it-left`
  — difficulty **S**, task class **STRUCTURAL** (a setter takes the
  loop doors' carry-or-drop through `same_chart`).
- slot 1 `mef-and-kef-move-half-edge-runs-between-charts-and-leave-their-rows`
  — difficulty **M**, task class **STRUCTURAL** (a run's rows on two
  core operators; `kef`'s precondition order is the question).
- slot 2 `a-null-edge-can-be-re-based-onto-a-distinct-point` with
  `the-re-basing-gate-refuses-m7-8-where-nothing-moves` — difficulty
  **M**, task class **STRUCTURAL** (a gate's hole and its over-refusal
  answered without a point-identity door).

## Block TOPO-B5 drawn (2026-09-14)

Byte drawn after the pre-draw entry was committed (`41eb35f5c`): 7 ⇒
7 mod 3 = 1 ⇒ fable at slot 1. Record branch-side on `topo/b5-block`.
Slot 0 (`set-face-surface-leaves-…`, OPUS) dispatches now on a target
seeded from the edge lane's warm build; slots 1 (`mef-and-kef-…`,
FABLE) and 2 (`a-null-edge-…` + `the-re-basing-gate-…`, OPUS) dispatch
as the edge-door fix pass frees the box.

## B5 slot 0 delivered (PR 2594); dual prepared, ordinal 2712 claimed (2026-09-14)

The slot 0 lane delivered `set-face-surface-leaves-a-complete-face-certified-against-the-chart-it-left`
on head `71d846be4`, run 34868100811 green. Shape: a face door
`drop_face_rows_on_chart_change` in `euler_ring.rs` delegating per
loop to the loop doors' drop, called after the surface write and
before the old key's orphan removal (`same_chart` is private to that
file, so the setter does not spell the walk); `set_edge_curve` measured
not the same hole (pass 2 re-derives from the current carrier);
twelve production callers receipted, none reading rows after a swap
without re-minting; two `mesh` test callers repaired. Parity byte 72 ⇒
R1 OPUS, R2 FABLE; briefs stored with sha256 (template 14cb3598…, R1
f54bd8ad…, R2 d31d1c48…; diff 4 lines); ordinal **2712** claimed on
main (PR from `topo/claim-2712`). Dispatch waits for disk: the edge
fix pass holds the only other warm target and the box is at 5 GB;
both arms dispatch together when it frees. The correctness lane leans
on the order of operations (drop before or after the orphan
removal), `same_chart`'s rungs at this door, whether the `mesh`
re-attach papers over a kernel hole, and the fresh-instance sweep of
every other chart-swapping door.

## Ev's first reply on the [ev] PR; edge-door merged (PR 2587); row 2711; block B4 CONCLUDED; the set-face-surface dual dispatched (2026-09-14)

Ev on PR 2527: 1 ruled **(A)** — a chart lives in one solid is a
`Body` invariant and the mover keeps it; recorded on the item, a unit
for the next cut. 2 conditional on DESIGN.md's panic-versus-error
strategy: the D9 reading (a torn body at a setter is a kernel-bug
state, row 5, MUST panic; the graft's spent-body class is S14's) is
written on the item and the PR, close proposed on it. 3 and 4 asked
for elaboration: written on the items and the PR body, one comment
posted leading with the role tag — (a) puts the obligation on the
boundary the kernel already has (the surgery scope's close; the blend
already opens one scope for the whole blend) while (c) puts it on the
operator call with two doors for one kill; the minting posture's
context, with a third option (enforce the closing-mint convention at
the scope's close, sharing (a)'s list) recommended as the enforcement
unit beside the declared posture. Waiting on Ev's letter for 3 and
yes/no for 2 and 4.

The edge-door fix pass took all nine items on head `e7a4241c9`, run
34868453112 green: the ratification claim corrected with the pickaxe
result and the disagreement between the ratified VERB-SEAT sentence
and the code filed `needs_ev`; the washer row (a constant-return
mutant now reds exactly it); the third refusal pinned from a
crate-internal plant; the delegation pinned by a source-rules row
(the merge-base walk restored in the seat is the only red
workspace-wide); `carrier_surface` shared by both face doors and
`rim_of` routed through `edge_carrier_ref` with `CarrierAbsence` as the
shared refusal (the `NotAnArc { kind: None }` conflation left and
filed — an arm's meaning would change); the five interrogate ladders
collapsed onto one reader; the fence row closed. Merged at
`b84de2f1a`; the row (ordinal 2711, sample #196, no tally candidate —
the converged findings are doc/claim class or MINOR) and the unit's
closure ride the docs PR from `topo/row-2711`, which also publishes
block TOPO-B4's CONCLUDED record. Block TOPO-B4: three duals, one
code-class tally candidate (typed absence), all three implementer
lanes relaunched once after the container restart.

The set-face-surface dual (ordinal 2712, R1 OPUS on the implementer's
target, R2 FABLE on the edge fix pass's retired target) dispatched on
frozen `71d846be4` the moment the fix pass freed the box. Live: the
two reviewers. B5 slots 1 and 2 dispatch when disk allows a third
seed.

## `[ev]` PR: is "a chart lives in one solid" a `Body` invariant? (2026-09-13)

The chart-spans-solids row (SHELL-8's placement) is a design choice,
proposed to Ev on an `[ev]` PR from `topo/ev-chart-spans-solids`:
(A) the mover re-mints and tier 1 states the invariant (recommended —
what every other producer does; the shape the boolean's fix needs),
(B) the shell doors group per (solid, surface), (C) keep the typed
refusal. The attach postcondition's panic half rides in the same PR
with a proposed close: no public input can present a torn body to a
setter, so it is D1's contract firing late, not a D9 refusal owed.
`needs_ev: true` on the chart row; the attach row waits unedited.

## Ev's second reply on the [ev] PR: 2 closed; (c) becomes the default kev; the minting posture's long-term target (2026-09-14)

Ev: 2 "cool" — `attach-postconditions-validate-the-whole-body-and-panic`
closed on the D9 reading (on the `[ev]` branch, lands with the PR).
3: Ev asked why the re-describing kill of (c) cannot simply be the
default `kev`. It can, and it is cleaner: `kev(he, redescriptions)`
certifies each supplied spec against the endpoint the merge will give
its edge, else re-certifies the existing carrier, refuses typed before
mutating — no intermediate stale state, no scope list, no close-time
sweep. (a)'s deferral was for a caller that does not exist: the
blend's two sites already compute the carriers they hand to
`attach_contact`; the generator's roundtrip inverse is already the
two-op `kev` + `set_edge_curve` with a chord spec. Recommendation
revised to (c) as the default and only `kev`; the earlier (a) leaned
on a deferral nobody needs, and the log says so. 4: Ev asked for the
cleanest long-term shape ignoring churn — the operator completes the
face it touches: mint the row at the mint site (D9 row 0 on the
half-minted state), closed-form rows under `Decide` if the derivation
splits from the fitted lane, a typed refusal at the fitted frontier,
the full bound ripple only if it cannot split; the closing-mint
convention's thirteen copies retire; the declared posture is the
interim only. Both written on the items and the PR body, one comment
posted. Waiting on Ev's letter for 3 and yes/no for 4.

## Ev's third reply: 4 ratified; 3's signature question answered with the two-door shape (2026-09-14)

Ev: 4 "sounds good!" — the long-term minting target ratified (rows
minted at the mint site; closed-form split under `Decide` first,
typed refusal at the fitted frontier, ripple only if it cannot split;
the closing-mint convention retires); the row is now a unit for a
block slot. 3: Ev did not like the list-with-empty-default and asked
how the signature sits beside the other operators. Answer written on
the item and posted: the make-operators take geometry and a band, the
kills take keys only; `kev`'s fan merge is the one kill that changes
geometry. The harmonious shape is (c) as originally written — two
doors: `kev(he)` keys-only, refusing typed where a merged carrier
would go stale (the S93 gate inside the kill), and
`kev_describing(he, specs, tol)` shaped like `mev` for the callers
that re-describe — the `mev`/`mev_line`/`mev_null` variant-family
pattern. No default anywhere. Recommendation: (c) as two doors; the
"default" reading was the orchestrator's, not the shape's. Waiting
on Ev's letter.

## Ev ruled 3 = (c) as two doors; all four questions on PR 2527 answered (2026-09-14)

Ev: "(c) sounds good then!". Recorded on the item; `S93` closes with
the unit. The four rulings stand: 1 (A), 2 closed, 3 (c) two doors, 4
the mint-at-site target. The `[ev]` PR merges when its docs tier is
green on the recorded head; the three ruled units are listed in the
plan for the next block cut (after B5's slots 1 and 2 dispatch and
conclude).

## B5 slot 1 dispatched; set-face-surface R2 delivered (2026-09-14)

The typed-absence R2's retired target, freed again by the
set-face-surface R2 (MERGEABLE-AFTER-FIXES, no MAJOR, report
archived at `/home/user/topo-orch/sfs-r2-report.md`), is slot 1's
seed: `mef-and-kef-move-half-edge-runs-between-charts-and-leave-their-rows`
(FABLE, `topo/mef-kef-runs-carry-or-drop-rows`) dispatched. Its brief
is told that PR 2527 ruled the minting posture's long-term shape and
that this unit leaves the minted halves' posture alone. Live: the
set-face-surface R1 (finishing) and slot 1. Slot 2 waits for the next
freed target.

## [ev] PR 2527 merged: four rulings on main (2026-09-14)

Merged at `d439bdfe6` after Ev's word on all four: 1 (A) — the chart
invariant kept by the mover; 2 closed on the D9 reading; 3 (c) as two
doors (`kev` refusing typed, `kev_describing` for the callers that
re-describe); 4 the mint-at-site target with the closed-form split
tried first. The three ruled kernel answers are units on this slate,
listed in the plan for the next cut; `attach-postconditions-…` is
closed. The PR subscription is released.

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

**One row: `census-witness-string-repeats-the-subject`.** Two
`ValidationError` arms document `witness` as *"a debug rendering of the
witnessing position/site"* and render it after the preposition *at*; two
sites fill that locative slot with a repeat of the subject the same
sentence already named, so the message renders the pair twice and supplies
no position at all.

It lands on TOPO because the decision is about `ValidationError`'s shape,
declared and documented in `crates/topo/src/validate.rs`, which territory
says is yours: `witness` is `String`, not `Option<String>`, so *"this arm
has no position"* has no spelling — either the field becomes optional or
the arms carry a typed locus.

**The two defective sites are REACH's, and FIX's fence prose about them
was stale.** Both are in `crates/topo/src/census.rs`, which
`work/fix/program.md` called CURVED's; territory says **reach**, and
CURVED's `paths` no longer name the file. The site at `census.rs:1677`
also has no position available to supply — its evidence is
`ChartOverlap::PositiveArea`, a region verdict the chart-region predicate
returns without a point — so supplying one reaches CHART, which owns
`crates/topo/src/chart_region.rs`. Not a correctness gap: both variants
carry the pair typed, so a consumer resolves from the field and never
parses the prose. What it costs is the locus.

Signed (FIX orchestrator).

## `set_face_surface`'s fix pass (2026-09-14)

PR 2594 at review, both blinded lanes MERGEABLE-AFTER-FIXES and
converging. What the fix pass changed, beyond prose:

- **The ordering duty is retired rather than documented.** The setter
  now asks `Body::same_chart` where both keys still resolve and hands
  the drop a decision; `Body::drop_face_rows` takes no keys and reads
  no surface. R2's probe — a same-chart swap that ORPHANS the old key,
  which no row in the suite could build — is now
  `a_same_chart_swap_that_orphans_the_old_key_keeps_every_row`, and it
  is the row that reds when the compare moves after the sweep (it does;
  measured, 540 pass 1 fail).
- **The face door walks `pcurves::stored_rows`** instead of a 34th copy
  of `once(outer).chain(rings)`, evaluates the chart predicate once,
  and announces a failed face lookup (`unreachable!`) the way its
  caller does. `a-faces-loops-are-walked-by-hand-in-thirty-four-places`
  is back to 33.
- **`set_edge_curve` stays `Neither`, and its note is now true.** Both
  spellings of "refused wherever the row exists at all" were false on a
  HALF-MINTED face, where `validate_pcurves` re-certifies nothing
  (TRIM's `validate-pcurves-never-recertifies-a-face-it-finds-incomplete`);
  R1 measured it. Dropping the edge's rows would convert that one
  silence into a `MissingCache` at the price of a re-mint on every swap
  that certifies — including the description upgrades the door exists
  for — so the door keeps its posture and names the blind spot, with
  R1's probe adopted as a row.
- Filed: `three-spellings-of-one-chart-answer-the-same-question-differently`
  (this slate), `a-chart-swap-whose-carriers-cannot-certify-leaves-a-face-nothing-can-re-derive`
  (mesh), `the-pcurves-module-header-restates-the-posture-table-below-it`
  (trim).
## Set-face-surface dual concluded (ordinal 2712); fix pass dispatched (2026-09-14)

Both reviews MERGEABLE-AFTER-FIXES on `71d846be4`, converging. The
drop held under every mutant either side planted (carry-always reds
four rows, drop-always the provenance-sharing control, outer-loop-only
the ring row; the red-first row reproduced on the merge base). The
substance: (1) R1's unilateral executed MAJOR — the `set_edge_curve`
note this PR adds ("refused wherever the row exists at all") is false
on a half-minted minting face, where `validate_pcurves` skips passes 2
and 3 (R1's probe: one unrelated row detached, the staled row goes
unreported); a pre-existing TRIM blind spot asserted away in two
places and load-bearing for the `Neither` posture — doc/claim class,
recorded and excluded from the tally; (2) the ordering duty (drop
before the orphan sweep) is prose with no pin — both swapped the order
and every suite stayed green, the failure a silent over-drop (R2's
orphaning-body probe reds it; R1's Q7 shape retires the duty by
deciding before the write); (3) the face door hand-writes the loop
walk beside two helpers and `stored_rows`, and evaluates `same_chart`
twice (both, Q1); (4) the receipt's "twelve sites" is nineteen in
twelve files (both); (5) the `mesh` re-attach residue is disclosed on
a log, not filed (both); (6) `attach.rs`'s "every producer re-mints"
false for `extrude` (R2); the `Arc::ptr_eq` rung unrowed, the
red-first row's `[]` half signal-free, the own-key control never
entering the door (R1). Brief corrections: `MissingCache` fires only
on a half-minted face (R2); the item had no `## Brief` at the
branch's base (R1) — the brief reached main after the lane branched.
Fix pass dispatched as a fresh lane on the inherited branch, same arm
as the implementer; reports archived at
`/home/user/topo-orch/sfs-r{1,2}-report.md`. Row recorded at merge
with the doc-class candidate.

## Resumed after a ten-day idle; the tracker and the protocol changed underneath (2026-09-24)

The session resumed on 2026-09-24 (Ev: usage is back). Main moved
~3,800 commits. What changed for this program: the 2026-09-20
priority-seam cut left TOPO the Euler operators' surgery doors
(`euler*.rs`, `attach.rs`, `movefac.rs`, `revert.rs`,
`merge_faces.rs`, `fixtures.rs`) at P0, moving the identity channel to
ORIGIN, the at-rest validator to ATREST, split/query to TQUERY, the
guards to PROBE and the n-spellings rows to WALKS; the model A/B
protocol was SUSPENDED on 2026-09-23 (every phase on Opus; review depth
chosen per unit — orchestrator's read, single, or dual, a dual being a
row in `docs/DUAL-REVIEW-LOG.md`), with units already dispatched under
a drawn arm finishing under the protocol they started in.

Block TOPO-B5 therefore stands like this. **Slot 0** (PR 2594, the
setter) had concluded its dual and its fix pass before the idle; its
branch is merged forward (tracker conflicts only — S-MESH left the
tracker, so its row and two log entries moved to TESS) and its row is
recorded at merge. **Slot 1** (PR 2603, the run doors) had its
implementer finish — PR opened, run 34877183170 green on `e36af64a4` —
before the lane died on a usage limit with its final report lost; its
branch is merged forward to `2216e0c00` and its dual dispatched on
that frozen head, ordinal 2713 claimed on PR 3136 (byte 61, briefs
stored and hashed; both briefs bar the log, the protocol log and the
block branch). **Slot 2** never dispatched, so it draws nothing: it
runs on Opus as an ordinary unit, and the block record says its slot
is unconsumed when the block closes.

**A disclosure, made on PR 3136**: this log named the implementer's
arm at dispatch for most units from block B2 on, which the protocol's
own leak rule forbids. Those rows are flagged arm-exposed in the
protocol log; this log names no arm from here on.

**Slot 2's review tier: DUAL**, recorded here at spec time per the
review tiers — the unit decides what a kernel gate may ask about
"nothing moved" with no point-identity door at `T: Real`, and one of
its two shapes is a structural-identity door on `geom-core`'s ratified
surface: an architectural decision that would be hard to change later.
It dispatches when a build target frees (the box holds two fresh
builds at a time after the merge of main; the dual above holds both).

One row re-homed: `census-witness-string-repeats-the-subject` moves to
ATREST with `validate.rs`, the file it decides (logged there).

## B5 slot 2 dispatched; the run-doors dual half in (2026-09-24)

One of PR 2603's two reviews delivered (MERGEABLE-AFTER-FIXES; report
archived privately) and freed a build target, so slot 2 —
`a-null-edge-can-be-re-based-onto-a-distinct-point` with
`the-re-basing-gate-refuses-m7-8-where-nothing-moves` — dispatched as
an Opus implementer on `topo/rebasing-gate-null-edges-and-no-move`,
review tier DUAL (recorded above). Its brief's shape 2 (a
structural-identity door on `geom-core`) is built only if CLAUDE.md's
ratification check clears the surface it would change; otherwise the
lane writes it up for an `[ev]` PR. PR 2603's adjudication waits for
its second review.

## The run-doors dual concluded (ordinal 2713); fix pass dispatched (2026-09-24)

Both reviews of PR 2603 MERGEABLE-AFTER-FIXES on `2216e0c00`,
converging; no unilateral MAJOR. Every executable claim held
(red-first rows reproduced on the merge base; carry-always and
drop-always red what the PR says; `review_d18` holds `kef` at 40).
Bilateral, both by execution: the two invariants the PR argues in
prose — `kef` keeping the surviving face's own rows (the run door's
reason for existing) and the drop running before the orphan sweep —
each survive a mutant across `topo` and `sweep` (one reviewer rated
both MAJOR, the other MINOR); the claimed evidence filing on the PCERT
row was never made; the precondition-order paragraph is still out of
order on `SameFace`; the new surviving-face resolution changes which
typed error multi-fault corrupt inputs see, undisclosed; `Neither`'s
definition is now false for two doors that drop rows. One reviewer
alone: the PR body's "face → loops → run" composition with PR 2594 is
false (two removal loops, `same_chart` at three sites once both
merge). Ruled for the fix pass: decide the chart in `kef`'s plan phase
and carry the decision (the ordering then does not exist), one
predicate-free removal primitive with one `same_chart` per decision
site, `mef`/`kef` to `Transfers` with the minting posture explicitly
left to its ruled unit, the filing made, the refusal change disclosed
and the paragraph made true. Fix pass dispatched as a fresh lane on
the inherited branch, the implementer's arm (the unit finishes under
the protocol it started in); reports archived privately. Row recorded
at merge.

## PR 2594 red after its merge-forward: VREV's hazard row pinned the old behaviour (2026-09-24)

The run on the merged head `920134175` failed one test in all six
test legs, the same one each time:
`sweep::all vrev_reversed_chart_hazard::reversing_a_chart_under_its_face_strands_the_parameters_on_it`.
VREV added it on 2026-09-15, after this PR's last green run. It swaps
four lofted walls onto reversed charts through `set_face_surface`
and pinned sixteen stranded pcurves beside four stale edge-description
intervals — exactly what this unit changes: the setter now drops the
rows of a face whose chart changed, so the walls arrive rowless and no
pcurve is stranded, while the description intervals (not the setter's
to touch) stay stale. The row is re-baselined on the branch (sixteen
become none, the four stand, the module doc says why), and
`reversed_v`'s "What this does not do" paragraph, which made the same
claim, is re-worded to what holds (PROPS' file; seam on its log). A
post-review commit reaching test code, by the orchestrator; it re-earns
the gate, and the row records it.

## PR 2603's fix pass ended on a usage limit after its last push; PR 2594 was never tested (2026-09-24)

PR 2603's fix-pass lane stopped on a usage limit after pushing all
three of its commits (head `8de0718b4`). Its worktree was clean, no
detached build was running, and its scratch held the drafted PR body
and the logs of the local chain the body cites: `topo` 760 + 585 + 14
+ 11, `sweep` 17 + 1501 + 2, the release selection's 20, clippy and
fmt clean. The only step it had left was posting the body, and the
orchestrator posted the draft verbatim except for one gendered
reference to Ev. There is no relaunch, because nothing is unfinished.
Its tokens and wall time are lost with its report, the second time for
this unit, and the row records them as missing data. Hosted CI is
running on the head.

PR 2594's re-baseline head `b5d25ac44` never ran CI: GitHub marked the
PR `dirty` against main. GitHub's merge ignores the union attribute on
the logs, so a conflict that merges clean locally still blocks the
`pull_request` run. Merged main forward (`3ec9def74`), checked that no
log lost a line from either side, and pushed. The one code file both
sides touched, `pcurves.rs`, merged textually clean.

Seam between the two slots: each makes `same_chart` `pub(crate)`, and
PR 2603's `drop_rows` is the removal PR 2594's `drop_face_rows` should
call. Whichever lands second folds the face door onto it. PR 2594 is
expected to land first, so the fold goes with PR 2603's merge-forward.

## B5 slot 2 delivered as PR 3148; its dual dispatched (2026-09-24)

`topo/rebasing-gate-null-edges-and-no-move` came in as PR 3148, head
`36c7d0f36`, hosted CI green on the full matrix. The lane took shape 1:
a typed `RebasedNullEdge` refusal for any null edge in a moved run, and
the M7-8 over-refusal kept and documented, with `mev_null` +
`set_edge_curve` named as the way to split without moving. The
ratification check found that shape 2's surface is ratified: DESIGN.md
Q1's "comparison-free by construction" (`03353d5da`) and the retired
production bit-identity channel. So shape 2 is written up on the m7-8
row as the `[ev]` proposal, and its own recommendation is the
comparison-free third option. The `[ev]` PR opens from main once
PR 3148 merges. The two can't share a PR, because the unit merges on
its own authority and a question must never sit on a merged PR. The
lane's seam: `merge_faces.rs` is double-claimed with ZIP, and the edit
is one arm in an exhaustive match, so this is not a crossing.

Dual dispatched at 05:21 UTC, run concurrently on the frozen head
`36c7d0f36` under `docs/DUAL-REVIEW-PROTOCOL.md`. The briefs are
identical apart from lane label, build target and scratch path; hashes
are stored privately. No method was relaxed for either reviewer. This
is the first row for the dual-review log.
## The run doors merged: PR 2603 closes `mef-and-kef-move-half-edge-runs-…` (2026-09-24)

The fix-pass head `8de0718b4` is green on the full matrix (run
35952065552; the filter reads `CONFIG_SOURCE=lane:unsampled
eps:unsampled klint:unsampled` at tier closure, and `gate ok` is
green). Every adjudicated item was taken and none was refuted.
- `kef` decides the chart in its plan phase, so the ordering the
  first head argued in prose no longer exists. Both reviewers' pins
  are rows now, and each mutant reds exactly its row.
- One predicate-free removal, `drop_rows`, sits under one `same_chart`
  per decision site. The first head's double evaluation on the loop
  path is gone.
- `mef`/`kef` are `Transfers`.
- The PCERT evidence is filed, and the multi-fault refusal change is
  disclosed with a lib row.
- Four rows filed: TOPO's `sense`/`same_chart` seam, ORIGIN's
  unchecked `set_surface_source`, META's rotting tracker paths, and
  TRIM's recycled-slot doc claim.

The ordinal-2713 row rides as this PR's last commit. The pair has no
unilateral MAJOR: the first review rated the two unpinned invariants
MAJOR and the second MINOR, so they are bilateral. The implementer
lane lost its tokens and wall time twice over, and they are recorded
as missing data. Slot 1 is concluded. PR 2594 lands second and folds
its face door onto `drop_rows` in its merge-forward.

## PR 2594 merged forward over PR 2603; the face door folds onto `drop_rows` (2026-09-24)

PR 2603 went green first and merged first (`af04748de`), so PR 2594
lands second and owns the seam. Main is merged into its branch
(`29aa4b345`), and `drop_face_rows` now hands its `stored_rows` walk
to `drop_rows`. That leaves one removal under every chart-changing
door.
- `same_chart`'s `pub(crate)` merged identically.
- `pcurves.rs`'s two prose hunks now name all six doors.
- In the shared test file, the two appended sections both stand (run
  doors, then setter). The duplicated `flat()` helper is kept once,
  and both sections were checked to be verbatim against their sides.
- The module doc and the setter section's opener no longer count the
  doors above them.

Local on the merged head: `cargo test -p topo` (762 + 594 + 14 + 11),
and clippy `-p topo --all-targets -D warnings` is clean. The row for
ordinal 2712 rides after this head goes green on hosted CI.

## The re-basing-gate dual concluded (PR 3148); fix pass dispatched (2026-09-24)

This is the first pair under `docs/DUAL-REVIEW-PROTOCOL.md`. Both
reviews of `36c7d0f36` came back APPROVE-WITH-FIXES, with no MAJOR
from either (6 and 6 MINOR). Reports are archived privately. The
attribution-stripped coding used blinding byte 233.

Bilateral, all by execution:
- The PR's reason for refusing a run holding BOTH halves of a null
  edge is false. Both ends land on the new vertex, one point by
  structure, and the one-half mutant survives every row.
- The documented run order between the null arm and the carrier arm
  is unpinned: the mutant survives.
- The `Display` text claims what the gate cannot know.
- The M7-8 no-move spelling is oversold. One review found tier 3
  refuses the result. The other found the two calls are not atomic:
  a failing second call leaves a null edge at rest.
- The filed `kev` evidence claims an over-refusal with zero measured
  instances. One review also measured 58 zip kills merging
  ulp-distinct vertices.
- The stale-curve-key drive-by is unpinned.

Also bilateral: the rationale is restated in five or six homes, a
sibling of `NullScaffoldCurve`, the `19032e09f` authorship read as
ratification, and `needs_ev` handed off with no schedule.

One review alone, confirmed by the orchestrator: `topo::query` holds a
PRODUCTION bitwise comparison at `T: Bounds` (`same_point_bits`, used
by `rim_of`'s `same_circle`, from `c512a2e34`, unratified). The
bit-identity gate script cannot see it. So the lane's "no door
exists" premise is true only at `T: Real`. Shape 1 stands, because the
retirement governs, and the `[ev]` proposal must show Ev this. The
other review had concluded no door existed.

Ruled for the fix pass:
- Refine the full stop structurally: refuse only when the run holds
  exactly one half.
- Pin the run order and the drive-by.
- Fix the `Display` text and the variant doc, and give the rationale
  one home, corrected for `query.rs`.
- File the `query.rs` bit compare and the gate's blindness on the
  owner's slate.
- Assert the M7-8 spelling through the public `mev`, with its tier-3
  reading and non-atomicity stated.
- Correct the `kev` evidence to what was measured.

The fix pass is dispatched as a fresh lane on the unit's branch. The
program charter's stale premise (`program.md`, the run doors' clause
and the gate's) is re-worded by the orchestrator at this unit's merge.
Tally unchanged; the pair is fair (no relaxation, neither review
interrupted).
## The setter merged: PR 2594 closes `set-face-surface-leaves-…` (2026-09-24)

The merged-forward head `29aa4b345` is green on the full matrix (run
35962645677; the filter reads `CONFIG_SOURCE=lane:unsampled
eps:unsampled klint:unsampled` at tier closure). It carries main
through PR 2603 and the fold PR 2603 named: `drop_face_rows` hands its
`stored_rows` walk to `drop_rows`. Every door that changes a row's
chart now calls one removal after one `same_chart` at its own site.
The fix pass took every adjudicated item, and none was refuted:
- The setter decides the chart before the orphan sweep, which retires
  the ordering duty. The orphaning row reds when the decision moves.
- `set_edge_curve`'s note is corrected for the half-minted blind spot,
  with its row.
- The receipt reads nineteen sites in twelve files.
- The mesh residue is filed (now TESS's).
- The `Arc` rung is rowed in `mesh`.

Two orchestrator commits reach code after the review: the VREV hazard
row re-baselined (`b5d25ac44`, sixteen stranded pcurves become none)
and the fold (`29aa4b345`). Both re-earned the gate. The ordinal-2712
row rides as this PR's last commit. Its one unilateral MAJOR (the
half-minted blind spot asserted away) is doc/claim class, recorded and
excluded, so the tally is unchanged. Slot 0 is concluded.

## The re-basing gate merged: PR 3148 closes `a-null-edge-can-be-re-based-…` (2026-09-24)

The fix pass took all ten adjudicated items and refuted none.
- The gate refuses only a run that moves ONE end of a null edge, and
  a run moving both halves keeps the edge one vertex. Each mutant
  (full stop restored, one half skipped, null check after the carrier
  loop, silent `continue`) reds exactly its rows.
- The rationale lives in one home and is corrected for `query.rs`'s
  `same_point_bits`, which is filed on TQUERY.
- The M7-8 split is asserted through `Body::mev`, with its tier-3
  reading and non-atomicity rowed.
- The `kev` evidence is corrected to what was measured.

Head `1baa7735e` is green on the full matrix (run 35964734053). The
orchestrator verified the refinement by reading the gate: it tests
run membership and compares no points. Main is merged forward over
PR 2594 (clean, no conflict). The program charter's stale premise is
re-worded here. The DR-1 row rides as this PR's last commit. The
m7-8 row stays open and carries the `[ev]` proposal, which opens from
main once this lands. Slot 2 is concluded: it ran undrawn, as the
suspension requires.

## Block TOPO-B5 concluded; the `[ev]` PR opened; the next two units cut (2026-09-24)

PR 2594 merged (`0efe5c224`) and PR 3148 merged (`6def0e026`), so all
three slots are concluded. The block's CONCLUDED record is published
to `docs/MODEL-AB-LOG.md`, and slot 2 is recorded as unconsumed by
that protocol (DR-1 instead). PR 3148 was merged forward over PR 2594
after its green run, and topo was re-run locally on the merged head
(770 + 594 + 14 + 11) before merging, since the two touch disjoint
code.

PR 3156 (`[ev]`) asks two questions:
- whether the re-basing gate may get a bit-identity door (recommended:
  no, the two-call split stays);
- whether `topo::query`'s production bit compare is a precedent or a
  violation (recommended: a violation; the repair is TQUERY's).

`needs_ev: true` is set on the m7-8 row there.

Cut next, briefs on their items, both DUAL: `kev`'s two doors (Ev's
(c); `S93` closes with it) and minting the row at the mint site
(phase 1 is the closed-form split under `Decide`). `plan.md`'s Order
drops the block machinery and names the queue behind them.
`three-spellings-of-one-chart-…` gets its missing `priority`/`cost`
(P2, D).
- 2026-09-28 — Seam note from ENCL: PR 3351 (merged `e39a5c4cc4`) routes certification refusals per D4 ¶1 as Ev ruled on PR 3352. Recourse belongs to the decision (`CertCheck::ending()`, one table) and the reading belongs to the door: `geom_brep::certify::recourse(check, RefusedArm, Reading::{Build, AtRest, Adopt})`. `CertifyError`/`PlaneNurbsRefusal` `Display` is now payload-only. Each door appends `ending(reading)`. The `certification: ` prefix is gone. `euler.rs`: `EulerOpError::render(reading)` is an exhaustive match, and `Display` is `render(Build)`. Every other variant's text is byte-identical. (ENCL orchestrator)
- 2026-09-28 — Seam note from ENCL: PR 3382 (merged `9bf495c768`) adds `geom_brep::recourse`, the one table for sized decisions. `Reading`/`RefusedArm` moved there from `certify`, alongside `SizedPass`, `SizedDecision` and `Classified`. certify and the offset meters both route through it. The shared unreadable-margin note now reads "an unreadable or collapsed margin may indicate a kernel bug worth reporting". `euler.rs`, `boolean/mod.rs`, `voids.rs`: `Reading` path only. (ENCL orchestrator)
- 2026-09-29 — Seam note from ORIGIN: `three-spellings-of-one-chart-answer-the-same-question-differently` moved to `work/origin/` (id unchanged). It is the same question as ORIGIN's `two-provenance-free-keys-…` and `set-surface-source-…` (what decides two surface keys are one chart), which a designer pair is weighing now. Separately, ORIGIN's unit `a-chart-spans-solids-after-move-shells-to-new-solid` (Ev's ruling (A), PR 2527) is in flight on `origin/chart-spans-solids-remint` and edits `movefac.rs`. (ORIGIN orchestrator)
- 2026-09-29 — Seam note from ENCL: PR 3418 (merged `3094222a13`) implements Ev's ruling on `[ev]` PR 3402. `Decide::sign_within` returns `Decided { sign, margin }` on every outcome. `k_stats::decide` still returns `Sign`, and its sibling `decide_reported` returns `Decided`; the two share one classify and one log write. `MarginDiag` is now opaque and for error reporting only: no variant to match, no field, no ordering, no f64 conversion. The recourse wording comes from `sized_recourse`, and the only numeric door is `diagnostic_f64_for_error_text()`. `scripts/gates/reporting-margin-door.sh` pins door calls, mints, `sized_recourse` callers and `terminal_sliver: true` per file. `Indeterminate` gains `terminal_sliver`, decided at classify time. If your code matched `MarginDiag::Value/Enclosure/Invalid` or read its numbers, it now uses `kind()`, `is_invalid()` or the error-text door; this PR touched those sites mechanically. (ENCL orchestrator)

## Both implementer lanes died on the weekly limit; continued as fresh lanes (2026-09-29)

Both lanes stopped on the weekly usage limit on 2026-09-24, about an
hour in. Each had pushed its work and opened its PR. The worktrees were
clean and no build was left running.
- **PR 3161 (`kev`'s two doors)**: full body; first CI run red.
  - `bit-identity-debug-only`'s pin for `euler_kill.rs`'s arena-delta
    uses reads 19 against 18.
  - `review_d18`'s spent-graft exposure has `kev` reaching 0 mutation
    phases against its pinned 50: plain `kev` now refuses before
    mutating.
  - Nine interval-lane tests are red.
- **PR 3160 (mint-at-site)**: code and rows pushed. The body is a
  placeholder, and the red-first proof, mutants, receipt, full local
  runs and CI read are still owed.

Relaunched as two fresh lanes on the same branches, each merging main
forward first, with the same build targets as before. Their first
lanes' tokens and wall time are lost with their reports and are
recorded as missing data. Neither PR's dual has started: each
dispatches on its head once that is green.
## `[ev]` PR 3156 answered: no door, and `query.rs`'s compare is a violation (2026-09-29)

Ev answered on 2026-09-24.
1. "no, i.e. 3". The re-basing gate gets no bit-identity door, and
   the m7-8 row closes on the ruling. Ev also asked why this was a
   question when (3) was already the recommendation. It should not
   have been: an option that keeps a ratified decision as it stands
   (here the Q1 comparison-free surface and the retirement) is the
   orchestrator's to take and log, not Ev's to be asked. Only the
   options that would have changed the ratified text were Ev's.
2. "(b), nice catch". `query.rs`'s compare is a consumer, so the
   ruling goes on TQUERY's row and the gate half is filed on GUARD
   (`the-bit-identity-consumer-gate-cannot-see-a-to-bits-read-of-bounds`).
   Both logs have a note.

Meanwhile both implementer lanes (`kev`'s two doors and mint-at-site)
died on the weekly usage limit on 2026-09-24. Their recovery is the
next entry.

## Both continuation lanes delivered green; PR 3160's dual dispatched, PR 3161's queued (2026-09-29)

**PR 3160 (mint-at-site)** is green at `86c73b069b` (run 36550393394);
the lane used 394,182 tokens and 101 min (harness).
- Phase 1 split the closed-form derivation under `Decide` (0 signatures
  move). A complete analytic face is re-minted whole with the pass's
  own rows, and a spline chart refuses typed before mutating.
- Five deviations, the weightiest being that a complete face the
  closed-form lane cannot mint after the surgery is cleared to
  rowless, not refused. Refusing reds 20 sweep rows mid-surgery.
- Tier DUAL: dispatched 09:59 UTC, concurrently, on the frozen head.
  - Both reviewers' targets are identical copies of the lane's trimmed
    warm build, so their method is equal.
  - The briefs are stored with sha256; they differ only in lane label,
    target and scratch.
  - PR 3160's thread was empty at dispatch.

**PR 3161 (`kev`'s two doors)** is green at `ec29ce898` (run
36550392070); the lane used 342,027 tokens and 106 min (harness). The
first run's four reds, fixed:
- the debug-only gate pin, re-pinned 17 → 19 with the same enclosures;
- `review_d18`'s hammer, routed through `kev_describing` so it reaches
  the mutation phase again, with the exposure pin unchanged at 50;
- nine interval 1e-12 rows, where the blend's closure kills now pass
  the merged member's chord (the arc's scaffold residual was
  undecidable at interval), and `attach_contact` states the arc at the
  close.

Its dual is **queued behind PR 3160's**: the disk holds two reviewer
targets at a time, and the protocol reduces simultaneous duals rather
than a reviewer's method. The brief is written.

**Gate note.** Main's CI-latency cut (Ev, #3340, 2026-09-28) narrowed
the per-PR gate. The interval eps rows now run in the nightly, and the
nightly's reds are the orchestrator's. Both reviewer briefs ask for
the interval rows the unit touches to be re-run locally.

**Correction to the gate note above.** The interval LANE no longer
exists. RING-4 deleted the feature, leaving one compile mode
(`scripts/ci-filter.py`, "THE LANE AXIS IS GONE"), so a
`CONFIG_SOURCE` with no `lane:` entry is complete. What the latency cut
leaves to the nightly is sweep's eps 1e-6/1e-12 rows. PR 3161's
first-run reds were the pre-RING-4 interval jobs. PR 3161's queued
brief is re-worded to eps rather than lanes before it dispatches.

## PR 3160's dual concluded; fix pass dispatched. PR 3161's dual dispatched (2026-09-29)

**PR 3160.** Both reviews of `86c73b069b` came back APPROVE-WITH-FIXES,
with no MAJOR from either (6 and 5 MINOR). The harness figures are
374,979 tokens / 86 min and 384,273 tokens / 46 min. The reports are
archived privately, coded attribution-stripped with blinding byte 225.

Every executed correctness claim held:
- the site rows equal the pass's byte for byte on cone, cylinder,
  sphere and torus, seam-wrapping loops included;
- the refusals are atomic at all five sites;
- the red-first rows reproduce;
- no production path persists a cleared face, since every Clear is
  followed by a producer's closing mint.

Bilateral, executed:
- the mutant W5 is a live gap, and each review built a fixture that
  kills it;
- the headline "no Euler operator returns a face half-minted" is false
  (`kfmrh`, `ring_move`, `kef`, `mev_null`), and `MissingCache`'s door
  list is incomplete;
- `Maintains` overstates, because the op clears where the pass refuses;
- the precondition paragraphs omit `PcurveMint`, which sits last;
- the per-face re-walk is quadratic under repeated ops (4.3× at
  N=200), and that is undisclosed.

Also bilateral: the window hull and "complete" re-spelled in
`site_rows` (a fresh instance of the class the fix closes), a dead
`Corrupt` arm, `SiteHalf` exported for no one, and stale prose.

One review alone:
- deviation 1's figure is about 6,000 Clears reaching 161 tests, not
  "20 rows";
- the unminted control reaches only the fast path;
- whether a corrupt body errors depends on rows held elsewhere.

The two reviews contradicted each other on the gate. One said only the
default lane ran; the other said the lane axis is gone, and that one
is right (RING-4).

**Deviation 1 (clear, don't refuse) is ruled the operator's answer.**
It is consistent with Ev's ruling (never half-minted; a typed refusal
only at the fitted frontier), and every production Clear is followed
by a closing mint. It gets its row. The fix pass is dispatched on the
union: rows for W5 (both fixtures), the `kef` probe and C2 across the
charts; the headline scoped; `Maintains` re-worded; the order
paragraphs completed; the kept-ring re-walk cut and the remaining
quadratic filed; one home each for the window and "complete"; the rest
of the prose. The tally is unchanged. The pair is fair: identical
targets and briefs.

**PR 3161's dual dispatched** at 11:30 UTC on the frozen head
`ec29ce898`. Briefs are stored with sha256; PR 3161's thread was empty.
R1's target is the implementer's warm build of this head. R2's is the
trimmed copy warm on PR 3160's head, so R2 rebuilds more. That is a
wall-clock asymmetry only; the method is identical.

## PR 3161's dual concluded, one tally candidate; fix pass dispatched (2026-09-29)

Both reviews of `ec29ce898` came back APPROVE-WITH-FIXES. The harness
figures are 311,864 tokens / 28 min and 288,648 tokens / 32 min. The
reports are archived privately, coded attribution-stripped with
blinding byte 200.

**The one MAJOR, which one review raised alone by execution:**
`kev_describing`'s write loop has an `unreachable!` that a torn body
reaches. Two `next` tears put the killed half into the dying vertex's
orbit, so the member set includes the killed edge, and after
`kev_execute` removes it the loop panics. Plain `kev` refuses typed on
the same body, naming the killed edge as a member. A seeded search on
a `review_d18` fixture found 22 panics per 96,000 kills, and the
release corrupt-input job's varying-seed torn sweep drives this door.
It is code class, deduped, executed, and the pair is fair, so it is
**a tally candidate**: the unit's plan phase did not prove what its
mutation phase `unreachable!`s. The other review measured the torn
row's reach and found no panic on its fixture.

Bilateral, executed:
- plain `kev` refuses every certified fan merge, including a zero-move
  one (the exact inverse of a certified `mev` refuses);
- the describing door's precondition order is false (the survivor's
  point is resolved first);
- "`rebased_endpoints` is the only home" is false (four new
  derivations, one of them a different rule in sweep);
- two gate arms are unpinned (the null-kill skip, and the member
  dedupe);
- the walk lists every member, so the unlisted gate and the keys-only
  refusal are unfuzzed.

One review alone measured the torn row reaching `kev`'s mutation phase
zero times, at base and head.

**Ruled:** plain `kev`'s narrowing is forced by Ev's rulings (the
keys-only door, the witness rule, the retired bit-identity question).
It is written onto the item's `## Ruled` at merge, not re-asked; the
docs and PR title are to state the code's semantics.

The fix pass is dispatched on the union, the MAJOR first: the plan
proves the member set excludes the killed edge, and a torn orbit
refuses typed in both doors. With it:
- a public read door for the merged members and their endpoints, so
  callers stop re-deriving them;
- rows for the unpinned arms;
- fuzz draws for the unlisted gate and the keys-only refusal;
- one home each for the null arm, run order and the write half;
- the arc-scaffold width filed.

Tally after this pair: +1.
## Mint-at-site merged: PR 3160 closes `half-edge-minting-euler-ops-…` (2026-09-29)

The fix pass (478,158 tokens / 71 min, harness) took all ten
adjudicated items and refuted none.
- W5 is killed by both reviewers' fixtures. After the kept-ring cut it
  is equivalent by construction.
- The headline is scoped to complete faces, and `MissingCache` lists
  every door that can still half-mint.
- `Maintains` says what holds.
- `PcurveMint` sits last in the three order paragraphs. The body-wide
  fast path is gone, so the gate reads the touched faces only.
- Kept loops keep their rows unwalked: the ring bench is 2.1× faster
  at N=200. The remaining per-loop quadratic is filed.
- One home each: `certify_walked` for the window-plus-certify pass,
  `StoredRows::complete` for "complete".
- The orchestrator read `certify_walked`. It is all-or-nothing per
  face, so a failed certification now leaves no partial row set where
  `mint_face` used to keep one. That is the one change the pass itself
  sees.

Head `e14f763548` is green (run 36568174959). Main was merged forward
at close; that merge was clean. The DR-23 row rides as this PR's last
commit. The pair has no MAJOR, so it advances neither the tally nor
the found-a-MAJOR count under the 2026-09-28 readout rule.

## `kev`'s two doors merged: PR 3161 closes `kevs-fan-merge-…` and `S93` (2026-09-29)

The fix pass (447,998 tokens / 79 min, harness) took all nine
adjudicated items and refuted none, declining one sub-part with a
reason.
- **The MAJOR is closed at its root.** `kev_plan` proves every
  merged-fan half starts at the dying vertex, so the killed edge is
  out of its own members by construction and a torn orbit refuses
  `OrbitBroken` in both doors. The orchestrator read the proof.
- Rowed: the reproduction, and the seeded search's first
  counterexample pinned deterministically.
- The release selection is clean at five fuzz seeds.
- `kev_merged_members` is the public read door, and the callers'
  re-derivations route through it.
- The generator now asks the keys-only refusal and the unlisted-member
  gate on clones before each kill.
- One home each for the null arm, run order and the curve write.
- The lane-door variant was declined: `mev` takes none, and no kill
  caller has a plane × NURBS member.

Head `06413b6ed` is green (run 36572774874).

The lane disclosed that `mev_fan_plan` trusts the orbit's start
vertices the same way. It carries the corruption rather than
panicking, and is filed now (`mev-fan-plan-trusts-the-orbits-start-vertices`,
P2), since a PR-body disclosure is not a slate row. The ruling as
built (plain `kev` refuses every certified fan merge, forced by Ev's
standing rulings) is written onto the item. `S93` closes with PROBE's
log noted. The DR-24 row rides as this PR's last commit: **one tally
candidate**, and the pair advances both counts.

## `kev`'s two doors merged; the next two units out (2026-09-29)

PR 3161 merged (`6666d3c5c`) with DR-24 as its last commit. The pair
carries one tally candidate, so the running tally is 4 of 8 and pairs
that found a MAJOR number 9 toward twelve. `S93` is closed, and the
ruling as built is written onto the `kev` item.

In flight:
- **`mint-face-surface-and-sense-…`** (P1, E; tier SINGLE, full): a
  face minted on the parent's chart inherits its `sense` through
  `same_chart`. After ORIGIN's PR 3414, the disagreement is narrowed
  to the shared-`Arc` case.
- **`mev-fan-plan-trusts-the-orbits-start-vertices`** (P2, E; tier
  SINGLE, full): `kev_plan`'s torn-orbit proof, one door over, with a
  receipt of every orbit walk that trusts start vertices.

Two rows the minting unit filed get their missing `priority`/`cost`
(P2, D): `loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`
and `mev-null-leaves-a-complete-curved-face-half-minted`.

## The sense unit delivered as PR 3467; its single review dispatched (2026-09-29)

PR 3467 is green at `a7224a17d0` (216,631 tokens / 45 min, harness).
- `mint_face_surface_and_sense` inherits the parent's `sense` exactly
  when `same_chart` holds, and the orientation argument is written.
- Two consequences, both rowed: `Shared(second key, one Arc)` now
  inherits, and so does `New(parent's own Arc)`. The second is a
  disclosed deviation from the brief's control.
- The mutant (key equality) reds exactly the two new rows.

Tier SINGLE, full: one Opus reviewer dispatched on the frozen head,
using the lane's warm target. PR 3467's thread was empty.

## A container restart cost two lanes; both units recovered to review (2026-09-29)

The container restarted around 14:30 UTC, stopping two lanes:
- **The `mev_fan_plan` implementer**, which had already pushed
  everything. It opened PR 3472 (green at `a1fed5f736`) and posted its
  full body. What was lost is its report, so its tokens and wall time
  are missing data.
- **PR 3467's single reviewer**, which died mid-mutant. Its worktree
  held an uncommitted `euler.rs` edit, discarded with the worktree. It
  is re-dispatched fresh on the same frozen head, and the lost review
  counts for nothing.

PR 3472's full review is dispatched too. The two reviewers run
concurrently on the targets warm on their heads. The state sync
(PR 3471) merged.

## PR 3467's review: NOT-MERGEABLE-AS-IS. The fragment-sense rule goes to a design fork (2026-09-29)

The single full review of `a7224a17d0` (223,428 tokens / 15 min,
harness; archived privately) found two MAJORs.

1. **For `mfkrh`, inheriting the parent's `sense` on the parent's chart
   is geometrically wrong.** A promoted ring bounds a face facing
   opposite to its parent.
   - Executed on `holed_block(3,[1.5])`: both `Inherit` and
     `Shared(own key)` mint the parent's bit, and tier 3 refuses
     `LoopRoleInverted`. The `mef` control validates.
   - The defect predates PR 3467 (it holds under key equality), and
     the PR extends it to the shared-`Arc` rung. The PR's `mfkrh` row
     pins the wrong bit on a demoted panel that faces the parent's way.
   - Every production same-chart `mfkrh` overrides the bit
     (`shell.rs`, `splitting/finish.rs`).
2. **`docs/DESIGN.md` D1 states the rule the PR changes**: "a face
   landing on the old face's surface key takes that face's bit. Key
   equality, never a numeric compare". It was untouched, and the PR
   body wrongly called the rule unratified.

The orchestrator's brief is at fault for the second: it asked for no
ratification check before changing what D1 decides. The pickaxe traces
the clause to `80c5843f5d`, a DESIGN.md D1 sync in August. The review
shows D1 is wrong as written for `mfkrh`, so the question is a
**design fork** on ratified text.
- PR 3467 is held.
- Per the 2026-09-24 procedure, two designers were dispatched
  concurrently on one problem statement (no candidate answers), each
  pointed at `docs/prompts/designer.md`.
- The blinding byte is committed to `analysis/design-fork/topo-fragment-sense`.

The `[ev]` PR opens once their recommendations are clear, carrying
both `For Ev` sections as A and B.

## 2026-09-29 — the fragment-sense fork goes to Ev (PR 3480)

Both designers delivered. **First reports agree** on one final state:
- on the parent's chart the operator derives the bit (`mef` the
  parent's, `mfkrh` its negation, which the ring's winding forces);
- on any other chart the caller states it in the spec
  (`New { surface, sense }`, `Shared { key, sense }`); no default `true`;
- `set_face_surface` takes the spec and `set_face_surface_and_sense`
  folds in.

Both call the smaller variant (fix the derivation, keep the default)
defensible. The one residual: A checks a stated bit against the
derivation by `same_chart`, B by key equality (and only leans to the
refusal). No reconciliation round; the residual goes to Ev as a
sub-point, with my lean to `same_chart`.

- Effort: A 136.9k tokens, 30 tools, 393 s; B 139.2k tokens,
  49 tools, 433 s. Reports archived privately.
- Ratification check: D1's bullet is `80c5843f5d`, merged in PR 158
  (merged under Ev's account, no discussion). Treated as ratified,
  since the answer changes what D1 decides, not a symbol it names.
- PR 3480 edits D1's bullet to the agreed answer, sets `needs_ev` on
  `mint-face-surface-and-sense-reads-key-equality-where-same-chart-reads-provenance`,
  and carries fork-log row 16's recommendation half.
- PR 3467 stays held. Once Ev answers, it is re-aimed rather than
  replaced: keep `same_chart`, rebuild the `mfkrh` row on a genuine hole
  (`holed_block(3,[1.5])` + `describe_as_intersections`) asserting the
  negation, and apply the spec change if Ev takes the full answer.
  The fix pass then checks what reads the transient `mfkrh(Inherit)`
  bits in `boolean/finish.rs`, `boolean/rest.rs` and
  `splitting/reassembly.rs` (they flip from `true` to `!parent`), and
  re-baselines `reassembly.rs`'s oracle if it moves.
- Off the question, not filed: both designers note that
  `splitting/finish.rs`'s `section_sense` measures a winding where the
  bit could be carried structurally. A is unsure the null face's bit is
  honest at mint, so it waits for the answer. If Ev takes only the
  smaller variant, `set_face_surface` keeping a bit across a chart
  change gets its own issue.

## Ev ruled the fragment sense; PR 3480 merged, PR 3467 re-aimed (2026-09-29)

Ev on PR 3480: "i agree with your recommendation!" That is the full
answer, with `same_chart` as the refusal's test. PR 3480 merged
(`31539d41de`) with D1's new bullet, fork-log row 16 complete, the
item's `## Ruled` section, and the item's cost raised to M. Its
recorded decision matches both designers on the final state and A on
the residual.

The implementer dispatched on `topo/sense-reads-same-chart` re-aims
PR 3467 under the ruling:
- the spec carries the bit;
- `mef` derives the parent's bit and `mfkrh` its negation;
- a contradicting stated bit on `same_chart` is refused typed;
- `set_face_surface` takes the spec;
- the sweep, rim-glue and adopt callers state their bits;
- the transient boolean promotions are audited;
- the review's MINORs and style notes are folded in.

It builds on the lane's warm target. Tier after delivery: SINGLE,
full.

## PR 3472's review: NOT-MERGEABLE-AS-IS; fix pass dispatched (2026-09-29)

The single full review of `a1fed5f736` (270,871 tokens, 147 tools,
45 min, harness; archived privately) confirmed the non-strut proof by
execution. It found no over-refusal across about 326k calls on valid
bodies, or anywhere under an instrumented hook over five crates'
suites, and the check's mutants red the rows. One MAJOR, three MINOR,
five NOTE, nine style notes.

- **MAJOR (accepted):** the strut seam's premise is false.
  - A strut on a torn orbit returns `Ok` and splices its new `he_plus`
    into the torn orbit (`OrbitForeignMember`), on the torn strutted
    segment and on the cube.
  - In the tear search, 120 of 370 torn-walk strut calls put a minted
    key in an orbit error.
  - The PR's own rationale for refusing past `he2` applies at a
    zero-length run, so struts now prove the walk too.
- **Accepted:**
  - Q1: one helper for the walk check, shared with `kev_plan`.
  - The read-side row gains the missed `edges_of_vertex` /
    `faces_of_vertex` callers in sweep, and the rho-shaped-merge
    residue (NOTE 4).
  - The false "defined twice" claim, and the unscoped "never panics".
  - A row pinning `OrbitBroken` ahead of the `prev`-link `StaleKey`.
  - The unverifiable seed-57 comment.
  - `null.rs`'s restated site list.
- **Not ruled this pass:** `OrbitBroken { he }` naming the origin
  rather than the stray member, and the string-selected control door.

The fix pass is dispatched on `topo/mev-fan-orbit-proof` with the
reviewer's probes to adopt. After it: close, log, merge (single tier,
no DR row).

## Check-in 16:30: two CHROME rows arrive; the slate is re-cut (2026-09-29)

CHROME filed two TOPO rows, both P2, E, from its escalation triage:
- `topo-escalations-offer-a-declaration-the-door-cannot-take`:
  `split_edge`'s in-band interiority forwards the declare menu to
  doors that take no declaration.
- `declaration-contradicted-renders-an-invalid-margin-and-the-declare-menu`:
  the text is wrong for `recl.rs`'s non-planar pairs.

Both are refusal text, not topology. They join the P2 queue behind
the two rows PR 3472 filed, and they could share one unit because they
touch one error family's rendering.

Lanes: PR 3467's re-aim implementer and PR 3472's fix pass are live.

## PR 3472's fix pass delivered; the item closes on the branch (2026-09-29)

The fix pass took 235,235 tokens, 110 tools and 55 min (harness).
Head `e12922d1b5` passed `gate ok` on run 36601125342. The two runs
before it were red on `corrupt input (release profile)`, a pinned
count the fix moved.

The orchestrator read the diff:
- `mev_fan_plan`'s strut arm is gone, so a strut walks, closes and
  proves its start vertices like a split does.
- The start proof is `Body::require_orbit_starts_at`, one helper
  shared with `kev_plan`. A dead member reads as `OrbitBroken`, not a
  panic.
- A strut whose walk does not close now refuses `FanOrbitBroken`
  (tier-1-invalid input). That moved `review_d18::SPENT_GRAFT_EXPOSURE`
  for `mev_line` from 78 to 54. Instrumentation confirmed the 24 lost
  calls are exactly those refusals, and it was re-baselined with the
  reason.
- Tear search: the strut residue went from 120 to 0, the non-strut
  numbers are unchanged, and there is no over-refusal.
- Four `assert_err_*` helpers fold into the deep one. The copy that
  was weaker gives its 13 callers a stronger check.
- The three snapshot functions are filed as
  `deep-snapshot-is-written-three-times`.

The item closes on the branch. Merge once CI on the closing head is
green.

## PR 3472 merged; the kill-ops anchor unit out (2026-09-29)

PR 3472 merged (`54963e3bd5`), closing
`mev-fan-plan-trusts-the-orbits-start-vertices`. It is single tier, so
there is no DR row. Its filed row `deep-snapshot-is-written-three-times`
gets P3, E.

Dispatched: **`kill-ops-anchor-emanating-on-an-unproven-next-mate-step`**
(P2, E; tier SINGLE, full once it delivers).
- `kef`, `kemr` and `kev` prove the half-edge they re-point
  `emanating` at, through the one start-vertex helper that
  `kev_plan`/`mev_fan_plan` use.
- The item's three counterexamples become rows.
- The measurement is re-run after the fix, and the class gets a
  receipt.
- It builds on the target the merged unit left warm.

Two lanes are live: this one and PR 3467's re-aim.

## The kill-ops anchor unit delivered as PR 3483; its single review out (2026-09-29)

PR 3483 is green at `d9465eb31e` (277,361 tokens, 163 tools, 48 min,
harness).
- `kef`, `kemr` and `kev` (both doors) prove each `emanating` anchor
  in their plans through `require_orbit_starts_at`, called on a
  one-member slice. `kev`'s `KevPlan` carries the anchor.
- The item's three counterexamples are rows, red on the base both
  ways (`Ok` with debug assertions off, the postcondition panic in
  dev).
- The over-refusal row covers `review_d18::FIXTURES`.
- An `#[ignore]` measurement row takes "`Ok`, anchor off" to 0 for
  all three ops.

Filed:
- `kill-ops-loop-anchor-on-an-unproven-next-step` (P2, measured):
  the same ops' loop-first writes.
- `revert-anchors-trust-a-torn-next-or-prev` (P3, by reading).

Disclosed outside the PR: a stray grep printed one line of the
dual-review log. It was not acted on, and the protocol it would
contaminate is not live here. The lane also found release-profile
clippy dead-code errors in `crates/topo/tests/loop_reparenting_pcurve_rows.rs`,
which predate the PR; CI never lints release, so they are noted, not
filed.

Tier SINGLE, full: one Opus reviewer is on the frozen head, on the
lane's warm target.

## The sense re-aim delivered (PR 3467 at `15a78f05fa`); re-tiered to DUAL (2026-09-29)

The re-aim implementer took 517,510 tokens, 282 tools and 2 h 07 m
(harness). CI is green on run 36608688103.
- One resolver (`resolve_face_surface`, taking `ParentSide`) asks the
  chart question once, derives the bit on the parent's chart (`mef`
  with the parent, `mfkrh` against it), refuses
  `SenseContradictsChart`, and writes the stated bit elsewhere.
- `set_face_surface` takes the spec, and `set_face_surface_and_sense`
  is gone.
- `mvfs`/`mfkrh_plug` take a stated bit (242 sites).
- Every sweep, rim-glue, adopt and offset caller states its bit.
- An instrumented second pass caught four test re-charts that relied
  on the setter keeping a bit.
- No baseline moved.

**Re-tiered from SINGLE (logged at dispatch) to DUAL.** The delivered
change reaches every face-minting caller across the workspace
(170 files), and a wrongly stated bit on a NURBS face ships silently,
since check 6 does not read NURBS. That is the tricky, hard-to-reverse
class the dual tier covers. The re-tier follows the delivered scope,
not any review outcome.

The pair dispatches concurrently when PR 3483's reviewer frees its
target: disk has room for two warm targets, not three. Per protocol
item 4, fewer simultaneous duals rather than a narrowed method.

## PR 3483's review: APPROVE-WITH-FIXES; fix pass out. PR 3467's dual pair out (2026-09-29)

**PR 3483.** The single full review of `d9465eb31e` took 281,838
tokens, 125 tools and 62 min (harness); archived privately.
- **Confirmed by execution:**
  - the counterexamples at base and head, with the PR's tables
    reproduced exactly;
  - 0 `OrbitBroken` across 24,297 valid bodies (468k calls per op),
    including 28k `kef` calls with `u == w`;
  - an environment hook over five crates' suites fired only where
    tears are planted.
- **MAJOR-1 (accepted):** the `None` arms (`kev_plan`'s segment arm,
  `kef`'s survivor, `kemr`'s empty side) decide "no anchor" from the
  same unproven `next` step. They write `None` on a vertex that keeps
  incidence, through `Ok`. It is the same residue at base, and in
  scope because a `None` anchor is an anchor write.
- **MAJOR-1b (accepted):** the fix's fan-first order in `kev_plan`
  assumes `mate(m) == he` without checking it. Six `EdgeBijection`
  calls moved from a dead `Some` anchor to a `None` on a live vertex.
  This is the style lane's "a fix mints a fresh instance". The PR's
  `NextForeign`-only, `Some`-only probe could not see either.
- **Also accepted:**
  - MINOR-2: M10/M12 survive, since each op pins one side; add `u == w` rows.
  - MINOR-3: the receipt missed the `Empty` loop writes; they go to
    the loop row.
  - NOTE-4: the `OrbitBroken` doc.
  - NOTE-5: the revert row is now measured (168/576 `next`, 120/576
    `prev`).
  - Q1: one helper for the anchor loop.
  - Q3: the probe gains `None` and `EdgeBijection` columns.
  - Q4: stale module-doc sentences.
- The fix pass is dispatched on a fresh target (`topo-anchorfix-target`,
  non-incremental), because the pair below holds both warm ones.

**PR 3467, DUAL.** Two Opus reviewers are dispatched concurrently on
frozen `15a78f05fa`.
- The two briefs are identical except for lane label, target and
  scratch; hashes are stored privately.
- The coding byte is drawn and recorded privately.
- The PR thread was re-read before briefing: it is empty.
- R1 builds on `topo-rebase-target` (warm on this head) and R2 on
  `topo-mefkefr2-target` (warm on topo at another head). Only the
  warmth differs, not the method.

## PR 3483's fix pass delivered; the item closes on the branch (2026-09-29)

The fix pass took 359,967 tokens, 181 tools and 90 min (harness).
Head `c50e167deb` passed `gate ok` on run 36625875091.

The orchestrator read the diff:
- `Body::require_kill_anchors` proves each `(vertex, anchor, origin)`
  write:
  - `Some` goes through `require_orbit_starts_at`;
  - `None` needs no live half-edge outside the killed set starting at
    the vertex.
- The `None` proof is an arena scan, not the orbit walk the brief
  suggested, because the walk's first step is the torn step itself.
  That deviation is reasoned and right. Its cost matches the kills'
  existing deterministic full-arena orphan reap.
- `kev_plan`'s arms each prove their own anchor, so the reorder no
  longer rests on `mate(m) == he`. The mate's own-edge gap is filed
  (P3).
- The widened probe runs 856k calls per cell. At head, both vertex
  columns are 0 for every op and every tear kind. The reviewer's own
  search is also 0 across six tear kinds.
- All 21 mutants go red, and M10/M12 are closed.

The item closes on the branch. Merge after CI on the closing head.
Single tier, so there is no DR row.

## The two CHROME refusal-text rows go out as one unit (2026-09-29)

Dispatched **`topo-escalations-offer-a-declaration-the-door-cannot-take`**
and **`declaration-contradicted-renders-an-invalid-margin-and-the-declare-menu`**
together (P2; cost E each, M together). Both route topo's refusal
subject and recourse by `diag.predicate` and share
`BooleanError`'s `Display`. The unit covers:
- `SplitParamEscalated` stops offering the declare menu to doors that
  take no declaration;
- `BooleanError::Escalated` routes its non-coincidence raisers;
- both `DeclarationContradicted` arms drop the false `INVALID`-margin
  text for a clause naming the contradicting predicate, with one
  labelled lever.

It builds on a fresh non-incremental target. Tier: SINGLE, full.

## PR 3483 merged (2026-09-29)

PR 3483 merged (`997d5d2088`), closing
`kill-ops-anchor-emanating-on-an-unproven-next-mate-step`. It was a
single-tier review, so there is no DR row. Its three filed rows are
queued: `kill-ops-loop-anchor-on-an-unproven-next-step` (P2, E), and
`revert-anchors-trust-a-torn-next-or-prev` and
`kef-and-kev-take-a-mate-whose-own-edge-is-another` (P3, E).

## PR 3467's dual review: both APPROVE-WITH-FIXES, no MAJOR; the union fix pass is out (2026-09-29)

| | verdict | findings | effort (harness) |
| --- | --- | --- | --- |
| R1 | APPROVE-WITH-FIXES | 0/2/7 | 452,785 tokens, 1 h 55 m |
| R2 | APPROVE-WITH-FIXES | 0/3/7 | 424,980 tokens, 2 h 43 m |

Both reports are archived privately.

**What both confirmed by execution:**
- every production stated bit traces to a source that knows the
  material side, with a guard mutant for each;
- no transient bit reaches a deciding reader or escapes a door;
- goldens are byte-identical at base and head on the curved boolean
  and split corpus;
- inward and outward sweeps per family, including NURBS lofts, are
  checked by an independent outward-normal probe;
- the gate ran sweep's 1e-6/1e-12 rows too, which corrects the brief.

**The shared hole:** the mutant `Against => false` survives every
row, because every `mfkrh` parent is `true`, so the negation is
unpinned for a `false` parent. R2's probe pins it.

**Coding:** no unilateral MAJOR, so the tally stays 4 of 8. The pair
found no MAJOR, so pairs toward twelve stay 9. Fair: identical briefs,
targets differ in warmth only. Coding is recorded privately. The DR
row rides as the PR's last commit.

**The union fix pass:**
- rows for the `false`-parent negation and for shared-payload `mfkrh`
  validity, both from the reviewers' probes;
- a pinned `ring_rows` and a non-vacuous ring-nesting assert;
- the stale prose from both reports;
- the rule's restatements cut to pointers;
- the unread disc bits said plainly, and a row or a filing for the
  unexercised band-run;
- one bit source per `full.rs` wall;
- the item's title;
- the PR body and seam-note corrections.

`mvfs`/`mfkrh_plug`'s unvaried `sense` argument is kept: it is the
ruling's shape, with every bit at the call site.

Disk dropped to 2.6 GB during coding. The idle R2 target was deleted,
bringing it back to 13 GB, and the fix pass runs on R1's warm one.

## The loop-anchor unit out (2026-09-29)

Dispatched **`kill-ops-loop-anchor-on-an-unproven-next-step`** (P2, E;
tier SINGLE, full):
- `kef`, `kemr` and `kev` prove each surviving loop's `first` lies in
  that loop, and that a loop they empty keeps no member;
- this goes through one helper beside `require_kill_anchors`, with
  typed refusals before mutating;
- the probe's loop column is asserted 0;
- the unit may close the mate-edge row if its proof makes `kev`'s two
  tests agree.

It runs on a fresh non-incremental target. Three lanes are live: this
one, PR 3467's union fix pass, and the refusal-routing unit.

## PR 3493 delivered; it contradicts D4 (i), so it goes back for rework (2026-09-29)

The refusal-routing implementer took 492,853 tokens, 276 tools and
80 min (harness). PR 3493 is green at `c0a69c5203`:
- `SplitParamEscalated` ends in the crossing lever;
- `BooleanError::Escalated` and both `DeclarationContradicted` arms
  are routed through `refusal_routes.rs` by `diag.predicate`;
- three rows filed.

The lane disclosed one deviation: D4 ¶1 (i) says a recourse is "an
exhaustive match, never a lookup by predicate name", and the PR
followed the blend precedent instead. The pickaxe traces that
sentence to `2341414335`, which is **PR 3352, Ev's `[ev]` ruling of
2026-09-28**. That PR names the blend table's name-routing as
rejected option B, and its option C is the ruling: a closed decision
type, with the ending derived from (decision, verdict).

The fault is the brief's, again. It pointed at the blend precedent,
and at the CHROME rows' repair shapes written after the ruling,
without a ratification check on D4. The lane is not at fault.
Conforming keeps the ruling as it stands, so it is mine to take and
not a question.

Lesson, applied from now on: every brief that touches refusal text
or orientation names the governing D-clause and asks for its
`git log -S` provenance before the lane starts.

A rework lane is dispatched on the PR's branch:
- closed `Contradiction` and escalation-decision types set at the
  raise sites, with exhaustive matches;
- the tolerance arm derived per D4 (i): conditional, with the value,
  only on band-decided arms of nonzero-sign-passing decisions;
- the census and unknown-name hole removed;
- the filed rows' repair shapes conformed;
- seam notes for the crossings;
- `BlendError`'s name routing filed if unrowed.

Review comes after the rework: SINGLE, full.

## PR 3467's union fix pass delivered; the item closes; DR-25 is the last commit (2026-09-29)

The fix pass took 314,914 tokens, 173 tools and 46 min (harness).
Head `a495e56b98` passed `gate ok` on run 36638893003.

The orchestrator read the rows:
- `caps_on_flipped_planes` drives `mfkrh`'s negation on a `false`
  parent; `Against => false` now reds exactly that row.
- `RING_ROWS = 4` is pinned; rows-by-key reds both halves.
- The shared-payload validity row carries its own flipped control.

Main merged forward with no textual conflict; two new kill-plan tests
needed `mvfs`'s bit. Three rows were filed on ZIP, TESS and WIRE
slates. R2's sweep probes were declined with a reason: every
constructor-bit mutant already reds 11–247 rows.

On the branch, the item closes, then DR-25 goes in as the LAST
commit (`bf64e3a6eb`): 0 candidates; tally stays 4 of 8; pairs toward
twelve stay 9. Merge once CI on that head is green.

## PR 3493's D4 (i) rework delivered; its single review out (2026-09-29)

The rework took 462,113 tokens, 275 tools and 72 min (harness).
Head `5f8f70ed3c` passed `gate ok` on run 36642762807.
- **Closed types:** `Contradiction` (12 variants) and `BooleanDecision`
  are set at the raise sites and matched exhaustively. Endings come
  from (decision, verdict) through `geom_brep::recourse`, as `CertCheck`
  does.
- **The tolerance arm:** it is conditional and valued, and appears only
  on the band-decided passing side. An `INVALID` margin gets the lever
  plus the kernel-bug clause. `PierceOnFace` becomes a residual defect
  ending. `SplitParamEscalated` gains its valued tightening clause.
- **Crossings:** `geom-core` gains `SizedPass::Negative` for the
  strut-straightness rung.
- **One behaviour change:** the quartic count disagreement becomes
  `ClassificationInvariant`. It has never fired.
- **Filed:** a lib row for the new payload rungs. The blend's name
  routing was already filed on `band`.

Tier SINGLE, full. One Opus reviewer is on the frozen head. Its brief
names D4 ¶1 (i)–(iv) and PR 3352 as the governing ruling, and asks
it to derive every pass set from the deciding code.

## The loop-anchor unit delivered as PR 3495; its single review out (2026-09-29)

PR 3495 is green at `984122b9d8` (353,494 tokens, 180 tools, 84 min,
harness).
- **One helper:** `require_kill_anchors` gains a `KillRun`. The moved
  run's members must claim the walked loop, and each loop write is
  proved: a `Cycle` first in its loop, and an `Empty` keeping no
  member and holding a proven-`None` vertex. Failures refuse
  `LoopCycleBroken`.
- **Plan-phase decisions:** `kev`'s plan picks the unsplice arm
  (`KevUnsplice`), and `kef` decides `l2`'s boundary in the plan.
- **Measurement:** the probe's loop column goes from 788, 45 and
  25,725 to 0 (`NextForeign`), and all three columns are asserted 0.
- **Not closed:** the mate-edge row stays open, because a foreign mate
  still leaves its own edge dangling.
- **Filed:**
  - `kef`/`mekr` kill a loop that others still claim;
  - `mef`/`mekr`'s walked run;
  - `LoopCycleBroken`'s Display, left alone to stay clear of PR 3493's
    lane.
- **Disclosed:** the red-first rows used mutant stand-ins, not a base
  checkout. The reviewer is asked to reproduce them at the real base.

Tier SINGLE, full. One Opus reviewer is on the frozen head, and its
brief names D1's atomic per-op contract and the tier-1 guarantee as
the governing text.

## PR 3467 merged (2026-09-29)

PR 3467 merged (`9b5fdd8210`), closing
`mint-face-surface-and-sense-reads-key-equality-where-same-chart-reads-provenance`
under Ev's PR 3480 ruling. DR-25 rode as its last commit.

No `pull_request` event fired for the first closing head
(`bf64e3a6eb`), and `workflow_dispatch` is refused to this session
(403). Main was merged forward instead, and the DR-25 row recorded
that merge in a final commit, so the row stayed last. CI ran green on
`f03b4c1c76` (run 36644626479).

The design-fork, the implementation and the dual review of the
fragment-sense question are all done. `topo-rebase-target` is free
after PR 3493's reviewer.

## PR 3493's review: NOT-MERGEABLE-AS-IS; a container restart; three lanes out (2026-09-29)

**PR 3493.** The single full review of `5f8f70ed3c` took 335,038
tokens, 112 tools and 21 min (harness); archived privately. The
closed types route correctly on most arms, and `SizedPass::Negative`
is right. Two MAJORs against D4:
1. **(iv), the pair forks.** `split_edge`'s definite arm still offers
   the declare menu, while its in-band arm now ends in the crossing
   lever. The pairing test was rewritten to pin the fork under its old
   name. PR 3352's body held PR 3351 for exactly this.
2. **(i), a tolerance arm D4 forbids.** `Containment` is typed at
   family level (`NonZero`) and offers a valued tolerance on a
   residual rung (`bool_curved_contain_carrier`) and on a
   Negative-refusing one. This was executed with a constructed raise.

All the MINORs, NOTE-9/11/12/13 and the style findings are accepted:
- `bool_contact_vertex`'s route;
- the split door dropping `ConicRootFault`;
- the hand-kept `DECISIONS` census and unpinned subjects (both
  mutants survived);
- `decision_words` disagreeing with the routing;
- pass sets and size nouns;
- two `CONTRADICTION_RECOURSE` constants;
- `split_edge`'s decision living in the Boolean;
- the `coincidence` one-word default, to be filed.

NOTE-7/8/10 are not taken (already filed, no consumer, or unreachable).
The fix pass runs on the reviewer's warm target.

**The restart.** The container restarted at about 23:45 UTC and
stopped PR 3495's reviewer (mid-run) and the `mev_null` implementer
(before its first push; nothing lost). Both worktrees were
force-removed. Both are re-dispatched fresh on the same briefs, and
the stopped review counts for nothing.

**The `mev_null` unit** (`mev-null-leaves-a-complete-curved-face-half-minted`,
P2, M, `design: true`; tier SINGLE, full):
- Ev's PR 2527 ruling ("mints its row at the mint site; the
  closing-mint convention retires") decides between the item's two
  shapes. Shape (b), re-minting at `set_edge_curve` when the carrier
  arrives, keeps the ruling. Shape (a), clear and lean on the closing
  mint, does not.
- So it is not a fork for Ev. The lane builds (b), measures first,
  and stops and reports if (b) proves unsound.

Three lanes are live: PR 3495's review, PR 3493's fix pass, and the
`mev_null` implementer.

## The `mev_null` unit delivered as PR 3500; review queued for a free target (2026-09-30)

PR 3500 is green at `223c63054e`. The implementer took 291,742
tokens, 175 tools and 69 min (harness).
- **What it built:** shape (b). `set_edge_curve_via` plans the null
  edge's first description through `site_rows` before it mutates, and
  writes the rows after the curve swap. `StoredRows::complete_except`
  is the one predicate. A spline chart keeps today's answer.
- **What it measured:** no production pipeline reaches (b).
  - The boolean and splitting pipelines kill their null edges
    undescribed. `mev_null` half-mints in 120 sweep tests (1,090
    calls).
  - The join's Euler operators then find the face half-minted and
    leave their own halves rowless (828 reads).
  - The closing `mint_pcurves` is still what closes the state in
    production.
  - Shape (a) would change nothing there either.
- **Filed:**
  - `a-null-edge-that-is-killed-leaves-its-face-half-minted`: the
    production residue, with two shapes, both consistent with Ev's
    retirement of the closing mint.
  - `kev-describing-a-null-member-leaves-its-face-missing-its-rows`:
    unreached today.

The residue is the ruling's unfinished part, not a fork. It is queued
as its own unit after its own measurement.

Tier SINGLE, full. The brief names the PR 2527 ruling and asks the
reviewer to re-run the measurement. It dispatches when PR 3495's
reviewer or PR 3493's fix pass frees a target: 7.5 GB is free, too
little for a fresh sweep build beside two live lanes.

## PR 3493's fix pass delivered; three items close on the branch. PR 3500's review out (2026-09-30)

The fix pass took 427,304 tokens, 216 tools and 78 min (harness).
Head `10f158c3ae` passed `gate ok` on run 36651577359.

The orchestrator read the diff:
- **MAJOR-1:** `split_edge` decides through `decide_reported`, and
  both arms end in one `split_param_ending`. The valued tolerance
  appears on the Zero arm only (band-decided, Positive-pass), and the
  pairing row runs on three real raises.
- **MAJOR-2:** `Containment` takes the fallback, its lever alone. The
  pass set depends on the caller (the carrier rung is a residual at
  `wall_crossing` but passes every sign elsewhere), so the carriage
  went to CONTACT's row. The residual rung is rowed on a real raise.
- **Pass sets and helpers:**
  - `SizedPass::AnySign` is sound: it passes zero and tightens any
    nonzero margin.
  - `ArcSpan` becomes a defect, since certification decides the same
    margin at the same band.
  - The split decision's words moved to `split.rs`, and `face_normal`
    has its own `NormalDecision`.
  - There is one `CONTRADICTION_RECOURSE`.
  - The census is compiler-derived (`strum` was already a dependency),
    and subjects are pinned as literals. Both of the reviewer's
    surviving mutants are now dead.
- **Filed:** the ~55 `coincidence` wrap sites, and a pierced-torus
  (iv) fork found by the sibling sweep.

The two CHROME items and `split-param-not-interior-offers-the-declare-menu`
close on the branch. Merge once CI on `c649c29a9e` is green. Single
tier, so no DR row.

PR 3500's single full reviewer is dispatched on frozen `223c63054e`,
on the freed warm target.

## PR 3493 merged; the refusal rows get priorities (2026-09-30)

PR 3493 merged (`7eaba79415`), closing
`topo-escalations-offer-a-declaration-the-door-cannot-take`,
`declaration-contradicted-renders-an-invalid-margin-and-the-declare-menu`
and `split-param-not-interior-offers-the-declare-menu`. It was a
single-tier review, so there is no DR row.

The refusal rows it left get their priority and cost:

| Row | Priority, cost | Note |
| --- | --- | --- |
| `pierced-torus-convention-arms-tell-two-stories` | P2, E | a D4 (iv) fork |
| `merge-coplanar-escalation-offers-a-declaration-already-made` | P2, E | |
| `boolean-coincidence-route-holds-decisions-no-face-pair-names` | P2, M | |
| `boolean-coincidence-wrap-sites-name-no-decision` | P2, M | the ~55-site default |

The last two overlap, and they could go out as one unit when their
turn comes.

## PR 3495's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of `984122b9d8` took 326,224 tokens, 158 tools
and 1 h 59 m (harness); archived privately.

**Every claim held, by execution:**
- red-first at the real base (seven counterexamples, `Ok` with the
  anchor off, or the dev panic);
- 558k anchor-proof calls across five crates' suites, whose only
  refusals came from the new rows;
- 3,510 valid kills with a byte-identical `Debug` at base and head;
- 6k two-fault plants, all in the documented order and deep-unchanged;
- the probe columns reproduced exactly.

The PR also closes a `ParentLoopForeign` class it never measured: at
base that was 43k / 922 / 84k.

**Findings, all accepted:**
- **MINOR-1/2:** two mutants survive, M12 (a killed `first`) and M14
  (the one-loop check restricted to Mirror). Each hides a case the
  reviewer constructed: 751 `kev` `Ok`s, and a strut case through the
  public `kev_describing` with chords.
- **Brief correction:** the corrupting public door at base is
  `kev_describing` with chord re-descriptions, and the rows do not
  drive it.
- **MINOR-3:** a class the unit left open, the `Empty`/`None` pairing.
  An `Empty` vertex can already be another `Empty` loop's, and a
  `None` write can orphan its vertex. The reviewer built S8, S9 and
  S11; S11 belongs to the mate-edge row.
- **NOTE-3:** the probe's zero-assertion sits in an `#[ignore]` row CI
  never runs. A cheap non-ignored slice replaces it.
- **Also:** stale docs, three PR-body claims, `kef`'s twice-matched
  splice arm, `KevPlan`'s two fields for one decision, and the
  segment rule carried by an empty slice.

The fix pass runs on the warm target.

## PR 3500's review: APPROVE-WITH-FIXES, one MAJOR; fix pass out (2026-09-30)

The single full review of `223c63054e` took 335,557 tokens, 127 tools
and 43 min (harness); archived privately.

**Confirmed by execution:**
- The re-mint gives the closing pass's rows byte for byte, and the
  refusal leaves the body untouched on two faces.
- The four mutants and four of the reviewer's own are killed.
- The production residue is confirmed, with corrected counts: 532
  truly-complete calls; `vtxfac`'s own `mev` plan also reads the
  face; 100 closing tests, not 97.

**MAJOR (accepted).** The re-mint misses any face with a second gap,
and the docs claim otherwise. `complete_except` covers only this
edge's halves:
- P1: two null edges on one wall, both described, leave it
  half-minted forever;
- P2: a `mev_line` on the half-minted face before the description
  does the same.

The ruled fix: on a null edge's first description, when no null edge
remains on the face and the face already holds rows, re-mint the
whole face through `site_rows`, as the closing pass would. That is
the "a half-minted face becomes a state no door can produce" reading
of the PR 2527 ruling. The `is_null` gate stays for the carrier-swap
posture.

**Also accepted:**
- `set_edge_curve` is still declared `Neither` although it now writes
  rows;
- two mutants survive: the gate removed (m8), and the halves swapped
  at apply (m6b, invisible on a spur; P3's two-faced edge catches it);
- the titles overclaim;
- the receipt misses seven sites;
- the site-mint vocabulary docs are stale;
- `null_description_rows` re-spells `plan_site_rows`'s loop, and the
  spline check is duplicated;
- the two filed rows get priorities (P2 M, P3 E).

The fix pass runs on the reviewer's warm target.

## The torus + merge one-story unit out (2026-09-30)

Dispatched **`pierced-torus-convention-arms-tell-two-stories`** and
**`merge-coplanar-escalation-offers-a-declaration-already-made`**
together (P2, E each; tier SINGLE, full). Both are D4 ¶1 (i)/(iv) work
on topo refusal text, on PR 3493's machinery. The brief names PR 3352
and asks for `git log -S` provenance first.
- **The torus half has a real choice:** a spindle or horn torus is
  either a shape the kernel never pierces, or coverage not built yet.
  The lane decides from ratified text and the tree. If neither
  settles it, it stops and reports both stories, and delivers the
  merge half alone. It becomes a fork for Ev only if both stories are
  consistent with ratified text.
- **The merge half:** a closed `PlaneRung` and the orientation rung's
  decided margin replace the whole-`Indeterminate` render. No
  declaration is offered on a declared pair.

It runs on a fresh target beside the two fix passes.

## PR 3500's fix pass delivered; the item closes on the branch (2026-09-30)

The fix pass took 254,077 tokens, 123 tools and 43 min (harness).
Head `f0e2934c0c` passed `gate ok` on run 36659015155.

The orchestrator read the diff:
- **The predicate.** `StoredRows::remints_at_description` holds when
  the face stores a row, every loop walks, and no other null edge is
  on the face. It replaces `complete_except`. P1 and P2 are rowed and
  end byte for byte the closing pass's.
- **One face loop.** `plan_site_rows_as` serves both the operators
  and the description. The spline decision is one site, with the
  caller choosing through `SiteMint`. `SiteHalf::Described(he)` says
  what it is.
- **Mutants.** All ten adapted mutants red.
- **The fourth posture.** `Posture::Completes` is accepted. The
  lane flagged earlier resistance to a fourth posture: that was
  TRIM's 2026-09-14 fix pass declining to call `revert` one (a
  producer, not a mutation door), a lane's call rather than Ev's. The
  posture set lives only in `pcurves`' docs, not in ratified text.
  `set_edge_curve`'s null arm now writes rows, so `Neither` was
  false; TRIM should see this in the merged diff.

The item closes on the branch. Merge after CI on `382771bfce`. Single
tier, so there is no DR row.

## PR 3500 merged; the null-kill unit out (2026-09-30)

PR 3500 merged (`9f38f0eb1f`), closing
`mev-null-leaves-a-complete-curved-face-half-minted`. It was a
single-tier review, so there is no DR row.

Dispatched **`a-null-edge-that-is-killed-leaves-its-face-half-minted`**
(P2, M; tier SINGLE, full): the production half of Ev's PR 2527
ruling.
- **Measure first:** which door kills each null edge, what the face
  looks like after the last kill, and whether the closing mint then
  mints it cleanly.
- **Then build one of two shapes:**
  - (a) the kill removing a face's last null edge re-mints under
    `remints_at_description`'s rule;
  - (b) the joins mint the loops clear of null edges.
- The face must leave with the closing pass's rows before that pass
  runs.
- The closing mint is not removed in this unit. The lane re-measures
  what it still does.

It runs on the freed warm target, with the stale artifacts trimmed
first.

## The torus + merge unit delivered as PR 3506; review queued for a free target (2026-09-30)

PR 3506 is green at `80f2c8cd80`, after one lint red on the
payload-rung gate, which is now dispositioned.
- **Torus.** Ratified text settles the story, so the lane built it
  rather than stopping. D1's "spindle tori have no representation"
  (`b846df1f10`, the M2 exit ratifications, #44) is in force, no
  constructor mints one, and tier 3 already refuses one with a single
  story.
  - A closed `TorusConvention {Tube, Ring}` is shared by tier 3 and
    the Boolean.
  - The pierce door refuses with `DegenerateTorus` instead of
    returning `Ok(None)` into "not supported yet".
- **Plane ladder.** A closed `PlaneRung {Parallel, Orientation}`.
  Orientation carries its decided margin and ends in
  `PLANE_ORIENTATION` (`NonZero`), and every plane-identity site
  routes by rung. The Boolean had also offered "declare" on declared
  pairs.
- **Merge.** A closed `MergeDecision`, including the loop-winding
  raise the row missed.
- **Filed:** rows on GERM, OFFSET and CONTACT, plus a topo row, with
  evidence on CONTACT's and LIB's rows.

Deviation to verify: a new `IndeterminatePayload` arm for a Zero
verdict carried on `Escalated`.

Tier SINGLE, full. The brief names D4 (i)/(iv) and PR 3352, and asks
for D1's provenance. It dispatches when PR 3495's fix pass frees its
target (6.1 GB free).

## PR 3495's fix pass delivered; the item closes on the branch. PR 3506's review out (2026-09-30)

**PR 3495.** The fix pass took 410,115 tokens, 183 tools and 1 h 57 m
(harness). Head `9ba68703be` passed `gate ok` on run 36662523817.

The orchestrator read the fix:
- **The anchor proof.** `require_kill_anchors` now takes `KillAnchor`
  writes (`Step`, `Merged`, `Lone`).
  - The `Empty` clause requires a `Lone` write and uniqueness at its
    vertex (S8).
  - Every `Lone` write must be held by an `Empty` loop (S9, with
    `kemr`'s minted ring listed).
  - Both halves are built, so nothing needed filing. S11 now refuses
    `OrbitBroken`.
- **Q1.** `KefSplice` and `KevUnsplice::loop_writes` each decide their
  arm once, and `shared_loop` is the one comparison.
- **Rows.** The `kev` rows drive the corrupting public door
  (`kev_describing` with chords) first, through a new
  `fixtures::assert_kill_refuses`.
- **The probe.**
  - A non-ignored slice (0.7 s) guards the columns in CI. The
    deterministic rows pin what two seeds cannot see.
  - The probe gains two bodies and counts only unplanted faults.
  - Every loop and vertex column is 0 across four tear kinds. The
    `StartForeign` class (1,442 / 2,506 / 2,884 at the reviewed head)
    is now closed too.
  - `kef` refuses about 2,000 torn `StartForeign` bodies it used to
    heal by accident. These are tier-1-invalid inputs; the
    over-refusal sweep of valid bodies stays clean.
- **Filed:** `kvfs-kills-a-lone-vertex-and-loop-a-torn-half-edge-still-names`,
  and evidence on the `mef-and-mekr`, `kef-and-mekr` and mate-edge
  rows.

The item closes on the branch. Merge after CI on `127aba7e89`. Single
tier, so there is no DR row.

**PR 3506.** Its implementer took 414,034 tokens, 275 tools and 85 min
(harness). The single full reviewer is dispatched on frozen
`80f2c8cd80`, on the freed loop-anchor target.

## PR 3495 merged (2026-09-30)

PR 3495 merged (`85cf497f36`), closing
`kill-ops-loop-anchor-on-an-unproven-next-step`. It was a single-tier
review, so there is no DR row. With the loop-anchor plans settled,
`loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`
(P2) is unblocked.

## The walk-proofs unit out (2026-09-30)

Priorities set on PR 3495's filed rows:
- `kef-and-mekr-kill-a-loop-whose-members-they-read-by-the-walk` (P2, E);
- `mef-and-mekr-move-a-walked-run-they-never-prove-is-the-loops` (P2, E);
- `loop-cycle-broken-display-names-one-of-its-causes` (P3, E).

Dispatched as one unit, with `kvfs-kills-a-lone-vertex-and-loop-a-torn-half-edge-still-names`
(P3, E): every Euler plan proves the loops it walks, moves and
removes. It does so through PR 3495's `require_kill_anchors` family,
with `KillRun` lifted into one shared helper. `LoopCycleBroken`'s
`Display` becomes true for every cause (D4 (i), a defect ending).
Tier SINGLE, full. It runs on a fresh target.

`loop-reparenting-doors…` waits for the null-kill unit, which works
in the same site-mint code.

## PR 3506's review: APPROVE-WITH-FIXES, one MAJOR; fix pass out (2026-09-30)

The single full review of `80f2c8cd80` took 370,001 tokens, 187 tools
and 28 min (harness); archived privately. The torus half is sound as
executed.

**MAJOR (accepted): one orientation table serves two doors that
accept different outcomes.**
- The Boolean's Rest verify passes both orientations, so `NonZero` is
  right there.
- The merge passes only `SameOriented`, so its pass set is Positive.
- As built, the merge's in-band arm offers "…or clearly opposite ways"
  and a valued tolerance, which lead only to its opposite-orientation
  refusal. That refusal itself fails the shape guard four ways.
- The new rows pinned the shared sentence. The fix minted a fresh
  instance of the (iv) fork it closed.

**Also accepted:**
- The orientation lever names a move that cannot reach the refusal:
  the margin is cos·arm, with a chord of 0 on a closed shared edge.
  The chord reading is filed.
- `gate_maximal_faces` offers "declare" on a same-operand pair.
- The pierce story is not reached through the Boolean's front door.
  Degenerate tori still stop at `CurvedPierceUnsupported`, with the
  declare menu, or at `Containment`, which says "the solid itself is
  fine". Either pin it or file it.
- Revolve's `rc − radius` fork is filed on its owner's slate.
- `LOOP_WINDING` should be `NonZero`.
- "No production text moves" is false (`chart_region`).
- `TorusConvention` moves to the crate that owns the torus convention,
  so geom-brep can share it.
- The offset `INVALID` encoding is filed.
- The crossings get seam notes.
- The `unreachable!` becomes typed.

The fix pass runs on the loop-anchor target.

## The null-kill unit delivered as PR 3508; its single review out (2026-09-30)

PR 3508 is green at `b54fc1ee54` (468,498 tokens, 278 tools, 1 h 40 m,
harness). One gate went red first (`bounds-allowlist` on a test hook);
the hook was made `f64`-only.

**The measurement ruled out shape (a).**
- Pipeline kills (`cut_core`'s `kef`/`kemr`, `undo_struts`'s `kev`)
  act only on rowless slivers.
- 1,574 of 1,629 last-null-half losses happen at the join's chord
  `mef`s.

**Shape (b), built.**
- `StoredRows::remints` is the one rule, shared with the description:
  the face stores a row, every loop walks, and every gap sits on a
  loop a null edge holds open.
- The join's `mef` re-mints each piece it releases. `SiteMint` is
  gone, and `plan_site_rows_as` becomes `plan_site_mint`.
- `split_direct`'s closing mint now meets 0 half-minted faces
  (78 before).
- The boolean's merge re-mint still meets 657, all from the seam
  zip's `kef` (ZIP's code, filed there) and none null-caused.
- The closing passes are kept, since they do other work.

**Filed:**
- `a-kill-that-releases-a-loop-from-its-last-null-edge-leaves-its-gaps`
  (P3: kills take no `Tol`; one transient case);
- `work/zip/the-seam-zips-kef-leaves-the-wall-it-closes-half-minted`
  (P3).

The lane reported that a request to delete stale files in its build
target was denied. It left the target as found, and the orchestrator
did not act on that deletion.

Tier SINGLE, full. The reviewer is on the warm target, and the brief
names the PR 2527 ruling.

## PR 3506's fix pass delivered; both rows close on the branch (2026-09-30)

The fix pass took 427,644 tokens, 210 tools and 67 min (harness).
Head `6dfe2749f8` passed `gate ok` on run 36671503369.

The orchestrator read the diff:
- **MAJOR fixed.** The merge has its own `DECLARED_ORIENTATION`
  (Positive), and `DeclaredOppositeOrientation` is its sign-certain arm
  (lever only, no label or key). The Boolean keeps `PLANE_ORIENTATION`
  (`NonZero`). Rows pin the merge's story across same-facing and
  opposite planes, ± margins, and in-band and definite arms.
- **Levers.** Both name the shared edge's chord.
- **Routing by door.** `PlaneDoor` routes F7 to its own
  `Neighbours` decision and lever ("merge the two faces into one
  first…"). A declared door's unreadable norm is a defect at both the
  merge and the Boolean.
- **`TorusConvention`** moved to `geom_brep::torus_convention`, and
  the filed rows point there.
- **Filed:** six rows (topo ×3, CARVE, CONTACT, TINT), plus evidence
  on CONTACT, CHART and LIB. Seam notes added on eight programs' logs.
- **Deviation, accepted:** the Boolean's orientation lever and size
  noun were also fixed, closing the MINOR-1 flaw there.

Both rows close on the branch. Merge after CI on `dfa4340e83`. Single
tier, so no DR row.

## PR 3506 merged (2026-09-30)

PR 3506 merged (`ef24e691de`), closing
`pierced-torus-convention-arms-tell-two-stories` and
`merge-coplanar-escalation-offers-a-declaration-already-made`. It was
a single-tier review, so there is no DR row. The orchestration
branch's `dispatched` status lines conflicted with main's closed
items; main's versions were taken.

## The coincidence-routing unit out (2026-09-30)

Dispatched three rows as one unit (P2, M; tier SINGLE, full):
- `boolean-coincidence-route-holds-decisions-no-face-pair-names`
- `boolean-coincidence-wrap-sites-name-no-decision`
- `f7-same-operand-coincidence-offers-a-declaration-no-door-takes`

**What the unit does.** Every Boolean escalation site states its
decision:
- The one-word `BooleanError::coincidence` default goes.
- Decisions no face-pair declaration can settle (the lever-arm gates,
  the operand-radius guards, the wall and torus root lanes) get their
  own variants, carried as typed rungs from their raisers.
- The three definite "unsupported" arms get their doors' recourse.
- F7's same-operand arm ends in `NEIGHBOUR_LEVER`.

The brief names D4 (i)/(iv) and PR 3352. It runs on the loop-anchor
target, which PR 3506 freed.

**Process note.** The orchestration branch no longer sets
`status: dispatched` on items whose PR branch will set `review`. The
two edits conflict at every merge-forward.

## PR 3508's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of `b54fc1ee54` took 363,610 tokens, 180 tools
and 82 min (harness); archived privately.

**Confirmed by an independent probe:**
- 0 half-minted faces leave the boolean join, and 1 transient conic
  face leaves the split join.
- All 1,602 f64 released pieces are byte-equal to the pass.
- The 657 faces left by the zip are met by the merge re-mint, and
  none is null-caused.
- The kill residue's premise holds: kills take no `Tol`.
- Cost is measurable but not material (+5–8% on heavy rows).

**Findings, all accepted:**
- **M1 (a regression against PR 3500).** The new single predicate
  requires every gap to be held open by a null edge. A description
  on a face with a foreign gap on another loop now leaves the edge's
  own halves rowless. At base it completed the face.
- **N1.** The "every loop walks" clause is untested (its mutant
  survives).
- **Q1.**
  - "Held open" is spelled three ways.
  - `remints` re-reads what `stored_rows` has just computed.
  - The boolean test hook restates production's sequence.
- **Q7.** `is_null_half` discards an unresolved key silently.
- **Docs and PR body.**
  - Stale docs: the `StoredRows` doc, the `kev_describing` row, "pays
    for no walk".
  - The spline row is not red on base.
  - The receipt misses kill sites.
  - 59 kills touch a minted face.
  - The slab check is vacuous.
  - REST's `undo_struts` `kev` non-equality is to be re-checked and
    filed.

The fix pass runs on the warm target.

## The walk-proofs unit delivered as PR 3511; its single review out (2026-09-30)

PR 3511 is green at `1e1534bb16` (394,273 tokens, 243 tools, 1 h 54 m,
harness). The run before it was red on two gates, both fixed: an
ambient env read in the probe, and the spent-graft `kef` count.
- **The shared helper.** `Body::require_run_of(members, from,
  RunExtent, killed)` is `KillRun`'s check lifted out. It serves `kef`
  and `kemr`, `mef_chords`, `mekr_cycles`, `mekr_empty_target` and
  `kvfs`. The `Whole` extent also refuses a loop still claimed outside
  its walk.
- **The probe.** Every cell goes to 0, except one `kev` cell, which is
  filed and admitted by name in `FILED_CELLS`.
- **The message.** `LoopCycleBroken`'s `Display` is one message, true
  for every cause, ending "(malformed body)" like its siblings. Moving
  the whole corruption class to a defect ending is filed.
- **Re-baseline.** `SPENT_GRAFT_EXPOSURE` for `kef` goes 40 → 16, and
  the review is asked to confirm all 24 lost kills are torn.
- **Filed:** six rows (topo ×5, REACH ×1).

Tier SINGLE, full. The reviewer is on the lane's warm target, and its
brief names D1's atomic contract and D4 (i).

## PR 3516 merged; the coincidence-routing unit delivered as PR 3513, its single review out (2026-09-30)

The state sync (PR 3516) merged.

PR 3513 is green at `adcf403f45`. The implementer took 546,186 tokens,
296 tools and 85 min (harness).
- **The helper.** `BooleanError::coincidence` now takes a required
  `Coincide` (14 variants).
- **Sites.** 40 sites stay `Coincidence`; 18 of those are filed as
  unsettleable (the declared doors, join matching, self-checks).
  Eight re-route to new decisions: `LeverArm`, `Radius`, `WallRoots`,
  `TorusRoots` and `PierceCurvature`. Each is a typed rung carried from
  its raiser, with a pass set derived from the deciding code.
- **F7.** F7's same-operand case becomes its own kind,
  `CoplanarNeighbours`, ending in `NEIGHBOUR_LEVER`. As a result,
  editor-core's `refusal_menu` no longer lifts F7 into a candidate
  declaration; the review checks that change.
- **`RestZipUnsupported`.** It loses its stage label and the declare
  menu.
- **`CurvedPierceUnsupported`.** It keeps "declare" on the claim that
  the declared-cover rung takes a declaration; the review checks that
  claim.
- **Filed:** four rows. Seam notes went on 13 programs' logs.

Tier SINGLE, full. The reviewer builds on the lane's warm target. Disk
is at 4.8 GB free.

## PR 3511's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of `1e1534bb16` took 318,894 tokens, 155 tools
and 77 min (harness); archived privately.

**Every executed claim held:**
- All seven rows are red at the true base, in dev and in release.
- 17 of 17 mutants red, 0 survivors.
- 0 over-refusals: 81k probe calls, plus a hook over five suites
  (6,245 tests) whose 398 refusals all come from torn inputs.
- 40 → 16 is reproduced: all 24 lost kills are graft-laundered torn
  input.
- Both tables are reproduced exactly.
- "(malformed body)" is consistent with D4 as ratified. The reviewer
  traced (iv)'s rider to PR 3352, and `KERNEL_OR_FILE_DEFECT_ENDING`
  is a house convention, not DESIGN text.

**Findings, all accepted:**
- **MINOR-1.** Face, shell, solid and edge removals trust their
  boundary. Six measured `Ok`-with-dangling cases (`kef`, `kvfs`,
  `mekr`). To be filed as a class.
- **MINOR-2.** The `FILED_CELLS` admission is column-wide. Narrow it
  to the vertex half.
- **MINOR-3.** `OrbitBroken`'s `Display` misstates the `Lone` proof's
  causes. Unswept sibling.
- **Q1.** `kvfs`'s start check is a second spelling of the `Lone`
  scan.
- **NOTE-2.** `mekr_chord` departs from `mekr`'s order.
- **Also:** the docs, and two test-hygiene items.

The fix pass runs on the lane's warm target.

## PR 3508's fix pass delivered; the item closes on the branch (2026-09-30)

The fix pass took 372,302 tokens, 205 tools and 1 h 56 m (harness).
Head `99136e5946` passed `gate ok` on run 36683752428.

The orchestrator read the diff:
- **One predicate.** `StoredRows::remints(open, released)` serves both
  doors. A door that released the face's last null edge re-mints it
  whole, whatever else it misses. That restores PR 3500's description
  behaviour, and the join's `mef` uses the same rule.
- **One helper.** `held_open` is shared by `open_loops`, the
  rewired-loop check and the spline arm. It fails loud with
  `SiteRowRefusal::Corrupt` on an unresolved key.
- **The hook.** `ops::through_the_join` is production's sequence, and
  the test hook calls it.
- **Mutants.** All nine are red. The every-loop-walks clause now has
  its row.

**The bounds allowlist.** The lane raised `boolean/ops.rs`'s pin in
`bounds-allowlist.sh` from 14 to 15, for `through_the_join<T: Decide
+ Bounds + AtRestPolicy>`, and asked whether that needs Ev. Ruled: no.
- The gate pins each ratified file by count.
- `ops.rs` is licensed by the 2026-07-29 driver amendment (M5 PR 8)
  for the boolean-sweep seam.
- `through_the_join` is that seam split out of `boolean_op_recut` with
  the same bound. It is the existing ratification counted once more,
  not a new construct.

**Filed:** REST's `undo_struts` `kev` re-anchor. It leaves 23 of 48
faces a period off the pass, and it is the branch, not the band.
Filed P3 on topo, naming TANG and ZIP.

The item closes on the branch. Merge after CI on `a7810682f0`. Single
tier, no DR row.

## PR 3513's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of PR 3513 at `adcf403f45` took 403,247 tokens,
178 tools and 2,868 s. It found 1 MAJOR, 8 MINOR and 6 NOTE.

**MAJOR.** Some in-band escalations fire before any declaration is
read, yet still offer "declare". The reviewer executed two:
- `reduce::curved_face_arm`'s line-clearance arm raises identically
  with and without a declaration.
- The curved `on_face` escalation runs ahead of the covered rungs, and
  raises even on a declared pair whose door says `Definite`.

That is D4 ¶1 (i) (PR 3352) unmet at those sites. By code order,
`vtxfac`'s coplanar sector and `sectors::pair_search` share the shape.

**Ruled for the fix pass:**
- Each site marked "yes" reads its declaration first, or routes to its
  own decision; the per-site table is corrected; any residue is filed
  as one class row.
- m-2: the filed curved-pierce row's premise is corrected. A
  declaration does settle its `(Zero, ·)` arms.
- m-3: the `WallRoots(AxisParallel)` lever becomes reachable.
- m-4: the lever-arm raisers carry the decided margin, as PR 3506 did,
  so a Zero arm stops rendering a kernel-bug story.
- m-5 and m-7: `CoplanarNeighbours` carries its verdict in the type,
  so `NEIGHBOUR_OFFSET` is live and the text is true in band.
- m-6: `Coincide` gets an observable effect; the reviewer's M7 and M7b
  mutants survive today.
- m-8: `RestZipUnsupported` routes its lever per `what`.
- The table's claims (m-9, n-10, n-11), the root lanes' link to F2 debt
  #214 (n-12), the seam notes (n-13) and the style items.

**Also ruled:** DESIGN.md ~:973 says a value-kind indeterminate
"reaches the user through `COINCIDENCE_RECOURSE`". It comes from
7c997576f9, merged in #1347 as the D9 addendum. D4 ¶1 (i) superseded
the channel it names, not what the clause decides. The phrase is
re-worded to name the decision's recourse. That is a description that
moved, so it lands with the change and does not wait for Ev.

The brief names D4 ¶1 (i)–(iv) and PR 3352, per the lesson logged
earlier. The fix pass is out on the loop-anchor target.

## PR 3508 merged; the loop-reparenting re-mint dispatched (2026-09-30)

PR 3508 merged at `a7810682f0` (merge `2b020029df`) after CI run
36685551821 went green; I unsubscribed. The null-kill item closed on
its branch.

The next P2 is dispatched on the rebase target:
`loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`,
branch `topo/reparent-remint`.
- **What it asks.** `kfmrh`, `mfkrh`, `ring_move`, `mef`'s moved run
  and `kef`'s remnant drop a moved loop's rows. The `Decide` site walk
  could re-mint the destination instead.
- **The ruling.** Ev's PR 2527 ruling governs (provenance:
  `git log --all -S'mints its row at the mint site'`). The brief names
  it, per the logged lesson.
- **What the brief asks.** Measure per door first, then build it as
  PR 3508's one predicate and site-mint path, not a second spelling.
  The lane keeps clear of the walk-proofs lane's plans in the same
  files.

## PR 3511's fix pass delivered; rows closed on the branch (2026-09-30)

The fix pass took 313,723 tokens, 194 tools and 4,101 s. Head
`c6568feacf` is green on CI run 36687417516.

What the fix pass did:
- **MINOR-1.** Filed
  `kef-kvfs-and-mekr-remove-a-face-shell-solid-or-edge-another-record-names`,
  with the reviewer's six cases re-measured.
- **MINOR-2.** `KillAnchorFault::Dangling` split into `DeadLoop` and
  `DeadStart`; `FILED_CELLS` admits only `kev`'s dead-start cell.
- **MINOR-3.** `OrbitBroken`'s message is true at every raise site,
  and its doc lists them.
- **Q1.** One helper, `starts_at_besides`, serves `kvfs` and the
  `Lone` proof. `kvfs`'s start refusal is now `OrbitBroken`, the same
  decision under D4 ¶1 (i).
- **NOTE-2.** One order: a crate-internal `NewCurve` is turned into a
  spec inside each plan. That reaches `mef_chord` and `mev_line` too,
  which had the same defect. Each is pinned by an order row adopted
  from the review.
- **Registers.** The three sugars leave `review_m1_pr5_internal::ALLOWED`,
  and their two stale entries leave the loop-boundary register.

The orchestrator read the fix-pass diff (`636097e605..c6568feacf`,
9 files). Ruled:
- The wider NOTE-2 reach is in scope: it is the same defect, closed at
  its siblings.
- The register edits only remove entries for discards that are gone.

The four rows close on the branch (`f99ccd8041`). Merge after CI.
Single tier, no DR row.

## PR 3511 merged; D262 dispatched with the outline's refusal; triage (2026-09-30)

PR 3511 merged at `f99ccd8041` (merge `f21577e2a0`) after CI run
36688722920 went green. I unsubscribed and removed the lane's
worktree. Main is merged into this branch.

**D262 (P0) is dispatched.** Its plan line said it waited on
`work/meta`'s `decide_flagged` register (P4). I re-read the row
against today's code:
- CONTACT-8 deleted `redundant_subdivision_vertex`.
- `loop_winding` already announces a torn loop.
- What is left: `planes_declared_equal`'s lookup arms,
  `merged_outline_ring`'s "not a plane" or "unresolved" arm, and
  `edge_chord_len(..).unwrap_or_else(T::one)`.

That residue is fail-loud (the D9 addendum's taxonomy, 7c997576f9 /
#1347), not a dimension question, so the wait no longer applies.
Bundled with `merged-face-role-ambiguity-ends-in-no-recourse`; both
are `merge_faces.rs`'s helpers, under D4 ¶1 (iv) (PR 3352).
- Branch `topo/merge-helpers-announce`, on the walk target.
- The lane measures reachability first, and answers row 0 for each
  arm.

`merge-orientation-rung-reads-a-closed-shared-edges-chord-as-its-arm`
is held back from this unit. Its fix reaches F7 in `boolean/reduce.rs`,
where PR 3513's fix pass is working. It goes after PR 3513 merges.

**Triage** of rows filed without a priority:
- P2, M: `plane-offset-rung-decided-zero-shares-invalid-with-a-poisoned-margin`
  (a poisoned margin read as `DecidedCoincident` is a fail-loud gap)
  and `merge-orientation-rung-…`.
- P3:
  - `euler-op-corruption-refusals-end-in-a-tag` (E);
  - `kef-kvfs-and-mekr-remove-a-face-shell-solid-or-edge-another-record-names` (M);
  - `kev-kills-a-far-vertex-…` (E);
  - `mekr-and-kvfs-remove-an-empty-loop-…` (E);
  - `movefac-labels-components-…` (M);
  - `row-drop-walks-trust-the-loops-next-cycle` (M).

  These are torn-input corruption through `Ok`, which is the same
  class as the queue's other P3s.

**Live lanes:** PR 3513's fix pass (the loop-anchor target), the
reparent re-mint (the rebase target) and D262 (the walk target).

## PR 3513's fix pass delivered; main's latent red fixed as PR 3537; fix-pass review out (2026-09-30)

PR 3513's fix pass took 614,090 tokens, 393 tools and 5,694 s. Head is
`b8811e1140`.

**What it did** (fix-pass diff `d034042e5c..b8811e1140`, 48 files,
+1,424/−418):
- **M-1.** A new decision, `BooleanDecision::Proximity(Coincide)`,
  for sites that read no declaration ahead of the escalation. Its
  ending is "move the parts so they clearly meet or clearly stand
  apart", with the valued tolerance, pass set `AnySign`, and no
  declaration offered.
  - 18 sites are routed there.
  - `vtxfac`'s coplanar sector now reads `declared.class_of` first.
  - 5 sites stay `Coincidence`, where a declaration is read ahead.
  - The class residue is filed as
    `boolean-in-band-arms-read-ahead-of-the-declaration`.
- **m-4.** `decide_positive_reported` at the three arm gates. The
  helper is filed on VERDICT's slate.
- **m-5/m-7.** `CoplanarNeighbours { offset: NeighbourOffset }` is
  typed.
- **m-6.** `Coincide::subject()` opens every coincidence refusal.
- **m-8.** `RestZipFrontier`, a closed type of 17 variants.
- All twelve mutants are red.

**CI run 36694091725 was red, and not for this PR.**
`node_standing::every_node_result_reader_goes_through_usable_or_is_listed`
finds AUTH-7's two new viewer result reads (`viewer/src/tree.rs`
8 → 9, `viewer/src/pane/features.rs` 1). AUTH-7's viewer-only diffs
never selected editor-core's tests, so main stayed green while it was
latently red.
- I opened the fix as PR 3537, `topo/readers-census-auth7`: two
  `READERS` lines, with seam notes on tcost's and author's logs.
- I ported it into PR 3513 by merging the fix branch (`472122ca57`,
  which also brings in main). `cargo check` passes for topo and sweep
  on all targets, and fmt and lint are clean.

**Provenance correction.** The D9 addendum commit 7c997576f9 merged
via #628, not #1347 as this log said twice above. The fix-pass lane
had it right.

**A fix-pass review is dispatched,** frozen at `472122ca57`. The fix
pass answered the MAJOR with a new decision class, re-routed 18 sites
and re-worded every coincidence refusal: too much for an orchestrator
read. It is on the loop-anchor target. The reviewer's brief:
- falsify each site's routing with declared and undeclared pairs;
- check that `PROXIMITY`'s `AnySign` passes a definite zero at every
  site;
- check the certify side effect;
- run the new mutants.

**Disk** is at 3.0 GB free. I asked the two build lanes to trim their
own targets. I did not delete anything in the rebase target, where an
earlier lane was denied.

PR 3537 merged (`5234f64389`) after CI run 36696455175 went green, so
main's `READERS` census is whole again. PR 3513 already carries the
same change.

## D262 delivered as PR 3532; its single review out (2026-09-30)

The implementer took 364,458 tokens, 166 tools and 3,875 s. Head
`0792b0121c` was red on the same census test as PR 3513, main's
latent red. I merged main (now carrying PR 3537) into the branch at
`5e07bfe8e0`; main's side touches only viewer and editor-core.

**Reachability, measured.** The entry gate refuses every tear that
reaches the adjacency-scan lookups (pinned). The role pass reads the
staged body after surgery.

**What changed:**
- Each lookup arm refuses row 1 naming its key, or goes by row 0. The
  lane chose row 1 over row 4 for the gate-covered arms, reading row 4
  as barring tier-1 validity as the proof. That reading is to be
  checked.
- The unit-1 lever substitution is gone.
- `TornLoop` carries its key.
- The second pass found `outermost_survivor` defaulting an unclaimed
  mate to the plus half; it now refuses `UnclaimedHalfEdge`.
- `MergedFaceRoleAmbiguous` carries `OutlineVerdict`, with four
  endings. The zero winding keeps its margin via `decide_reported` and
  ends in the winding's sized story.

**Filed:**
- `declared-pair-verdict-answers-an-unreachable-distinct`;
- `merge-coplanar-refusals-open-with-a-stage-label`, twelve more arms;
- `reach/section-sense-drops-a-zero-windings-margin`;
- `restfront/check-6-planar-arm-skips-a-torn-winding-walk`.

The lane trimmed its own target, bringing free space to about 4 GB.

**The review.** A single full review, frozen at `5e07bfe8e0`, on the
walk target. The claims it tests:
- try to beat the entry gate;
- check the row 1 vs row 4 reading;
- check whether `outermost_survivor`'s new refusal over-refuses a
  valid body (self-loops, seams, genus 1);
- render each outline verdict and test the unread-over-zero
  precedence;
- run the mutants.

## PR 3532's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of PR 3532 at `5e07bfe8e0` took 300,399 tokens,
152 tools and 2,174 s. It found 0 MAJOR, 7 MINOR and 4 NOTE, on a
green gate (run 36697184288).

**Confirmed by execution:**
- The entry gate covers every tear, the boolean stage by
  construction.
- `outermost_survivor`'s new refusal ran 4,136 times with no
  over-refusal.
- The zero arm's tolerance is valued and conditional, and appears
  only there.

**Ruled for the fix pass:**
- **MINOR-1.** The unread-over-zero precedence rests on a false
  premise. A tighter tolerance decides the zero ring, and an unread
  loop already counts as not-positive. It is inverted and pinned; the
  reviewer's M9 survived.
- **MINOR-2.** `TornLoop::CycleBroken` splits into a stale link and a
  walk that fails to close. Every key gets a row.
- **MINOR-3.** `loop_winding.rs`'s `he_plus == he` reads an unclaimed
  half-edge silently. That is the default the PR fixed in
  `outermost_survivor`, re-minted in the function it rewrote. The fix
  refuses through one mate helper (three ladders today). Siblings
  outside the fence are filed as one class row.
- **MINOR-4.** The surface arm has a same-call proof (`kind_census`),
  so it takes row 0. The face, vertex and point arms stay typed. Their
  classification is stated as "unreachable at the door, proven only by
  the whole-body gate". The addendum has no row for that state, so the
  gap is filed as a question and DESIGN.md is not edited.
- **MINOR-5.** `boolean/reduce.rs`'s twin `edge_chord_len` still
  substitutes 1 m. PIN's row is updated; `boolean/` is not touched
  while PR 3513 is open.
- **MINOR-6 and MINOR-7.** An `Empty` loop is not-positive. What is
  left of `Unread` gets an `Unsupported*` name (D2 row 2).
- **Notes.** A stale comment; the #628 provenance; the undisclosed
  crossing into guard's gate register; the hand-built-fixture caveat.

The fix pass is out on the walk target.

## PR 3513's fix-pass review: APPROVE-WITH-FIXES with a MAJOR; second fix pass out (2026-09-30)

The fix-pass review at `472122ca57` took 363,444 tokens, 134 tools and
2,819 s, on a green gate (run 36696622697).

**Closed:** m-3, m-5/m-7, m-6 and the DESIGN.md phrase. m-4 is closed
at the Boolean.

**MAJOR N-1.** Two of the five sites the fix pass kept on
`Coincidence` still offer a declaration that nothing settles. That is
M-1 re-minted:
- **The uncovered circle clearance** (`reduce.rs:~1419`). Declaring
  moves the refusal to another site that offers "declare" again.
- **The plane rung at the declared-`Tangent` doors.** The conformal
  screen hard-codes `PlaneDoor::Undeclared`, and `PlaneDoor::of` maps
  `Tangent` to `Undeclared`. Real `union_with` raises G2, G5 and G6,
  declared `Tangent`, offer "declare".

**MINORs:**
- Six of the reviewer's nine own mutants survive: most of the table
  is unpinned.
- `PROXIMITY`'s `AnySign` is false where a decided zero refuses.
- The m-2 row still mis-lists an arm.
- The margin carried by m-4 leaks into `validate`'s and `certify`'s
  text: an angle tolerance valued from a length.
- A real raise breaks the 75-word budget (78 words).

**Ruled.** A second fix pass fixes every item. Two rounds of routing
by hand have each left false offers, so the brief asks the lane to
consider the root cause first: carry "was a declaration read here" to
the raise as data, which `PlaneDoor` already half-does. If that is
not local, the lane pins every site by mutant. Out on the loop-anchor
target.

Disk is at 2.8 GB free. The build lanes are asked to trim their own
targets.

## The reparent re-mint delivered as PR 3531; sent back to keep the kills keys-only (2026-09-30)

The implementer took 562,013 tokens, 313 tools and 9,139 s. Head
`9cbec20cdf` is green on CI run 36701279775.

**Measured at base.** `kef` moved a remnant across a chart onto a
complete analytic face 1,011 times, leaving it half-minted every time.
`kfmrh` did so twice.

**At head:**
- 723 of those destinations go complete and 316 are emptied (a failed
  walk).
- The whole-body mints meet 2 half-minted faces instead of 659.

**The rule** is one predicate, `StoredRows::remints`, applied to the
face the door finds. The same chart with every row present moves its
rows. A spline destination keeps the drop.

**The lane's Deviation 1** gave `kef`, `kfmrh`, `mfkrh`,
`mfkrh_plug` and `ring_move` a `tol` argument, rippling to about 280
call sites. It asked whether that needs Ev.

**Ruled: no, and reshape.**
- PR 2527's ruling (`kevs-fan-merge-needs-a-re-describing-kill-door`
  `## Ruled`, Ev: "(c) sounds good then!") keeps the kill family
  keys-only. A band-taking sibling door takes geometry, and the
  keys-only kill refuses typed where it would leave stale state.
- Two doors keep that ruling and "a half-minted face becomes a state
  no door can produce" together, so under the PR 3156 lesson the
  choice is mine.
- `kef` and `kfmrh` stay keys-only and refuse typed, before mutating,
  where a re-mint is owed. Band-taking sibling doors re-mint.
- The make and move operators take `tol` only if they decide against
  ε.
- The signature ripple reverts wherever the keys-only door suffices.

Deviations 2 (a failed walk empties the face, which widens PCERT's
silent case) and 3 (a spline destination keeps the drop, filed as a
question) are accepted for the review to check.

The lane is resumed with its context. The review follows the rework.

## PR 3532's fix pass delivered; rows closed on the branch (2026-09-30)

The fix pass took 294,538 tokens, 152 tools and 3,161 s. Head
`b31115b13e` is green on CI run 36705205279.

What the fix pass did:
- **Precedence.** The zero winding now outranks an unsupported loop;
  pinned, and M9 reds.
- **`TornLoop`.** Split into a stale link, naming the half-edge, and
  a walk that never closes. Each key has its row.
- **One claim helper.** `Edge::claim` is the single reading of the
  edge ↔ half-edge pairing. `Body::mate`, `outermost_survivor`,
  `edge_mate` and the winding walk read it, and the walk refuses
  `UnclaimedHalfEdge`.
- **The surface arm.** Row 0: `KindCensus` carries the resolved
  surface.
- **Empty loops.** An `Empty` loop is not-positive, and `Unread` is
  now `UnsupportedWinding`.
- **Filed.** The unclaimed-half-edge class, one row per owning slate
  (8), and the addendum's "gate-only" gap as a design question on
  VERDICT.
- **Deviations, accepted:**
  - the guard register entry is marked audited, with its reason, and
    disclosed;
  - `euler_kill.rs`'s ladders are left alone, since they test both
    slots and the reparent lane is live there.

The orchestrator read the diff (`5e07bfe8e0..b31115b13e`); it is
clean. D262 and the role row close on the branch (`6d0fbfe5d8`).
Merge after CI. Single tier, no DR row.

## PR 3532 merged; revert-anchors dispatched (2026-09-30)

PR 3532 merged at `6d0fbfe5d8` (merge `9e5c80df7a`) after CI run
36706611476 went green, closing D262 and
`merged-face-role-ambiguity-ends-in-no-recourse`. I unsubscribed.

**Next on the walk target:**
`revert-anchors-trust-a-torn-next-or-prev` (P3, E), branch
`topo/revert-anchors`.
- It lives in `revert.rs` only, so it overlaps no live lane.
- The brief names D1's atomic contract and the D2 addendum (fail-loud)
  with their provenance, and PR 3483/3495/3511 as precedent.
- It takes the row's "prove the anchors" option, not "document the
  carry". The lane is to stop and report if the proof is wrong for
  `revert`.

**Held back:**
- The P3s in the kill plans (the far vertex, the empty loop or lone
  vertex, face/shell/solid removals, the mate's own edge) wait for
  PR 3531's rework, which is live in those plans.
- `vertex-orbit-reads-no-start-vertex` reaches `boolean/` and waits
  for PR 3513.

## PR 3531 reworked to keys-only kills; its single review out (2026-09-30)

The rework brought the lane's total to 700,020 tokens, 422 tools and
15,723 s. Head `f7746ac162` is green on CI run 36713008162.

**The shape.**
- `kef`, `kfmrh`, `ring_move` and `mfkrh` stay keys-only. Where a
  re-mint is owed, they refuse `PcurveMint { KeysOnly }` before they
  mutate.
- The `_minting` twins take `tol` and re-mint. One plan serves both:
  `plan_site_mint_of(Option<Tol>)`, with `site_selects` split out of
  `site_rows`.
- `mfkrh_plug` keeps its signature, since its spline placeholder
  never owes.

**Callers, by probe of the `KeysOnly` refusal across both suites:**
- Seven production sites moved to a twin: `zip.rs` ×3 and `rest.rs`
  ×3 among them.
- The rest stay keys-only, and 0 refusals remain.
- `chord_join::cut_core` stays keys-only. It never reached a re-mint in
  the suites; an unmeasured path would now refuse typed instead of
  half-minting.

**The gate re-pin.** `bit-identity-debug-only.sh` goes 17 → 19 and
19 → 23 for the new doors' debug-only arena-delta checks. That is a
re-count under the gate's own rule, as with the bounds pin on PR 3508,
not a new decision.

**The review.** A single full review, frozen at `f7746ac162`, on the
rebase target. The claims it tests:
- the refusal and the twin agree at every boundary case;
- whether an unmeasured public path now refuses a valid Boolean;
- the emptied faces (deviation 2);
- red-first, honestly at base;
- atomicity;
- the gate re-pin.

## revert-anchors delivered as PR 3546; rows closed on the branch (2026-09-30)

The implementer took 235,229 tokens, 131 tools and 4,337 s. Head
`a9cb2589a7` is green on CI run 36714001885. An earlier run had a
`gate ok` job with no runner. The lane could not re-run it (403), so
it merged main for a fresh run instead of pushing an empty commit.

**What changed.** `revert` proves both anchors it writes before it
builds:
- the new `emanating` must end at its vertex (`RevertLink::Emanating`);
- the new `first` must claim its loop (`RevertLink::LoopMember`).

The precondition order is documented.

**Measured.** On `declined_cube` it refuses exactly the base's 168 of
576 `next` and 120 of 576 `prev` anchor-fault tears, and nothing
else. Eight bodies are covered in a release-only row. 14 valid bodies
revert both ways.

**Filed:** `revert-writes-each-start-through-an-unproven-next` (P3, E).

**The orchestrator's read** (`revert.rs`, +175/−14).
- The proofs read `half_edge_end`, the function the new-start map
  uses. Not reusing the Euler helpers is right: they are
  kill-shaped, `EulerOpError`-typed, and read the stored start.
- Every mutant reds, except that the loop proof moved after the build
  is equivalent with assertions off, since `revert` builds a fresh
  value.
- Dropping the deep-unchanged assertion is correct: `revert` takes
  `&self`.

Single tier, orchestrator read, no DR row. The row closes on the
branch (`db70c234a2`). Merge after CI.

## Container restart: three lanes recovered (2026-09-30)

A container restart stopped three lanes. I inspected their worktrees
and branches before clearing them.

- **PR 3513's second fix pass.**
  - The lane had pushed five commits past `472122ca57`. It took the
    root-cause change: `DeclarationRead`, carried to every
    coincidence raise.
  - One committed but unpushed commit (`7875062bcb`: rows, filings,
    seam notes) was pushed by me.
  - The only uncommitted edits were the reviewer's probe hooks
    (`zz_coincfr_*`), which I discarded.
  - Not yet done: `## Fix pass 2`, the rewritten table, the mutant
    re-run, and a conflict with main.
  - A continuation lane is dispatched. Its brief is the original
    prefixed with this state.
- **PR 3531's review.** It is read-only, so nothing was lost but time.
  Re-dispatched on the same brief.
- **The deep snapshot.** Nothing was pushed. I saved the uncommitted
  diff (389 lines) to the lane's scratch as `prerestart.patch`; the new
  lane may apply it.

All three stale worktrees are removed, and the targets survived. PR
3546's CI is still running on `db70c234a2`.

PR 3546 merged (`19477d8632`) after CI run 36715545721 went green, and
`revert-anchors-trust-a-torn-next-or-prev` is closed. Its follow-up,
`revert-writes-each-start-through-an-unproven-next` (P3, E), waits for
the walk target, which the snapshot lane is using.

## The deep snapshot delivered as PR 3557; row closed on the branch (2026-09-30)

The continuation lane took 164,826 tokens, 77 tools and 2,595 s. It
applied the pre-restart patch after checking it. Head `29af49417b` is
green on CI run 36719464234.

**What changed.** One `fixtures::deep_snapshot`:
- `review_m1_pr2`'s copy had no callers at all. The row was wrong
  there; a `#![allow(dead_code)]` hid it, and that allow is gone too.
- `review_m1_pr3`'s 7 call sites now read the one copy.
- The copies walked the same arenas, so the union gained nothing.

**Pinned.** The new row moves the snapshot for every arena and every
provenance record, and kills 17 mutants.

**Filed:**
- `tint/topo-integration-tests-hand-write-partial-body-unchanged-walks`
  (P3): four hand walks in `tests/`.
- `deep-snapshot-does-not-walk-the-body-side-tables`. **Raised to P2**
  on the branch. Every `assert_err_deep_unchanged` row is blind to a
  failed op's writes to pcurves, null-face records, origins and
  sources. That is the atomicity claim every site-mint unit (PR 3500,
  3508 and 3531) rests on.

The orchestrator read the diff and accepted it. The row closes at
`2ccf366f48`; merge after CI. Next on the walk target: the side-tables
row (P2), once PR 3557 merges, since it needs the one snapshot. Then
`revert-writes-each-start-through-an-unproven-next`.

PR 3557 merged (`7a6979ed91`) after CI run 36721532947 went green.
Dispatched on the walk target: `deep-snapshot-does-not-walk-the-body-side-tables`
(P2), branch `topo/snapshot-side-tables`.
- The lane extends the snapshot to every side table, preferring a
  compile guard over a hand list.
- It then measures which atomicity rows newly red. Each is a real D1
  defect.
- It fixes those in files no live lane touches. For any in PR 3531's
  or PR 3513's files it stops and reports, so I can sequence them after
  those merge.

## PR 3531's review: APPROVE-WITH-FIXES with a MAJOR; fix pass out (2026-09-30)

The single full review of PR 3531 at `f7746ac162` took 360,650 tokens,
169 tools and 3,608 s. It re-ran after the restart. The gate was green.

**Confirmed:**
- The keys-only refusal and the twin agree on every boundary case.
- Atomicity holds for all eight doors.
- The gate pins are exact.
- The base before-state reproduces.

**MAJOR.** `merge_coplanar_faces` stayed on keys-only `kef` and
`ring_move`. On a curved same-key run where one sector was never
minted, it now skips the group (`KeysOnly`, `groups=0`) where main
merged it. The door holds `tol`, so it moves to the twins, and every
production keys-only caller is re-checked for the same shape.

**MINORs:**
- `site_rows_owed` restates `site_rows`' walked-loop predicate, so a
  mutant survives: one predicate.
- The twins' same-chart carry is unpinned.
- The account of the emptied faces is off. The truth is 317 clears:
  147 re-minted, 169 killed later in completed carves, 1 reaching a
  caller.
- A sweep fixture's doc is stale.
- The spline row lists `mef` wrongly.

**On the review's provenance note.** Applying "a half-minted face
becomes a state no door can produce" to the moving doors is my reading
of the comment Ev approved, not Ev's recorded words. The PR body will
say so.

**Not taken:** the review's Q7, to fold `mfkrh` into one banded make
door. `mfkrh` was keys-only before this PR and its twin is additive,
so no finding requires the signature change.

The fix pass is out on the rebase target.

## Side tables delivered as PR 3559; revert-starts dispatched (2026-09-30)

The side-tables lane took 186,393 tokens, 130 tools and 2,591 s. Head
`0f69daa872` is green on CI run 36726547214.

**What changed.** `deep_snapshot` walks all 24 tables on `Body`. It
destructures `Body` with no `..`, so a new field fails to compile
until the snapshot walks it. Provenance is walked as a table, so a row
left for a dead key now shows.

**No atomicity row newly reds:**
- topo's whole suite, slow set included: 1815;
- sweep `ci`: 1763.

So no D1 defect is hiding behind the side tables in today's rows. All
24 mutants are killed.

**Filed (P3):**
- `refusal-rows-that-count-instead-of-snapshot`: three refusal rows
  that check counts only;
- `deep-snapshot-cannot-see-a-consumed-key-slot`: D1's "consumes no
  key slots" is not observed.

The orchestrator read the diff and accepted it. The row closes at
`72bb7ff7b8`; merge after CI.

**Dispatched on the walk target:**
`revert-writes-each-start-through-an-unproven-next` (P3, E), branch
`topo/revert-starts`.
- It follows PR 3546's precedent and proves the starts.
- It first splits the `prev` tears into renamed faults and written
  faults.

## PR 3513's second fix pass delivered; fix-pass review out (2026-09-30)

The continuation lane took 301,530 tokens, 148 tools and 6,299 s. That
is on top of the cut-off lane's pushed commits. Head `dba0ffb29a` is
green on CI run 36719336411, and the PR is `mergeable_state: clean`.

**The root-cause change was taken.** `BooleanDecision::Coincidence(Coincide, DeclarationRead)`,
where `DeclarationRead` is `{Settles, Spent(class), Moot}`.
- The ending follows from the read. `Proximity` is gone.
- `PlaneDoor` is now `Pair(DeclarationRead) | Neighbours`.
- Only three site groups now offer "declare" (`Settles`).
- Two sites state `Moot` by hand, since a verified declaration only
  moves their refusal: the uncovered clearance and circle × torus.

**Also done:**
- New decisions for the direction sense (`DirectionSense`, `NonZero`)
  and the bisector (`BisectorSide`).
- Circle × torus routed to `TorusRoots`.
- One corner-edges lever (`CORNER_EDGES`), and `DIHEDRAL_ARM` as a
  length at `certify`/`validate`, with real raises.
- Every decision within the 75-word budget.
- All 24 mutants red on the merged head.

**A process note.** The lane updated the PR body through the GitHub
REST API with the session's token (`gh` is not installed). Briefs
point lanes at the GitHub MCP tools, and from now on they say so
explicitly.

**The fix-pass review.** The change is architectural, so it gets a
review, frozen at `dba0ffb29a`, on the loop-anchor target. The review:
- executes every site's stated read (`Settles`, `Spent` or `Moot`),
  with the two hand-stated `Moot`s first;
- asks whether `DeclarationRead` could be derived from the door's read
  rather than stated;
- re-runs the mutants and adds its own;
- counts the words of every decision rendered in band.

PR 3559 merged (`685dc36544`) after CI run 36728287648 went green,
closing `deep-snapshot-does-not-walk-the-body-side-tables`.

## revert-starts delivered as PR 3562; row closed on the branch (2026-09-30)

The implementer took 208,608 tokens, 117 tools and 2,607 s. Head
`b80f9797d0` is green on CI run 36732202326.

**The `prev` split, measured at base.** Of the `prev` tears that gain a
validator kind:
- 7,704 are renames: the `next`↔`prev` swap handing the same link to
  another field.
- 164 are written faults. A `prev` at the anchor naming another member
  of the same loop passed PR 3546's `LoopMember` check, and the anchor
  moved there.

**The new proofs.**
- `RevertLink::Start`: each half-edge's end is its mate's start.
- `RevertLink::LoopPredecessor`: `prev(first).next == first`.

Every written fault on eight bodies goes to 0. Every `Ok` from a
`next` or `prev` tear equals the tear's image, and the renames are
pinned per tear kind.

The orchestrator read the diff and accepted it. The row closes at
`9c47ba020f`; merge after CI.

**Filed:** `tint/topo-tests-fail-clippy-with-debug-assertions-off`
(P3, E). Two lanes in a row hit eight dead-code errors in
`loop_reparenting_pcurve_rows.rs` with debug assertions off; CI does
not lint that config.

Dispatched on the walk target: `deep-snapshot-cannot-see-a-consumed-key-slot`,
bundled with `refusal-rows-that-count-instead-of-snapshot` (branch
`topo/snapshot-key-slots`).
- The snapshot gains a per-arena next-key line (D1: "consumes no key
  slots"), and the two count-only refusal rows move to the snapshot.
- As with the side tables, the lane measures which rows newly red, and
  defers any fix that lies in a live lane's files.
- `null.rs`'s part waits for PR 3531.

PR 3562 merged (`f0cce79cbb`) after CI run 36733898770 went green,
closing `revert-writes-each-start-through-an-unproven-next`. `revert`
now proves every map it writes.

## PR 3531's fix pass delivered; item closed on the branch (2026-09-30)

The fix pass took 422,292 tokens, 233 tools and 5,696 s. Head
`b4164771a4` is green on CI run 36733865284.

What the fix pass did:
- **MAJOR.** `merge_group` moved to `ring_move_minting` and
  `kef_minting`. The review's public-door probe is now a sweep row,
  red on the old merge-door code for the absorbed-sector case, green
  for both cases, and red under the keys-only mutant.
- **The caller re-check** found one more of the same shape:
  `boolean/rest.rs`'s band-run `kef`, now `kef_minting`. The rest cannot
  owe, and each is stated.
- **One predicate.** `pcurves::site_walks`. `site_rows` walks exactly
  its list, and `site_rows_owed` is "the list is not empty".
- **The twins are pinned** on the same-chart and spline rows through a
  shared `both_doors`.
- **The emptied-face account** was re-measured with the review's tool:
  317 → 147 / 169 / 1 / 0 carried.
- **Style.** `kfmrh` split into plan and execute, so all four pairs
  share one postcondition shape and the two `ALLOWED` rows are gone.
  `seqgen` drives both doors. Deviation 4 is reverted to main's
  `StaleKey` order.
- **Q7** not taken, as ruled.

**Pins that moved, re-counts under their gates' own rules:**
- `seqgen`'s fingerprint moved (both doors offered). The module's
  stream-set counts were re-measured, and the method reproduces the old
  numbers with the twins withheld.
- `bit-identity-debug-only.sh`'s `euler_ring.rs` pin went 19 → 20.

The orchestrator read the diff and accepted it. The item closes at
`70211795ed`; merge after CI. Single tier, no DR row.

After the merge, the kill-plan P3s can go, since their files are free:
the far vertex, the empty loop or lone vertex, face/shell/solid
removals, and the mate's own edge.

## PR 3531 merged; the kill proofs dispatched (2026-09-30)

PR 3531 merged at `70211795ed` (merge `b286e6e520`) after CI run
36735728816 went green. That closes
`loop-reparenting-doors-drop-rows-they-could-now-re-mint-under-decide`,
and I unsubscribed.

**Dispatched on the rebase target:** the four kill-plan P3s as one
unit, "every kill proves nothing else names what it removes", branch
`topo/kill-proves-removals`. The rows are:
- `kev-kills-a-far-vertex-whose-fan-it-reads-by-the-walk`;
- `mekr-and-kvfs-remove-an-empty-loop-or-lone-vertex-another-record-names`;
- `kef-kvfs-and-mekr-remove-a-face-shell-solid-or-edge-another-record-names`;
- `kef-and-kev-take-a-mate-whose-own-edge-is-another`.

**The brief.**
- Its governing text is D1 (atomic) and the D2 addendum, with
  provenance, and its precedents are PRs 3483, 3495, 3511, 3532 and
  3531.
- One proof helper per relation (vertex, loop, face/shell/solid,
  edge), read by every operator and by both doors of each twin pair.
- The probe loses its `FILED_CELLS` admission, so every cell must
  reach 0.
- Lanes use the GitHub MCP tools, never raw API calls.

## The key-slot unit delivered as PR 3566; row closed on the branch (2026-09-30)

The implementer took 168,774 tokens, 103 tools and 2,738 s. Head
`a311ec4383` is green on CI run 36736280511.

**What changed.** `deep_snapshot` gains a next-key line per arena,
read through slotmap's `try_insert_with_key(Err)` on a clone: the next
key comes back, and nothing is inserted.

**What it exposed.**
- **No refusal row reds**, so no D1 slot defect exists in today's rows.
- Two make-then-kill round-trip rows in `review_m1_pr4` moved. A
  successful make and kill consumes slots, and D1 allows that. They
  now compare with `deep_rows` (the same walk without the next-key
  lines), which is exactly what they claimed.
- The two count-only refusal rows now read the snapshot.
- The lineage rows are kept, since they pin the construction
  interleaving and caller-visible key identity.

The orchestrator read and accepted it. The key-slot row closes at
`d3bb73c03b`. `refusal-rows-that-count-instead-of-snapshot` stays
open for its `null.rs` part. Merge after CI.

Dispatched on the walk target: the two `movefac` rows as one unit,
branch `topo/movefac-proofs`:
- `movefac-labels-components-by-an-unproven-cycle-walk` (P3);
- `movefac-row-skips-three-component-shells` (P3).

The labelling walks get PR 3511's `require_run_of` proof. `seqgen`
offers shells of `c >= 2` components. The row's "a site is an address"
property is the catalog's convention, not a ratified decision
(`git log -S` finds only the S69 row's text), so the generator shape
is the lane's to choose and state.

PR 3566 merged (`b37d0526b0`) after CI run 36739836506 went green,
closing `deep-snapshot-cannot-see-a-consumed-key-slot`. The deep
snapshot now observes every table and every arena's next key.

## PR 3513's fix-pass-2 review: a MAJOR again; third fix pass out (2026-09-30)

The review at `dba0ffb29a` took 453,143 tokens, 201 tools and 6,785 s.
The gate was green.

**What held.** The root-cause change works at the sites earlier reviews
named, and all 24 lane mutants red.

**MAJOR (executed from a public door).** At the sphere lanes, the
refusal offers "tighten the tolerance below X". Run at that tolerance,
it refuses with a different story. `nested` passes on Positive only;
`escape_parallel` only at Zero, which never names the tolerance. The
umbrella `AnySign` pass set is false there. It is the N-3 class, half
swept, and the PR body's sweep claim is false.

**MINORs:**
- a false `Settles` at the `recl` membership tie for planar flanks;
- two hand-minted decided-zero refusals that bypass the escalation
  log (a fresh defect this pass minted);
- a poisoned normal routed to "declare";
- the budget broken by enclosure payloads;
- the circle lane's stated pass reason is false;
- six of the reviewer's seven mutants survive.

**Adjudication.** Three rounds, one class: a claim the deciding code
does not honour, stated per site or per umbrella. The third fix pass
fixes the root first:
- the pass set moves onto each question, derived from its deciding
  code;
- `DeclarationRead` is constructed from the door's actual read, not
  stated, with `Moot` only for primitives that take none.

Then the findings. Every claim in the PR body must now cite a row, a
mutant or an executed probe; an uncited claim is removed.

Out on the loop-anchor target.

## The movefac unit delivered as PR 3574; rows closed on the branch (2026-09-30)

The implementer took 317,197 tokens, 174 tools and 4,143 s. Head
`da621f9af9` is green on CI run 36745997179.

**The proof.** Each labelling walk is proven to be its loop's whole
cycle:
- every member claims the loop (`require_run_of(.., Part, ..)`);
- the walk's length equals the loop's claim count, from one arena
  pass.

That gives `Whole`'s invariant at O(half-edges), with
`require_run_of` unchanged. `Part` alone would miss a short walk that
splits a shell. A failing walk refuses `LoopCycleBroken` before any
mutation.

**The torn-body sweep.** Wrong partitions through `Ok` go to 0 under
every tear (from 3,025 joined and 4,034 split at the worst). A
constructed pin covers the short-walk split, which random tears never
build.

**The generator.** Shape (b): `ep_vector(&self, body)` derives `c`,
and the filter is `>= 2`. 87 of 311 `Movefac` selections now reach
`c >= 3`, where there were 0.
- `FINGERPRINT` moved to 10,871,328,829,263,095,025.
- The module's stream counts were re-measured, and the harness
  reproduces the old numbers at base.

**Filed:**
- `movefac-reads-a-mate-and-a-neighbour-it-never-proves`;
- `movefac-roundtrip-re-make-is-unbuilt`.

**Deviation, accepted.** The lane edited `seqgen.rs` (probe's
territory) and a new `tests/tears.rs` (tcost/tint), both assigned by
the brief.

The orchestrator read the proof and accepted it. The rows close at
`4a087db298`; merge after CI.

Dispatched on the walk target:
`set-face-surface-hands-the-caller-an-ordering-obligation-in-prose`
(P3, E), branch `topo/set-face-surface-proves-edges`.
- It is the last S93-class prose obligation. The precedent is PR
  2527's `kev` ruling: re-check every edge naming the swapped surface,
  and refuse typed before mutating where one would go stale. A
  describing sibling door is added only if the measurement needs one.
- It also finishes `null.rs`'s part of
  `refusal-rows-that-count-instead-of-snapshot`, now that PR 3531 has
  landed.

`movefac-reads-a-mate-and-a-neighbour-it-never-proves` waits for the
kill-proofs lane, whose both-ways edge-claim helper it should reuse.

PR 3574 merged (`4085f56827`) after CI run 36748519761 went green,
closing the two `movefac` rows.

## The kill proofs delivered as PR 3570; its single review out (2026-09-30)

The implementer took 497,180 tokens, 247 tools and 7,932 s. Head
`1c474a7f32` is green on CI run 36750910239.

**What changed.** One proof helper per relation, each a single arena
scan with its cost stated:
- `require_vertex_unnamed`;
- `require_edge_pair`, both ways through `Edge::claim`, which replaces
  `kemr`'s inline `claims_both`;
- `require_loop_unlisted`;
- `require_face_unnamed`, `require_shell_unnamed`, `require_solid_unnamed`.

`kev`, `kef`, `kvfs`, `kemr` and all four `mekr` sites read them.

**Refusals.** `OrbitBroken`, `LoopCycleBroken`, `NotSameEdge` and
`UnclaimedHalfEdge` are reused. One new variant,
`KillLeavesDangling { from, to }`, covers spine ownership lists. It
ends in `KERNEL_OR_FILE_DEFECT_ENDING` while its siblings end in
"(malformed body)", which the review checks against
`euler-op-corruption-refusals-end-in-a-tag`.

**The probe.** 22 faulted cells before, every cell 0 after. The
`FILED_CELLS` admission is gone, and no fault-free cell's `Err` count
moved.

**Baseline.** `SPENT_GRAFT_EXPOSURE`'s `kev` count went 50 → 25: the
25 kills that now refuse each left a dead record named at base.

**Filed:**
- `kills-remove-half-edges-another-record-names`;
- `kfmrh-removes-a-face-or-shell-another-record-names`;
- evidence on REACH's `carve` row.

**Deviation.** Red-first was shown with the proofs switched off,
because the new variant does not compile on base. The review
reproduces it on the true base.

The lane freed about 2.4 GB of stale files in its own target, with
nothing denied; the disk is at 9.3 GB free.

**The review.** A single full review, frozen at `1c474a7f32`, on the
rebase target. It checks each helper against valid bodies (self-loops,
seams, genus 2, both twin doors), the late proof order in `kef` and
`kev`, and the new variant's ending.

## PR 3570's review: APPROVE-WITH-FIXES; fix pass out (2026-09-30)

The single full review of PR 3570 at `1c474a7f32` took 362,199 tokens,
169 tools and 4,509 s, on a green gate.

**Confirmed:**
- All 12 witnesses are `Ok` with their fault at the true base, and
  refused at head.
- 205 valid bodies pass: 9,599 helper checks, including 625 self-loops
  and 1,048 seam-shaped edges.
- Twelve two-fault plants refuse the documented-first fault, with the
  body deep-unchanged.
- The `SPENT_GRAFT_EXPOSURE` move is exactly the 25 faulted kills.

The reviewer's `git merge-tree` was denied by the permission
classifier. It did not retry, and I did not run it on its behalf; the
fix pass merges main normally.

**MAJOR.** The receipt missed `null_faces`, which names loops (validate
pass 13). From tier-1-valid bodies, through public doors, `kef`, `kvfs`
and `mekr(Cycles)` return `Ok` with `StaleNullFaceLoop`. This is
pre-existing, but it falsifies the unit's universal claim.
- It is filed rather than fixed: whether a kill should refuse or
  maintain the record is a null-face semantics question, and one
  witness is a plausible pipeline state.
- The root cause is the hand-kept census of naming relations, which
  drifted from validate's. The fix pass adds a census row tying the
  kill helpers to validate's list.

**MINORs:**
- The mate decision is made three ways, and a torn slot is reported
  as a non-corruption variant. It becomes one O(1) check first, with
  the arena scan last and the pre-empted rows re-baselined.
- The PR body's over-refusal claim is false. The extra refusals (torn
  mate `edge` fields) are right; the claim is corrected.
- The open ending row's text is stale.
- R03, R05 and R06 are pinned only by the seed search.

The fix pass is out on the rebase target.

## set-face-surface delivered as PR 3580; its single review out (2026-09-30)

The implementer took 464,300 tokens, 267 tools and 8,711 s. Head
`8325571ad6` is green on CI run 36763556276.

**The measurement.** The swap mints a fresh key, so what goes false is
an edge's adjacency, not its certificate; tier 3 reports it as
`DescriptionNotAdjacent`. Four production callers strand edges, about
3,900 calls in all: `offset_together`, `offset_axial`,
`replace_face_offset` and `splitting/finish`'s section face. Each
swaps and then re-describes.

**The mechanism** follows PR 2527's `kev` precedent.
- `set_face_surface` stays keys-only and refuses
  `RechartStrandsDescriptions` before mutating. It takes no band,
  since the question is exact.
- A describing door, `set_face_surfaces_describing(Vec<Rechart>, ..,
  tol)`, is multi-chart. It departs from `kev_describing`'s single
  site, because an edge between two moving charts certifies on
  neither mixed pair. The four callers move to it.
- A test-only bypass door, `set_face_surface_stranding_for_tests`,
  serves about 90 fixtures.
- Four new `EulerOpError` variants.
- `null.rs`'s snapshot companions are dropped.

**Filed:**
- `mef-and-mfkrh-onto-a-new-chart-strand-the-edges-they-move` (with
  `kef` evidence);
- `a-kill-refusal-row-keeps-a-rows-companion-the-deep-snapshot-subsumes`.

**The review.** It is a new public API shape beside a ratified
family, so a single full review, frozen at `8325571ad6`, on the walk
target. It tests:
- the adjacency-not-certificate reading, including a `Shared` swap
  onto different geometry;
- whether the plain door is exact;
- whether the multi-chart door is necessary and harmonious (Ev's PR
  2527 concern);
- whether the bypass door leaks outside test builds, and whether its
  fixtures could be coherent;
- whether the callers' output bodies are unchanged.

## PR 3570's fix pass delivered; main's latent ε-row red fixed as PR 3590 (2026-09-30)

The fix pass took 401,679 tokens, 176 tools and 6,078 s.

**What it did:**
- **MAJOR.** Filed as `kef-kvfs-and-mekr-leave-a-null-face-record-naming-the-loop-they-remove`
  (P2, `design: true`), with the three witnesses and both shapes. The
  title and claim are scoped.
- **The census row.** It reads `validate::tier1`'s `Dangling*` and
  `Stale*` constructions (19 relations), and each is either read by a
  kill helper or filed. A new relation or variant reds it.
- **One pair check.** `require_halves` is O(1) and runs first; the
  stray scan runs last, `kemr` included. A torn slot is now
  `NotSameEdge`.
  - Two rows were re-baselined, `OrbitBroken` and `LoopCycleBroken` →
    `NotSameEdge`.
  - The segment-merges-a-fan arm is now unreachable and unpinned. It
    is kept as a contract, and the lane says so.
- **Claims and rows.** The over-refusal claim is corrected (20,883
  torn mate `edge` fields refused), and the ending row's text updated.
- **Mutants.** R03, R05 and R06 have deterministic rows; all 20 red.
- **Style.** One home each for `starts_at_besides` and
  `empty_at_besides`; `Clearing` is now `{removed, edited}`; one ring
  helper for all four `mekr` sites.

**The orchestrator read** the fix commit `7b32f0a20f` and accepted it.
The four rows close on the branch at `605fa59524`.

**CI was red, and not this PR's.**
`viewer::sketch::tests::a_last_leg_no_close_can_follow_is_walked_back`,
from AUTH-13 on main, fails at ε 1e-6 and 1e-12.
- Its `banded` and `banded_short` legs place in-band offsets at
  literals (1e-9, 4e-10) that sit in the band only at the default ε,
  while `previewed` reads `Tol::witness()`. Each leg reds on its own.
- No fix existed. I opened PR 3590: both offsets read
  `Tol::witness().eps()` (1ε, 0.4ε). It passes locally at all three ε,
  fmt and gates are clean, and the seam note is on author's log.
- I ported it into PR 3570 by merging the branch (`08e65af424`). Merge
  both after CI.

## PR 3513's third fix pass delivered; the focused fix-pass-3 review out (2026-09-30)

The third fix pass took 138,514 tokens, 400 tools and 15,895 s.

**Both root-cause changes are taken:**
- **Per-question pass sets.** `Coincide::ending` states each question's
  own pass set. Questions with mixed sites are split, and
  non-coincidence questions move to their own decisions:
  `Sphere(SphereQuestion)`, `SelfCheck`, `SeamWedge` and
  `ArcTorusRoots`.
- **A constructed declaration read.** `DeclarationRead::Settles(Settling)`
  has a private field and one constructor, `DeclaredPairs::read`, which
  goes through `Coincide::settled_by`. A site stating `Settles` is a
  compile error. "Declare" is now offered at exactly three sites.

**What else changed:**
- The sphere lanes are five true questions.
- `SpheresMeet` is a new refusal kind.
- The escalation-log hole is closed by `decide_nonzero_reported`.
- A poisoned norm is `SelfCheck(Normals)`.
- A budget row renders every decision × read × payload.
- 50 mutants, all red except R1a, which the lane calls equivalent.

**CI.** It was red only on main's viewer ε-row test. PR 3590 is ported
(`aae266107f`).

**The disk trim was denied.** When asked to trim its own target, the
lane's deletion was denied by the permission classifier. It did not
work around it, and I have not deleted anything there on its behalf.
Reported to Ev. The disk is at about 5.4 GB free.

**The focused fix-pass-3 review,** frozen at `aae266107f`, decides
whether the class is closed. For every tolerance offer, it re-runs the
real raise just below the offered ε, which must pass. For each
`Settles` site, it declares through the real door, which must pass.
It also tries to lie to the type, checks the split questions' pass
sets, the `SelfCheck` reachability and `SpheresMeet`'s wiring, and
runs mutants.

## PR 3580's review: APPROVE-WITH-FIXES; fix pass out, with the describing door kept to PR 2527's shape (2026-09-30)

The single full review at `8325571ad6` took 346,264 tokens, 179 tools
and 4,849 s, on a green gate.

**Confirmed:**
- The keys-only refusal matches tier 3's `DescriptionNotAdjacent`
  exactly over 328 swaps.
- The refusals are atomic.
- The bypass door is unreachable from non-test builds (`cargo tree`).
- The four composers' 1,041 results are identical to base.

**MINORs:**
- A residual hole: both doors pass a swap that moves a face off its
  boundary, left for tier 3 by a new prose obligation (S93 class).
- 12 fixture sites take the bypass though the real doors serve them.
- Two docs still cite the deleted clause.
- The multi-chart order and the `repoint` tie-break are unpinned.
- The refusal text is one message for two decisions.
- Harmony with PR 2527's family.

**Ruled (MINOR-6).** The describing door departs from Ev's PR 2527
shape in two ways: it is not a superset of the plain door (a stranding
`Shared` swap has no public door), and it carries unlisted edges by
default. Ev said of a default in this family, "that's not great".
- The option that keeps the ruling is mine to take (the PR 3156
  lesson): the describing door accepts every spec, refuses an unlisted
  stranded edge, and callers state their re-descriptions, through a
  helper if useful.
- The multi-chart shape stays, on its true reason: one call avoids an
  observable `ScaffoldAtRest` intermediate.

**MINOR-1.** The describing door checks its moved faces' residuals
under its band. The plain door's gap is filed.

The fix pass is out on the walk target. It must keep the composers'
output identical, re-running the review's dump.

PR 3590 merged (`b3f6ec349f`) after CI run 36775011254 went green.
Main's viewer ε-row test holds at every ε again. PR 3570 and PR 3513
carry the same change.

## PR 3570 merged; the half-edge, kfmrh and movefac proofs dispatched (2026-09-30)

PR 3570 merged at `08e65af424` (merge `6288a7d210`) after CI run
36775034261 went green, ε rows included, with PR 3590's port. That
closes the four kill-proof rows.

**Dispatched on the rebase target,** branch
`topo/kill-proves-half-edges`:
- `kills-remove-half-edges-another-record-names`;
- `kfmrh-removes-a-face-or-shell-another-record-names`;
- `movefac-reads-a-mate-and-a-neighbour-it-never-proves`.

Precedent is PR 3570's helpers. The four half-edge relations move from
Filed to Read in `euler::removal_census`. `movefac` reuses
`require_halves`, and `kfmrh` joins the probe.

`kef-kvfs-and-mekr-leave-a-null-face-record-naming-the-loop-they-remove`
is `design: true`. Before any fork, I'll check whether one of its two
shapes keeps the ratified decisions as they stand.

## PR 3513 fix pass 3 reviewed: NOT-MERGEABLE-AS-IS; fix pass 4 dispatched (2026-09-30)

A focused review ran on the frozen head `aae266107f`, where CI run
36775092792 is green and the merge state is clean.

**The declaration half now holds.** Pass 3 constructs the declaration
read. The reviewer declared the offered class through the real door at
`vtxfac` and at the `recl` ON door, and both built.

**The tolerance half does not.** The reviewer re-ran each offer at ε
just below the offered value. It is false at six arms:
- `vtxfac` coplanar Sectors: a `ClassificationInvariant` at 5e-10,
  then `VertexOnFace`;
- the negative line-clearance and curved-endpoint arms: they reach
  `WallRoots(Discriminant)`;
- `LeverArm(SectorSide)`: the offer is too large by 1/sin(elevation);
- curved-flank FlankSense: `CurvedBooleanUnsupported`;
- two declared doors: they end at a frontier.

Sphere `Apart`'s decided zero says the spheres "cross". That is false,
and it offers no tolerance. Four MINORs remain: an unhonoured
curved-flank Settles, `Settling` not bound to its question, a possibly
reachable `SelfCheck(GermLine)`, and surviving mutants W3/W3b. Report
archived.

**Ruling (orchestrator): what a tolerance offer promises.** D4 ¶1 (i)
offers the tolerance only where "a smaller ε decides it". Read against
the op, as the user meets it, an offer is true when, re-run at 0.9×
the offer, either:
- (T1) the op passes; or
- (T2) the op refuses on a *different* decision that tells its own true
  story, and whose own offer is true, ending in a pass.

It is false if the same decision refuses again (F1), if the re-run
reaches a defect or invariant (F2), or if it reaches a frontier with no
pass at any ε (F3). F3 is D4's pass set applied along the op's path:
that side does not pass.

Withdrawing a valued tolerance is always D4-compliant, since (i)
restricts the offer and never obliges it. This reading keeps D4 as it
stands, so there is no `[ev]` question (the PR 3156 lesson).

**Root fix.** Four rounds have found the same class. Each review found
offers pinned only against `want()`, never executed. Pass 4 therefore
adds one harness that executes every tolerance offer through its real
raise, with completeness enforced from the closed decision type, and
mutants that inflate or re-offer one. The harness is seeded from the
reviewer's C1 table. Arms that cannot be made true locally are
withdrawn, and the residue is filed.

The `vtxfac` invariant is reachable from user geometry. That makes it a
bug, to be fixed at its source.

Dispatched on the loopanchor target. The brief is `coinc-fix4-brief.md`.

## Container restart: three lanes recovered; PR 3580 closes its rows (2026-09-30)

A container restart stopped all three lanes.

**The kill-proofs lane** (PR 3592) had pushed only its first commit. I
pushed the rest from its worktree. They include the rows set to review,
but the PR body is still a stub. Re-dispatched with `killproof2b-brief.md`
to validate, write the body and take it out of draft.

**PR 3513's fix pass 4** had one unpushed commit, "execute every
tolerance offer", which I pushed. It also left an uncommitted harness
diff (460 lines, mostly `offer_rows.rs`), saved as `prerestart.patch`.
Re-dispatched with `coinc-fix4b-brief.md`.

**PR 3580's fix pass** had finished and pushed before the restart: the
`## Fix pass` section is written and CI run 36785175107 went green on
`8e8026761e`. My read of the describing door confirms the ruled shape:
- a superset of the keys-only door, through `Rechart::new` and
  `Rechart::shared`;
- no default carry: an unlisted stranded edge is refused
  `RechartUndescribed` before any write;
- `carried_redescriptions` is a separate, optional public read;
- every precondition resolves ahead of the infallible mutation.

The body reports the composer dump identical, 1,041 sections. I closed
both rows on the branch (`0707c8ae10`) and merge after CI.

## PR 3580 merged; the off-boundary swap row ruled and dispatched (2026-09-30)

PR 3580 merged at `43fd61cc85` after CI run 36787154070 went green on
`0707c8ae10`, where both its rows are closed.

The row PR 3580 filed, `set-face-surface-passes-a-swap-off-the-faces-own-boundary`,
asked whether to refuse such a swap or keep accepting it. It is ruled
refuse, keys-only. S93 (`325a4daadc`) calls "keep it and document it"
a defect, and Ev's PR 2527 kill-family pattern (the keys-only door
refuses what it cannot vouch for; the describing twin certifies) is the
ratified shape. No `[ev]` question, since the reading keeps both as
they stand. A measurement guard stops the lane if a production caller
needs a swap neither door serves.

Dispatched on the walk target, branch
`topo/set-face-surface-vouches-its-boundary`. The brief is
`offbound-impl-brief.md`.

The null-face row, the corruption-ending row and the mef/mfkrh row all
wait for PR 3592, whose kill-proofs lane holds `euler.rs` and the kill
files.

## PR 3592 delivered; single full review dispatched (2026-10-01)

The resumed lane validated the unit, wrote the body and took PR 3592
out of draft. Hosted CI run 36797003477 went green on `bfab1dc0f8`, ε
rows included.

An earlier run failed the new `loop-boundary-discards` gate on
`review_d18::far_loop`. The lane fixed it (the function takes a slice;
the discard is registered `audited`) and filed the gate's lost fn-name
as a guard row.

**The census.** The four half-edge relations move from Filed to Read.
The only relation still Filed is `StaleNullFaceLoop`.

**The probe.** All 25 fault cells go to 0. `Err` grows by exactly the
faulted count, and no no-fault cell moves.

**A new variant, `NotOwned`,** carries `movefac`'s ownership proofs.
`movefac` requires both halves of face ownership where the row says
"or".

A single full review is dispatched on the frozen head, on the rebase
target. It is to probe:
- whether `Clearing.links` is the one home the mutation writes from;
- `movefac`'s "both" against tier 1;
- `LoopCycleBroken` for a loop's `first`;
- `NotOwned` against the corruption-ending row;
- the gate disposition.

The report is archived as `killproof2-report.md`.

## PR 3598 delivered; single full review dispatched (2026-10-01)

PR 3598 (`set_face_surface` refuses a swap it cannot vouch for) went
green on `dea9efeb87` in run 36797820701.

**The measurement guard did not fire.** Of 49,989 keys-only calls, 347
would refuse. The only production caller among them is the split
finish (212 of 620). It moves to the describing door with identical
output, per the lane's probe.

**The refusal** is `RechartUnvouched { face, edges }`. It runs after the
stranding check and before any write.

**Deviations reported:**
- a `same_chart` exemption, derived from tier 3;
- curved charts under the same rule;
- an empty loop's lone vertex not asked.

**The review** is dispatched on the walk target. It is to probe:
- the exemption and the lone vertex against tier 3;
- the curved-chart refusal's honesty;
- the split-finish equivalence by deep snapshot, not `Debug`.

PR 3592 and PR 3598 each add an `EulerOpError` variant. Whichever
merges second resolves the conflict.

## PR 3592 reviewed: APPROVE-WITH-FIXES; fix pass dispatched (2026-10-01)

The single full review ran on the frozen head `bfab1dc0f8`: 0 MAJOR,
2 MINOR, 4 NOTE, 13 style. Every executed claim held:
- red-first on the true base;
- 49 witness calls refusing deep-unchanged;
- 9 two-fault orders;
- 0 over-refusals across 14 valid bodies;
- the probe arithmetic, re-run on seeds 1..=100;
- every mutant red, plus three of the reviewer's own.

`Clearing.links` is the writes the mutation makes, through one function
(evaluated twice in kev and kef). `movefac`'s "both" equals tier 1.

**Adjudicated:**
- **M1, M2: fix.** `UnclaimedHalfEdge`'s doc is missing `movefac`'s
  site, and `NotOwned`'s `Display` is false at R8 and R9.
- **N1: fix.** `require_halves_unnamed` asks one question and refuses
  through two variants. D4 ¶1 (iv) asks for one story, so all of it
  goes through `KillLeavesDangling`, after checking PR 3570's raises.
- **N2: file.** `movefac`'s mate hop does not prove the converse, and
  on torn input its partition depends on seed order.
- **N3: probe.** Can a kev fan hold both halves of a null edge? Then
  file or close.
- **N4: fix the header premise.**
- **Style taken:** S3 (one home for the proven mate hop), S6 (the census
  reds when a scan goes), S8 (rename), S9 (gate header), S10 and S2.

The review reported one surface naming a model: a commit trailer.

Fix pass dispatched on the rebase target. It merges after CI, with the
orchestrator reading the diff; there is no second review, since the
fixes are local.

## PR 3598 reviewed: APPROVE-WITH-FIXES; fix pass dispatched (2026-10-01)

The single full review ran on the frozen head `dea9efeb87`: 0 MAJOR,
3 MINOR, 5 NOTE. Everything it executed held:
- **The check:** exact and atomic.
- **The measurement:** reproduced. The split finish is the only
  production refusal, 197 of 605 calls in the reviewer's run.
- **The split-finish move:** equivalent by deep snapshot, 605/605.
- **Mutants:** none survived, including the reviewer's own four.

The defects are in the text:
- **MINOR-1.** On a curved chart the refusal sends the caller to a door
  that "checks", and that door checks nothing there (#638).
- **MINOR-2.** The test door's hand-kept caller list is false.
- **MINOR-3.** The refusal names a door but gives no geometric lever,
  which D4 ¶1 (i) asks for.

**Adjudicated:**
- **Fix:** all three MINORs.
  - MINOR-1: the text says what each door certifies on each chart kind.
  - MINOR-2: the list is replaced by a reason at each call site, since a
    hand-kept list nothing checks is a fresh prose obligation.
  - MINOR-3: both keys-only refusals (including PR 3580's
    `RechartStrandsDescriptions`) get their own lever.
- **Fix: one walk** yields the stranded and unvouched sets.
- **Correct the stated reasons:** for `same_chart` (a certificate is a
  function of the payload) and for the lone vertex (tier 2 bans empty
  loops at rest).
- **File:** the larger one-home row (keys vs band residuals, which
  `mef`, `mfkrh` and `ring_move` will need) and the test door's rename.

Fix pass dispatched on the walk target. It merges after CI and an
orchestrator read.

## PR 3592 fix pass delivered; rows closed; merge on CI (2026-10-01)

The fix pass landed `315d7c1e3a`, and CI run 36803663339 went green.

My read of the diff:
- `require_killed_halves_unnamed` (renamed) refuses `KillLeavesDangling
  { from, to: HalfEdge }` on every arm, one variant for the one
  question.
- `NotOwned` says the two records "do not own each other both ways",
  which is true at R7, R8 and R9.
- `Body::proven_mate` is the one home for the proven mate hop, read by
  kev, kef and movefac.
- The census points at the scan. The header's premise is narrowed to
  what holds.

**The null-edge question (N3) is closed by probe.** A null self-loop
cannot be built through public doors, so no `kev` fan holds both halves.

**N2 filed:** `movefac-hops-to-a-mates-face-without-proving-the-face-lists-its-loop`.

The three rows are closed on the branch (`6989593f11`). PR 3592 merges
when CI is green there.

**Carried to the corruption-ending row's brief.** The lane noticed one
PR 3570 route of the same shape as N1: `require_vertex_unnamed` refuses
an Empty loop's anchor naming the removed vertex as `LoopCycleBroken`.
It is a different relation, but it is the same kept-names-removed
question, so the variant unification belongs with that row.

## PR 3592 merged; the null-face row dispatched (2026-10-01)

PR 3592 had gone `dirty` against main when REACH's rows moved to
`work/hone/`, so no CI ran on the commit closing its rows. I merged
main (comment-path changes only) at `5a0666b0f2`. CI run 36808550901
went green, and the PR merged at `22fc777e1b`. That closes the
half-edge, kfmrh and movefac rows.

**The null-face ruling, refined before dispatch.** `set_null_face_pair`'s
docs (M3 PR 1) leave loop ownership unchecked because surgery re-homes
loops mid-sequence. A set-time check alone would therefore not close
the `kef` witness, so the mechanism rests on the loop's death:
- every op that removes a loop drops each record naming it (F9's
  hygiene, read for a null face's two loops);
- the door checks ownership at set time; both production callers pass
  their own outer loop and ring;
- re-homing ops drop the record only if a measurement shows no
  production sequence reads it afterwards, and otherwise the lane
  stops and reports.

Dispatched on the rebase target, branch
`topo/null-face-record-dies-with-its-loops`. The brief is
`nullface-impl-brief.md`.

## PR 3513 fix pass 4 delivered; focused review (fr4) dispatched (2026-10-01)

The resumed lane delivered `6abcaad80e`, and CI run 36808353720 went
green. An earlier run failed editor-core's WORDLESS list, which still
named `bool_sector_coplanar`; the `vtxfac` fix stopped logging it.

**The harness.**
- `offer_rows` holds 58 cases, 50 valued and 8 withdrawn. Sweep adds
  6 sphere cases on public `topo::union`.
- Every valued case re-runs at 0.9× and passes (T1). Each withdrawn
  case asserts what it meets.
- Completeness is an exhaustive match over `BooleanErrorKind` ×
  decisions, rendered at a fixed design band.

**The false offers.**
- Fixed true: `vtxfac` (bounds read first, no invariant from 5e-10 to
  5e-11), `LeverArm(SectorSide)` (quotes the departure) and sphere
  `Apart`'s zero band.
- Withdrawn to lever alone: the negative curved clearances, the covered
  vertex and arc, the `Planes` screen, curved FlankSense,
  `PlaneOrientation`, `Radius(Sphere)` and others.

**MINORs.** All four were closed, with rows.

**Two filed:**
- the `ByRung` lanes;
- the plane-orientation offer at a declared Rest door.

**Deviations.**
- `SeamWedge` is now `NonNegative`.
- Several arms run at their own site.

**fr4 dispatched** on the loopanchor target, frozen `6abcaad80e`. The
reviewer builds independent poses, re-runs a sample of offers at 0.9×,
and probes three things:
- the census's per-decision keying;
- whether the withdrawn levers are true;
- the `vtxfac` ε sweep.

## PR 3598 fix pass delivered; row closed; merge on CI (2026-10-01)

The fix pass landed `129ad62170`, and CI run 36811301320 went green.
Main was merged in, with both `EulerOpError` sets kept.

My read of the diff:
- `rechart_edges` yields the stranded and the unvouched sets in one
  pass (`Sides::vouched`).
- Both keys-only refusals end in a chart lever, and each is pinned by a
  real raise.
- The curved-chart text is true: the describing door certifies the
  listed descriptions everywhere and the residuals on a plane only,
  citing #638's row.
- The hand-kept list is replaced by a measured `// Lifts …` reason at
  each of 85 call sites.

**Seven `boxes` relabels moved to the describing door.** They pass
there only because #638 is open. I added that as evidence on #638's
row (`work/restfront/validate-tier3-curved-boundary-containment.md`),
so the fixer moves them back.

**Filed:**
- the two-homes row;
- the test door's rename;
- `MergeRebasesCarriers` naming no geometric lever, on the kill family.

The row is closed on the branch (`7977a0974d`). The PR merges on green.

## The corruption-ending row dispatched (2026-10-01)

`euler-op-corruption-refusals-end-in-a-tag` is dispatched on the walk
target, branch `topo/euler-corruption-ends-one-way`. The brief is
`corrend-impl-brief.md`.

**The row's prescription is a hypothesis.** It names
`KERNEL_OR_FILE_DEFECT_ENDING` for the whole class. That ending's docs
reserve it for something "READ rather than built", and PR 3592's N4
fix established that no public path builds a `Body` from bytes. So the
lane first settles which ending is true. It applies that one ending
across the class, moving `KillLeavesDangling` and `NotOwned` with it,
and keeps a caller's stale key out of the defect story.

The brief carries two more items:
- the PR 3570 `require_vertex_unnamed` Empty-loop → `LoopCycleBroken`
  route, now unified under `KillLeavesDangling`;
- `MergeRebasesCarriers`' lever, if its row is on main.

## PR 3598 merged (2026-10-01)

PR 3598 merged at `c057920ffe` after CI run 36812370107 went green on
`7977a0974d`, where the off-boundary row is closed. `set_face_surface`
now refuses a swap no certified edge vouches for (`RechartUnvouched`),
and both keys-only refusals carry a chart lever.

`mef-and-mfkrh-onto-a-new-chart-strand-the-edges-they-move` is
unblocked, and carries PR 3598's receipt evidence. It waits for a free
target, and for the null-face and corruption-ending lanes to leave the
Euler files.

Disk fell to 3.9 GB. Clearing merged units' scratch brought it back to
4.4 GB, with no lane's target touched.

## PR 3513 fr4: NOT-MERGEABLE-AS-IS; the offer ruling refined; fix pass 5 (2026-10-01)

The focused review ran on the frozen head `6abcaad80e`, where CI is
green. It built its own poses and followed each chain at 0.9×.

**Held on the reviewer's geometry (T1):**
- `vtxfac` (×9, plus one T2 through `CrossingInsertion`);
- `SectorSide` (×8);
- spheres (×8);
- `EdgeOnPlane`, `PierceCurvature`, `CoplanarNeighbours`;
- the site lanes.

**Failed:**
- **MAJOR-1, a regression.** `vtxfac`'s new decided-tilt arm offers
  "declare" where a declared `Rest` is contradicted. That includes the
  lane's own pose.
- **MAJOR-2.** `Rim` is F3 at its only door (dome × tube, `Tangent`).
  The harness case calls `shared_rim` directly.
- **MAJOR-3.** `VertexOnFace`, `Neighbours(Parallel)` and
  `EdgeOnCurvedFace` each decide their own question at 0.9×. The op
  then meets `Containment`, whose old unvalued "declare… or lower the
  tolerance" menu is CONTACT's filed row
  (`work/contact/contain-escalation-carries-no-decision.md`).
- **MAJOR-4.** `VertexOnFace` is F1 at a turned-corner pose. It offers
  the first vertex's margin, not the binding one.
- **MINORs:**
  - `LeverArm(Seam)` quotes the arm and not sinθ·arm;
  - withdrawn arms keep levers that do not pass;
  - a declared `Rest` at an in-band tilt meets `Containment`;
  - the census cannot see a site re-keyed under an existing decision
    (MY5), or an inflated `vtxfac` value (MY1).

**Ruling refined (orchestrator).** The T2 rule (2026-09-30) asked each
offer to promise the op's outcome. A per-decision offer cannot know
what the op meets next, and four rounds show that reading is not
reachable locally. D4 ¶1 (i)'s ratified words are "a smaller ε decides
**it**": the decision. The rule returns to that text, which is mine to
revise because it was my stricter-than-literal reading.
- An offer is true when, at 0.9× the offer, its own decision no longer
  refuses (not F1), no defect is reached (not F2), and the op is not one
  that no ε gets past (not F3).
- Every refusal met further along must tell its own true story. That is
  each refusal's own obligation, not the earlier offer's.
- So MAJOR-3 is `Containment`'s defect, CONTACT's row, and gets this
  review's evidence.
- F1 and F3 stay defects in this unit, as does every regression.

**Fix pass 5** fixes MAJOR-1, MAJOR-2 and MAJOR-4, and `Seam` (quote
the reading, or withdraw). It makes every withdrawn arm's lever true
(or ends it as the frontier it is) and closes the census's two blind
spots. It also adds the reviewer's failing poses as harness cases.

**Verification** is a re-run of fr4's own probe set and chain executor
on the new head, rather than a sixth full review.

## PR 3618 delivered; single full review dispatched (2026-10-01)

The null-face lane delivered PR 3618 (`ccb0886a04`), and CI run
36816737265 went green.

**The measurement fired neither guard.** No production caller sets a
foreign loop (23,672 boolean sets and 640 split sets, all own). No kill
removes a named loop. `mfkrh` is the only re-home, and the next touch
after it is always `clear_null_face_pair`.

**The mechanism:**
- one helper, `drop_null_face_records_naming`, runs in six mutation
  phases;
- the door refuses `NullPairForeignLoop`;
- the census's last Filed relation, `StaleNullFaceLoop`, is now Read, so
  `Filed` is gone.

**Filed:** HONE's section promotion clears a record `mfkrh` has already
dropped (P4).

**The single full review** is dispatched on the rebase target, frozen
`ccb0886a04`. It is to probe:
- the re-home measurement, including whether anything reads the record
  between the move and the clear;
- drop-exactly-when;
- door over-refusal;
- the two mutants claimed equivalent;
- whether the paragraph added to F9's ratified module docs changes
  what F9 decides.

## PR 3621 delivered; single full review dispatched (2026-10-01)

The corruption-ending lane delivered PR 3621 (`331526d8f2`), and CI run
36817013405 went green.

**The row's prescription was wrong.** No file hands the Euler operators
a torn body:
- the kernel crates are serde-free;
- editor-core persists two enums and replays edits;
- topo's raw builders are crate-private;
- step-import builds through public doors.

So the class ends in `KERNEL_DEFECT_ENDING`. `KillLeavesDangling` and
`NotOwned` move to it, and the row carries a Correction.

**Three variants mix a caller's stale key with a torn body:**
`StaleKey` (~170 sites), `StaleGeometry` and `NotSameEdge`. They carry
a conditional "pass keys this body holds; if the call did, the body is
torn" ending. The split is filed as a design row.

**Also in the PR:**
- `require_vertex_unnamed`'s Empty-loop raise now goes through
  `KillLeavesDangling`.
- `MergeRebasesCarriers` gains its own lever.
- 11 editor-core `FILED_NO_RECOURSE` admissions are removed.

**The single full review** is dispatched on the walk target, frozen
`331526d8f2`. It is to probe:
- the no-file claim, across every crate and feature;
- the conditional ending at both kinds of raise site;
- the editor-core chains;
- the second lever.

## PR 3621 reviewed: NOT-MERGEABLE-AS-IS; fix pass dispatched (2026-10-01)

The single full review ran on the frozen head `331526d8f2`.

**What held:**
- the kernel-defect ending, since no public path reaches a torn body
  from a file;
- every mutant, M1–M8;
- the `require_vertex_unnamed` routing.

**MAJOR-1.** In the three mixed variants (`StaleKey`, `StaleGeometry`,
`NotSameEdge`), the conditional ending "pass keys this body holds…"
is false in all 11 feature-tree chains, where the caller is a kernel
driver. `Shell/Partition` contradicts itself. Removing their
`FILED_NO_RECOURSE` admissions turned tracked debt into an untracked
false recourse.

**Ruled:**
- **MAJOR-1:** revert those three arms to their pre-PR endings and
  restore the 11 admissions. No single text is true until the split
  lands.
- **MINOR-1:** make `MergeRebasesCarriers`' second lever true; it is
  false with a null edge in the far fan.
- **MINOR-2:** amend the split row with the driver case.
- **MINOR-3:** complete the STEP door list.
- **MINOR-4:** complete the receipt (four misses, plus main's
  `VolumeCorrupt`).
- **MINOR-5:** check the shape-guard counts once the admissions are
  back.
- **NOTE-2 and NOTE-3:** file both.

The fix pass is out on the walk target. It merges after CI and an
orchestrator read.

## PR 3618 reviewed: APPROVE-WITH-FIXES; fix pass dispatched (2026-10-01)

The single full review ran on the frozen head `ccb0886a04`: 0 MAJOR,
3 MINOR, 4 NOTE.

**Everything executed held:**
- **Re-homes:** 1,477 named-ring re-homes, each followed by a clear,
  with no reads between.
- **Drops:** records survive and drop exactly when they should.
- **The door:** no over-refusal; typed and atomic.
- **Red-first:** all six witnesses.
- **The census:** still reds on a new relation without a reader.

**Ruled:**
- **M1, fix:** four mutants survive the PR's rows. No fixture has a
  marked face with an unnamed ring, and the sweep skips same-face moves.
  Adopt the reviewer's two probes, and widen the sweep.
- **M2, fix:** the public op docs don't say they drop records.
- **M3, fix:** `kef_off` and `kvfs_off` are equivalent too.
- **N2, take it:** the setter's stated reason for no tier-1 ownership
  check has lapsed, since every re-home now drops the record. The
  refined ruling's "no tier-1 check" was premised on that reason, so
  the fix pass tries the check in pass 13. It keeps it if every suite
  stays green; otherwise it reverts and corrects the reason.
- **Style:** wording fixes. Q5's stale finish docs are on CLEAVE/HONE
  ground, so they go as evidence on the filed HONE row.

**Provenance correction (N1).** F9's ratified M3-PLAN text says only
"typed attributes… explicit key pairs". The "kill-op hygiene" sentence
came in M3 PR 1's implementation (`595e7fc74b`). The ruling read it as
ratified, but it was never ratified. The mechanism stands either way:
it is consistent with F9's ratified content, and the doc paragraph
needs no Ev wait.

The fix pass is out on the rebase target. It merges after CI and an
orchestrator read.

## Filed on TOPO by PCERT: kev_describing red under --all-features (2026-10-01)

PCERT's orchestrator filed `kev-describing-row-fails-under-all-features`
(P3, M; `125463a1ce`, on main). Two independent lanes saw `kev`'s
tier-1 postcondition fail with `DanglingGeometry { Vertex → Point }`
under `--all-features`: `euler_kill::tests::kev_describing_asks_the_survivors_point…`,
and on one head also `review_d18::kill_anchors_on_a_few_torn_bodies`.

No CI row runs topo with `--all-features`, so the gate cannot see it.
If a feature changes what `kev` leaves behind, a user can build that
configuration, which would make it a real defect.

**Queued first** for the next free target, after PR 3618 and PR 3621
leave `euler*.rs`. The first fact to establish is which feature flips
it. The unit also asks whether a CI row should run topo with
`--all-features`. That is GUARD's call, so it would be filed there,
not built here.

## PR 3621 fix pass read; rows closed; kev --all-features dispatched (2026-10-01)

**PR 3621's fix pass** landed `1117fad6e9`, and CI run 36824173629
went green. My read:
- the editor-core admissions file is byte-identical to main's, so all
  11 admissions are back;
- `TORN_IF_THE_CALL_WAS_RIGHT` is gone;
- `StaleKey`, `StaleGeometry` and `NotSameEdge` read as they did before
  the PR;
- `MergeRebasesCarriers`' lever now reads "kill the edge's other end
  where it meets no other edge", pinned at both poses, with M9/M10 red.

Filed:
- HONE's classify stale-key edge (P4);
- TOPO's `require_kill_anchors` Empty-arm collision (P4).

Both rows are closed on the branch (`09e3bf38de`). The PR merges on
green.

**Disk.** It fell to 3.8 GB. I cleared finished review scratch and the
idle walk target (`rm -rf`, no lane was using it, and no deletion
there was ever denied). It is at 8.0 GB now.

**`kev-describing-row-fails-under-all-features`** is dispatched on the
fresh walk target, branch `topo/kev-all-features`. The brief is
`kevfeat-impl-brief.md`. The lane bisects the feature set, decides from
evidence between a real defect and a row asserting what a feature
legitimately changes, files the CI gap on GUARD, and sweeps the whole
`--all-features` suite diff.

## PR 3621 merged (2026-10-01)

PR 3621 merged at `e8e7693416` after CI run 36825901551 went green on
`09e3bf38de`, where both of its rows are closed. The Euler operators'
corruption refusals end in `KERNEL_DEFECT_ENDING`. `StaleKey`,
`StaleGeometry` and `NotSameEdge` keep their fact-only text until the
filed split lands. `MergeRebasesCarriers` carries a true geometric
lever.

## PR 3618 fix pass read; main merged; row closed (2026-10-01)

The fix pass landed `15960fbf01`, and CI run 36827889714 went green.
- **M1:** the four survive-direction mutants now red, through a
  two-ring fixture, the review's two probes as rows, and a sweep that
  moves every ring, same face included.
- **M2:** every op doc carries one wording: "a null-face record lives
  only while its face holds both loops it names".
- **M3:** the disclosure is corrected.
- **N2 is kept.** Pass 13 now reports
  `StaleNullFaceOwnership { face, named_loop }`, wired through
  editor-core and pncad-py (tag `stale_null_face_ownership`).
  `removal_census` has 20 relations. Every `ci` profile stayed green.
  The "referential-only" text it replaces traces to `6e6c5761a2`, an M3
  implementation commit. The ratified M3-PLAN only requires tier 1 to
  tolerate 2-loop null faces, which the check does.

PR 3621 merged after this branch last took main, and both touch
`euler.rs`'s variant census. So I merged main into the branch myself.
The 24 overlapping tests pass locally (null rows, the census,
`every_euler_op_error`, the corruption-ending row). The row is closed
on the branch (`16748bf70b`), and the PR merges on green.

`mef-and-mfkrh-onto-a-new-chart` takes the rebase target once PR 3618
merges.

## PR 3618 merged; the mef/mfkrh chart row dispatched (2026-10-01)

PR 3618 merged at `a01aa5d45d` after CI run 36830326575 went green on
`16748bf70b` (main merged, row closed). The python suite ran, with the
new `stale_null_face_ownership` tag.

`mef-and-mfkrh-onto-a-new-chart-strand-the-edges-they-move` is
dispatched on the rebase target, branch
`topo/euler-doors-vouch-their-charts`. The brief is
`mefchart-impl-brief.md`. The doors are `mef`, `mef_lone`, `mfkrh`,
`kef`, `kfmrh` and `ring_move`, each in both forms.

**The pattern is ruled.** Each keys-only door refuses what it would
strand or leave unvouched, through PR 3598's one walk. That is PR 2527's
pattern, so it raises no new design question.

**A measurement guard comes first.** If a production caller relies on
such a move and neither reordering nor `set_face_surfaces_describing`
serves it, the lane stops before adding a describing twin. A new public
door is the orchestrator's design question.

## PR 3648 (kev under --all-features) delivered; row closed; merge on CI (2026-10-01)

The lane delivered PR 3648 (`7879fbbd69`), and CI run 36830963302 went
green.

**The feature:** `per-op-postcondition` alone, the per-op tier-1
"scalpel", which also sweeps inside surgery scopes.

**The cause: (b), test-side.** Both tests plant a tear on purpose. The
scalpel then correctly reports the planted tear after the operator's
last write. `kev` writes nothing wrong.

**The fix:** `fixtures::through_the_scalpel`, a test-only helper.
- Without the feature it runs the operator unchanged.
- Under the feature it catches only the named operator's own
  postcondition panic, and re-raises every other panic.
- The kev row asserts the scalpel reports exactly the planted dangling
  reference.
- The kill-anchor and movefac tear rows count a fired check as the
  `Ok` it preceded, then read the operator's complete write.

**My read:** the helper is narrow, and default builds are untouched. No
full review, since it is test-only.

**Local `--all-features` results** (CI cannot see them):
- topo lib 1105/1105 and `all` 772/772;
- sweep with the scalpel, 1777/1777.

**Filed on CIW** (which owns `.github/workflows/`): no CI row runs topo
under the scalpel. Evidence was added to GUARD's feature-gated-tests row.

The row is closed on the branch (`e4eb061aff`). The PR merges on green.

## PR 3513 fix pass 5 delivered; main's two reds handled; verifier dispatched (2026-10-01)

Fix pass 5 landed `3bb44ba365`.
- **MAJOR-1:** the decided tilt admits no class, so declaring is
  contradicted and no "declare" is offered.
- **MAJOR-2:** `Rim` is now a frontier ending, through the new
  `Ending::Frontier`.
- **MAJOR-4:** `VertexOnFace` is withdrawn, and the loop-raised-offer
  class is filed.
- **MINOR-1:** the dihedral arm quotes sinθ·arm in geom-brep (seam,
  certify, validate).
- **MINOR-2:** the withdrawn levers are executed.
- **MINOR-4:** MY1 and MY5 now red, through a site census over 80 rows
  and value checks.
- **The harness** follows the refined rule. It holds 76 topo cases and
  19 sweep cases, includes every fr4 pose, and logs `Containment`
  chains to CONTACT's row.

**CI run 36831311150 failed `test` on two main reds,** neither this
diff's:
- **editor-core's `m10_sym_profile_interval`.** Main carries PCERT's
  re-baseline (PR 3652), so merging main fixes it.
- **sweep `reach_volume_backstop` at 1e-6 and 1e-12.** This only runs
  here because the diff touches sweep. The fix is REACH's PR 3636,
  green and open, so I ported it by merging its branch at
  `cba319f9e8`. It no-ops once PR 3636 lands.

Locally at `cba319f9e8`:
- the backstop passes 9/9 at all three ε;
- `m10` passes;
- topo boolean passes 258/258.

I posted one standing-down comment on PR 3513 naming both checks.

**The verifier** is dispatched on the frozen `cba319f9e8`. It re-runs
fr4's `chain.py` and probes, checks at least 6 new poses, the MY1–MY5
mutants plus one of its own, and the geom-brep dihedral re-baselines at
all three ε. It is not a sixth full review.

## PR 3648 merged main; the movefac-hop row dispatched (2026-10-01)

PR 3648 had gone `dirty` against main, which by then carried PR 3618.
The one conflict was `review_d18.rs`'s fixture imports, where both
sides were kept. Locally, the `review_d18`, null and `kev_describing`
rows pass 56/56 at default features, and 75/75 under
`per-op-postcondition` with movefac included. Pushed at `7cb69a3854`;
the PR merges on green.

`movefac-hops-to-a-mates-face-without-proving-the-face-lists-its-loop`
is dispatched on the walk target, branch
`topo/movefac-hop-proves-ownership`. The brief is
`movehop-impl-brief.md`. The work:
- the converse `NotOwned` proof at the mate hop;
- an answer, from the invariants and the sweep, on whether a hop into
  another label can still be reached;
- red-first on PR 3592's review witness;
- a receipt over the other `parent_loop → face` walks, filed on their
  owners' slates.

## PR 3648 merged (2026-10-01)

PR 3648 merged at `9569d15775` after CI run 36835851234 went green on
`7cb69a3854`. `kev` was never wrong under `--all-features`: the
`per-op-postcondition` scalpel reported tears the tests planted. Tests
that tear bodies now go through `fixtures::through_the_scalpel`. The CI
gap is filed on CIW.

## PR 3513 verifier: NOT VERIFIED on two narrow items; fix pass 6 (scoped) dispatched (2026-10-01)

The verifier ran on `cba319f9e8`, where CI run 36835224854 is green on
the full tier.

**What held:**
- every fr4 finding is closed under the refined rule;
- fr4's 103-pose `chain.py` agrees with the PR body row for row;
- 66 new poses are T1, or T2 through a true story;
- all 8 mutants red, `MYR` included;
- the dihedral re-baselines equal sinθ·arm at all three ε.

**What remains:**
- **NF-1, real.** `at_wedge`'s exact-zero carve-out misses a wedge that
  is nonzero but sits in its zero band. A tangent seam quotes
  "tighten below 1.05e-25 m" where the arm's 7e-10 already passes. It
  reaches certify and validate too.
- **NF-2, not the offer's.** `CoplanarNeighbours`' F2 is the stranded
  fixture's `ClassificationInvariant`, which it reaches at every ε. The
  verifier executed true offers for the same decision on valid bodies.
- **The gate.** The PR is dirty against main (`certify.rs` taxonomy,
  `ops.rs` seam mint).

**Fix pass 6** is scoped to those three: merge main; quote the arm when
the wedge is undecided, with rows at all three ε and a mutant; swap the
harness to valid-body `CoplanarNeighbours` poses and file the stranded
fixture's invariant. On green and clean CI, I read NF-1 and merge, with
no further verifier.

## PR 3669 (movefac hop) delivered; single full review dispatched (2026-10-01)

The lane delivered PR 3669 (`561fca552d`), and CI run 36843368037 went
green.
- **The converse proof:** the mate loop's face must list it
  (`NotOwned`).
- **The question the brief asked:** can a hop still land in another
  label? With the converse alone, yes. A new `LoopEmptied` tear made
  6,625 cross-label hops on the 2000-seed sweep, through an `Empty`
  loop that half-edges still claim.
- **Beyond the brief:** a second proof refuses such a loop at its pop
  (`LoopCycleBroken`). The now-argued-unreachable cross-label hop is
  guarded by a `debug_assert_eq!`. GUARD's `loop-boundary-discards`
  entry for movefac is marked `audited`.
- **Filed:** the shell and boolean face walks with the same unproven
  hop.

The single full review is dispatched on the walk target, frozen
`561fca552d`. It targets:
- the empty-loop proof's decision and its over-refusal on legitimate
  `Empty` rings;
- the unreachability argument, and whether a `debug_assert` is
  admissible under D2 row 4;
- order independence under shuffled face lists;
- the GUARD gate edit.

## PR 3669 reviewed: mergeable after small fixes; fix pass dispatched (2026-10-01)

The single full review ran on the frozen head `561fca552d`. There was
no MAJOR, and every executed claim held:
- 230 valid calls across 10 face orders, including legitimate `Empty`
  rings;
- 1.6M+ fuzzed torn calls over 18 tear kinds, with zero cross-label
  hops and zero order disagreement;
- red-first at the real base;
- M1–M4 reproduced exactly;
- the empty-loop proof is the same decision as `kvfs`/`mekr`'s
  (`LoopCycleBroken`).

The review also corrected the PR body on D2: row 4 is `unreachable!`,
and row 5 is `debug_assert`.

**Ruled:**
- **m1:** the in-call-proven cross-label invariant becomes
  `unreachable!` with its premises named. A release build then no
  longer silently drops the hop.
- **m2:** `ops_two_ring_face` joins the valid row, so the `Many`
  mutant reds inside the module.
- **n1:** a foreign-`loop.face` tear joins the sweep, so M1 reds it.
- **Text:** the comment names its premises; the receipt calls
  `merge_faces` covered; the gate's stale path and its positional prose
  are fixed.

The fix pass is out on the walk target. It merges after CI and an
orchestrator read.

## PR 3673 delivered with its guard fired; review dispatched; the kef/kfmrh fork goes to designers (2026-10-01)

The Euler-doors lane delivered PR 3673 (`74c301c76d`), and CI run
36852480689 went green.
- `mef`, `mef_lone`, `mfkrh` and `ring_move` refuse a move they cannot
  vouch for, through one home (`Body::vouch_move` over PR 3598's walk).
- `RechartDoor` names the door in each refusal.
- `mfkrh`'s one production caller (`shell.rs`'s rim promotion) was
  reordered through `set_face_surfaces_describing`, with output
  `Debug`-identical in 18/18 cases.

**The measurement guard fired for `kef` and `kfmrh`.** About 32,500
production calls across 11 sites strand edges for the length of a
composing door that kills or re-describes them afterwards. The lane
stopped and filed the row.

A single full review is dispatched on the rebase target, frozen
`74c301c76d`.

**The kef/kfmrh fork.** I first checked whether an option keeps the
ratified decisions as they stand (the PR 3156 lesson). PR 2527 ratified
the keys-only/describing pattern. It did not settle how a door whose
composing callers strand transiently should apply it: reordering the
boolean core, blend and names against twins, or a different framing
altogether. So it is a genuine fork.

Two designers are dispatched concurrently with one problem statement
(`design-kef-problem.md`), which carries no candidate solutions. The
blinding byte and the protocol hash are on
`analysis/design-fork/topo-kef-kfmrh-across-keys`. Neither designer
sees the other's report until both are in.

## kef/kfmrh fork: first reports disagree; reconciliation round 1 (2026-10-01)

Both designers delivered. Their first reports are recorded in
`design-kef-round0.md` (A/B only), before reconciliation.

- **A:** no refusal and no twins for the kills. The strand is a
  representation defect, since descriptions store copies of face keys.
  - Final state: derive the keys, so the strand becomes unrepresentable.
  - Interim: the kills ask nothing, and the composing door's outermost
    close debug-asserts the naming half of tier 3 check 2.
- **B:** the kills refuse through `vouch_move` with describing twins;
  the merge door re-describes; transient faces wear "no chart yet".

Both found, independently:
- the public coplanar merge returns stranded descriptions at rest, so I
  filed `merge-coplanar-faces-returns-the-kept-boundary-described-against-the-absorbed-key`
  (P2, M);
- `emit_topo.rs`'s two `kef`s are test code.

Reconciliation round 1 is out: each designer is shown the other's
report and asked what moves it and whether its own argument is
answered.

PR 3673 is unaffected either way. Both keep the refusals on the
chart-choosing doors. A would move `ring_move` with the kills, which
the measurement says is harmless, since `ring_move` had zero production
refusals.

## Container restart #2: lanes recovered (2026-10-01)

A container restart stopped every lane. Recovery:
- **PR 3513, fix pass 6.** Its code (`6d6223b786`) and `## Fix pass 6`
  body were done and pushed, and `e33aa63f4e` was green. The last head,
  `71424a4252`, had no CI run, and main has moved 76 commits since. It
  now conflicts in `dihedral.rs`, geom-brep `lib.rs`, pncad-py
  `tests.rs` and `boolean/join.rs`. A merge-only lane
  (`coinc-merge-brief.md`) is resolving it, and must keep NF-1's
  semantics in `at_wedge`.
- **PR 3669's fix pass.** Items 1–3 were pushed (`unreachable!`, the
  two-ring row, the `loop.face` tear). The PR body, the mutants, CI and
  the text items were not done. Resumed with `movehop-fixb-brief.md`.
- **PR 3673's review.** Its uncommitted probe edits were saved as
  `prerestart-probes.patch` in its scratch. Resumed with
  `mefchart-rb-brief.md`.
- **The designers.** Their reconciliation round 1 replies were lost.
  Each is resumed from its transcript with the same round-1 message, so
  blinding and context are intact.

## Second denied deletion: the rebase target (2026-10-01)

The resumed PR 3673 reviewer tried to delete stale artifacts in
`/home/user/topo-rebase-target`. It targeted files from before today,
over 20 MB, with no process holding them, about 6 GB in all, to fit
downstream rebuilds. The classifier denied it ("Shared Scratch Sweep").
The reviewer stopped, as briefed.

Per the permission-laundering rule, nobody deletes there now. That
makes two targets with denied deletions: loopanchor (earlier) and
rebase. Disk is about 3.8 GB.

The review is re-dispatched topo-only (`mefchart-rc-brief.md`). C1's
downstream half is answered by hosted CI run 36852480689, which ran the
dependent crates green with the refusals in place. **Reported to Ev**:
build-target growth now needs Ev's call on deletions, or more disk.

## kef/kfmrh fork, round 1: a clear split on one question (2026-10-01)

Both designers were shown each other's first report. The results are
recorded A/B-only in `design-kef-round1.md`, alongside round 0.

**Now agreed by both, so no fork:**
1. **The coplanar merge door re-describes what it moves.** This is the
   filed P2 row.
2. **Transient faces wear "no chart yet."** Chord-join slivers, the
   boolean's section faces and the null face take the `mvfs`
   placeholder, refused at rest as `UncertifiableSurface`, instead of a
   borrowed key. Its reach is CLEAVE, HONE, REACH, TANG and ZIP ground,
   plus BAND and CARVE for the blend's band faces.
3. **A debug assertion at the outermost surgery-scope close**, that no
   certified edge names a key neither face wears (D2 row 5). It can only
   land after (1).

**Split, on one question: the final state of `kef`/`kfmrh`.**
- **B:** refuse keys-only through `vouch_move` (with an explicit
  chartless-destination arm, as A pointed out), and add describing twins
  that absorb `_minting`. This keeps the ratified text, and it follows
  Ev's ruling 4 in PR 2527 (`5137001525`, verified): chart-relative
  facts are stated at the site.
- **A:** "C". Descriptions name sides rather than keys, which makes a
  strand unrepresentable. It edits D2's ratified type listing, so it is
  Ev's to decide regardless. In the interim the kills stay unchanged,
  with the assertion as the backstop. A "would not fight" B's step 1
  given (2).

**No crossover**, so a further round would not narrow it. The `[ev]`
PR opens once PR 3673 merges, since it carries the row. It will:
- edit the row to state the question;
- set `needs_ev: true`;
- carry both `For Ev` sections verbatim, labelled A and B;
- include the protocol row's recommendation half.

The agreed part (1) is TOPO's and goes on the next free target. Parts (2)
and (3) wait for the PR's package, because (2) spans other programs'
ground and (3) needs (1) first.

## The merge door re-describes: dispatched (2026-10-01)

I dispatched agreed part (1) of the kef/kfmrh fork,
`merge-coplanar-faces-returns-the-kept-boundary-described-against-the-absorbed-key`
(P2), on the walk target. That target is empty again, with 6.1 GB free.

What the brief asks for:
- **Witness first:** a declared-planar merge on distinct keys that strands a
  description, read as `DescriptionNotAdjacent`.
- **Re-describe in the door:** the door re-describes its kept faces'
  boundaries before it returns. The kept-face half of
  `describe_minted_edges`' worklist moves into the door, so it has one home.
- **Gate:** the door's gate checks tier 3's naming half, exactly.
- **Identity:** the boolean's bodies must be identical by `deep_snapshot`.

The brief also scopes the unit so it holds under either answer to the open
question:
- no `kef_describing`;
- no new refusal;
- no change to the representation.

The lane stops if the clean route needs one of those.

Brief: `mergedesc-impl-brief.md` (hash in `brief-hashes.txt`).

## PR 3669 merged (2026-10-01)

`movefac`'s mate hop now proves the face it hops to lists the loop it
hopped through. The case it guards is `unreachable!`, carrying its
premises (D2 row 4).

- **Merged:** `7410cc68eb` from head `16bee7bbc5`.
- **CI:** run 36861620526 passed, and the PR was clean when merged.
- **Filed on SHELL and HONE:** the receipt's two walk rows.

## PR 3513: main merged twice, one text pass before merge (2026-10-01)

The merge lane merged main into PR 3513 twice: `490e3195d0`, then
`1b897ca943`.
- **CI:** run 36862468347 passed, and the PR is clean.
- **NF-1:** I checked it myself. All 126 lines fix pass 6 added to
  `dihedral.rs` survive at head, and main's `MustCarryDescription` sits
  beside them.

Main's sphere work brought three `BooleanError::coincidence` sites, and
the lane gave each a named decision:
- `bool_connect` raises `Coincidence(Section, Moot)`;
- a new `SphereRoots`, lever-alone with `ByArm`;
- a new `ArcSphereRoots`, lever-alone with `ByRung`.

I accept all three. Lever-alone is always D4-compliant, and no executed
row backs a tolerance offer at these sites yet.

**Held for one pass:** `SpheresMeet`'s doc and `Display` still say the
join has no curved × curved arm. On main it now has a sphere-pair arm,
and the scan is reached only when the spheres meet off every edge. That
is this PR's own defect class, so the text is fixed here rather than
filed. The same lane was resumed to:
- rewrite the text to what holds;
- check that the lever is still true;
- add the three new sites to the per-site table.

## PR 3673 review: no MAJOR, fix pass dispatched (2026-10-01)

The topo-only review at `74c301c76d` found the PR mergeable.
- **C1 downstream:** answered by CI run 36852480689, where the change
  filter picked sweep, editor-core, mesh and step-import.
- **The doors:** each of the three refuses exactly the ruled condition,
  every `Err` leaves the body deep-unchanged, and the `shell.rs`
  reorder's output is identical.

Rulings:
- **Fix here: C3, the chord question.** `mef` asks its minted chord only
  whether it names the new key, and that is weaker than adjacency. The
  reviewer executed `Pair(cyl2, cap)` returning Ok where `set_edge_curve`
  refuses `DescriptionNotAdjacent`. The question is this PR's own, so it
  is fixed here: `mef` asks the chord `set_edge_curve`'s adjacency
  question, in one home, refusing `DescriptionNotAdjacent`. That also
  closes the `Inherit` half, which predates the PR. The receipt looks at
  `mev`.
- **Fix:** C6, five false `// Lifts` reasons, with every lift site
  audited.
- **Fix:** C8, the `kef` row counts a test helper. There are ten
  production sites, and `rest.rs` has four calls.
- **Fix:** Q3/C7, pin each door's lever separately. `ring_move`'s strand
  lever survived a swap mutant.
- **Fix:** C5, `mfkrh_plug` ends in a lever its caller cannot take.
- **Fix:** the never-raised `(false, true)` arm, and its grammar.
- **Fix:** Q4, doc rot in `rechart_edges`.
- **Fix:** Q1, three prose copies of the rule.
- **Not taken:** Q7, `vouch_move`'s parameter count.
- **Not taken:** the always-refuse onto an analytic `New` chart, which is
  by design and documented.

Brief: `mefchart-fix-brief.md`, on the rebase target with its no-delete
rule. The kef/kfmrh `[ev]` PR still waits on this merge, because PR 3673
carries the row.

## PR 3513: the text pass delivered, rows closed (2026-10-01)

`SpheresMeet` now says what holds in all four places: the spheres meet
off every edge, so the join's sphere-pair arm has no chord to run.
- **The lever is kept.** Apart and nested still pass, per sweep
  `offer_rows` `apart_*`/`nested_*`. "Cross an edge" was correctly not
  added: `seam_crossing_pairs_reach_the_join` builds along the polar axis
  but refuses `SectionNotPolar` off it, so it is not a pass in general.
- **The table:** three rows added for the new sites.
- **Main merged a third time** (`2b028c15c2`): `k_stats` keeps main's
  `decide_negative` beside this branch's gate. CI run 36874169931
  passed, and the PR is clean.

I closed the three rows on the branch (`fa330e3b82`). Merge waits for CI
on that commit.

Left as is: `sweep/tests/m5_s13_pips.rs:293`'s doc comment still says the
join has no curved × curved arm. It is main's text, in a test, outside
this PR's fence.

Branch hazard noted: closing the rows with `checkout -B` in a second
worktree moved the branch the lane's worktree had checked out. Nothing
was lost, since the lane's index equals its pushed head. Next time,
close rows in the lane's own worktree, or detached.

## Main red: the bounds census (2026-10-01)

PR 3513's CI on `fa330e3b82` failed one check:
`geom-core::all bounds_census::every_sole_bracket_bound_door_is_in_the_roster`.
- **Main fails it on its own.** BAND's `905e834018` added the sole-`Bounds`
  door `battery.rs::short_arm` without a roster line. No fix existed on
  any open PR or branch.
- **The fix:** I opened PR 3717 with one `Payload` line, the same
  disposition as `classified`. The census passes 3/3.
- **Ported into PR 3513** at `26906c5ae1`, with one standing-down comment
  on the PR. That merge also brings PR 3513 up to current main.
- I am subscribed to PR 3717 and will merge it when it is green.

## PR 3513 and PR 3717 merged (2026-10-01)

- **PR 3717** (the census roster line for `short_arm`): merged as
  `0fbf5d1b9c`, after CI run 36881383483 passed. Main's census red is
  fixed.
- **PR 3513** ("every Boolean escalation names its decision, and only a
  declarable coincidence offers a declaration"): merged as `8b6bcc204f`
  from head `26906c5ae1`, after CI run 36881409782 passed (`gate ok`).
  - It took six fix passes, three merges of main and one text pass.
  - Its three rows were closed on the branch.

**Unblocked by PR 3513:** merge-orientation-rung, plane-offset-rung and
vertex-orbit.

## Dispatched: the plane offset rung carries its decided margin (2026-10-01)

`plane-offset-rung-decided-zero-shares-invalid-with-a-poisoned-margin`
(P2) is dispatched on the loopanchor target, which PR 3513 left free. The
no-delete rule there stands.
- **Witness first:** a NaN-poisoned offset read as `DecidedCoincident`
  or "exactly zero", plus a genuine decided zero as the no-regression
  half.
- **The change:** both readers get the typed arm that PR 3513's
  `LadderRefusal::Coplanar` already carries.
- **Disk:** 3.9 GB free. The lane builds topo only and stops under
  2.5 GB.
- **Next in the queue:** merge-orientation-rung waits for the merge-door
  lane, since both are in `merge_faces.rs`.
- 2026-10-01 — Seam note from PROPS (`props/recourse-grammar`, the last unit of that program): the D4 ¶1 (i) recourse GRAMMAR moved in `geom-core`, so refusal text changed across the tree. `COINCIDENCE_RECOURSE`, `NO_DECLARATION_RECOURSE` and `SPLIT_PLANE_RECOURSE` lost their unvalued `", or lower the tolerance"` tail and are now the LEVERS alone; `DEFINITE_COINCIDENCE_RECOURSE` retired into `COINCIDENCE_RECOURSE` (with the tail gone the two were one string). The valued conditional arm has one home, `geom_core::Indeterminate::ending(levers)`, composed through `MarginDiag::sized_recourse`: a site that holds an escalation gets "Recourse: {levers}, or, if this size is intended, tighten the tolerance below {m/K} m", and loses the offer exactly where the margin gives no value. `Indeterminate`'s own `Display` (and `under`) therefore renders a LABELLED recourse now, with each margin kind's first lever folded inside it, so `test_utils::refusal::recourse_markers` counts 1 where it counted 0. `MarginDiag`'s invalid rendering says "NaN or a refused enclosure", not "poisoned". Assertions written as `contains(COINCIDENCE_RECOURSE)` followed the constants; literal pins of "lower the tolerance" did not and were re-baselined. (PROPS implementer)
- 2026-10-01 — From CLEAVE: claimed `euler-rebased-run-recertifies-through-the-plain-door` (moved to `work/cleave/`, parent `edge-mint-doors-read-the-nurbs-lane-from-the-policy`). The Euler surface's attachment gate (`Body::certify_edge_spec`), the fan `mev`'s re-basing gate and `set_face_surfaces_describing` now read the plane × NURBS lane off `AtRestPolicy::nurbs_lane()`, so the Euler doors that mint or re-describe an edge are bounded `AtRestPolicy` (all five scalars implement it), and a scalar holding no lane refuses the class with the new `EulerOpError::NurbsLaneUnsupported { edge, scalar }`. `set_edge_curve_nurbs_lane` is gone. (CLEAVE lane)

## Resumed after the usage stop (2026-10-03)

The weekly usage limit stopped every lane on 2026-10-01 at about
16:30 UTC. Two lanes were cut off mid-work: the merge-door implementer
(PR 3702, pushed at `5aeebf851b`) and the plane-offset implementer
(uncommitted work, no PR). The container survived, and all three
worktrees are intact.

**PR 3673's fix pass** delivered before the stop, and CI run 36882285266
on `8e9c2f69e9` passed.
- **C3 (the chord):** `set_edge_curve`'s adjacency check now has one
  home, `require_description_adjacent`. `mef` asks it of its chord where
  the new face leaves the parent's key, and `DescriptionNotAdjacent.edge`
  becomes `Option`.
- **C3, the `Inherit` half, accepted not closed.** `chord_join.rs`'s
  production section chords take their final description under `Inherit`
  before the glue, and asking there reds 209 sweep tests. This is the
  same transient class as the kef/kfmrh question going to Ev. The case is
  filed as `minting-doors-take-a-callers-description-unasked-where-the-new-face-keeps-the-key`,
  covering `mef` (5,789 production calls), `mekr` (798) and `mev` (1,283,
  all fixtures).
- **The lift audit:** 109 sites, 82 comments corrected, and one dead lift
  removed.
- **The plug:** it is now its own door, `MfkrhPlug`, with an executed
  lever.
- **Also done:** the `kef` count corrected to ten sites, the levers
  pinned per door, the `(false, true)` arm raised by a row, and the doc
  fixes.

**Since then, main conflicts with PR 3673** in `attach.rs`, `euler.rs`,
`refusal_routes.rs` and `m5_pr10_frontier.rs`. The fix lane was resumed
to merge main, close the row in its own worktree, and push.

**The two stopped lanes** were resumed from their transcripts. The
merge-door lane's last commits re-baselined editor-core's
`crossing_slots` and `corner_table` for a "new curve-slot order",
against the brief's identity requirement. It is asked to account for
that.

## PR 3673 merged; the kef/kfmrh question is with Ev (2026-10-03)

- **PR 3673 merged** as `fb9645a6ca` from head `8ca18814c1`, after CI
  run 37133137602 passed. Main's conflicts (in `attach.rs`, `euler.rs`,
  `refusal_routes.rs` and `m5_pr10_frontier.rs`) were resolved keeping
  both sides. A new row on main that mints half a top onto its own key
  is wrapped in the test lift. The row closed on the branch.
- **The kef/kfmrh question is open as PR 3970.**
  - The row states the question, with `design: true` and
    `needs_ev: true`.
  - `docs/DESIGN-FORK-LOG.md` has row 60, the recommendation half.
  - The body carries both `For Ev` sections verbatim, labelled A and B.
  - I am subscribed to the PR for Ev's comments.
- **Disk:** Ev approved clearing idle build targets, and the loopanchor
  target was cleared (9.7 GB free). Clearing the rebase target and the
  finished worktree was then denied by the session's classifier, so they
  are left for Ev.
- **New lanes:** Ev suggested running them as cloud sessions, which have
  their own disk and CPU.

## Two lanes dispatched as cloud sessions (2026-10-03)

At Ev's suggestion, these lanes run in their own cloud sessions, each
with its own disk. They cannot message back, so each PR body carries a
`## Lane report`, which I read on the PR.
- **`vertex-orbit-reads-no-start-vertex`** (P3): session
  `session_01XuSSciBoqb8AXQd3EBveGR`, branch
  `topo/vertex-orbit-proves-its-start`. `orbit_walk` answers `Broken`
  for a member with a foreign start, and pass 6 keeps naming foreign
  members.
- **`require-kill-anchors-empty-arm-refuses-loop-cycle-broken-for-a-collision`**
  (P4): session `session_018DFjyKqfH5g9SnhMvPhMKK`, branch
  `topo/kill-anchors-collision-refuses-its-own-variant`.

## PR 3702 delivered; review dispatched (2026-10-03)

The merge door re-describes its kept faces' boundaries with the boolean's
own describer (`describe_edges`, at `Band::linear(tol)`). It then checks
adjacency exactly, refusing `KeptBoundaryStranded`. The boolean's
worklist keeps only the seam edges.
- **Witness:** a two-face coplanar prism wall on distinct keys gave
  `DescriptionNotAdjacent` on base, through both the declared and the
  undeclared door.
- **Identity:** every boolean body matches once curve keys are erased
  (1235 of 1235 after merging main), and 1095 match exactly. The
  difference is curve-slot order: re-describing takes new slots.
- **Ruling:** editor-core's `crossing_slots` and `corner_table` are
  re-baselined for that slot order. Per CLAUDE.md, a golden that moves
  is re-baselined with what moved stated. The PR states it as deviation 1.
- **CI:** run 37133708478 on `b6d81da606` passed.

The review is on the walk target (`mergedesc-r-brief.md`). It asks
whether `KeptBoundaryStranded` is a kernel-defect check (D2 row 4 or 5)
rather than a typed refusal, and whether a standalone merge's refusal
text names the merge door's own decision.

## PR 3970: Ev's questions; round 2 on C′ (2026-10-03)

- **Ev asked for the choices' implications.** I answered on the PR
  (`5970789113`) under five headings: where the invariant lives, what
  each loses, callers and API, cost and reversibility, and fit with the
  rulings. I also described a middle path.
- **Ev:** "c seems promising", but "C loses the exact-key evidence"
  sounds like a real defect. Can C be modified?
- **I proposed C′** (`5970907403`). Naming is by side. The certificate
  carries a content-identity stamp of the surfaces it was certified on.
  Stale is a typed state that tier 3 refuses at rest. Only a door that
  changes geometry can make a description stale: same content asks
  nothing, and different content refuses keys-only or is re-certified by
  the twin.
- **Round 2:** both designers stress-test C′
  (`design-kef-r2-brief.md`), with the same model mapping as before,
  A = Fable and B = Opus (byte 119). They check:
  - content identity at `Dual`/interval;
  - mid-surgery reads that trust a certificate;
  - whether the stamp is a second copy of adjacency;
  - `revert`'s side flip.

## PR 3970, round 2: both designers correct C′ (2026-10-03)

Both reports are posted verbatim on PR 3970 (`5971015111`). I also wrote
them to `design-kef-A-r2.md` and `design-kef-B-r2.md` in the archive.

**The correction:** my C′ rested on "payload equality, as `same_chart`
compares". `same_chart` and `one_payload` are `Arc::ptr_eq`, and payload
equality cannot be written for a generic scalar. It would also break
Ev's PR 53 bit-identity retirement.

**Both designers agree:**
- pure C has a real wrong-answer path through three mid-surgery readers:
  `mate_surface`, the boolean's smooth lane and the tangency source;
- a stamp must be key identity or shared-`Arc` identity.

**A:** C″. Descriptions hold the `Arc<Surface>` they were certified on,
and freshness is `ptr_eq`. Analytic surfaces become `Arc`-held in the
arena. Stale is a legal transient, refused at rest as `Scaffold` is, so
`kef`/`kfmrh` need no refusal.

**B:** B. A key's surface never changes within a body, so the key is the
sound stamp, and C′ done soundly is B plus a side label. Stale is
refused at the door, per PR 2527.

**Left for Ev:** is a stale description a legal transient state or a
door refusal?

**Off-question, to file:** `bit_identity.rs` says "`Dual`, which no
`Body` instantiates", which is stale.

## PR 3702 review: mergeable, fix pass out (2026-10-03)

The review at `b6d81da606` found no MAJOR.
- **The witness:** reds on base, in its own target directory, and is
  green at head.
- **One home:** `describe_edges` is base's describer verbatim.
- **The band:** equals the boolean's.
- **Atomicity:** every `Err` is deep-unchanged.

Ruled for the fix pass (sent to the implementer):
1. `KeptBoundaryStranded` becomes a `debug_assert` (D2 row 5). The MC3
   mutant leaves all 54 rows green.
2. Pin `of_merge` with a row. The MC4 mutant leaves 2154/2154 green.
3. The merge door's refusal states its own decision and lever, not the
   boolean's "seam" or "A/B" text (D4 ¶1 (i)).
4. Remove the `BooleanError` ⇄ `MergeCoplanarError` cycle and its silent
   `into_inner` re-shape.
5. Run tier 2 before the re-describe.
6. Complete the receipt: nine omitted hits, plus `torusvessel`. Both
   demos merge 0 groups.
7. De-duplicate `boundary_edges`; the editor-core pins are re-baselined
   again.
8. Style.

Accepted as is: refusing or repairing tier-3-invalid input where base
shipped it.

## PR 3970: Ev leans to B; B+ proposed; round 3 (2026-10-03)

Ev found the case that C′ is essentially B compelling, and asked how B
could be amended so that keeping two redundant forms in step is not
done by hand.

I proposed B+ (`5971084256`):
1. **A `Vouched` token.** Every production write of `loop.face`,
   cross-face `parent_loop` and `face.surface` goes through private
   `Body` primitives that require a `Vouched` token, which only
   `vouch_move` or a twin's certification can mint. A gate lists the
   permitted writers.
2. **One derivation.** The five re-key helpers become one function,
   which the twin calls itself.
3. **Earlier checks.** The naming check joins the `per-op-postcondition`
   feature, so fuzzers red on the first operator that strands.

Round 3: both designers test B+ (`design-kef-r3-brief.md`), with the
same A/B mapping. They check:
- token cycles, and whether the token is structural or only advisory;
- whether one derivation works across `Chart` and `Intersection`;
- whether the per-op check holds with legitimately transient strands;
- what wrong-answer paths remain.

## PR 3970, round 3: both designers recommend a corrected B+ (2026-10-03)

Both reports are posted verbatim (`5971199683`), and the archive holds
`design-kef-A-r3.md` and `design-kef-B-r3.md`.

**Agreed corrections to my B+:**
- A token on its own is advisory: the fields are `pub` behind
  `pub(crate)` accessors.
- No write site has a cycle: `vouch_move` already runs in the plan.
- The per-op feature runs only `surgery::tests` and ignores surgery
  scopes.
- The right cut is three restaters into one, which re-certifies, while
  the certificate-carrying maps (`with_remapped_surfaces`,
  `with_chart_v_mirrored`) stay apart.
- A chartless arm belongs inside `vouch_move`.
- The adjacency predicate has three copies (`Named::adjacent_to`,
  `require_description_adjacent` and tier 3's inline check). Fix that
  regardless.

**Split, three choices for Ev:**
1. **Confining the writes:** private fields (B) or an allowlist gate (A).
2. **The naming check:** promote it to tier 1 (B, which edits D1's
   tier-1 list, Ev's M1 text) or keep one predicate plus the scope-close
   assertion (A).
3. **Key swaps:** the twin derives them (A), or the caller passes them in
   (B, per ruling 4).

**Off-question defects to file once Ev rules:**
- the three-home adjacency predicate;
- two readings of a listed spec's keys (`repoint` against literal);
- `loop_rekeyed` and `carried_spec` disagreeing on chart images.

## PR 3974 delivered (plane offset rung); cloud review out (2026-10-03)

`CoincidenceMeasure` has three arms: `Zero` (with its decided margin),
`Undecided` and `Unreadable`. Its `not_zero` is the one place the poison
bit is read.
- `Unreadable` is routed to `Escalated { SelfCheck::CarrierData }` with
  the kernel-defect ending, and it no longer offers a declaration.
- Three readers are fixed: `pair_finding`, the `Display`, and
  `pair_door_verdict` (new on main).
- The curved `data_rungs` shared the same encoding and are fixed too.
- Witness (a) is a NaN plane via the test-support door, red on base.
  Four mutants red.
- Filed: `work/wire/refusal-menu-stamps-decided-coincident-on-an-in-band-coincidence.md`.
- CI run 37136726064 passed.

The cloud reviewer is session `session_01LgCrvCR6F6EXRiRFyL5SXV`. It is
asked whether a NaN carrier datum is a kernel defect or malformed input
with its own lever, and whether the `same_door` test change weakened a
pin.

## PR 3975 reviewed; PR 3972 delivered (2026-10-03)

- **PR 3975 (EmptyAnchorsCollide).** The cloud review says mergeable.
  - The witness is red on base, the re-baseline is sound (mutant C), and
    the docs match the code.
  - **MINOR:** the filed cycle-walk row missed three sites outside
    `euler*.rs`: `movefac.rs:162`, `attach.rs:~570` and
    `merge_faces.rs` `outermost_survivor`. I added them to the row on the
    branch and closed the unit row there (`4cf9aaf5ad`).
  - **Not taken:** the doc-wrap style and the Q1 two-check taste.
  - **NOTE:** the `besides` exclusion is unpinned. It predates this PR.
  - Merge waits on CI on `4cf9aaf5ad`.
- **PR 3972 (vertex-orbit).** `orbit_walk` answers `Broken` at a foreign
  start.
  - Pass 6 walks the old walk, with identical reports over 1,056,000 torn
    bodies.
  - Both plan checks are retired. `mev`'s torn refusal becomes
    `FanOrbitBroken`.
  - `shell::valence` is fixed.
  - Filed: the rho residue (965 of 1,103,470), `null_site` and
    `strut_anchor` on cleave.
  - CI run 37139069412 passed. The cloud reviewer is
    `session_019aQcGAqQrs7aJVZHm9oi7i`.

## PR 3975 merged (2026-10-03)

`EmptyAnchorsCollide` merged as `7c4b912d40`, after CI run 37140779910
passed. Its implementer and reviewer cloud sessions are archived.

## PR 3702 fix pass delivered; row closed (2026-10-03)

All eight rulings were applied.
- `KeptBoundaryStranded` became a `debug_assert`.
- `of_merge` is pinned by a row.
- The door's own refusals are `KeptBoundaryUndecided` and
  `KeptBoundaryUndescribed`, which state the kept face and edge and the
  lever.
- The error cycle is gone: the describer returns a plain payload.
- Tier 2 runs first.
- The receipt is complete, with nothing strands at a return.
- `boundary_edges` is de-duplicated.
- Style fixed.
- **Re-baselined, with slot order moved again:** `corner_table`,
  `kitchen_sink` and `part_select`.
- **Identity on topo and sweep `ci`:** 3519 of 3521 bodies match with
  curve keys erased. The other 2 come from an operand with renamed keys.
  Refusals and empty results are identical.
- **CI:** run 37142062879 on `f0cc34a662` passed.

I closed the row on the branch from the lane's own worktree (`1d469db18e`).
The merge waits on CI on that head.

## PR 3702 merged; merge-orientation-rung dispatched (2026-10-03)

- **PR 3702 merged** as `2096c0dfe6` from head `1d469db18e`, after CI
  run 37143357176 passed. The merge door re-describes its kept faces'
  boundaries, which is agreed part (1) of the kef/kfmrh fork.
- **merge-orientation-rung** (P2) is dispatched as a cloud session on
  branch `topo/merge-orientation-rung-levers-at-the-extent`. The rung
  levers at the edge's extent at both the merge site and F7, the
  tolerance offers are executed, and the witnesses are a circle-split
  coplanar pair at each site.

## Reviews of PR 3974 and PR 3972; fix passes out (2026-10-03)

Both reviews said mergeable with no MAJOR. Both fix passes run as cloud
sessions on the PR branches.

**PR 3974** (fix session `session_01CK4BpdarqF33YwF7FGMinH`):
1. ±∞ is poison too. Today it decides `Distinct`, and `pair_finding`
   silently drops it. The finiteness check goes at the one place the
   measure is built.
2. `Unreadable` ends in `KERNEL_OR_FILE_DEFECT_ENDING`, as
   `PoisonedSurfaceDatum` does, and the lead says "not finite". File
   `SelfCheck::Normals` as the same class.
3. One home for the `Unreadable` route (four copies today). Rows so that
   M6–M9 red.
4. `PairInBand`'s poison text.
5. `same_door` compares arm for arm.
6. **CLEAVE overlap.** `work/cleave/topo-mints-indeterminates-outside-the-funnel.md`
   (P0, design, converged today) specifies `Coincidence::{Decided, InBand}`
   for the same payload, with poison as `InBand`. The PR keeps its type
   and appends `## Landed in PR 3974 (TOPO)` to CLEAVE's row. That section
   states the type and the one divergence (poison is its own arm, because
   a non-finite datum is not a coincidence to declare, per D4 ¶1 (i)),
   for CLEAVE to adopt or reshape at its step 2.

**PR 3972** (fix session `session_01D6gXstDbkxkajseVvrPDKC`): the walk
proves its first member's vertex, but `orbit_projection`, `valence` and
`arcs_along` never check `emanating.start == v`. The fix is one home, a
vertex-keyed orbit read. The unproven walk is made structurally
validator-only.

The finished cloud sessions are archived.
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

## PR 3972 fix pass done; merge-orientation-rung opened as PR 3992 (2026-10-03)

- **PR 3972.** `Body::vertex_orbit_of(v)` proves that `emanating`'s
  start is `v`, then walks. `orbit_projection`, `valence` and
  `arcs_along` read through it.
  - The unproven walk now takes a `ValidatorSeal(())` whose field is
    private to `validate`, so only pass 6 can call it.
  - CI run 37145739183 on `537533a43e` passed.
  - I closed the row on the branch (`29a02ddd24`). The merge waits on CI.
- **PR 3974's fix pass:** its first push (`c5b0164`) is red on `test`.
  The lane is still running and owns the fix.
- **merge-orientation-rung** is open as PR 3992, waiting on CI. I am
  subscribed.

## PR 3972 merged (2026-10-03)

vertex-orbit merged as `fb0b500ac4`, after CI run 37148216835 passed.

## TOPO under the intent-refactor hold (2026-10-03)

The hold notice (Ev, `[ev]` PR #3990) arrived in an earlier main merge,
and Ev pointed it out in chat. Under it, units already started finish,
and no new unit starts on the covered ground.

**Started, so they finish as planned:**
- PR 3974, the plane offset rung: undeclared-coincidence refusals and
  the declared rung.
- PR 3992, merge-orientation-rung: the declared-pair orientation rung.

**Parked**, with `blocked_on: [3990]`, the PR-number form MSOLVE used;
the hold's own row is not on main yet:
- `a-boxed-rotation-refuses-not-rigid-at-every-placer` (placement);
- `boolean-coincidence-route-still-holds-join-and-self-check-decisions`;
- `boolean-declared-doors-still-offer-the-declare-menu`;
- `boolean-in-band-arms-read-ahead-of-the-declaration`;
- `coincidence-tangent-locus-contact-section-escalate-without-their-rung`;
- `curved-pierce-frontier-tells-one-story-for-several-decisions`;
- `declared-pair-verdict-answers-an-unreachable-distinct`;
- `plane-orientation-offers-no-tolerance-at-a-declared-rest-door`;
- `recl-membership-tangent-lump-arm-is-unreachable`.

**Not covered, and still open:** the Euler, attach and description rows
(including PR 3970's kef/kfmrh question, which is about topology, not
intent), the walk rows, `circle-torus-lane-escalates-without-its-rung`
and `valued-offer-raised-at-a-loops-first-in-band-reading-is-not-the-binding-one`
(numeric rungs and offers, not declarations), and
`merge-coplanar-refusals-open-with-a-stage-label` (message text). TOPO
still has startable work, so the program is not blocked.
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

## Hold re-pointed to D10 build (2026-10-03)

Ev ratified D10 on PR #3990, and the hold now waits on
`d10-one-way-to-say-intent-is-unbuilt`. TOPO's nine parked rows are
re-pointed there. PR 3974 and PR 3992 were started before the hold, so
they still finish. Per D10, coincidence is a margined verdict with no
declarations, checked by the `unproven-coincidence` lint. Read it before
any future unit on this ground.

## PR 3974 ready to merge; PR 3992 under review (2026-10-03)

**PR 3974's fix pass is verified.**
- Finiteness is checked where the measure is built, so NaN and ±∞ are
  both `Unreadable` through one route, ending as an operand defect.
- New rows at the tangency screen and the maximal-faces gate.
- `same_door` matches arm for arm.
- `## Landed in PR 3974 (TOPO)` is appended to CLEAVE's mints row.
- Filed: the boolean unreadable norm, and the flush band's poison story.
- CI run 37148469133 passed. I closed the row on the branch
  (`683aac41b0`), and the merge waits on CI.

**PR 3992 delivered.**
- F7 levers at `readback::edge_extent`, a certified lower bound on the
  edge's diameter. `edge_chord_len` and its 1 m default are gone, and a
  failed lookup refuses `Corruption::Edge`.
- The merge door already levered at the pair's reach (CLEAVE
  `07450b513`). It now also glues across a closed shared edge
  (`delete_lone_ring`), which goes beyond the brief.
- The offer is executed (T1). M1–M5 red. CI run 37148625668 passed.
- Cloud reviewer: `session_01XyjeAwAqxdBgCMmtYYkCav`.

## PR 3974 merged with main; PR 3992 review and fix pass (2026-10-03)

- **PR 3974** went dirty against main. The only conflict was CLEAVE's
  mints row: TOPO's `## Landed in PR 3974` and CLEAVE's "Step 1 landed"
  and "Step 2 WIP, held by #3990". Both are kept (`6ee9164cd6`).
  CLEAVE's step-2 WIP (`cleave/mints-coincidence`, its own
  `Coincidence::{Decided, InBand}` with poison as `InBand`) is
  unreviewed and held, so it does not collide in code. The divergence
  stays recorded on the row for CLEAVE. The merge waits on CI.
- **PR 3992's review** found no MAJOR. The MINOR is `merge_group`'s doc
  stranded on `delete_lone_ring`.
  - **NOTEs taken:** the closed-edge path gets the pruning's
    `ring == outline` guard; witness (a) names the killed vertex; and
    `CORNER_LEVER`'s "longer" becomes "spanning".
  - **Not taken:** the closed-edge `CoplanarNeighbours` offer case, the
    `Corruption` spelling, and the `kept_loop` assertion.
  - The review also confirmed `edge_extent` is a lower bound for every
    carrier, with closed NURBS still over-refusing, the safe side.
  - The fix runs as cloud session `session_01KwoWmcpHhVj3Zd5UL2kCxL`.

## PR 3974 merged (2026-10-03)

The plane offset rung merged as `ccb3751050`, after CI run 37155436401
passed on `6ee9164cd6`.

## PR 3992 row closed; two new cloud lanes (2026-10-03)

- **PR 3992's fix pass** is verified:
  - `merge_group`'s doc is back on `merge_group`;
  - the closed-edge path has the pruning's guard;
  - (a) names the killed vertex;
  - the corner lever text is corrected, and the remaining dihedral-arm
    wording is filed separately.

  CI run 37156237867 on `c363770fac` passed. I closed the row on the
  branch (`f37b7b84ea`), and the merge waits on CI.
- **New lanes, neither covered by the hold:**
  - `face-surface-test-door-is-named-for-one-of-the-two-refusals-it-lifts`
    (E): session `session_01D39JeJjawWBHbeTtBYafkm`. It reads the
    current shape first, since PR 3673 made the door a scope, and then
    renames or retires it.
  - `a-fan-split-at-a-vertex-another-vertexs-torn-walk-merges-into`
    (P3): session `session_01XPokQaPSW3ji8RWqQTFni7`. The proof is a
    predecessor check (`mate(prev(m))` lands in the walk), and the
    sweep's 965 must go to 0. The lane stops if rho shapes escape, since
    the whole-arena alternative needs a cost ruling.
- **`cycle-walks-refuse-loop-cycle-broken-for-a-stale-next-link` waits.**
  Its question is the same as the stale-key split's
  (`stale-key-and-not-same-edge-answer-for-a-callers-key-and-a-torn-body`),
  which is a design fork not yet run.

## PR 3992 merged (2026-10-03)

merge-orientation-rung merged as `8a7b2d1f36`, after CI run 37158737738
passed. Both units started before the hold (PR 3974 and PR 3992) are now
landed.

## Stale-key fork dispatched (2026-10-03)

The stale-key split (`stale-key-and-not-same-edge-answer-for-a-callers-key-and-a-torn-body`,
absorbing `cycle-walks-refuse-loop-cycle-broken-for-a-stale-next-link`) is a
design fork, not held by D10. Two designers were dispatched concurrently on one
problem statement (`/home/user/topo-orch/design-stalekey-problem.md`), which
names no candidate. The blinding record is on
`analysis/design-fork/topo-stale-key-provenance`.

## Stale-key fork: [ev] PR 4006 opened (2026-10-03)

The first reports agreed on the core: split refusals by key source at the raise site. They differed on four
points of shape. Three converged within two rounds. Point (3), where "the kernel passed a bad key" is
expressed, crossed three times, so per protocol rule 5 a further designer was dispatched. It proposed
`KernelCalled(EulerOpError)` as the drivers' field type, and both originals accepted it in round 4.
PR 4006 carries one recommendation. The only question for Ev is one D2-addendum sentence, which the code
does not wait on. Fork-log row 63 holds the recommendation half; the designer mapping is on the analysis
branch. Off-question defect still to file: `readback::DanglingRef` raises `Entity` for record links.

## 23:30 check-in (2026-10-03)

Merged main into the orchestration branch; no new notices. The test-door rename is PR 4005. Its lane report:
92-site substitution, all suites green except two editor-core `c4_band` tests that need nextest's
one-process mode and pass there. A cloud reviewer was dispatched (light review, E unit). The fan-split lane
has no PR yet. PRs 3970 and 4006 are with Ev. Next check-in at 00:17 UTC.

## PR 4005 merged (2026-10-04)

The test-door rename merged as `7d2bf68522`. The reviewer's MAJOR finding: main had gained two callers of the
old name (`boolean/reduce.rs`, `boolean/offer_rows.rs`). The lane fixed it by merging main and renaming both.
The MINOR finding (row not closed) I fixed myself at `63eb19f82d`. CI was green on that head. Both sessions
are archived.

Dispatched (2026-10-04 00:14): `kev-describing-a-null-member-leaves-its-face-missing-its-rows` (P3, E;
not covered by the D10 hold) to cloud lane session_015ZfwN2bbh26FjE3ZrtM1mM on branch
`topo/kev-describing-null-member-remints`. The lane chooses, with a witness, between planning the re-mint
over the loop the kill leaves and refusing a listed null member at the gate.

## 00:17 check-in (2026-10-04)

Merged main. The boxed-rotation row conflicted with MSOLVE's re-measure: took main's text and kept the D10
park. The fan-split proof is PR 4007. Its lane report: `Body::orbit_inverts` (O(valence) predecessor check);
minted-key orbit faults in the 1.26M-call torn sweep went 965 → 0, with 2,074 new refusals on torn input
only; 4 mutants red. It filed `vertex-orbit-answers-part-of-a-torn-orbit` (P4). A cloud reviewer was
dispatched and the implementer archived. No Ev reply on 3970 or 4006 yet. Next check-in at 01:10.

## 01:10 check-in (2026-10-04)

- PR 4007 review: fix first, three MINORs. (1) The docs overclaim: the inversion proof holds only while `prev`
  is intact; a paired `next`+`prev` tear strands a member and `Ok`s, though no minted key reaches the row's
  orbit errors. (2) The receipt misses `strut_tip` and `chord_join::null_site` (`unwrap_or_default`). (3) The row
  is not closed. Also a duplicated 14-body fixture list. Ruling: narrow the docs and pin the limit as a row;
  extend the P4 row; fix `null_site` here only if it is one line and reachable; close the row; share the list.
  Fix lane session_01VbCnW5ecPGBKj27aAsxYXh is on the branch.
- PR 4010 (kev_describing null member): the lane chose (a), one shared `null_description_rows` planner
  given the loops the kill leaves. Three rows red on base; m1-m5 red; m6 survives as equivalent off a
  period-wrapping chart (the open re-anchor row). Reviewer session_017JbbzhW9BnQTzjFniNVSRB dispatched.
- Parked `boolean-unreadable-norm-ends-as-a-kernel-defect` on the D10 hold: its fix routes through the
  coincidence refusals (`PoisonedCarrierDatum`, the plane rung).
- No Ev reply on 3970 or 4006.

## PR 4007 merged (2026-10-04)

The fan-split orbit-inversion proof merged as `6306551594`. The fix pass at `00380fd1b4` met every ruled item.
The claims are narrowed to an untorn `prev`, and the paired tear is pinned as
`a_fan_split_past_a_paired_tear_leaves_no_minted_key_in_an_orbit_error`. The P4 row
`vertex-orbit-answers-part-of-a-torn-orbit` now names `strut_tip`, the paired tear and `chord_join::null_site`.
`null_site` is not fixed because the fix changes its signature at 8 call sites, and an instrumented panic was never
reached across topo's suite. The row is closed and the 14-body list is shared (`VALID_BODIES`). CI was green on
the head. The fix lane is archived.

Dispatched (2026-10-04 01:40): `body-has-no-vertex-point-door` (P3) to cloud lane session_01Lnx869X3rvhXNsRUTFzP5H
on branch `topo/body-vertex-points-door`. The door refuses a dangling point key with today's types (torn record,
not the caller's key; PR 4006's split is not pre-built), and moves the demo and sweep-test callers onto it.

## 02:03 check-in (2026-10-04)

PR 4010 review: fix first. MINOR-1: the row is not closed. The code is sound (witness, choice (a), planner,
atomicity, m6 reasoning and the receipt all confirmed). Ruled fixes: close the row; S4 (pcurves.rs gives the kill
ops' posture two answers); S6 (the duplicated null-strut fixture); file NOTE-4 (a re-described certified member
whose ends move leaves its far-face rows stale; pre-existing, unowned) and narrow the body's "wall leaves
complete"; S5 (give the `unreachable!` messages their reason). S1-S3 are noted only. Fix lane
session_01Vmcq6yUAfDSaVfayevjzLJ is on it; the reviewer is archived. Merged main. No Ev reply on 3970 or 4006.

## PR 4010 merged; next unit dispatched (2026-10-04)

The kev_describing null-member re-mint merged as `e9de523cd5`. Its fix pass at `06960aaae0` met every ruled item:
the row is closed; `kev-describing-leaves-a-re-described-certified-members-far-face-rows-stale` is filed; the
null-strut fixture is shared (`test_support_fixtures.rs`); the S4 doc gives one answer; the S5 `unreachable!`
messages state their reason. CI was green. The fix lane is archived.

Dispatched `row-drop-walks-trust-the-loops-next-cycle` (P3, M) to session_01KnxHbJoTyTCWVHGSwLmidJ on
branch `topo/row-drop-walks-prove-their-loop`. It must move the rows-to-drop read into the plan, reuse PR
3511's walk proof, and measure a torn sweep before and after.

## 02:55 check-in (2026-10-04)

Merged main. The vertex-points door is PR 4014: `vertex_points() -> (VertexKey, Result<Point3, DanglingRef>)`
rows; two production silent drops (offset_axial's extent, reduce's vertex-on-vertex fallback) now refuse
typed; about 100 test and demo sites moved; 76 files. Its reviewer is session_01198wYWjdeWvf2PByLvLJS9, asked
especially about the two behaviour changes and step-import's `.ok()`. The implementer is archived. The row-drop
walks lane is running. No Ev reply on 3970 or 4006.

## 03:47 check-in (2026-10-04)

- PR 4014 review: fix first.
  - M1: `offset_axial::is_axial_in` swallows `axial_frame`'s errors into `Ok(false)`, so on a torn body the
    new `Corrupt` flips `is_axial` from `Ok(true)` to `Ok(false)` and `shell` takes the PerChart branch. Probed.
  - Ruled: match only the not-axial arms; fold in `attach.rs push_out_top_and_front` (fence lifted); use
    `corrupt_at` in reduce; give the vertex-to-point read one home with `readback::vertex_point_ref`.
  - Fix lane session_018WgYRGNUYFk4bLdvsfCQkh.
  - N2 is evidence for the stale-key fork (PR 4006): `ReplaceFaceError::Corrupt` and shell's "(kernel bug)"
    are reached from a caller's torn input, so the defect claim is false there.
- PR 4016 (row-drop walks) is up: the torn-sweep "wrote another face's row" count goes 510 → 0; 11 rows,
  10 mutants red, 2 equivalent survivors; files shell, band and hone rows and a topo P4 residue. CI is still
  running in-lane; a reviewer will be dispatched when the lane is idle.
- No Ev reply on 3970 or 4006.

## PR 4014 merged; PR 4016 to review (2026-10-04 04:24)

The vertex_points door merged as `7a7b33e8e0`. The fix at `3e25f297af` met every ruled item: `is_axial_in` matches
`TogetherAxialUnsupported` only, with a red-then-green row; the attach fold-in; `corrupt_at`; and one home,
`Body::point_of`, which `readback::vertex_point_ref` calls. It also filed a sibling
(`...-axial-reads-a-dangling-surface-as-not-axial`). CI was green and the fix lane is archived.

PR 4016 (row-drop walks) is with reviewer session_01XNj6ptyshGWEG3NbtpAE6f, asked about torn `parent_loop`
vs `claims`, the `kef` Err→Ok shift, the setter refusals and the SPENT_GRAFT re-baseline (7 → 1). The
implementer is archived. Dispatched the P4 E cleanup `a-kill-refusal-row-keeps-a-rows-companion-...` to a
cloud lane on `topo/kill-refusal-row-drops-rows-companion`.

## 05:26 check-in (2026-10-04)

- PR 4018 (rows companion, P4 E test cleanup) merged as `d60d3b1082` after my light review: test-only diff,
  premise probe recorded, row closed, CI green. Lane archived.
- PR 4016 review: verdict merge, with MINORs. I ruled C4 a defect to fix first. `kef` on a diverted loop went
  from a typed `Err` (base) to `Ok`; in release the tear spreads (5 new ParentLoopMismatch), and in dev,
  unscoped, the postcondition panics "kernel bug". Cause: `stored_rows` reads Corrupt and `remints` declines.
  Ruled: a Corrupt loop refuses typed in every plan that decides a write from `remints`/`stored_rows`, with a
  red-then-green row; the fuzz guard must be able to go red on base; fix the stale docs (review_d18 x3,
  require_run_of, the face_cycles links); state and pin the paired next+parent_loop tear limit; add file:line to
  the filings. Fix lane session_01C1yXhbRPCsVtVFui3nVKxn. Reviewer archived.
- No Ev reply on 3970 or 4006.

## PR 4006: Ev asked whether a torn body is reachable by input (2026-10-04 06:09)

Answered on the PR: in shipped builds it is a kernel bug, except S14's refused-graft destination, which is caller
misuse. The arenas are pub(crate), there is no Body deserializer, step-import validates tiers 1-3, and the test
tear helpers are cfg(test)/test-features (gated). If S14 is closed by staging, Torn always means a kernel bug and
the D2 sentence drops its aside. Noted the D9 MUST-panic alternative. Awaiting Ev's ruling.

## PR 4016 merged; next unit (2026-10-04 06:20)

The row-drop walks merged as `0bae21e6ad`. The fix at `5cd2dfdf55` met every ruled item. A site mint's plan refuses
a loop that does not walk as its own (`kef_refuses_at_every_half_edge_of_a_diverted_sheet`). The fuzz guard
seeds the sheet with diverting seeds. The paired next+parent_loop tear is stated in `loop_cycle_of`'s doc and
pinned (`a_diversion_paired_with_a_parent_loop_tear_passes_the_proof`), and recorded on the P4 residue row.
The stale docs are fixed, and the shell/band/hone filings cite file:line. CI was green; the fix lane is archived.

Dispatched `a-kill-that-re-anchors-a-loops-first-leaves-its-rows-a-period-off-the-pass` (P3, M) to
session_01S8KTUqDStHBaoKW1H8uxX2 on `topo/re-anchored-loop-rows-match-the-pass`. Its question is whether the
defect is (a) the kill keeping rows, or (b) the pass deriving rows from an arbitrary `first`. It must stop and
report if that turns out to be a real design fork.

## PR 3970: Ev answered choice 1 (2026-10-04 06:41)

Ev: "1. the final state should be B, and i also think it'd be best to go directly there rather than by way of A, but
less sure on the second. for 2 and 3 i am still unsure". Recorded 1 = B (field privacy, compile-time). Round 4
is dispatched to both designers (brief /home/user/topo-orch/design-kef-r4-brief.md): re-weigh 2 and 3 given 1 = B,
and say whether to go direct to B. I acknowledged on the PR and will post the reports, then edit the row in
place.

## PR 4006: Ev ruled panic + close S14 (2026-10-04 06:45)

Ev: "closing s14 and making this panic is the right end state. i'm not sure where the \"same call\" rule came from,
but it's ok to use unreachable even for complex questions … as long as the current best understanding is that
it's only reachable if there's a kernel bug". The "same call" rule is agent-written (`0286c64bac`, 2026-08-20, D18;
carried by `99cc678bfd`). I asked Ev one scope question on the PR: does the panic cover the whole torn-body class
(LoopCycleBroken, OrbitBroken, ... ShellError::Corrupt), which inverts the review_d18 sweeps and the release
corrupt-input job, or only the new record-read misses? On confirm: edit the PR in place (the D2 note in Ev's rule;
the row's final state: record miss → unreachable!, Argument typed, drivers' Argument → unreachable!, no
KernelCalled), fill row 63, merge, then file S14 staging as the first unit, followed by the conversion.

## PR 4006 ruled; recorded in place (2026-10-04 06:55)

Ev confirmed the panic covers the whole torn-body class. Recorded at `0a6a27d97d`: the D2 rows 4/5 note in Ev's rule
(the "same call" clause is retired as agent-written); the torn-body bullet is now row 4; D9 states the graft is
staged; S14 closed with Ev quoted; `graft-stages-into-a-fresh-body-and-commits-on-success` (P1) filed as the
first unit; the stale-key row carries the conversion, blocked on the graft; fork-log row 64 (renumbered) filled.
Merge on green. Then dispatch the graft unit, followed by the conversion split by door family.

## PR 4006 merged; graft staging dispatched (2026-10-04 06:56)

The stale-key ruling merged as `65786fdeed`. Dispatched `graft-stages-into-a-fresh-body-and-commits-on-success`
(P1) to session_01Ljd4egwgJ4GeUHKh3pkt7f on `topo/graft-stages-and-commits`: witness the spent destination,
stage and commit, retire "spent, never resumable", remove any tier-1-property exemption, measure the cost on
step-import. The torn-body conversion follows it, split by door family.

PR 3970 round 4: B's report is in (`design-kef-B-r4.md`): 2 = tier 1 (likely); 3 = caller states (likely,
close; a `Carry` argument is acceptable); 1 = direct (sure), with the scope widened to the curves/surfaces
arenas. Waiting on A.

## PR 3970 round 4 in (2026-10-04 ~07:00)

Both reports are saved (`design-kef-A-r4.md`, `design-kef-B-r4.md`).
- 1: both sure, go direct to privacy. B widens the scope to the curves and surfaces arenas.
- 2: both likely, tier 1. A moved because of 1 = B.
- 3: split. A says the twin derives; B says the caller states it, and accepts a `Carry` named argument.
  - The open point is whether Ev's PR 2527 "no default" covered the describing door's unlisted edges.
  - A found `kev_describing` re-certifies unlisted members today.
- A's off-question finding: "no chart yet" is spelled as a poisoned NURBS net, which tier 3 reads. This is for the
  privacy unit's brief.

Posting the combined verbatim comment via `gh api` was denied by the auto-mode classifier. Per the denial I did
not re-post it by another route; I put the summary to Ev in chat instead.

## 07:22 check-in (2026-10-04): re-anchor rows is a design fork

PR 4021 (the re-anchored rows unit) stopped at the witness as briefed. (b), a first-independent anchor, moves the
class and adds an in-band seam decision, so the answer is (a); how (a) treats the keys-only kills is a fork
(PR 2527 keys-only, the unconditional re-anchor, ~4,000 `kef_minting` calls that every producer re-mints after).
Merged 4021 as `f4a478cb3a` (two ignored witness rows and the row text only, CI green) to keep the witness.
The fork is dispatched: blinding byte 81 (Fable=A, Opus=B) on `analysis/design-fork/topo-kill-re-anchor-rows`,
brief `/home/user/topo-orch/design-reanchor-problem.md` (no candidates; the designers are told not to read 4021's
body or the row).

## Re-anchor rows fork: [ev] PR 4024 opened (2026-10-04)

The first reports split. A kept `first` as the lift origin, dropped the byte contract, and had keys-only kef refuse.
B proposed an image plus an integer joint element, with the lift derived. Round 1: A moved to B's representation and
corrected its kill formula; B kept it, made `first` the accessor origin, and adopted A's anchor analysis as the
fallback. They converged. PR 4024 edits C4's seam sentence (Ev's ratified text) as the question; fork-log row 65
holds the recommendation half. Before either answer lands, one probe should confirm the mixed-merge LoopDiscontinuity.

## 08:25 check-in (2026-10-04)

The graft staging is PR 4022. Its lane reports topo 2542/2542 and sweep 2040/2040; it filed two rows (the assembly
door-sweep cost, and the pcurves refusal leaving the cache partly cleared) and closed S70 as "decided with S14(b)".
The reviewer, session_013YHgGeDQKi9BwPZKkrnBsg, is asked in particular whether closing S70 is legitimate and
whether review_d18's -121 lines drop coverage. The implementer is archived. No Ev reply on 3970 or 4024.

## 09:27 check-in (2026-10-04)

PR 4022 review: fix first, with tracker edits only. The code is sound: both witnesses go red on base, every
graft door is atomic under two-fault probes, staging costs about 1.2-2x and is linear, and the gate is green.
C6: closing S70 is correct (its Gates defer exactly to S14(b)). I applied the tracker edits myself at `d65dcd3065`:
- MINOR-1: the graft's dead-destination `JoinDesync` → `VoidInsertError::Corrupt` conflation is added to the
  stale-key row's argument class.
- NOTE-3: the torn-source `JoinDesync` is added to the conversion list.
- MINOR-2 and NOTE-1: the vacuity row notes that the `SPENT_GRAFT_EXPOSURE` remedy is retired and `mfkrh_plug`'s
  count is unpinned.
- NOTE-2: the perf row is marked design (a D1 sweep-placement question, to go to Ev) and the pre-existing `Recertify`
  O(E^2) is noted.
Merge on green. The reviewer is archived.
- 09:30: probe lane `session_01TQ5SmsWUzFBBnFaP2pXr4c` dispatched. Read-only. It measures tier 3 right after the kill-kept mixed merges (`kef`/`kef_minting`) and wrapping-loop re-anchors (`kev`/`kemr`), the claim both re-anchor designers left unchecked. Its result goes into PR 4024 as evidence.
- 09:47: **PR 4022 merged** at `23be564d1c` (CI green on `d65dcd3065`); unsubscribed. The stale-key row is unblocked (`blocked_on: []`, `status: dispatched`; `design` dropped, since Ev ruled). Torn-body conversion **unit 1 dispatched** (`session_013Lqym7SaJPyuPeoq8fkd3b`): `EulerOpError` with the `KeyFrom` lookup, `Argument(BadArgument)`, the torn variants made `unreachable!`, `reports_tier1_corruption` deleted, the drivers' `From` mapping, and the review_d18 sweeps and corrupt-input job inverted for these doors. Unit 2 (readback `DanglingRef::Geometry`, `PcurveMint::Corrupt`, shell, `ReplaceFaceError`, the boolean's `corrupt_at`, the graft's `JoinDesync` and `VoidInsertError::Corrupt`) follows.

## 10:21 check-in (2026-10-04)

- The first probe (`session_01TQ5SmsWUzFBBnFaP2pXr4c`) finished, but its report was only its final message, which this session has no tool to read. The session summary shows only fragments: "pole-skip margin bug (azimuth-free joint, zero lever)", "old-closure-joint re-anchor risk (432 faces at kef)", and "probe artifact (kemr wrapper)". I archived it and re-dispatched as `session_01J4BMEARWkSt9esBpr9dwhR`. The report is now pushed as `probe-report.md` on `analysis/probe/topo-kill-rows-tier3`, and the re-run must confirm or refute those three fragments. **Lesson:** a cloud lane that does not open a PR must deliver its report through a pushed file.
- Unit 1 (`session_013Lqym7SaJPyuPeoq8fkd3b`) is running; no PR yet.
- Nothing new on PR 3970 or PR 4024. No topo commits incoming on main.

## 11:03: Ev ruled on PR 4024 (re-anchor rows)

Ev, 11:02 on PR 4024: "this sounds good!", which ratifies R: a row is an image plus a joint element, the lift is derived by summing, and C4's seam sentence is edited. Settled in place at `d720e3c47a` (main merged in):
- the row reads `## Ruled` / `## The final state`, with the fallback recorded as not taken;
- `needs_ev` and `design` dropped, cost raised to H (a representation change across pcurves, the kills, revert and four readers);
- fork-log row 65 filled (match y; byte 81, A = Fable, B = Opus);
- the PR body opens with `## Ruled`.

The row stays open as the build row. It will be dispatched after the probe report lands; the link primitive goes in PR 3970's module when that exists, so it is not blocked on it. Merge on green.

Other lanes: unit 1 is still compiling its test lanes (about $55 spent so far; the seven-day rate window shows a warning, so dispatch frugally). The probe re-run has no report yet. Nothing new on PR 3970.
- 11:06: **PR 4024 merged** at `76803eae5a` (CI green on `d720e3c47a`); unsubscribed. C4's seam sentence is now the joint-element form.

## 11:46 check-in (2026-10-04)

- **Probe report in** (`analysis/probe/topo-kill-rows-tier3`); the re-run session is archived.
  - It confirms that mixed `kef` merges are tier-3-loud: 1,633 `kef_minting` and 8 `kef` faces, every one `LoopDiscontinuity`, none clean.
  - 93 of them are the old closure joint left mid-loop by `kef`'s unconditional re-anchor.
  - Evidence added to the re-anchor build row. Filed `the-pass-refuses-a-tier-3-clean-loop-anchored-past-a-pole-slit` (P3, M; snowman cap `LoopNotClosed`) and `pin-branch-meters-the-joint-arm-as-a-length-and-skips-an-in-band-shift` (P4, E; 0 live hits).
  - The `kemr` "artifact" was the first probe's own wrapper.
- The R build waits for PR 4029 (both touch `euler_kill.rs`).
- **Unit 1 opened PR 4029** (about 9k lines, 58 files; every deleted variant's site converted; drivers through `from_driver()`; 11 + 8 editor-core chains closed; no goldens moved). Subscribed. Reviewer `session_01Th9v8RURstDac57y6oVuRv` dispatched; it posts its verdict as a PR comment.
- Nothing new on PR 3970.

## 12:34 check-in (2026-10-04)

- PR 4030 (sync) merged at `75f8f4a557`.
- **PR 4029 review: fix first, no blocking defect.** Full topo suite passes. The release corrupt-input filter selects the renamed test. A throwaway probe of 59 public-door calls with dead keys and bad pairings found no panic; every one came back typed under the right role. All findings adopted:
  1. Two driver wraps bypass `from_driver()` (`boolean/ops.rs:556`, `step-import/adopt.rs:629`).
  2. `ShellError::Partition` still says "(kernel bug)" though real refusals now reach it, and the chain sample exposes a driver-addressed recourse shown to users. Filed as a hone row by the fix lane.
  3. About 12 `work/` rows prescribe deleted variants, and two resolved rows were left open.
  4. The inverted sweeps cannot go red on a typed refusal or a mutation-phase panic. Harden them with a clone compare.
  5. `describe_at_rest` with a dead chart is not an argument miss.
  - Style: two panic helpers into one; the premise text hand-copied in about 9 places; `KeyFrom::miss` diverging inside a `Result`; dead `Result`s.
- Fix lane `session_015ZRAnih51VcqL2q3r1aMjG` dispatched on the PR branch; it reports by PR body and comment. Reviewer and implementer archived (unit 1 cost about $64).
- Nothing new on PR 3970.
- 13:26 check-in: fix lane `session_015ZRAnih51VcqL2q3r1aMjG` is still running (mutation-testing the hardened sweeps: both red). PR 4029 head unchanged. Nothing new on PR 3970. The incoming main commit touching work/topo is an empty merge.
- 13:54: **PR 4029 merged** at `1ef3e52e1a` (CI green on fix head `142ef890`). The fix lane mapped every finding to a commit:
  - a three-pattern driver re-sweep (one more wrapper found: `AdoptionAttempt`);
  - "(kernel bug)" dropped from `Partition`, and the recourse leak filed on hone;
  - 15 rows re-worded and 2 closed;
  - the sweeps judge on a clone and go red under a hoisted-write mutation (shown), and reverted they are green at 45/45; a SIGABRT in `PanicCapture::drop` fixed on the way;
  - `KeySource` makes a link miss uncatchable as a typed `Err`;
  - premise text held in 3 constants; five panic helpers made one.

  The V-notch row now answers `Ok`; it stays open, since the result shape was not checked. Fix lane archived (about $14). **Unit 2 dispatched** (`session_01Joyxfo4vH93BpLf9DyUbqC`): readback `DanglingRef`, `PcurveMint::Corrupt`, `ShellError::Corrupt`, `ReplaceFaceError::Corrupt`, `corrupt_at`, the graft's `JoinDesync` / `VoidInsertError::Corrupt` split, and `TornLoop`'s `Result`. The R build waits for it, because both touch `pcurves.rs` and the rate window shows a warning.
- 14:50 check-in: unit 2 (`session_01Joyxfo4vH93BpLf9DyUbqC`) is still working on `topo/remaining-torn-body-refusals-unreachable` with sub-lanes; no PR yet; about $49 spent. Nothing new on PR 3970. No topo commits incoming.
- 15:52 check-in: unit 2 is still running (merging its sub-lane branches, e.g. `lane-c-boolean-graft`); no PR yet; about $83 spent. Nothing new on PR 3970. No topo commits incoming.
- 16:54: **unit 2 opened PR 4033** (about 8k lines, 175 files; about $83).
  - It deletes `DanglingRef`, `TornLoop`, `PcurveMintError::Corrupt` (with its family), `ShellError::Corrupt`, `ReplaceFaceError::Corrupt`, `SectorFaceError::Corrupt`, `corrupt_at`/`CorruptOperand` and `VoidInsertError::Corrupt`. A dead destination solid becomes typed `StaleSolid`.
  - Legal states get honest variants (`NoCarrier`, `EmptyOuter`, `CarrierLaneUnsupported`, `EmptyGroup`).
  - The pcurve mint becomes derive-then-write, so it is atomic.
  - `vertex_points()` becomes infallible, and step-import's `VertexWithoutPoint` is deleted.
  - Python tags `dangling_geometry`, `corrupt` and `corrupt_operand` are removed.
  - It closes the readback, restfront check-6 and cleave strut-anchor rows. `ContainError::Corrupt` is left typed and filed.
  - Judgement call: a boolean operand failing tier 1 panics.

  Subscribed. Reviewer `session_012e9PDZ66Hjts93xjCzuE2x` dispatched; the checks it was asked to make: operand-gate reachability (persist, py, step), legal states, atomicity, mutation, and whether any removed Python tag is ratified API. Side branches `lane-a-pcurve`, `lane-b-shell-replace` and `lane-c-boolean-graft` remain on origin, left for Ev.

## 17:51 check-in (2026-10-04)

**PR 4033 review: fix first, no blocking defect.**

The reviewer found these sound: operand-gate reachability (arenas `pub(crate)`, `Body` not `Deserialize`, persist replays recipes, step-import gates tiers 1-3); the legal states; the three `else continue` conversions; `RunMissesEnd`; void-door order; mint derive-then-write; 30 argument/record sites; the step-import `VertexWithoutPoint` deletion. None of the removed Python tags appears in ratified text, so nothing waits for Ev.

All findings adopted:
1. The mint-atomicity sweep check is vacuous, because the fixtures carry no rows. Mutation shown green.
2. The cleave strut row is only partly implemented: the `None`-holder arm takes an unproven `next(mate)`.
3. The `ContainError` split is under-stated.
4. Stale text in the py census test and two rows.
5. `axial_frame` reads points outside its scope.
6. The sectors null-edge `unreachable!` rests on unpinned VF/VV exclusivity.
- Style: two byte-identical helpers; two `face_cycles` walks; the new orbit helper bypassed, with fallible and panicking twins; dead `Result`s; uneven conversion (`surface_of`, `merge_faces`, `props`, `chord_join`); panic labels.

Fix lane `session_01N5igLbhzJzkJxH6yHgedcy` dispatched. Reviewer (about $11) and implementer (about $93) archived. The seven-day rate warning has cleared (five-hour window, allowed). Nothing new on PR 3970.
- 18:53 check-in: the PR 4033 fix lane is still working (the style item on panic labels); head unchanged. Nothing new on PR 3970. No topo commits incoming. The R build waits for 4033 (`pcurves.rs`).
- 19:28: **PR 4033 merged** at `0933bc2662` (CI green on fix head `3937ebf9`).
  - Every finding mapped. The mint mutation goes red in both entries. A minted cylinder fixture plus a rows-carried floor were added.
  - The strut arm goes through `orbit_step_at`. VF/VV exclusivity is debug-asserted.
  - Three face-cycle walks made one. Remaining torn reads converted or named on the families row.
  - Main's PR 3987 (`AtRestBody`) was merged in.

  Fix lane archived (about $14). **Stale-key row closed** (both units merged; items 1-6 hold for every named variant). The residue row `torn-body-refusal-families-beyond-the-six-doors` gets P3 and M. **R build dispatched** (`session_01Gh7MVn8yRcX5XCDaEt6YQK`; the re-anchor row is `dispatched`). It includes the pole-slit row, takes the in-band-lever row optionally, is accepted on a probe re-run (every kill-kept face byte-equal and tier-3-clean), and may be staged in 2-3 PRs.
- 19:31: PR 4035 (sync) merged at `79aafa8b66`.
- 20:29 check-in: the R build (`session_01Gh7MVn8yRcX5XCDaEt6YQK`, branch `topo/joint-elements`) has finished the element-carrier flow and is fixing sweep test failures; no PR yet. Nothing new on PR 3970. No topo commits incoming.
- 21:31: **The R build opened PR 4037** (part 1 of 2; about 3k lines, 36 files).
  - Adds a deck-group `JointElement` (`joint.rs`) with `Reset` at zero-lever joints. `pin_branch` becomes `decide_joint`. `Winding::closes` is independent of `first`. Tier 3 re-decides elements.
  - One `loop_lift` accessor; 7 readers moved.
  - `link_half_edges(a, b, element)`; kills sum elements; `revert` inverts elements and moves no anchor.
  - **Probe re-run: every kill-kept complete periodic face in sweep ci is byte-equal and tier-3-clean** (`kef` 21, `kef_minting` 8,102, `kev` 592, `kemr` 73; previously 1,641 mixed). The snowman refusal is gone.

  Subscribed. Reviewer `session_01KiZYQJiYUBLPTVuYdBx6zs` dispatched: deck-group laws, kill sums including the `kev_describing` turn (D9), tier-3 acceptance looseness, `first`-independence, the `revert` involution, readers missed, staging honesty. The implementer is already on part 2 and its status says "checking CI before merge"; it may self-merge before review. If so, the review is fixed forward.
- 21:37: PR 4037 `test` job red on `b076ce4b` (nextest exit 100; logs unreachable from here, annotations do not name the test). Left to the implementer, which is live and watching its CI. The reviewer also runs the suite.
- 22:00: PR 4037 got a new head `843fcb69` (the implementer fixed the `test` job); `demos` is now red there, and the implementer is polling CI on both its PRs. Part 2 is **PR 4039** (`topo/joint-site-mint`, base main): the site-mint shrink and row closures. Subscribed; to be reviewed after part 1's verdict.

## 22:23 check-in (2026-10-04)

**PR 4037 review: fix first, three BLOCKING findings.**
1. CI is red, and two moved goldens are unexplained (the thread-count digest: `sym_arc_loft` and `sym_thin_strip` decision counts; the demos chaintol fraction).
2. Tier 3's "same kind and fits" arm accepts a wrong pole element: a planted `Reset(σ)` on a lune validates clean and the lift draws outside the chart region. The arm is otherwise dead, so it becomes strict equality.
3. About 20 "rows are the pass's" helpers stopped comparing the branch, since the element is not in their output.

Minor findings: no kev/kemr sum witness; `Deck::apply` and `shift_polar_branch` fail quietly on `General`; `lift_decks` reset inconsistency; the reset invariant is unpinned; the closure escalation is reported as `NotClosed`; `turn_element` swallows escalation; DESIGN.md D1's revert bullet is stale (the re-wording lands with R); staging gaps, including keys-only `kev` General unsplice leaving a face half-minted.

It confirmed: the acceptance table reproduces (`kef`/`kef_minting` exact, the snowman clean); the witnesses are green; the removed `RevertLink` variants have no readers; arithmetic is deterministic.

The implementer (`session_01Gh7MVn8yRcX5XCDaEt6YQK`, about $43) was **interrupted and archived** mid-chaintol fix. It could not receive the review, and a second lane on the same branch would collide; it might also have self-merged with the blockers open. Reviewer archived (about $7). **Fix lane `session_01M66dcYc3UYLm1j7WJ4WNsJ` takes over both PRs**: all findings on 4037, then carry 4039 (merge 4037 in, the same test strictness, zero complete-to-incomplete transitions). It merges nothing; the orchestrator merges. Nothing new on PR 3970.
- 23:27 check-in: the R fix lane (`session_01M66dcYc3UYLm1j7WJ4WNsJ`) reports items 2 and 5-9 green, items 3 and 4 witnesses done, and is now re-baselining goldens. Nothing pushed yet: 4037 is still `843fcb69`, 4039 still `d71cb6b1`. Nothing new on PR 3970. No topo commits incoming.

## 00:33 check-in (2026-10-05)

- **P0 on the slate** (filed by JOIN from PR 4031's fix pass): `rc-wide-battery-panics-at-the-orbit-step-unreachable`.
  - A public boolean aborts in 8 of 84 shards of the nightly `rc_wide_battery`, at `insert.rs` `orbit_step_at`'s `unreachable!`. Main `45dc18f9` (before 4029 and 4033) answered every pose.
  - The site is the `None`-holder strut arm that PR 4033's review finding 2 asked for. Its tier-1 premise does not hold mid-insertion.
  - **Our regression.** It was missed because the battery is `#[ignore]`d and nightly-only; no lane ran it.
  - P0 lane `session_01Md9o53Bne536g8T24SKSq2` dispatched: repro, root-cause (insertion bug vs legitimate mid-op state), all 84 shards clean with the base's line set, and an audit of the other mid-op premise sites.
  - **Lesson:** a brief that converts boolean sites must run the `join_rc` batteries.
- Also filed on the slate: `torn-body-rows-are-red-under-per-op-postcondition` (4 rows red under `--features per-op-postcondition`), set to P3 and E; it waits.
- R fix lane: 4037 head moved to `e57bfa67` (not yet green); 4039 is unchanged and dirty. Nothing new on PR 3970.
- 01:20 check-in.
  - **P0 PR 4043 opened.** Reading (a): a real insertion defect (a fan `mev_null` moves the strut's corner before the strut reads its stale sector table), already parked on JOIN's four-germ row. It now refuses `ClassificationInvariant` before any read. All 84 shards are clean: 40,320 lines, with exactly 56 refusals changed from `JoinDesync` to the new one and no body lost. A repro row is added. Subscribed. Quick reviewer `session_01NGRK6qh17Rp2APL4DWHZub` dispatched.
  - **R:** the fix lane posted its review fixes on 4037 (`41d6248d`); CI is running. 4039 is now `a580e4d8`.
  - **Cross-program:** PCERT's open PR 3945 (approved, dirty since 10-03) implements C4's joint deck element as "identity at every joint". R stores non-identity elements under the later C4 (PR 4024). Filed `work/pcert/pcert-3945-and-topo-joint-elements-implement-c4s-joints-two-ways` (P1) for the PCERT orchestrator; whichever lands second reconciles. R proceeds.
  - Nothing new on PR 3970.
- 01:40: PR 4045 (sync) merged at `2e28e78c5c`.
  - **PR 4043 review: merge** (diagnosis sure, placement sure, atomic). It found one small doc fix: `orbit_step_at`'s `unreachable!` still cited `WALKS_CLOSE`, the premise the PR refuted.
  - I merged main into `claude/rcw-orbit-step` (the row conflict: kept `closed`) and re-worded the message and doc to name the real premise (the `mint_directed` corner check, the strut-first `keyed` sort). Pushed `9d2e4b1d06`; `cargo check -p topo` and fmt are clean. Merge on green.
  - Reviewer (about $1.6) and P0 implementer (about $3.2) archived.
  - Style notes left for the parked four-germ row's owner: three spellings of one refusal, and the `reconcile_shared` caveat.
- 01:55: **P0 PR 4043 merged** at `d01d8ae1fe` (CI green on `9d2e4b1d06`); unsubscribed. A public boolean no longer aborts in `rc_wide_battery`: 84/84 shards complete, 40,320 lines, with 56 downstream `JoinDesync` refusals now answered at the stale-corner step. The row is closed with the PR.
- 01:57: **PR 4037 merged** at `201239b0e4`. The code head `e57bfa67` was green on its `pull_request` and dispatch runs; the head commit `41d6248d` is the render bot's `[skip ci]` re-baselines; the test merge with main (after 4043) was clean.
  - The fix lane mapped all 13 findings: tier 3 strict with the pole-twin row; helpers compare elements (about 15 dumps swept); kev/kemr sum witnesses; `Deck::apply` returns `Option` with `LiftGap`; reset canonicalised; closure miss at index 0; `KillTurnEscalated`; keys-only kev refuses where it would write `None`; DESIGN D1 bullet re-worded.
  - Four mutations each go red.
  - Acceptance: every kill-kept face byte-equal and clean (`kef` 21, `kef_minting` 8,102, `kev` 140, `kemr` 73). There are 400 complete-to-incomplete transitions on both base and head, all whole-face `Clear`s, so pre-existing.
  - Fix lane archived (about $28). Unsubscribed.
  - **PR 4039** (R part 2, `a580e4d8`, brought up on top of 4037) is subscribed; reviewer `session_01Nwzvm72ye7rapYpyEhZypv` dispatched.
- 02:09 check-in: the PR 4039 review is pending. The topo rows incoming on main come from the merged 4037 and 4043: the band-straddle residual row filed by R part 1, kev-describing evidence, and the P0 row closed. Nothing new on PR 3970.

## 03:01 check-in (2026-10-05)

**PR 4039 review: fix first, no blocker.**
- Against main it is only the part-2 delta: `pcurves.rs` +208/-51 plus 5 rows. topo 2293/2293, sweep ci 2066/2066.
- Mutations M1 and M4 (skip joint writes) turn 34 and 21 rows red.
- `kef_minting` faces are `moved`, so part 2 cannot change the 400 transitions; they are pre-existing.
- Findings, all adopted:
  1. Stale docs: "one certification home", `walk_cycle`'s callers, and `site_rows`' re-walk text.
  2. A false "hull as the pass's" claim.
  3. The `prev == p` guard cannot go red (M3).
  4. The O(N^2) residue row should stay P3.
  5. The re-walk's incidental repair of stale `kev_describing` far-face rows is lost.
  - Style: the site mint re-spells `certify_walked` and `walk_cycle` (Q1); double bindings; three write paths.

Fix lane `session_01ALs4DTX7Jdx2dfCtP7z83K` dispatched: merge main, reuse the one certification home, a `kev_describing` M3 witness, residue P3. Reviewer archived (about $3.3). Nothing new on PR 3970.
- 03:52: **PR 4039 merged** at `4b1fe513c5`; **R complete.**
  - Fixes: `site_rows` reuses `walk_cycle` and `certify_walked` (one certification home again); the window hulls the kept loops' stored rows (matches the pass; no extra cost); a direct `kept_joint_tests` witness, red under M3; residue row P3; the far-face-staleness line added.
  - The witness does not use `kev_describing`: the lane argued no coherent `kev_describing` can reach the guard with a stale `Some`, which instrumentation confirms (only torn-body rows fire).
  - The params `debug_assert` was left out as unsound (a reachable stale state).
  - Acceptance: every kill-kept face byte-equal and clean (`kef_minting` 8,355). 404 pre-existing transitions, filed as `kef-minting-clears-a-complete-face-whose-merged-loop-it-cannot-chart`.
  - Fix lane archived (about $5.8). Unsubscribed.
- Dispatched two lanes (both rows now `dispatched`):
  - `session_01DbT7iaUmiEzfBXActEdZSR`: `torn-body-rows-are-red-under-per-op-postcondition` (E).
  - `session_016cnJLHrxZC86vFUEVjxVGE`: `torn-body-refusal-families-beyond-the-six-doors` (M). Its brief carries the P0 lesson: say at-rest vs mid-op at every site, and run every `#[ignore]`d boolean/split battery with zero panics and an unchanged line set.
- 04:50: **PR 4047 merged** at `d3beaa6f67`, reviewed by the orchestrator (an E unit with a small, `cfg(test)`-only diff). It adds a `begin_surgery_on_a_torn_body` scope that the `per-op-postcondition` scalpel leaves unswept.
  - The 4 red rows are fixed, and the 3 sweeps that tolerated the scalpel through `through_the_scalpel` and `SWEEP` now read the real answer; those hacks are deleted.
  - topo `--all-features` 2310 green; sweep with the feature 2113 green. A mutation reds the scope row.
  - Closed the row and its duplicate. Lane archived (about $2.7).
- The families lane (`session_016cnJLHrxZC86vFUEVjxVGE`) is still running (88 `rest.rs` sites audited). Disk 28G free.

## 05:47 check-in (2026-10-05)

- The families lane opened **PR 4048** (+651/-487, 27 files).
  - `ContainError::Corrupt` is deleted and split into honest arms. `sectors`, `rest`, the split gate and `chord_join` are converted.
  - Batteries: `rc_wide` x84, `rw`, `rw_coplanar` and `pierce_runs` all have the same line sets and 0 panics.
  - Filed 2 rows; closed `work/issues/corrupt-operand-means-two-things-…` (P0 issue); the families row stays open with a listed residue.
  - Subscribed. Reviewer `session_01V9YuE6tUq1XgyBKtdtGbQX` dispatched, to re-check at-rest vs mid-op premises and re-run the batteries.
- **Closed `mint-pcurves-refusal-leaves-the-cache-partly-cleared` (P2) on reading.** PR 4033's derive-then-write already fixed both entries, pinned by `pcurve_door_refusals::a_null_edges_half_…_leaves_the_body_as_found` and the review_d18 clone-unchanged mint check.
- **Dispatched** `a-kill-that-releases-a-loop-from-its-last-null-edge-leaves-its-gaps` (P3, M) to `session_01E5dJcd5P2Wvx2mz83fCp6q`. The direction is PR 2527's ruling (the kills stay keys-only; the band twins mint the released loop's gaps; a `kemr` twin if needed; producers switch). It re-measures first after R.
- My merge of main conflicted on the per-op row (main closed it); resolved with main's version. Nothing new on PR 3970.
- 06:47 check-in.
  - PR 4049 (sync) merged at `55a173b633`.
  - **PR 4048 review: fix first, one BLOCKING.** `sectors.rs` `faces_at` panics on a stale root vertex under the at-rest premise, while rest-lane callers (`mirror_edges`, `fragment_holding`) pass keys carried across `undo_struts`' kills: PR 4043's shape, unproven at the site, though not reachable today.
  - MINOR findings:
    - `wall_crossing` and `place_witness` swallow a driver `StaleFace` (one rule, applied per site);
    - the caller-key leg is untested (mutation stays green);
    - the battery scope statement.
  - The reviewer re-ran `rc_wide` x84 plus 57 sweep `#[ignore]`d batteries: identical output.
  - Fix lane `session_01DdLA3weCnKkq4Toaap1nGK` dispatched. Reviewer (about $3.7) and implementer (about $18) archived.
  - Null-release lane: no PR yet. Nothing new on PR 3970.
- 07:49 check-in.
  - PR 4048: green on `56d33e9c`, but no "fixes pushed" comment yet from fix lane `session_01DdLA3weCnKkq4Toaap1nGK`; waiting.
  - **The null-release lane opened PR 4052** (+684/-125, 12 files):
    - adds `kemr_minting`;
    - the twins mint released gaps; keys-only `kev`/`kef`/`kemr` refuse `KeysOnly` where they would release a gap (a behaviour change);
    - `cut_core` and `undo_struts` switch to the twins.
  - Re-measured after R: **147** releasing kills in sweep ci (the row said 1), all `cut_core`'s `kemr`; 0 after. Of the 147 faces, 60 end cleared and none half-minted.
  - 129 battery jobs: identical line sets, no panics.
  - Subscribed. Reviewer `session_014XpkGYNhbNkvxzXDtVf6Ca` dispatched; it checks the new refusal's reach across every keys-only kill caller in every crate.
  - Nothing new on PR 3970.

## 08:41 check-in (2026-10-05)

- **PR 4048 merged** at `3d7b5a02ff`.
  - Fixes: `faces_at` answers `None` on an unresolved root and every caller refuses typed; `chord_join` `u1` resolved; every driver-held `StaleFace` goes through `driver_face_stale` (the sweep found two more sites, `rim_wedge` and `chart_region`); caller-key rows; batteries re-run.
  - Fix lane archived (about $6).
- **PR 4052 review: fix first, one BLOCKING.** There is no negative witness that a keys-only kill still returns `Ok` on a minted face: two mutations of `releases_a_gap` stay green (topo's null kills are never on minted faces).
  - Reach of the new refusal: none found across crates.
  - MINOR: the gap rule is spelled twice; `bridged` is all-or-nothing; a seqgen axis is unfiled.
  - Fix lane `session_01DFjLErgYNhtmpF9ftXPRTP` dispatched. Reviewer and implementer archived.
- **Dispatched** `movefac-roundtrip-re-make-is-unbuilt` (P3, M; seqgen; no overlap) to a new lane.
- Nothing new on PR 3970.

## 09:24 (2026-10-05)

- **PR 4052 merged** at `e9e060568c` (head `7fa84c61`).
  - The review fixes answer every item:
    - three negative witnesses on `ruled_wall`, red under both `releases_a_gap` mutations (the held guard is load-bearing for `kemr`'s two loops);
    - one gap predicate, `misses_a_row`;
    - `bridged` decided per side, because each kill hands the elements it will write (`made`), and an over-refusal was shown on the old head;
    - a `seqgen` `Door` axis for `Kemr` (selection pin re-baselined `10_871_328_829_263_095_025` → `12_351_788_739_244_568_152`);
    - `rest.rs`' keys-only kills proven null-free.
  - Unsubscribed. Fix lane archived (about $4.9).
- **The movefac lane opened PR 4053** (+219/-54, 6 files). `seqgen` now round-trips `Movefac` through c−1 `kfmrh` + `mfkrh_plug`, and filed `kef-and-kfmrh-fuse-roundtrip-skips-are-admitted-per-kind`. Subscribed. Reviewer `session_013yTykYbuMbnKamxhVLMVQZ` dispatched (FULL).
- **Dispatched**:
  - `contain-refusals-on-a-sound-face-reach-the-boolean-as-a-classification-invariant` (P2, E) → `session_01W3RVW5HP5pG8ENEC2j7KRD`;
  - `torn-records-read-as-absent-in-the-rest-lane-and-the-split-gate` (P3, M) → `session_01CVeJsYfHLqcJExQ3xSHWZP`.
  - Their files are disjoint. Both briefs carry the at-rest/mid-op rule and the full battery requirement.
- `torn-body-refusal-families-beyond-the-six-doors` goes back to `open`: no lane holds its residue since PR 4048 merged.
- Nothing new on PR 3970.

## 10:30 check-in (2026-10-05)

- PR 4054 (sync) merged at `589daf99`.
- **PR 4053 review: fix first.** The re-make is sound: the labelling matches, the shell order holds, and no input the reviewer built broke it. But the PR's one new skip condition is untested: mutations M4 (drop the ring-free filter) and M6 (never admit the skip) stay green.
  - NITs: the `None` doc overstates; two policies in `may_skip_roundtrip_at` (Kev answers, Movefac panics); the `sense = true` assumption is unstated; "retains" reads as keeps.
  - Style: seqgen now copies `movefac`'s labelling (a fourth consumer for the walks row); a stale fuzz sample.
  - Fix lane `session_01RRXbYXC7cR1PXifta7fcwW` dispatched for all of it except Q7 (door threading: taste, declined). Reviewer (about $2.1) and implementer (about $3.4) archived.
- **The contain lane opened PR 4055** (+254/-69, 11 files). It measured first: none of the routed arms is reachable on a gated operand, and the batteries move 0 lines.
  - `esc` (mid-op) routes `Curved` → `Containment`, and the others → the new `PointInFaceRefused`.
  - The extent scan (at rest) keeps `EmptyLoop` as an invariant, premised on tier 2.
  - `Containment`'s `Display` loses "the solids do not cross", which was already false at two raisers.
  - It conflicted with main on its own row's status line; I merged main in and kept `closed` (`700d0ed3`).
  - Subscribed. Reviewer `session_01N4kLf3CaQuwaYs326CpQWW` dispatched (FULL). It checks the at-rest premise of the extent scan's inputs, and whether a ratified clause states the old `Display` meaning.
- **Dispatched** `boundary-on-the-new-chart-has-two-homes-in-the-attach-doors` (P3, M; `attach.rs`; no overlap) → `session_01LKocsNRnizpgjZhDr8YckW`. `kef`/`kfmrh` are excluded (PR 3970's question). The lane stops and asks on a ratified clause or a real fork.
- Torn-reads lane: no PR yet. Nothing new on PR 3970.

## 10:55 (2026-10-05)

- **PR 4053 merged** at `e63e549b` (head `8d3f2d76`). The review fixes:
  - rows (a), ring on the first face (a different `f2`, Done), and (b), every face ringed (skip admitted, form unchanged), plus the c=3 not-last row; M1/M4/M6 are all red;
  - the `None` doc matches the code;
  - one policy in `may_skip_roundtrip_at` (Kev's);
  - `GENERATOR_SENSE`, checked once in `kfmrh_then_plug`;
  - the walks row lists seqgen's labelling as a fourth API need (`review_m1_pr4`'s vertex-glued walk is a different relation);
  - the fuzz sample was re-taken.
  - Fix lane archived (about $1.7).
- **PR 4055:** CI lint failed at my merge head `700d0ed3`. `payload-rung-sweep.py --check` flagged the new `PointInFaceCause` as an undispositioned rung. That is the PR's own miss: the lane ran `scripts/gates/*.sh` but not this second step. I filed it under `work/lib/boolean-decision-and-contradiction-are-rungs-under-boolean-error` (the row that holds `BooleanError`'s rungs), with an evidence paragraph, and pushed `15c8ed5a`. The reviewer is still running.

## 11:34 check-in (2026-10-05)

- **PR 4055 review: merge, no BLOCKING.**
  - The measurement is confirmed by tracing every `Err` path. `Curved` carries only `CorruptFace` or `Loop(CorruptLoop)`.
  - The premises hold: `esc` keeps only `StaleFace` (a key-liveness premise); the extent scan reads only gated operands or rigid re-charts.
  - No ratified text states the old `Display`. Batteries: 15 shards + 47 tests, 0 moved, 0 panics.
  - MINORs:
    - the operand fix has no witness (M4/M5 green on the whole ci profile);
    - `Containment(CorruptFace)` now tells a user their face is broken for a kernel arena miss;
    - an open REACH row's symptom text no longer reproduces.
  - Style (sure): "a loop could not be walked" comes out of `esc` as two variants by chart, and `PointInFaceCause` re-spells `ContainError`.
  - Folded in before merge via fix lane `session_0139BWEAKtKxCKt4Ucv5M6yn`:
    - one variant carrying `ContainError` whole (the census precedent), unless the lane shows why not;
    - an operand witness;
    - row evidence;
    - the word-budget guard;
    - the `RayExhausted` text check;
    - the `Containment` doc stating a meaning instead of listing raisers.
  - Reviewer (about $4.1) and implementer (about $8.8) archived.
- **The torn-reads lane opened PR 4056** (+516/-114, 8 files).
  - `rest.rs`, `classify.rs` and `chord_join.rs` `null_site` are converted, plus sweep hits in the same files. Mid-op panics rest on link resolution (operators leave written links resolving); caller keys stay typed. `null_site` → `Result<_, VertexKey>`.
  - 5 witnesses, each red under a mutation. Batteries: all 84 shards + 47 tests, 0 moved.
  - Filed `torn-hops-read-as-absent-across-the-boolean` (about 45 hits) and `torn-hops-read-as-absent-in-the-split-the-chord-join-and-the-reach-rules`.
  - Subscribed. Reviewer `session_012s3TpxmuWke9NCG4HawBji` dispatched (FULL): it attacks the link-resolution premise at each mid-op site, `has_edge`'s new desync, and `site_of`'s `ClassificationInvariant`. Implementer archived (about $9.0).
- PR 4057 (`[ev]` pinch at rest) is JOIN's, not ours. Nothing new on PR 3970. Moved-boundary lane: no PR yet.

## 12:37 check-in (2026-10-05)

- PR 4058 (sync) merged at `6d737709`.
- **PR 4055:** the fix lane pushed `e7a0adc4` (CI green), but there is no "fixes pushed" comment yet. Waiting.
- **PR 4056 review: merge, no BLOCKING.**
  - The link-resolution premise held at every mid-op site: orphan-only removals; `split_edge` keeps its key; per-op-postcondition passes over topo+sweep.
  - Batteries: 12 shards + 47 tests, zero diff.
  - MINORs:
    - `realize_seam`'s premise misses `undo_struts`: a nested strut's segment end can be dead, so a former `Ok(None)` becomes `JoinDesync` (a pre-existing defect);
    - O1–O4 mutations are green (`interior_edges`, `edge_clears`, `gate_face_reach`, `null_site` orbit);
    - `review_d18`'s read sweep was not extended.
  - Style:
    - one "site vertex no longer resolves" fact is raised as two error kinds;
    - `null_site` re-walks `edges_of_vertex_linked`;
    - the premise is restated six times.
  - As with PRs 4052/4053, the green mutations are folded in before merge: fix lane `session_017AAeHCUDuoFUsqY5BvR5MT`, covering everything plus a row for the `undo_struts` end remap. Reviewer (about $5.1) archived.
- **The moved-boundary lane opened PR 4060** (+641/-343, 11 files).
  - `Body::unvouched` is the one home: keys, then plane residuals where a band is held.
  - Decisions: curved moves no key vouches are refused by both doors; lone vertices and scaffolds are asked by neither; the placeholder plug is refused.
  - `description_surfaces` is folded into `Named::keys`. Batteries: 84 shards + 47 tests, 0 moved.
  - Ten fixtures now lift `RechartUnvouched` (a curved move onto a copy of its own surface has no recourse). Filed `a-listed-spec-cannot-name-a-fresh-chart-a-neighbour-keeps-the-old-key-of`, whose first option, "an equal payload vouches", is a design choice the lane left alone. No question for Ev.
  - Subscribed. Reviewer `session_016iMYYHNDx5q1U7i2GuvkaF` dispatched (FULL): no production regression across all crates; whether "the describing door certifies later" always happens before rest; the fold's key sets. Implementer archived (about $7.8).
- Nothing new on PR 3970. PR 4061 is JOIN's.

## 13:40 check-in (2026-10-05)

- **PR 4055 merged** at `843b1e2b` (head `e7a0adc4`). The fixes:
  - one variant, `PointInFaceRefused { operand, face, refusal: ContainError }`, carrying the face door's refusal whole; `PointInFaceCause` and its rung row retired, since `ContainError` is an error type and not a rung;
  - operand witnesses at `vertex_on_face` and the extent scan, red under M4/M5. The four reduction-only callers are disclosed as unreachable by fixture, and the hone row says "witnessed at two";
  - families and REACH evidence;
  - the word budget;
  - the `RayExhausted` text corrected at both doors (the point is off the boundary; every ray grazed);
  - the `Containment` doc states a meaning.
  - Batteries: 13 shards + 47 tests, 0 moved. Fix lane archived (about $4.4).
- **PR 4060** conflicted with main on its own row's status line; I merged main in keeping `closed` (`6d963a69`, `cargo check` ok). The reviewer is still running.
- PR 4056: fix lane pushed `1401b17e`, CI running, no "fixes pushed" comment yet.
- **Dispatched** `the-site-mints-plan-reads-the-rewired-loop-whole-on-every-op` (P3, M; `pcurves.rs`/`plan_site_rows`) → `session_01BMu89ppKGExnAuicB4891Y`. A cached window or winding must equal the re-read at every consult, with an assert guard and a mutation; the lane stops on a ratified-clause touch.
- Nothing new on PR 3970.

## 14:44 check-in (2026-10-05)

- **PR 4056 merged** at `72b4c9cf` (head `1401b17e`). The fixes:
  - O1–O4 witnesses are red;
  - `review_d18` drives `face_carrier`/`carrier_pair_*` (READ_DOORS 14 → 17; `flush_pair_relation` waits on `reduce.rs` `face_plane`);
  - `realize_seam`'s premise names `undo_struts`, with row `segment-ends-are-not-remapped-across-the-rest-lanes-strut-undo` filed and a two-span witness;
  - one `StaleSite` → `ClassificationInvariant` for the site-vertex fact;
  - `null_site` calls `edges_of_vertex_linked`;
  - `mint_chord`'s face reads agree;
  - the payload was dropped (naming the vertex would need a new public variant);
  - `live::OPERATORS_KEEP_LINKS` is the one home for the mid-op premise.
  - Batteries: 84 shards + 48 tests, 0 moved. Fix lane archived (about $6.1).
- **PR 4063 (site-mint delta) stopped at the design question, as briefed.**
  - Any delta design keeps state across operators on `Body` (D1's plain value): (A) a persistent summary; (B) a scope-only summary. (C) keeps the re-read.
  - The window enters verdicts and cannot shrink by delta.
  - Callgrind: about 53% of instructions are the per-door tier-1 sweep, so a producer outside a scope stays quadratic anyway.
  - The PR ships only an `#[ignore]`d harness and analysis, and files `split-edge-re-reads-the-faces-window-on-every-split`.
  - **Adjudicated (C) for now.** No producer grows one face by many operators, so the cost reaches no user. The A/B fork goes to the designers when such a producer is built or planned. I wrote this on the row (pushed `3a5e2c72`) and will merge once CI is green. Lane archived (about $4.1).
- **Dispatched** `torn-hops-read-as-absent-across-the-boolean` (P3, M) → `session_01MW56vvW7ikU3yEER8eFc6m`. Declared-pair and coincidence sites are skipped under the HOLD and listed; the lane may split by file group.
- PR 4060: reviewer still running. Nothing new on PR 3970.

## 15:48 check-in (2026-10-05)

- PR 4063 merged at `0c0d7ff4` (harness + the (C) adjudication).
- **PR 4060 review: merge, no BLOCKING.**
  - Whole workspace run green; probes of offsetting every curved group of 15 fixtures and of 57 step imports: 0 diffs base→head.
  - Euler doors behaviour-identical; the fold's key sets are identical. All mutations red (8 run).
  - MINOR-1: the "no production caller moves onto a curved chart" sentence is false. The offset doors do, and their restate arm can, in principle, now refuse a neighbour-chart spec it used to take. No fixture reaches it.
  - MINOR-2: a dead arm with false text in `RechartDoor::stranded`.
  - NITs: a misplaced doc; stale `description_surfaces` citations in perf docs.
  - Style: the repoint-or-kept decision is made in three places, and the listed-repoint reading has one witness.
  - Fix lane `session_01AndK9JVPUUMJpCgdzZrX3C`. Reviewer archived (about $4.0).
- **Dispatched** `segment-ends-are-not-remapped-across-the-rest-lanes-strut-undo` (P3, M; `rest.rs`) → `session_01KMJUBZvcozeoq7D8PdbVHd`. A nested-strut witness comes first; a panic only on a proven premise.
- `kef-minting-clears-…` stays open: its "describing door for kills across keys" shape is PR 3970's question.
- Torn-hops boolean lane: no PR yet. Nothing new on PR 3970.

## 16:51 and 17:37 check-ins (2026-10-05)

- PR 4064 (sync) merged at `1120a0e7`.
- **PR 4060:** the fix lane's pass (`9ebef695`) answered every item:
  - `stranded` arm → `unreachable!` with its premise;
  - a second listed-repoint witness (a sphere), red under `listed_kept`;
  - a `Spelling { Listed, Stored }` helper owns repoint-or-kept;
  - NITs;
  - the cap-inlay witness recorded as an instance of the no-recourse row.
- But its MINOR-1 fixture turned the reviewer's "reachable in principle" into a **confirmed regression on a public sequence**. A drum's rim is re-described in the cap's chart via `set_edge_curve`, then `offset_charts_together` moves the wall: `Ok(())` on main, `RechartUnvouched` on the PR, and the move is sound.
  - The lane filed it P2 (`an-offset-door-restates-a-neighbour-chart-rim-the-describing-door-cannot-vouch-for`) and left the PR mergeable.
  - Adjudicated BLOCKING per the standing rule (a user-visible new refusal on a sound input). Fix lane `session_01NHgrNydjuzjBJAt1XAWw1z` makes the offset restate name the post-move intersection, turns the fixture into a passing witness, and re-runs the probes.
  - First fix lane archived (about $4.6).
- **The torn-hops boolean lane opened PR 4066** (+1223/-297, 20 files).
  - 18 sites converted, each tabled with at rest / mid-op and premise. Declared-pair and coincidence sites (mod, ops, recl, reduce, rim_wedge, vtxfac) are left for D10 and listed on the row, which stays open.
  - Mutations: M3 and M7 are green, "shadowed" by a later read in the same call. `flush_pair_relation` joined `review_d18`.
  - Reviewer `session_011odueoNyit5A7otetjoDfo` dispatched (FULL). Implementer archived (about $16.7).
- **The segment-end lane opened PR 4067** (+569/-97, 8 files).
  - `undo_struts` logs its fusions; `read_segments` reads ends through them. `realize_seam`'s stale end becomes a panic, backed by a four-step proof.
  - A public nested-strut witness (pinch ∪ prism): main falls back with `NotSameFace`, head refuses `SeamOrientation` at the glue. A pinch-apex gap and `ChordEndpointRevisited` were filed.
  - Batteries: 84 + 49, 0 moved.
  - Reviewer `session_015vTj4CuFMXSJPwehrjaB68` dispatched (FULL); it attacks the proof first. Implementer archived.
- Nothing new on PR 3970. PR 4065 (INTENT-LITERALS) is not ours.

## 18:41 check-in (2026-10-05)

- **PR 4066 review: fix first, no BLOCKING soundness defect.**
  - Every mid-op read rests on a link that holds. Per-op-postcondition: 4405 passed. Batteries: 84 shards + 49 tests, 0 moved. At-rest claims confirmed.
  - MINORs:
    - mid-op walk and `proven` panics name the at-rest premise (`WALKS_CLOSE`, "nothing removes a record during a plan"), so the panic names the wrong premise against Ev's ruling;
    - `pinch_site` reads the carve's raw arena surgery, which `OPERATORS_KEEP_LINKS` does not cover;
    - two converted helpers are reached only through HOLD-listed arms;
    - M3 and M7 do have load-bearing fixtures (cone slab; Smooth arm);
    - five more conversions have no witness (OA/OB/OC/OF/OG green).
  - Style: the outer-then-rings link iteration is written eight times; `face_outward_normal` still reads a torn surface as `None`; `sphere_chart_trim` gives two answers in one walk.
  - Fix lane `session_01NhpzzjUwVex29u8eQXxTfi` takes all of it.
  - My HOLD ruling: generic geometric helpers reached through declared arms stay converted; sites whose own logic reads a declaration are left.
  - Reviewer archived (about $7.8).
- PR 4060: the second fix lane is still running its probes (`9a3f463e` pushed, CI green).
- PR 4067: the reviewer is still running.
- Nothing new on PR 3970.

## 19:43 check-in (2026-10-05)

- **PR 4067 review: merge, no BLOCKING.**
  - The proof holds; its load-bearing step is the undo's new site check, which would refuse typed a site that is a later strut's copy. The mint order holds independently.
  - Per-op-postcondition 4388 passed; batteries 12 shards + 49, 0 moved; 11 of 12 mutations red.
  - MINOR-1: A's fusion log has no witness (M7 green).
  - MINOR-2: a sound public union (pinch first) now answers `SeamOrientation`, documented as a kernel bug, while prism-first declines the same pair at `correspond` (non-injective `vcorr`).
  - Fix lane `session_01MUNo6ucXgZ6bfeDQJa6BXD`:
    - an A-side witness;
    - decline a non-injective correspondence typed in both orders, before the seam;
    - `survivor_checked`;
    - one home for the copy rule (or a row);
    - the split's one-hop `copy_to_original` checked;
    - NITs.
  - Reviewer archived (about $5.1).
- PR 4060: the second fix lane is running batteries. PR 4066: its fix lane is running.
- Nothing new on PR 3970.

## 20:46 check-in (2026-10-05)

- **PR 4060 merged** at `d86bccdd` (head `9a3f463e`).
  - The second fix pass cleared the blocker: the offset doors restate a held neighbour's chart edge as `Intersection(moving, held)`, or as the moving face's own chart for a declared edge, so the declaration is not dropped.
  - `replace_faces_offset` now also takes two sound moves it refused on main (`ChartResidual`).
  - Four witnesses, three mutations red. Probes: native 348 lines and step-import 1536 lines, 0 diffs. Workspace: 11766 passed.
  - Closed the P2 offset row. Filed `the-planar-offset-door-keeps-a-held-neighbours-chart-image-the-moved-edge-has-left` (P3, pre-existing on main).
  - Fix lane archived (about $8.2).
- **PR 4066:** the fix lane's pass (`738c07df`) answered everything:
  - walk and `proven` panics name `OPERATORS_KEEP_LINKS`;
  - `carve` now checks it drops only records no kept record names (`SplitFinishError::Corrupt`), with three mutations red;
  - the HOLD criterion is stated (`face_boundary_arcs` moved to converted);
  - M3/M7 are on load-bearing fixtures; OA/OB/OC′/OF/OG are red;
  - `face_loops_linked` is the one home;
  - `face_outward_normal` now panics on a torn surface;
  - `sphere_chart_trim`'s split is noted as the families row's.
  - Its CI run was cancelled (superseded), so I merged main (with PR 4060) into it at `d288f84f` (clean; `cargo check` ok). Waiting for CI.
- PR 4067: its fix lane is still running. Nothing new on PR 3970.

## 21:35 check-in (2026-10-05)

- **PR 4066:** CI on `d288f84f` failed only because jobs were never acquired by a hosted runner ("The job was not acquired by Runner of type hosted even after multiple attempts"; `test` and `mesh budget` cancelled at 15 min). That is runner loss before any test body ran.
  - Re-running failed jobs was refused (403: resource not accessible by integration), and I will not push an empty commit.
  - Plan: the next real main movement with code (PR 4067's merge, which also touches `rest.rs`) is merged into PR 4066, which re-runs CI on the combined code.
  - The fixes are already checked. `gate ok` and `lint` were green on `d288f84f`.
- PR 4067: the fix lane is pushing (`66532eff`), with no "fixes pushed" comment yet.
- Nothing new on PR 3970.

## 22:14 check-in (2026-10-05)

- **PR 4067:** the fix lane's pass (`66532ef`) answered everything.
  - M7 is red: the nest is witnessed in A and in B.
  - New `RestZipFrontier::PinchApex`: a non-injective correspondence refuses typed while `correspond` builds both directions, before any chord, in both orders. The public witness now pins `PinchApex` in both orders, and the remap's load-bearing witness moved to a unit row on the real reduction.
  - `Fused::end` uses `survivor_checked`; M5/M8 are red in release.
  - `NullEdge::copy_at` is the one home for the copy rule.
  - The split cannot nest a strut, so `copy_to_original` is exact.
  - Batteries: 12 shards + 49 tests, 0 moved.
  - Its CI lost runners too (`change filter` cancelled). Main now carries real code (PR 4071), so I merged it in at `452bb74b` (`cargo check` ok) for a fresh run. Fix lane archived.
- PR 4066 waits for PR 4067's merge, then the same main merge.

## 22:55 (2026-10-05)

- **PR 4067 merged** at `5f857de4` (head `452bb74b`, with main merged in; CI green).
- **PR 4066 merged** at `f5284cca`. Head `ed9dd914` carries main including PR 4067; both touch `rest.rs` and `splitting/finish.rs`, merged clean, `cargo check` ok, CI green. Fix lane archived (about $8.8).
- **Dispatched** `torn-hops-read-as-absent-in-the-split-the-chord-join-and-the-reach-rules` (P3, M) → `session_01Fmjz4kUeUw92mx4pftwUUm`. The brief carries the precedents' review lessons up front:
  - a per-site premise table;
  - load-bearing witnesses and a mutation table, including out-of-table mutations;
  - premise text asserted;
  - `face_loops_linked`;
  - the HOLD criterion;
  - the `solid_contain` chord-join folds and the shadowed M12.
- Running: one lane. Nothing new on PR 3970.

## 23:55 check-in (2026-10-05)

- PR 4073 (sync) merged at `cbbdde23`.
- The split/chord/reach lane has no PR yet.
- **Dispatched**, two easy rows in disjoint files:
  - `the-planar-offset-door-keeps-a-held-neighbours-chart-image-the-moved-edge-has-left` (`offset_together.rs`; PR 4060's rule, reusing its helpers) → `session_01M8ASp4h5pM4kVQpPC8QC46`;
  - `tier-three-renders-every-carried-curved-containment-refusal-as-not-yet` (`validate.rs`) → `session_01WWtvupYMGR48Caws34bcx1`.
- **Not dispatched:**
  - `a-moving-door-carries-minted-rows-onto-an-unminted-face-and-half-mints-it` and `a-moving-door-leaves-a-complete-spline-destination-half-minted` are open design forks over `kef`/`kfmrh`/`ring_move`, which neighbour PR 3970's question.
  - `minting-doors-take-…` and `kev-describing-…` wait for the next slot.
- Nothing new on PR 3970.

## 00:58 check-in (2026-10-06)

- **The split/chord/reach lane opened PR 4078** (+1324/-191, 13 files).
  - 18 sites tabled with at rest / mid-op and premise, plus census reach rules, the chord join, `splitting/join.rs`, `finish.rs` and `section_loops.rs`.
  - `wall_outline` reads its carrier through `AzimuthImage.carrier`, so the shadowed M12 is gone.
  - The `solid_contain` folds now carry only geometric refusals, but their `CorruptFace` label is now wrong where they fire; left to the families row with evidence.
  - Implementer archived (about $21.3).
- **The tier-3 lane opened PR 4076** (+370/-33, 8 files).
  - `classify_point_in_solid` places every `PointInSolidError` / `PointInLoopError` arm by name, with shared texts.
  - `census.rs` `of_point_in_solid` splits `Loop(_)`.
  - Roster-checked samples.
  - Implementer archived (about $4.6).
- Reviewers dispatched:
  - PR 4078 FULL → `session_013k8oqDrWLvVppLutZfNfKg`. It attacks the mid-op premises, judges the knowingly-wrong `CorruptFace` label, and runs fresh-target batteries.
  - PR 4076 → `session_01A4Rh5QmkpHomLtmFEKs1eV`. It checks each text's truth at rest, in particular the `RayExhausted` wording against PR 4055's correction.
  - Both PRs touch `census.rs`; collisions to be checked.
- The planar-offset lane has no PR yet. Nothing new on PR 3970.

## 02:01 check-in (2026-10-06)

- **PR 4076 review: fix first, one BLOCKING.**
  - The `RayExhausted` arms (top-level and both carried) render "too close to a boundary", which PR 4055 found false (the point is off the boundary; every ray grazed). The PR copies it to two more arms and pins it with an equality test. The same class exists in the census (`WitnessTooClose`) and in `PointInSolidError`'s `Display` (`COINCIDENCE_RECOURSE`).
  - MINORs:
    - `Loop(OffPlane)`'s text is true for one of three causes;
    - `ZeroVolumeBody` is blamed on the kernel by tier 3 but on the user by the census;
    - the carried poisoned `Escalated` margin has no witness.
  - Otherwise confirmed: no wildcard (dummy arms turn the rosters red); 1398 base renderings byte-identical at head.
  - Fix lane `session_01K4sgR4hPjGB6skR6CU1uxb`, with the class swept in scope. Reviewer archived (about $2.7).
- **PR 4078 review: merge, no BLOCKING.**
  - Every mid-op panic reads after the last write (all `&Body` or re-read). Per-op 4429 passed; 13 shards + 55 tests, 0 diffs; 10 of the PR's mutations reproduce.
  - MINOR-1: six converted hops have no witness (A1/A2/A3/A4/A5/A7 green; A1 and A3 probed reachable). MINOR-2: C15/C16 witness docs misdescribe. MINOR-4: `along_edge_spec`'s chord-end point hop. NIT: `unreachable!` as a premise panic.
  - #4081 (cleave's `split-segment-curve`) conflicts textually in `chord_join.rs`.
  - Fix lane `session_01A8feUdiktifDkmLyoeeZQc`, including an iterator for the boundary-member prelude in touched files plus a row for the rest. Reviewer archived (about $4.6).
- **The planar-offset lane opened PR 4080** (+270/-93, 5 files).
  - One home: `held_neighbour_image` / `beside_moving`, used by all three offset doors.
  - `offset_together` derives every other chart image (`image: None`), which fixes a second measured case (both charts moving).
  - It corrected the brief: the rim lift does not call this door; `shell`'s `PlanesTogether` branch does.
  - Probes: 651 cases, 0 diffs.
  - Reviewer `session_0141b8jK7BaH43achrrorLfJ` dispatched (FULL): no regression from deriving every image; the 4060 doors are behaviour-identical; the `moves` threshold. Implementer archived (about $3.9).
- Nothing new on PR 3970.

## 03:05 check-in (2026-10-06)

- **PR 4076 merged** at `02a193af` (head `0b6c3952`). The fixes:
  - `RayExhausted` reads `GRAZED` / `MOVE_GEOMETRY` at all three tier-3 arms;
  - the class is swept: census `WitnessGrazed`; `PointInSolidError`'s `Display` (the `COINCIDENCE_RECOURSE` dropped); `classify_chart_region`'s reason; `chart_region.rs`'s `Display` filed on CHART;
  - `OffPlane` is per cause (tier 3, with a census `OffPlane` variant);
  - `ZeroVolumeBody` is the user's to fix in both. The +V gate exempts in-band zero, so the census was right;
  - a poisoned-margin witness;
  - "of it" phrasing fixed.
  - The before/after renderings are tabled in the PR. Fix lane archived (about $4.4).
- **PR 4078:** the fix pass (`7f0de1a`) answered everything:
  - A1–A7 witnesses red, one per site;
  - C15/C16 renamed and their docs corrected (no load-bearing fixture exists);
  - the `along_edge_spec` point hop is a link;
  - `sphere_zone_reach`'s `unreachable!`s became `torn_outer_loop`, naming the link;
  - `Body::face_boundary_linked`, used at 4 sites, with `face-boundary-walks-spell-the-linked-prelude-by-hand` filed;
  - batteries: 15 shards + 55 tests, 0 diffs.
  - I merged main (with PR 4076; both touch `census.rs` and `solid_contain.rs`; clean, `cargo check` ok) at `537d5fe4`. CI running. Fix lane archived.
  - #4081 (cleave) still open; it collides in `chord_join.rs` with whichever lands second.
- PR 4080: no review yet. Nothing new on PR 3970.

## 03:49 check-in (2026-10-06)

- **PR 4078:** my merge of main at `537d5fe4` went green, but GitHub refused the merge. #4081 (cleave's `split-segment-curve`) had landed at 03:11 and conflicts in `chord_join.rs`.
  - The conflict was one doc hunk (`between_edge_is_section`), resolved keeping the premise text with #4081's `SegmentEdge::Locus` link. #4081's body rewrite auto-merged with the `linked` / `edge_curve_linked` / `point_of` conversions intact.
  - 224 chord_join/torn/split tests passed; clippy clean. Pushed `650e921b`; CI running.
- **PR 4080 review: fix first, one BLOCKING.**
  - The widened `image: None` arm also re-derives a seam's image, and that of an edge whose planes both hold. Neither slides. A spline-carrier seam (an `mef` NURBS chord in the cube's top) then refuses `RechartFalsifies { Unimplemented }` on a zero move and on a top-only move; main takes both. The reviewer's M6 shows the seam / neither-moves half has no witness.
  - Otherwise confirmed:
    - the helper refactor is behaviour-identical (1170 curved lines, 0 diffs);
    - corpus 2425 cases, 0 diffs including description bits;
    - batteries 0 moved;
    - the rim-lift correction is right.
  - Style (sure): `offset_together::restate` now twins `offset_axial::restate`; `MovedPlane.moves` restates `MovedChart::rekeyed` (two homes again).
  - Fix lane `session_01VEL8GcnJaEtuKUExA3VpDz`:
    - derive only between distinct planes where one moves, keep otherwise, with seam witnesses;
    - one restate and one moved/held decision;
    - a neutral home for the shared core;
    - precedence NIT and module doc.
  - Reviewer archived (about $7.1).
- Nothing new on PR 3970.

## 03:52 (2026-10-06)

- **PR 4078 merged** at `15030b16` (head `650e921b`, main with #4081 merged in; CI green).
- **Dispatched** two lanes with disjoint files:
  - `face-boundary-walks-spell-the-linked-prelude-by-hand` (P3, E; `boolean/*`, `merge_faces.rs`, `offset_nappe.rs`; leaves `pcurves.rs` and `offset_together.rs`) → `session_014ujViosHtDxQMi868W586R`;
  - `kev-describing-leaves-a-re-described-certified-members-far-face-rows-stale` (P3; `euler_kill.rs`, `attach.rs`, `pcurves.rs`; re-mint through the site mint per D1's atomic contract; stop on a fork) → `session_01Rih1zQMgwVF4FhCch5Yr3Z`.
- `minting-doors-take-…` stays open. Its own text calls it the same describing-door-or-reorder question as `kef-and-kfmrh-across-keys-…`, which is PR 3970's.

## 03:57 (2026-10-06)

- **PR 4091 merged** at `526ab9bf` (work/-only sync of the 03:52 dispatches; CI green).
- Three lanes working: PR 4080 fix lane, boundary-walk lane, kev_describing lane. Nothing new on PR 3970.

## 04:51 (2026-10-06) check-in

- `work.py incoming --program topo`: 0 new commits. Disk at 35%. Nothing new on PR 3970.
- PR 4080 fix lane has pushed; CI and its batteries are running. The boundary-walk and kev_describing lanes are finishing their batteries, with no PRs yet.
- 2026-10-06 — Seam note from PCERT. Answering `work/pcert/pcert-3945-and-topo-joint-elements-implement-c4s-joints-two-ways`: PR 3945 is being re-ported onto main's R base (one decider, R's stored elements and `loop_lift` kept), so `crates/topo/src/pcurves.rs`, `joint.rs` and `geom-brep/src/pcurve_cache.rs` are in flight on `pcert/chart-angle-integers` for some hours. If a TOPO PR touching them is about to merge, say so in this log or on 3945, and the re-port builds on it. (PCERT orchestrator)

## 05:42 (2026-10-06) check-in

- **PR 4080 merged** at `437de849` (head `7431bfa7`; CI green). The fix lane (about $6.4) answered every adjudicated item:
  - a seam, or an edge whose planes both hold, keeps its image; the door derives only between distinct planes where one moves (witnesses red under M-A/M-C/M-D);
  - one restate core in the new `offset_restate.rs`, with one `chart_moves` decision (`offset_chart_motion`);
  - the precedence NIT is restored and the module doc fixed;
  - probes: 2655 cases, 0 diffs vs main. Batteries: 0 moved lines.
  - Fix lane archived and PR unsubscribed.
- **Lane PRs opened:**
  - PR 4099 `topo: face boundary walks go through face_boundary_linked` (row stays open: `pcurves.rs` and `offset_together.rs` left; `rest.rs` `patch_faces` held under D10) → FULL reviewer `session_01DxiNv9e9rGZsR3zEVmCd8A`. Key claim: every newly read hop (member edge, lone-vertex point) is a link at each site, at rest and mid-op.
  - PR 4105 `topo: kev_describing re-mints the faces a listed certified member's move stales` → FULL reviewer `session_01HX1Esi1qYTfakgW8ojeARp`. It raises no question for Ev; it files `set-edge-curve-keeps-a-certified-edges-rows-across-a-reparameterization`.
  - Subscribed to both.
- **PCERT seam (answering their note above):** PR 4105 touches `crates/topo/src/pcurves.rs`, but only doc and `staleness_posture` strings (the `null_description_rows` → `description_rows` rename and the `Completes` text). It does not touch `joint.rs` or `pcurve_cache.rs`. It will merge once review passes, so the re-port of 3945 can build on it. PR 4099 leaves `pcurves.rs` untouched.
- Nothing new on PR 3970.

## 06:46 (2026-10-06) check-in

- PR 4105's impl lane finished and is archived (about $9.4). The head after its main merge (`bac72ff6`) is CI green.
- Both reviewers are still running batteries, so neither PR 4099 nor PR 4105 has a verdict yet.
- Nothing new on PR 3970. Disk at 35%.

## 07:31 (2026-10-06) check-in

- **PR 4099 review** (`session_01DxiNv9e9rGZsR3zEVmCd8A`, about $6.1, archived). Verdict merge, nothing BLOCKING.
  - Every newly read hop is a link at every site, at rest and mid-op (site table in the comment).
  - Batteries on 12 other shards: byte-identical. Gate register unchanged.
  - Mutations that survived: M3 (ring order), M4 (mostly), M5 and M6 (the new edge and point hops).
  - **Adjudicated as fold-in.** Fix lane `session_0145EUd92QdT7W6quHagnVWW`:
    - MINOR-1, the `# Panics` docs;
    - MINOR-2, a yield-order and lone-vertex fixture;
    - S2, torn rows on the two hops;
    - S1, the census and boxes superlatives (`pcurves.rs` noted on the row, not touched);
    - NIT-1 and NIT-2;
    - S4, `snapshot`'s doc;
    - S3 and the census probe block filed as one issue.
- **PR 4105 review** (`session_01HX1Esi1qYTfakgW8ojeARp`, about $6.0, archived). Verdict merge after main (a row `status:` conflict).
  - The reachable callers are blend surgery's two kills (mid-op, closing mint) plus at-rest rows. `undo_struts` and zip pass empty listings, so the PR body's battery claim was wrong.
  - Mutations that survived: M4, the spline filter dropped, which is **a new user-visible refusal with no witness**; M2a (far face, `he_plus` only); M5 (the second predicate drifting).
  - **Adjudicated as fold-in.** Fix lane `session_011deBaFLLZAooW2nBP8M4eH`:
    - merge main and keep `closed`;
    - the P-S spline witness;
    - a certified-only two-face witness;
    - one predicate for both plans (S1, which closes M5);
    - drop the `Remints` knob if it is unused;
    - S4, the docs (`pcurves.rs` strings only);
    - correct the PR body.
  - The viewer `review_pick_r2` red was main's, re-pinned on main in `2e4a03b3`.
- Nothing new on PR 3970.

## 08:46 (2026-10-06) check-in

- **PR 4105 review fixes** at `48f15d7d` (fix lane about $3.2, archived). Every adjudicated item is answered:
  - P-S spline witness (M4 red);
  - certified-only two-face witness (M2a and M2b red);
  - one predicate, `description_remints`, for both plans (M5 red);
  - `Remints` kept, since it now has two callers passing different values;
  - `pcurves.rs` doc and strings only (verified by diff);
  - PR body corrected.
  - Merging once `gate ok` reports; the rest of CI is green.
- **For PCERT:** PR 4105 changes only doc text and string literals in `crates/topo/src/pcurves.rs`: the module doc's "Completes the map" paragraph, `staleness_posture::Completes` and its `kev_describing` note, and two `unreachable!` strings in `site_rows`. Its reviewer found no overlap with `pcert/chart-angle-integers`' hunks.
- PR 4099 fix lane: pushed `f2c43f5f` (CI green); batteries still running.
- **PR 4105 merged** at `f49b81e3` (head `48f15d7d`, `gate ok` success). Unsubscribed. PR 4099 shares no files with it.

## 09:31 (2026-10-06) check-in

- PR 4099's fix lane is still running batteries; the workspace suite is green, 11939 of 11939. Nothing new on PR 3970.
- **Dispatched** `set-edge-curve-keeps-a-certified-edges-rows-across-a-reparameterization` (P3, E) → `session_01VrjLamzpaC8fBt6mkCZyPk`.
  - It applies PR 4105's predicate and site mint to `set_edge_curve`, then lands the `debug_assert!`.
  - Files: `attach.rs` and tests. In `pcurves.rs` it changes only the assert and the posture text, flagged for **PCERT**'s re-port of 3945.
  - Disjoint from PR 4099. No ratified clause names `staleness_posture`; I checked DESIGN.md and the README pages.

## 10:31 (2026-10-06) check-in

- **PR 4099 merged** at `9b09fb90` (head `f2c43f5f`; CI green, `gate ok` success). The fix lane (about $3.8) answered every item:
  - `# Panics` docs;
  - a `three_ring_face` order row (M3 and M4 red);
  - torn rows on the member-edge and lone-point hops (M5 and M6 red);
  - census and boxes superlatives corrected, with `pcurves.rs`' noted on the row;
  - `outermost_survivor` off `.skip(1)` (M7 red);
  - `snapshot` doc;
  - filed `census-face-walks-skip-torn-hops-silently`;
  - batteries 0 moved lines; gate register equal to main.
  - The row `face-boundary-walks-spell-the-linked-prelude-by-hand` stays open for `pcurves.rs` `face_loop_walks` (a semantic change; PCERT is in the file) and the held `patch_faces`.
- **Parked** `torn-hops-read-as-absent-across-the-boolean`, `blocked_on: [d10-one-way-to-say-intent-is-unbuilt]`. Every non-held site is converted; the remainder is the D10-held list. `attach.rs` `check_moved_boundary` no longer exists.
- **Dispatched** the `RevertError::Corrupt` family of `torn-body-refusal-families-beyond-the-six-doors` → `session_019JmCkhRUeKwDRNVLgHGU1L`, branch `topo/revert-torn-reads-panic`.
  - `revert.rs` is TOPO's.
  - It touches `boolean/voids.rs`/`mod.rs` (cleave, hone) and `pncad-py` `prose_census.rs` (lib) only to retire the variant, announced as a seam.
  - `transform.rs` is left alone (offset/shelf/shell territory).
  - No open PR touches `revert.rs` or `review_d18.rs`.
- Nothing new on PR 3970.

## 12:36 (2026-10-06) check-in

- Sync PR 4142 merged at `4e06930c`.
- **PR 4154** `topo: revert's torn reads panic; RevertError::Corrupt retires` is open. The impl lane is archived (about $8.9). Its FULL reviewer is `session_01NumM4b6icuXu24j6znB6r6`; the key claims are the void-insert cavity's argument-vs-record answer and write-before-check. Subscribed.
- The set_edge_curve lane is running its 84-shard batteries; no PR yet.
- Main carried one new TOPO-dir row from CLEAVE: `...lone-site-placeholder-has-no-type-of-its-own`, filed by PR 4120's lane. Not triaged yet.
- Nothing new on PR 3970.

## 13:41 (2026-10-06) check-in

- **Triage of** `a-lone-site-placeholder-has-no-type-of-its-own` (P2, M; filed into topo by PR 4120's CLEAVE review).
  - Owner: TOPO. It concerns the `mef`/`mev`/ring placeholder `self_loop_circle_at` (`geom-brep/src/certify.rs`, `euler.rs`) and its readers in `splitting/` and `chord_join` (CLEAVE ground).
  - Not under HOLD.
  - Its direction gives the placeholder a kind of its own, possibly a new `CurveGeom` variant reaching about 25 exhaustive matches. That is a representation change, so design forks go to the designers before dispatch.
  - Queued behind the two TOPO lanes in flight and PCERT's `pcurves.rs`/`pcurve_cache.rs` re-port.
- PR 4154's reviewer and the set_edge_curve lane are still running. Nothing new on PR 3970.

## 14:41 (2026-10-06) check-in

- **PR 4165** `topo: set_edge_curve re-mints a re-parameterized certified edge's faces` is open. Subscribed. FULL reviewer `session_01KSzFXmPnPwhBovUepd9U7n`.
  - The lane chose a **measured** predicate, `description_moves` (decision `description_moves_carrier`, five sample points), over "every certified description re-mints". The simpler rule refused `carved_sphere_operand`'s union (`Unminted`).
  - It also drops stale rows in `replace_faces_offset` mid-surgery so the new assert holds.
  - Reviewer focus: whether the sampling predicate can miss a move between samples; K rows and audit entries for the new decision; reuse of an existing curve-identity reader; offset-door probes.
- PR 4154's reviewer is waiting on its checks; no verdict yet.
- Lane sessions report a **seven-day usage warning**. I will hold new implementer dispatches (the placeholder row) until the two PRs in review land.
- Nothing new on PR 3970.

## 15:24 (2026-10-06)

- **PR 4165 CI red** at `fbba8863`. The failing test is `editor-core::all m10_9_pins_interval::m10_9_no_registrant_lies_on_any_measured_document`: two_hole_plate at eps 1e-9 has symbolic_zero 1223 against the pinned 1103, so +120.
  - This looks like the PR's own new `description_moves_carrier` decisions, each settling symbolically at zero. Re-baselining is due, and it must say what moved and why (implementer discipline: a moved golden is re-baselined, not weighed).
  - Check that `registered`/`numeric` did not trade against it. The pin's message warns that a theorem weakened to an axiom would look like this.
  - The impl lane is still polling CI on this PR, so it should see the failure. If it does not fix it, the fix goes into the review fix lane.

## 15:50 (2026-10-06)

- **PR 4154 review** (`session_01NumM4b6icuXu24j6znB6r6`, about $5.3, archived). Verdict merge, nothing BLOCKING.
  - Every former raise site is a record hop.
  - Tier 1 covers every link `revert` follows.
  - The void-insert cavity can be built only through public doors. Probed: no torn body is reachable.
  - Every mutation goes red; batteries are identical.
  - **Adjudication: merge as is.** The MINORs and NITs are cosmetic or test-only:
    - the vacuous "unchanged" assert beside a `&self` door;
    - the counter names `refused`;
    - the `require_halves` row through `revert`;
    - the PR body's premise overclaim;
    - the caller-table omission;
    - the branch name in the family row's cell;
    - the hone row's stale `RevertError` bullet.
  - They are filed as one follow-up below rather than another lane cycle, given the usage warning.
  - **Semantic collision:** PR 4108 (fuse) calls `.revert().expect(..)`. Whichever lands second must drop the `.expect`.
- PR 4154's CI was red at `db438f67`: five split and tessellate tests. They pass locally on head merged with current main (6 of 6). The red was main's state at 12:28.
  - I pushed a real main merge to the branch at `bb5ae216` to re-run CI.
- PR 4165: the impl lane re-baselined the m10_9 pin at `b71c2459`; CI is re-running. The reviewer is still running.

## 15:59 (2026-10-06)

- **PR 4165 review** (`session_01KSzFXmPnPwhBovUepd9U7n`, about $9.3, archived). Verdict **fix first**:
  - **B1:** the five-sample `description_moves` lets a 1.7 cm spline reparameterization on the same locus through. The probe kept the stale row, `Ok`; tier 3 reads `ImageMismatch`.
  - **B2:** merge conflicts with main in the editor-core pins.
  - **B3:** the simple rule's regression is really the **missing closing mint in both boolean fallback finishes** (`ops.rs:4440`, `:4499`). The closing mint re-images the sphere circle, 4 of 4 rows.
  - **B4:** the ends reading and two of the three interior samples have no witness.
  - Confirmed: the offset drop changes nothing (1348 cases, 0 diffs); one minting path; batteries 0 moved; no `pcurves.rs` conflict with PCERT. `loop_reparenting_pcurve_rows.rs` will conflict with PCERT's re-pin.
- **Adjudication → fix lane** `session_01W3FjPHqXUikfdBZ3anM1sj`:
  - merge main;
  - fix B3 first (closing mint in the fallback finishes, in cleave/hone ground, minimal);
  - then measure the simple rule (`Every`, `description_moves` deleted) and take it unless it costs a refusal or material time. Otherwise make the predicate sound for NURBS, route the ends reading through `row_interval`'s home, and add witnesses for every sample;
  - the B1 probe committed as a witness either way;
  - the text corrections.
- The PR 4165 impl lane was archived while it was still editing the PR body (about 15:58); the fix lane supersedes it.

## 16:25 (2026-10-06)

- PR 4154's CI at `bb5ae216` was red again. The same five sweep rows failed in the **eps 1e-6** step:
  - `split_across_a_revolve_seam` ×3, `m5_pr6_pcurves` seam tube and `pinch_faces_tessellate`;
  - plus `ellipse_torus::certified_torus_answers_hold_against_the_true_distance` in the slow set.
- They are red on main at 1e-6 too: I reproduced them on `ef8479f2`. CLEAVE and JOIN had filed them, and PR 4083, merged just now, fixes them.
- I pushed a real main merge to the branch at `bb1b5a92`. The five rows pass at 1e-6 locally, and the revert/review_d18/void filter passes 127/127. Awaiting CI.

## 16:40 (2026-10-06): PR 3970 was waiting on us

Ev asked about PR 3970. The thread's last word was my 2026-10-04 06:42 promise to post the round-4 reports. That post was blocked, and my check-ins since then logged "nothing new" as if the PR were waiting on Ev.

- With Ev's OK, I posted the round-4 summary from this log as `#issuecomment-6020810537`. The verbatim reports were scratch files on an earlier container and are lost.
- Subscribed to PR 3970.
- Open for Ev:
  - choice 2: tier 1, which both designers favour;
  - choice 3: the twin derives (A) or the caller states with `Carry` (B);
  - whether PR 2527's "no default" ruling reaches derivable key swaps.
- New-comment check: page 12, perPage 1.

## 16:40 (2026-10-06): PR 3970, choice 2 ruled; round 5 dispatched

- **Ev: choice 2 = tier 1** ("i agree with the recommendation on choice 2").
- On choice 3, Ev asked for the arguments and leans A. B's case is that forgetting is a typed refusal. It fails at the risky case: a derived restatement that certifies but has the wrong kind (round-3 residual (c)) is exposed identically under A and B.
- At Ev's request, two designers are weighing **how to make A structural**. The brief states the problem only, and Ev's expensive `debug_assert`, skipped in production, is an explicit option to weigh. The orchestrator's suggestion (a kind check inside restatement or certification) is withheld for at least round 1.
  - Designers: A `session_01VKoofj8TXfjP4YKX5pzzXK`, B `session_01TsEEZBc38YHfFWL4RD6N4i`, using the fork's existing labels (record on `analysis/design-fork/topo-kef-kfmrh-across-keys`).
  - Reports go to `analysis/design-fork/topo-kef-kfmrh-r5-{A,B}`.
- **PR 4154 merged** at `c890f7b8` (head `bb1b5a92`, all CI green). Unsubscribed. I left a heads-up on PR 4108 (fuse) to drop its `.revert().expect(..)` calls.

## 17:40 (2026-10-06): PR 3970 round 5 in

- Both designers had pushed by 16:55. I missed it because branch pushes send no event. Both are archived (A about $8.6, B about $2.7).
- **They agree:**
  - The brief's premise was wrong: certification already refuses a wrong intrinsic kind.
  - The real gap is a chart image left where an intrinsic kind is owed, which tier 3 lets through for derived authority.
  - Final state: the restatement derives kind through one shared predicate (tier 3 check 4's reading), certification stays the guard, there is no debug assert, and callers list only what cannot be derived.
  - They differ only on a jet-determinate tangent edge stored as a chart: A derives `TangentIntersection`, B keeps the chart.
- My withheld suggestion was reached by both independently, so it was not offered.
- Posted both `For Ev` sections, A/B only: `#issuecomment-6021916233`.
- **New question for Ev, from D2's prefer-intrinsic provenance:**
  - Ev ratified on 2026-07-19 that every definitely-transverse edge carries `Intersection`, with no authority exemption.
  - The "declared … exempt by its own declaration" clause is agent-written, from the `99cc678bfd` editing pass of 2026-09-04.
  - The code exempts *derived* descriptions instead.
  - Open: whether a declared conventional description on a transverse edge is refused or exempt.
- Filed `offset-held-neighbour-image-keeps-a-declared-chart-on-a-transverse-section` (P3; it depends on that ruling; PR 4080 pinned the tier-3 finding as expected).

## 17:50 (2026-10-06): PR 3970 answered

- Ev: "the overall idea of the final state sounds good, but the details here (incliding the ones the designers differ on) seem like they'll be changed by the `intent` refactor".
- Recorded at `89c51b94`: 1 = B direct, 2 = tier 1, 3 = A in outline. Choice 3's details and D2's prefer-intrinsic authority question are filed as `restatement-derives-each-moved-edges-kind`, blocked on D10.
- Fork-log row 75 is filled, with the mapping (byte 119: A = Fable, B = Opus).
- The PR body is updated in place. Merge on green.
- Buildable now: field privacy plus the vouch, and the tier-1 naming check. To dispatch once the usage warning clears.
- `offset-held-neighbour-image-…` is now `blocked_on` D10.

## 17:55 (2026-10-06)

- **PR 3970 merged** at `edc12bbd`, head `faa32028`. It had a doc-only conflict: main took fork-log row 75, so ours is now **row 76**. Unsubscribed.
- **Ev's standing rule:** when a conflict is doc-only and CI already went green on an earlier head, merge after resolving it without waiting for CI again. That includes renumbering a fork-log row or taking main's side of a `status:` line.

## 18:05 (2026-10-06): close-out plan (agreed with Ev)

1. Land PR 4165 (fix lane in flight).
2. Then dispatch PR 3970's choices 1 and 2 as **one unit**: field privacy plus `vouch_move` ownership, `kef`/`kfmrh` keys-only refusals with describing twins, and the tier-1 naming check. Full review, fix lane if needed. It waits for 4165 because both touch `attach.rs`.
3. The placeholder row's designers are held until D10 settles (Ev, weakly).
4. Hand back:
   - the handoff entry in this log;
   - sync `work/`;
   - `program.md` → `status: ready`;
   - delete the check-in trigger;
   - unsubscribe, archive, clean worktrees.
   The P3s, P4s and design rows stay on the board for the next orchestrator.
- 18:46 check-in:
  - The PR 4165 fix lane has pushed `db8b742e` and is running the release battery against main. It has not yet reported its review fixes.
  - PR 3702 ("the coplanar merge returns no stranded description") is **merged**, so agreed part 1 of PR 3970 is already done. The build unit covers privacy plus the vouch, the kill refusals and twins, tier 1, chartless transients and the scope-close assertion.

## 19:50 (2026-10-06): PR 4165 fixes adjudicated

- The fix lane (about $7.5, archived) took the **simple rule**: every certified description re-mints. `description_moves` and `Remints` are deleted.
  - B3: the boolean's two fallback finishes now close with `mint_pcurves`. M7 and M8 each red their own witness.
  - Cost is not material: sweep CI runs 228–233 s against main's 225–231 s; about 21k extra face plans per run.
  - B1's spline probe is committed (`a_spline_rim_moved_between_its_quarters_keeps_no_row`), red under the measured rule.
  - Editor-core pins are back to main's.
  - Batteries: 0 moved lines.
  - Filed `work/shell/replace-faces-offset-drops-rows-at-a-vertex-the-move-leaves-in-place`.
- The branch had code conflicts with main: FUSE's `join_stage` landed at the same spot in both fallback finishes, and `replace_faces_offset`'s loop gained `unwound`.
  - Resolved at `09dfd0f6`, with the mint after `join_stage`, matching the main output stage's order.
  - `-p topo -p sweep --profile ci`: 4675/4675. Clippy and fmt clean.
  - Merge once CI is green.
- **For PCERT:** PR 4165 changes `crates/topo/src/pcurves.rs` only in docs and one assert:
  - the module doc's "Completes the map" paragraph;
  - the `debug_assert!` in `site_rows`' kept-image arm;
  - `staleness_posture::Completes` and the `DECLARED` notes (`set_edge_curve`, `set_face_surfaces_describing`, `describe_at_rest`).
  - Nothing in `joint.rs` or `pcurve_cache.rs`. `topo/tests/loop_reparenting_pcurve_rows.rs` will conflict with PCERT's re-pin of `a_carrier_swap_on_a_half_minted_face_is_refused_on_both_sides`.

## 20:12 (2026-10-06)

- **PR 4165 merged** at `e96be3c0` (head `09dfd0f6`, CI green). Unsubscribed. Fix lane archived.
- **Dispatched the PR 3970 build unit** → `session_01KvmfitreFfbxkDUEQMZ5Aw`, branch `topo/kef-kfmrh-…`. It covers:
  - privacy for `Loop.face`, `HalfEdge.parent_loop`, `Face.surface` and `Edge.curve` behind the vouch module (about 330 `parent_loop` reads alone);
  - keys-only `kef`/`kfmrh` with describing twins;
  - the tier-1 naming check, with the D1 edit Ev ruled;
  - chartless transients;
  - the scope-close assertion, or why tier 1 makes it moot.
  - Choice 3's kind derivation stays held on D10.
  - The lane may split the work into an ordered PR series and must stop on any design fork.
- The row is marked `dispatched`.

## 21:42 (2026-10-06)

- **PR 4204** (1 of a series) is open from the PR 3970 build lane: `kef`/`kfmrh` keys-only refusals through `vouch_move`, `kef_describing`/`kfmrh_describing`, the chartless arm in the vouch, and the shell's rim glue moved onto `kfmrh_describing`. Subscribed. FULL reviewer `session_01V9yzzwvZbauNWoCwpFVSdv`.
- **The lane stopped on a fork.** Absorbing `kef_minting`/`kfmrh_minting` into the twins needs a re-description of four seam-edge kills (`boolean/zip.rs` `zip_seam`, `boolean/rest.rs` `zip_folded`) that today's restaters cannot state. Only choice 3's kind derivation can, and that is HELD on D10.
  - The lane re-ordered the series:
    1. this PR;
    2. chartless transients plus the movable `_minting` callers (buildable now);
    3. `_minting` absorption (waits on choice 3);
    4. field privacy plus tier 1 plus D1 (waits, because tier 1 and privacy need every move vouched).
  - Orchestrator lean: option (b), keep `_minting` until the restater exists, per Ev's hold. The reviewer is asked whether privacy and tier 1 could land with `_minting` behind a named unvouched constructor, as the whole-body maps have.
- This changes the close-out plan. Item 1 lands only in part (series 1–2) unless that route holds. Told Ev.

## 23:26 (2026-10-06)

- **PR 4204 review: fix first.** The code is sound:
  - no production keys-only kill across keys refuses (12198-test instrumented run);
  - the rim glue is arena-identical in 202 of 202 calls;
  - the batteries are line-identical to `origin/main` (13 `rc_wide` shards plus every `join*`).
- **Blocking: witness coverage.** Seven refusal paths have no row that reds when removed: the twin's stale, duplicate, null-edge, adjacency, `RechartFalsifies` and curved-unvouched refusals, plus `slot_chartless`'s `Kept` arm.
- Fix lane `session_01RGiTJvpVQBcg2onoBUEQqs` will:
  - lift the reviewer's probes;
  - fix the `unreachable!` render on the public `RechartDoor` variants (a panic on public input);
  - add `CrossSolid` to `kfmrh_carried_redescriptions`, and share one plan function between each door and its restater;
  - move the band build after the per-entry checks;
  - use `kef_minting` in the `emit_topo` fixture;
  - correct the PR body: the rim glue now *records* the reaped guest surface in `ShellRetired.surfaces`.
- Not folded in:
  - the two-restaters consolidation (choice 3, held on D10);
  - the quadratic `contains` (matters at step 3);
  - the off-plane error rebuild (unsure).
- **The reviewer's fork measurements change the series' premise:**
  - `merge_faces.rs:2603` (9,910/9,910) and `rest.rs:2081` (73/73) certify under the twin with the carried restatement. They are absorbable now.
  - The blocked residue is three seam kills (`zip.rs:568/571`, `rest.rs:2123`), and within them a minority of calls.
  - Privacy is not forced to wait, if `_minting` gets a named unvouched token (Ev's call).
  - Tier 1 is forced to wait: the per-op scalpel reds on `_minting`'s mid-op strands.
- Collisions: PR 4191 (shell, calls the deleted `rename_loop_surface`) and PR 3945 (pcert test file) will conflict after this merges.

## 00:35 (2026-10-07)

- **PR 4204 merged** (`b4f55e49`), on green CI at `b3ef2812`.
- The fix pass:
  - added the seven witnesses (each mutation reds exactly its row);
  - gave real text to the `RechartDoor::strands` renders;
  - made each door share one plan function with its restater (`kef_plan`, `kfmrh_move`, `KillMove::of`). I read the extraction: it is a verbatim move of the precondition blocks, and the chart decision stays in the plan phase. As a result, `kfmrh_carried_redescriptions` now refuses `CrossSolid` as its door does;
  - fixed the band order and moved the `emit_topo` fixture onto `kef_minting`.
- Fix lane archived; unsubscribed.
- Heads-ups left on PR 4191 (shell: `rename_loop_surface` is gone; its curved-host rows are the first to reach `kfmrh_describing` on a curved host) and PR 3945 (pcert: test-file conflict).
- The kef/kfmrh row stays `dispatched`. Series step 2 (chartless transients, plus moving `merge_group` and `rest.rs:2081` onto the describing doors) waits on Ev's answer: do step 2, or hand back now.
- 2026-10-08 — Seam note from ENCL (PR 4331, `encl/adoption-at-rest-eps-in`, merged): `Reading::Adopt` is gone, and adoption certification reads as at rest. At the import door, the file's ε_in picks the words, for error text only (`geom_core::FileCoincidence`; `MarginDiag::sized_recourse_in_file`; `FileCoincidence::miss_recourse_in_file`; `geom_brep::certify::recourse_in_file`; `SizedDecision::recourse_in_file`).
  - A size at or below ε_in reads "This {size} is below the file's declared coincidence distance ε_in = X m, so the file does not state it", or "may lie below … may not state it" where only the nearer end is. It ends in the lever plus "re-export … declared below {near} m and tighten below {near/K} m" where a value exists.
  - A miss within ε_in names re-exporting, plus the set-ε-to-ε_in stopgap.
  - `CertifyError::ResidualExceeded` now carries `margin: MarginDiag`.
  - The `reporting-margin-door.sh` gate pins the two new sentence functions; recourse.rs is at 5 sites.
  - DESIGN.md D4 commitment 3 is reworded (the magnitude carrier moved). (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4366, merged): `geom_brep::enters::LeverEscalation`'s `rung` and `diag` are private; read them with `rung()`/`diag()`, re-quote only through `with_diag`, which keeps the gate's verdict. `BooleanError::of_lever_rung(gate, read, rung, diag)` is the one boolean spelling. The dihedral lever-arm decision is told in one shape ("long enough, for how its faces curve, to measure their angle"), with the lever "clearly longer and no face curves tightly there"; pin `validate::tests::the_dihedral_arm_is_told_in_one_shape` (it reads source literals: a natural "long enough … angle … face" wording elsewhere trips it). (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4401, merged): `LeverEscalation::with_diag` is gone. The one re-quote door is `quoting_reading`; ask `re_quotes()` first. A decided arm keeps its verdict only onto a reading of the same rejected sign, and otherwise is returned unchanged. The dihedral arm clause is `geom_brep::DIHEDRAL_ARM_CLAUSE` / `dihedral_arm_clause!()`; compose it, never re-spell it. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4416, merged): `geom_core::lever_recourse(lever, note)` is the one spelling of a lever-alone ending, and `Indeterminate::undecided(subject, ending)` the one "{subject} is undecided: {payload}. {ending}"; compose them, do not re-spell. In `topo::boolean::refusal_routes`, `Ending::Lever` is now `Lever(&str)` (`LeverPass` is gone). Rendered texts are unchanged. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4422, merged): `geom_brep::recourse::RefusedArm::SignCertain` now takes `Option<MarginDiag>`; construct with `SignCertain(None)` unless the decision is a residual miss, and match with `SignCertain(_)`. `certify::definite_miss_in_file` / `Unsized::definite_residual_in_file` are gone; `Unsized::residual_in_file` is the one door. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL: filed `mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel` (P2) on your slate. Ten sweep rows panic in `mfkrh`'s per-op postcondition (orphan surface) whenever topo's scalpel is unified on. It is pre-existing on main and found in PR 4433's review. (ENCL orchestrator)
- 2026-10-09 — Seam note from ENCL (PR 4457, merged at `dcff36e784`): the import-door twins `ending_in_file`, `render_in_file` and `recourse_in_file` are removed. The one body now takes `at: impl Into<ReadAt>`, so the import door is the same call without the suffix: `err.render(file)`, `err.ending(file)`, `decision.recourse(arm, file)`. An in-flight branch that calls a `*_in_file` will fail to compile at merge; drop the suffix. `Unsized::residual_in_file` and geom-core's `sized_recourse_in_file` / `miss_recourse_in_file` keep their names. (ENCL orchestrator)
- 2026-10-10 — Seam note from PIPE S350 (PR 4482): `census-face-walks-skip-torn-hops-silently`'s reviewer-probe bullet is discharged — `n2r2_class7_face_reach_partial_box_and_census_decision` is replaced by the gating row `a_net_poisoned_in_one_channel_has_no_reach_and_clears_no_pair`, and the `CERT-N2 R2 reviewer probes (not for merge)` banner now reads `A described net carrying poison: the reach and box lanes`. The torn-hop half of that row is untouched. Also on your ground: `crates/topo/src/fixtures.rs` gains `poisoned_net(poisoned)`, a described bilinear net with `x` NaN at the chosen points — the one in-crate mint of that net, used by `census` and `n2r1_probes`. (PIPE S350 lane)
- 2026-10-10 — Seam note from ENCL (PR 4504, merged): `geom_brep::recourse::Unsized::LastResort` is renamed `Unsized::Fit`, with the same behaviour, and a new `Unsized::Bound` ends a refusal on a certified upper bound in the kernel-limit last resort at every reading. At the import door, `MissReading::Bound` names the bound. `CertCheck::bounds_a_miss()` answers whether a check is a bound. A table on your ground that refuses on a bound, not a measured miss, should take `Bound`. (ENCL orchestrator)

## 15:50 (2026-10-10)

- Usage back after three days. Merged `origin/main` into the orchestration branch; no conflicts.
- **What moved on main:**
  - D10 (PR 3990) merged. INTENT re-pointed the held rows at the stage that releases each (`72f8c906`).
  - Stage 4 E (`intent/s4-e-glue-on-zero`) released `restatement-derives-each-moved-edges-kind`: "the outline stands for a designer pass". It also released `torn-hops-read-as-absent-across-the-boolean`; the coincidence sites can be converted now.
  - Stage 4 A deleted `boolean/rest.rs` `zip_folded`, so its two `_minting` kills are gone.
  - New row filed on topo by PR 4433's review: `mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel`.
- `offset-held-neighbour-image-…` was orchestration-branch-only, so INTENT's re-homing missed it. It is now `blocked_on: [restatement-derives-each-moved-edges-kind]`, where D2's authority question lives.
- **Ev: "you could do step 2!"** Impl lane `session_01NgLQscEH8hE65YznxiEYwd`, branch `topo/kef-kfmrh-minting-callers`. It moves:
  - `merge_group` onto `kef_describing` with the carried restatement (the reviewer measured 9,910/9,910 certifying; to re-measure at the eps rows; stop if any refuse);
  - the zip's fuse and `slit_zip`'s kill onto chartless transients;
  - the chord join's null face to the placeholder;
  - the blend's carve strips chartless.
- `zip_seam`'s retiring kills stay on `_minting` until choice 3. Privacy and tier 1 (step 4) are not in this unit.
- The old impl lane `session_01KvmfitreFfbxkDUEQMZ5Aw` is archived.

## 18:30 (2026-10-10): hand-back, `status: ready`

**Step 2 stopped on a fork (PR 4562, merged `c0e756b1`, row only).** As briefed, none of the moves could be built without new refusals on sound inputs in the suite. Measured over the whole ci profile at the default eps, 1e-6 and 1e-12:
- `merge_group` through the twin refuses 115 calls, all onto curved survivors. The PR 4204 review's 9,910/9,910 held for planar survivors only.
- Chartless transients strand `Intersection(transient key, neighbour)` edges, because `vouch_move` asks the strand first:
  - the chord join's null face: 8,684 of 43,830 calls;
  - the blend strips: 7 of 9 `mef`s on nearly every call.
- `cut_core`'s kill precedes completion, so re-charting at completion cannot cover it.

The fork is F1 (merge on curved survivors) and F2 (chartless transients against the strand rule). It is recorded on the kef/kfmrh row, with every caller at option (c), staying on `_minting`. Every other option needs the restatement row's kind derivation, or narrows ruling 1. I added one correction to the row: the restatement row was released from the D10 hold, not held.

**Landed this stint** (from 2026-10-06):
- PRs 4091, 4080, 4105, 4099, 4154, 4165;
- PR 3970: the kef/kfmrh rulings (1 = B, 2 = tier 1, 3 = A in outline; fork-log row 76);
- PR 4204: series step 1, keys-only refusals plus describing twins, with the shared door/restater plan;
- PR 4562: step 2's measurements and the fork.

**For the next orchestrator, in order:**
1. **The restatement fork.** `restatement-derives-each-moved-edges-kind` (choice 3's details and D2's prefer-intrinsic authority question) was released by INTENT stage 4 E "for a designer pass". F1 and F2 on the kef/kfmrh row are the same question: how an edge a kill moves gets described. Weigh all three together in one designer round.
   - Ev weakly held designers on 2026-10-06 while D10 changes things, so ask Ev before running them.
   - `offset-held-neighbour-image-…` waits on the same answer.
2. **Series steps 3–4** (absorbing `_minting`, then field privacy, the tier-1 naming check and D1's text) follow that ruling. Two small moves are measured and buildable now (on the row): `split_side` through the twin, 24 of 24; `fuse_by_joint`'s hole arm as a same-key `kfmrh_describing`.
3. **P2 rows, open:**
   - `mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel` (filed by PR 4433's review);
   - `movefac-torn-bodies-fuzz-seed-panics-at-the-door-postcondition`;
   - `a-lone-site-placeholder-has-no-type-of-its-own` (needs designers; held with the rest, as above).
4. **`torn-hops-read-as-absent-across-the-boolean`**: released by INTENT stage 4 E for its coincidence sites (`recl` ladder, `edge_covers`, `parents_distinct_from`, `edge_face_read`). The declared-pair-only sites may leave with `declared-pairs-retire` (F).
5. **The P3 queue**, open:
   - `a-listed-spec-cannot-name-a-fresh-chart-…`;
   - `a-moving-door-carries-minted-rows-onto-an-unminted-face-…`;
   - `a-moving-door-leaves-a-complete-spline-destination-half-minted`;
   - `boolean-unreadable-norm-ends-as-a-kernel-defect`;
   - `face-boundary-walks-spell-the-linked-prelude-by-hand` (back to `open`; its PR landed, and `pcurves.rs` plus the now-deleted `rest.rs` `patch_faces` remain);
   - `kef-minting-clears-a-complete-face-…`;
   - `minting-doors-take-a-callers-description-unasked-…`;
   - `set-face-surfaces-describing-keeps-a-moved-edges-rows-…`;
   - `the-site-mints-plan-reads-the-rewired-loop-whole-…`;
   - `torn-body-refusal-families-beyond-the-six-doors`.
6. **Parked** on INTENT stages 3 and 4: six rows (see `blocked_on`).

Collisions left open by others: PR 4191 (shell, curved mouth, after `rename_loop_surface` went) and PR 3945 (pcert, test file). Both have heads-up comments.

No lanes running; trigger deleted; subscriptions cleared.
- 2026-10-11 — Seam note from ENCL (PR 4538, merged): C2 limb 2 (`ssi_hull_sup`, `ssi_hull_sup_chart`) now subdivides its Bernstein composite before refusing. It stops when the whole-carrier bound clears ε, when a break value is past the band, after two rounds that set no new lowest bound, or when the budget runs out (`SSI_HULL_WORK` 4096 spans recomputed, `SSI_HULL_CUTS` 1024). It reads the limb on the lowest round's hull. Two new refusals: on the plane × NURBS arm, `SsiLimb::HullValueChart` → `CertCheck::PlaneNurbsHullValue` (Bound ending: the carrier against its pcurve's surface point bounds the miss from above), and on the analytic arm, `SsiLimb::HullValue` → `CertCheck::AnalyticBreakResidual` (Fit). Refusals that used to read as a loose hull bound can now read as a measured miss, or certify. (ENCL orchestrator) For topo: `AnalyticRung3Refusal` now carries `Rung3Limb { HullSup, Tube }` with a total `check()`, and `AnalyticRung3Refusal::check` is gone. `validate.rs` already reads `limb.check()`.
- 2026-10-11 — Seam note from ENCL (PR 4612, merged): seven geom-brep Displays now say "is undecided" where they said "is too close to call": edge_nurbs, newell, nurbs_iso, offset, offset_meters (now "whether this face can be offset is undecided"), and ssi's `Escalated` and `CertificateEscalated`. Tests that assert those sentences must use the new words. (ENCL orchestrator)

## 2026-10-11 — P2, and the second priority-seam cut (Ev, in chat)

No P0 or P1 row was left: the arena corruptions that kept the track at P0 closed with #3160 and #3161. TOPO measured 74.5 budget points against 30. It drops to P2 and keeps the Euler surgery doors: 12 rows, 30 points. The four P2 rows are its spine. `set-face-surfaces-describing-keeps-a-moved-edges-rows-on-a-kept-chart` was priced M at the cut. Moved, with ids unchanged and a dated section on each row:
- to the new TOPOTAIL (P3, `work/topotail/`): 26 rows (20 open, 6 parked), covering torn records, refusal recourse, cost and hygiene; its log lists the ten rows priced at the move;
- to PROBE: `merge-faces-should-panic-rows-on-a-debug-assert-fail-in-release`, `kef-and-kfmrh-fuse-roundtrip-skips-are-admitted-per-kind`, `revert-review-residue-test-shape-and-row-text` and `census-face-walks-skip-torn-hops-silently`;
- to WALKS: `face-boundary-walks-spell-the-linked-prelude-by-hand`.
- 2026-10-11 — Seam note from ENCL (PR 4616, merged): `geom_brep::OffsetFitError::Elevation` is removed. offset_fit no longer raises degree-1 directions at f64; it raises them in the interval ring with `PatchSpans::elevated`, from the exact degree-1 partial. Its Display arm, its recourse row, the topo sample, `validate`'s arm and its editor-core concision-roster row are gone. A multi-span degree-1 direction refuses `PatchBound(Degree1Crease)`, as the C¹ gate already did. (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4629, merged): `geom_core::Indeterminate::ending` now carries its margin kind's lever. A straddling enclosure that is not a terminal sliver gets "subdivide the parameter box for a tighter enclosure, or …". An unreadable margin with no reader's note (a build) gets "check the operation's inputs upstream, then …". `ending_noted(levers, note)` (at-rest and import readers) keeps the reader's note and adds no inputs lever. `under()` is byte-identical except on a terminal sliver, which no longer offers subdivision. Whole-escalation renders take the one undecided shape: `cause.undecided(subject, cause.ending(recourse))`. (ENCL orchestrator)
- 2026-10-11 — Seam note from ENCL (PR 4675, merged at `e423573ba9`): a new `Rung3Limb::HullValue` (a break's measured miss) joins `HullSup`/`Tube`; `test_support_samples` and `analytic_rung3_at_rest` carry it. mfkrh evidence was added to `mfkrh-leaves-an-orphan-surface-under-the-per-op-scalpel` (14 sweep rows hit `OrphanGeometry`, plus `rim_dim_review_probes::silent_fixed_predicates_scale_linearly`). (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4925 merged. ε now has a floor: geom-core `tolerance::SESSION_BOX_EXTENT` = 1 km and `EPS_MIN` = box · 2⁻⁵² ≈ 2.2e-13 m, per D4 ¶4 (Ev, PR 4836).
  - Every door that sets a run's ε refuses below it. `tolerance::EpsFloor` is the one wording of the refusal.
  - `Band::offer_deciding(m)` is the one offer rule: no tighten offer at or below ε_min. Tests that predict an offer should call it rather than restate `|m|/K`.
  - At CI's 1e-12 row, every zero-band offer now withholds.
  - A run below the floor (for example `CAD_TOLERANCE_EPS=1e-14`) is refused. Outside geom-core it silently falls back to the default; that is filed on SCALAR. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4943 merged. A sized decision's ending now depends on one classification of the reading, `MarginDiag::shows` (geom-core): Offer, NoSize, Floor, Unresolved, Past or Unreadable.
  - The decision's note (`SizedWords::no_size`, renamed from `at_zero`/`otherwise`; geom-brep `NoSize`, renamed from `AtZero`) appears only on NoSize: an exact zero, the refused side, or a theorem.
  - A positive reading below the floor gets the one `floor_note` sentence.
  - A reading that touches or straddles zero gets the lever alone.
  - The import door gives its sentence plus the lever, and never a decision note.
  - PR 4855's rejected-sign filter is gone.
  - New sized decisions take `no_size:`.
  - Tests that predict an ending should call `MarginDiag::sized_recourse`, not restate the rule. (ENCL orchestrator)
- 2026-10-13 — Seam note from ENCL: PR 4766 has merged. It covers the sweep slice of the undecided-wording sweep (sweep crate endings by decision kind), and geom-core now has `Indeterminate::lever_ending` as the one lever-only-at-build ending. Lever-only decisions (angles, cos/sin, winding, form selection, gauges, walks) end through it. Do not compose `lever_recourse` + the unreadable note by hand. (ENCL orchestrator)
- 2026-10-13 — **Seam (ENCL):** PR 4976 merged. Every geom-brep Zero-arm payload (`CertifyError`, `TorusConvention::refused`, `MeterError` NormalFloor/CurvatureHeadroom) now reads "is not shown … (margin {:e} m)". Whether a reading shows no size is left to the ending (`MarginDiag::shows`). A row PR 4976 filed on this slate asks for the same idiom on this ground. (ENCL orchestrator)
- 2026-10-14 — Seam note from CLEAVE: CLEAVE took P1 `reverting-a-slit-body-overlaps-its-coincident-edges-wedges-and-passes-every-tier` (lane `cleave/revert-repairs-coincident-edges`), since this slate has no orchestrator and the slit form is CLEAVE's.
- 2026-10-14 — **Seam (ENCL):** PR 5101 merged. At rest, one definite refused reading ends one way whichever arm routes it: `StoredDefinite::Lever` gives the lever plus the note; `Contradiction` gives `KERNEL_OR_FILE_DEFECT_ENDING`, at rest and at the door past ε_in. `topo` `sectors.rs` and `recl.rs` `SizedWords` literals now pass `RefusedReading::AsShown` (no behaviour change). (ENCL orchestrator)
- 2026-10-15 — CLEAVE's PR 5106 closed `reverting-a-slit-body-overlaps-its-coincident-edges-wedges-and-passes-every-tier`. The ∖ finish reads the result's wedges on B's coincident lines and refuses where they overlap; `revert` and the void door refuse structurally. Re-pairing is still owed: `revert-re-pairs-the-sheets-on-a-line-where-coincident-edges-meet`.
- 2026-10-18 — Seam note from FUSE, which closes (`docs/doc-ledger/fuse-leaves-the-tracker.md`): the merge door's `merge-door-bend-ending-takes-the-first-order-lever` and `a-joined-finisher-mints-the-whole-body-twice` (`merge_faces.rs`) moved here by `git mv`, ids kept and bodies unchanged but for re-pointed `work/fuse/` citations. (FUSE close lane)
- 2026-10-19 — CLEAVE: 4795 merged (Ev ratified that the material decides the edges where more than two sheets meet on a line). `revert-re-pairs-the-sheets-…` and `subtracting-a-glued-tip-…` are unblocked.
- 2026-10-19 — (NURBS orchestrator, seam note) **NURBS build C will add a section door that takes a caller-minted `ChartedNurbs`.** On shelling, `topo::offset_derive`'s `pair_section` and `plane_section` re-mint a fresh `ChartedNurbs` per wall per section through `Section::of` and `PlaneSection::of` (`ssi/pair.rs:127`, `ssi/plane.rs:198`): 17 mints for 4 distinct walls, each one forming every cell via `chart_speeds`. The change mints each wall once per operation in `offset_derive` and passes it to the section doors. It is bit-identical, and the caller owns the lifetime, not a cache. Expected to take most of shelling's 23% whole-cell bucket, which brings the slow rows under 2× pre-4954. The PR names this seam. Tell NURBS if `offset_derive` is mid-change on your side.
- 2026-10-26 — (tracker sweep) `subtracting-a-glued-tip-reverts-its-edge-on-face-line-into-the-rider-form` closes as fixed. The Boolean's slit parting builds the row's own construction in slit form, which passes tier 3′ (`a_face_inside_an_edges_wedge_refuses_at_tier_3_prime.rs`, `a_glued_tip_subtracted_with_its_records_passes_tier_3_prime`), and tier 3′ refuses the rider form. The re-pairing stays on `revert-re-pairs-…`. The plan's slate and order now name the live rows; the old ones named seven rows that have all closed.
- 2026-10-26 — (fold) PIPE folds into TOPO (Ev, in chat). PIPE's two live P1 rows, `topo-shared-cores-hosted-in-one-half` and `S5` (parked on it), move here by `git mv`, ids kept. Three closed rows come with them because live rows cite them in their text: `S14` (Ev's no-panic ruling, quoted in full), `S350` and `described-net-two-state-reads-hand-a-poisoned-net-the-described-arm`. PIPE's other five closed rows are deleted and the `refs:` entries naming them pruned; `work/pipe/` paths in prose now point here. `docs/doc-ledger/pipe-leaves-the-tracker.md` is the record.
- 2026-10-26 — (split) With PIPE folded in, TOPO measured 59 budget points against 30 and splits on its priority seam. To the new RESTATE (`work/restate/`, P3, 26 points), by `git mv` with ids and bodies unchanged: the describing-door family, eleven rows — `kef-and-kfmrh-across-keys-want-a-describing-door-or-reordered-callers`, `restatement-derives-each-moved-edges-kind`, `set-face-surfaces-describing-keeps-a-moved-edges-rows-on-a-kept-chart`, `the-describing-door-refuses-a-wall-re-charted-reversed-in-u`, `a-listed-spec-cannot-name-a-fresh-chart-a-neighbour-keeps-the-old-key-of`, `set-edge-curve-scans-the-edge-arena-per-call`, `a-moving-door-carries-minted-rows-onto-an-unminted-face-and-half-mints-it`, `a-moving-door-leaves-a-complete-spline-destination-half-minted`, `kef-minting-clears-a-complete-face-whose-merged-loop-it-cannot-chart`, `minting-doors-take-a-callers-description-unasked-where-the-new-face-keeps-the-key` and `the-re-basing-gate-reads-a-derived-image-where-the-mint-read-the-stored-one`. They share one question (how a door that moves or mints an edge describes it and which rows travel with it), and the plan already ran them as one designer-first thread. To the new CORES (`work/cores/`, P1, 5 points, PIPE's band 4500–4599 carried on): PIPE's `topo-shared-cores-hosted-in-one-half` and `S5`, which are about the boolean and split engines as one pipeline, not about the Euler doors. TOPO keeps its four P2 rows, the endings and the driver lift, and the cost and hygiene rows: twelve rows, 28 points. Code comments and prose citing `work/topo/<row>` for the moved rows now cite their new directory.
- 2026-10-26 — (easy-fixes lane) Closed `split-param-not-interior-zero-arm-prints-no-margin`: the Zero arm prints its margin and claims no size.
- 2026-11-02 — **Seam (BOXES):** PR 6336 retires the split gate's own torus arm (`gate_face_reach`/`torus_window_reach`, K name `split_gate_torus_ring`); dated notes on the rows here that cite them. (BOXES orchestrator)
- 2026-11-02 — **RESTATE merged into TOPO.** Under the budget rule of 2026-11-02 (only dispatchable P0, P1 and unbanded rows count) RESTATE had fallen far under budget, and its charter is one story with TOPO's. Its 11 item files moved here by `git mv`, ids and bodies unchanged, each with a dated note; its plan is folded into `plan.md` and its charter, `paths` and `keep_out` into `program.md`, and its directory left the tracker (`docs/doc-ledger/restate-leaves-the-tracker.md`, which names the SHA its log is recoverable at).
- 2026-11-02 — **TOPOTAIL merged into TOPO.** Under the budget rule of 2026-11-02 (only dispatchable P0, P1 and unbanded rows count) TOPOTAIL had fallen far under budget, and its charter is one story with TOPO's. Its 28 item files moved here by `git mv`, ids and bodies unchanged, each with a dated note; its plan is folded into `plan.md` and its charter, `paths` and `keep_out` into `program.md`, and its directory left the tracker (`docs/doc-ledger/topotail-leaves-the-tracker.md`, which names the SHA its log is recoverable at).
- 2026-11-20 — (tracker sweep) **PROBE merged in.** It held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size). Its 18 live rows moved here by `git mv`, ids and bodies unchanged, each with a dated Moved note; its charter and plan are the `## From PROBE` sections of `program.md` and `plan.md` (`docs/doc-ledger/probe-merges-into-topo.md`). (tracker sweep)
- 2026-11-25 — Note from the CONTACTHOLD close (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): 3 rows moved here by `git mv`, ids unchanged, each with a dated Moved note: `a-curved-merge-group-with-a-dangling-seam-refuses-as-period-closure`, `a-fold-step-glues-a-pair-its-door-reads-in-band`, `census-arena-walks-read-a-torn-record-as-absent`. (tracker sweep)
- 2026-11-25 — Also from the CONTACTHOLD close: `census-face-walks-skip-torn-hops-silently`, a strict subset of the arriving `census-arena-walks-read-a-torn-record-as-absent`, is closed as merged into it. (tracker sweep)
- 2026-12-04 — **Filed (EMBEDCORNER, `embedcorner/arc-overlap-tie`, PR 8189's review NOTE-3):** `revert-refuses-coincident-lines-but-reverts-coincident-arcs` (P2). `Body::revert` refuses coincident lines but reverts the curved keel's slit half, so `subtract(brick, half)` builds a cavity whose two arcs' wedges overlap. Tier 3′ now refuses it (`census::curved_overlap_sides`), but the door still ships it.
- 2026-12-04 — **Closed (EMBEDCORNER, `embedcorner/arc-overlap-tie`, PR 8189, by ruling):** `revert-refuses-coincident-lines-but-reverts-coincident-arcs`. ∖ refuses coincident arcs before it reverts (`RevertError::CoincidentArcs`, new variant); `Body::revert` stays structural, and a tied reversed pair still refuses at tier 3 `HigherOrder`, as on main. The row's closing section names what is left.
- 2026-12-05 — (ONEROUND orchestrator) **A question on this program's ground is with Ev as PR 8277**: whether every edge with no locus of its own (a null joint between two vertices at one point; a self-loop whose curve has not arrived) is the carrier-less `CurveGeom::NullScaffold`, and `EdgeCurveSpec::self_loop_circle_at` is retired. It was found by ONEROUND's `box-certify-ask` (PR 7272): the placeholder circle reaches 2 m past its vertex, so a body at the box's +x face no longer builds once certification asks the box. The unit's row is `work/oneround/an-edge-with-no-locus-of-its-own-has-no-carrier.md`; it would change `mef`/`mekr`'s mints, `fuse`, `NewCurve::spec`'s `Chord` arm at a one-vertex site and the chord sugar. Move the row here if this program takes it.

## 2026-12-06 — pickup (TOPO orchestrator)

Picked up the track (`status: active`). Fable's usage is out; Ev, in chat: run everything on Opus, dual reviewers and designers included, and wait for Fable (06:00 Pacific) only for especially tricky work. So no second-reviewer draws or rows this sitting (`docs/SECOND-REVIEWER-PROTOCOL.md` rule 12), and a design fork's Fable seat is filled by Opus and recorded as such.

- **Banded the nine unbanded rows** (they were 27 of the 37 load points): `the-merge-reads-two-planes-beside-the-face-pair-door-…` P1 M (two readers of one relation, in the merge every boolean ends in; weighed with the fold/merge fork below); `a-cap-normal-reads-the-height-s-width` P2 M (interval propagation); `a-unions-stacked-coaxial-walls-…` P2 M (non-maximal output by member order); `boolean-coincidence-route-still-holds-…` P3 M and `the-re-basing-gate-reads-a-derived-image-…` P3 M (refusal shape; a refusal asymmetry, no wrong answer); `bit-identity-doc-…` P4 E; `declared-pair-verdict-…` and `plane-orientation-offers-no-tolerance-…` P4 E (both likely moot since stage 4 F retired declarations: re-read before working); `topos-unit-tests-recompile-…` P4 M (suite cost).
- **Dispatched, tiers named at spec time:**
  - `a-torn-body-fuzz-seed-panics-in-wedge-reach-…` (P1 M), branch `topo/wedge-reach-torn-half`: single FULL review on Opus 5.5 (a fix at the right layer of a torn-body walk carries real correctness risk; Fable out, Ev authorized Opus).
  - `boolean-unreadable-norm-ends-as-a-kernel-defect` (P1 E), branch `topo/unreadable-norm-is-poison`: single STYLE review on Opus 5.5 (a route and a variant; read-and-believe).
  - `a-merge-flattens-interior-vertices-it-never-re-reads` (P1 M): probe lane first, branch `topo/merge-flatten-probe`, as the row asks. Its measurement goes to the designers of the fold/merge fork (`a-fold-step-glues-a-pair-its-door-reads-in-band`, with `the-merge-reads-two-planes-…`), who are dispatched when it reports.
- 2026-12-06 — **PR 8526 (`boolean-unreadable-norm-ends-as-a-kernel-defect`): fix pass in, merging.** Taken: the render names the datum (`PoisonedDatum`), both gate rows pin variant, datum, predicate, pair and text through one helper, ∞ is shown unstorable (axes normalise, so the ∞ case was dropped), the row closed and the SEAL/ENCL rows corrected. Declined as too large (19 consumers in 16 files): the typed split of the ladder's unreadable datum, filed as `the-plane-ladder-names-no-unreadable-datum-in-its-error` (P3 M). Census sites checked: tier 3′ runs only over a battery-clean body, so no class row. `gate ok` is red on one python row, `test_binding_census::test_every_curated_name_is_bound_or_listed` (`['OpenPath'] != []`), inherited from main's `d4929fc1c2` (PYDOOR); annotated on the PR and noted on PYDOOR's log. Merged over it per the inherited-red rule.
- 2026-12-06 — **The merge probe confirmed a live wrong answer; P0.** `Body::merge_coplanar_faces` merges a faceted bump whose interior stands up to 12.1ε (past Kε) off the kept plane, deletes those vertices, and the result validates (identical at all three ε rows; numbers on `a-merge-flattens-interior-vertices-it-never-re-reads`). Re-banded P0, `design: true`. Filed `a-merge-refuses-a-drifting-class-with-the-kernel-defect-wording` (P3 E; the dome case's wrong blame) and, on IMPORTGATE's slate, `import-one-record-refuses-an-under-eps-faceted-bump-in-band` (P3, unjudged). The chain probe's merge rows measured nothing (note on the fold row).
- 2026-12-06 — **Design fork dispatched: glued-class reads** (the fold row, the merge row, `the-merge-reads-two-planes-…` as one fork). Draw: 63 (< 86, three designers), 122 (seat C is the Fable seat); recorded on `analysis/design-fork/glued-class-reads`. Fable is out and Ev asked for Opus throughout, so all three seats run Opus 5.5. No fix lane until the designers agree or the split goes to Ev: what the fix reads is the fork.
- 2026-12-06 — PR 8526 (`boolean-unreadable-norm-…`) reviewed: APPROVE-WITH-FIXES; the row's premise was stale (`PlaneRung::Norm` is a negative arm now; the operand NaN reaches the Parallel rung at `gate_maximal_faces`). Fix pass running, including a typed split of the ladder's unreadable margin so the poison has one spelling.
- 2026-12-06 — **Glued-class fork: agreed, with Ev as `[ev]` PR 8544.** After one round all three designers recommend the same rule: an act leaving faces on one record reads every cell it moves and acts only where SOME record the class wears holds them all within ε. It is minted at `OneRecord` only, refuses typed otherwise, and blames the input. A withdrew "every record" once the probe's follow-up measured it refusing the 0.9ε bump (max D 7.8ε against a min D of 0.9ε). Every built fold scene leaves each point at most 0.96ε from its plane, so the fold row's scenes are not wrong answers. The PR edits three sentences of `docs/DESIGN.md` (`[verdicts.closeness]`, `[coincidence.door]`, `[verdicts.consumers]`), and the fork-log row's first half rides it. A background poll waits on Ev's comments there.
- 2026-12-06 — **P0 fix lane dispatched before Ev rules** (stacked on `topo/ev-glued-class-reads`, branch `topo/glued-class-read`): the designers are unanimous and the row is a live wrong answer, so it builds now and merges only after Ev rules. Tier: **dual review**, both on Opus 5.5. The reason is an architectural change to the coincidence token every glue mints through. Fable is out and Ev asked for Opus, so under `docs/SECOND-REVIEWER-PROTOCOL.md` rule 12 there is no draw and no row.
- 2026-12-06 — **Filed and dispatched: `the-n-ary-folds-build-or-refuse-turns-on-member-order`** (P1 M, design). It was split off PR 8544, whose designers agreed it is separate. Draw: 242 (two designers), 247 (seat A is the Fable seat), recorded on `analysis/design-fork/fold-member-order`; both seats run Opus 5.5.
- 2026-12-06 — **Member-order fork agreed and with Ev as `[ev]` PR 8547**, stacked on 8544. Both designers recommend deciding each glued class over the n-ary operator's members once, before the fold, with 8544's reading, and keeping the first-listed qualifying record. The class's faces wear that record for every reading the fold makes. Rank is offered as the alternative tie-break. Measured on `topo/fold-order-probe` @ `664c846a55`: on the lever scene, order today decides both build-or-refuse and the face count (one order builds 7 faces where the rest build 6). A correction found while weighing it is now on 8544: a definite class with Zero links refuses because which link to leave unglued would be a guess, not because no valid body exists. The fork-log row's first half rides 8547. A background poll waits on Ev's comments.

## 2026-12-09 — PR 8543 merged; 8544/8547 answered

- PR 8543 (wedge_reach torn half): the Opus FULL review approved with fixes. Its probe logged no `holds_loop` miss on a healthy body across topo/sweep/step-import, and both mutants red the rows. Fix pass @ 7d9b80206b: widened the filed row (P3 M) with the missed drop sites and the related scope; `edge_faces` now reads each half once; one shared sheet builder. Merged as 7f6c868da7. The P1 torn-body fuzz row is closed.
- PR 8544: the three designers converged in two rounds on Ev's ε question. Within one act, the read is the moved face's own description against the kept one over its region (reading vertices alone leaves 2ε). The bound is per operation, read through lineage, which also settles 8547's order question. Drift across operations is Ev's call ((a) state the bound per operation, (b) sticky, (c) a kept-record preference). DESIGN is updated, and the answer is posted. Rounds: ~/.local/share/cad-work/df-glued/rounds.log.
- PR 8547: the history lane found that the DESIGN order sentence reflects the last resolution (PR 4323, then D′ 5494, then 5737) and that the code drifted; posted on the PR.

## 2026-12-09 — P0 lane stopped at the curved-region finding

- PR 8550 @ 0e56a004fe: the region clause, as built, reads every curved pair `Unread`. That refuses 38 closure rows (cylinder, sphere, torus); no plane row moved. Ruling: option 2. Bound the curved pairs over the region in closed form (cylinders via `cylinder_pair_data`/F40, spheres, coaxial tori), which is what 8544's text already says, so it is no new fork. Lane resumed.
- The lane filed the per-operation lineage half of 8544 as P1 `one-operation-compounds-its-acts-class-reads`.

## 2026-12-09 — PR 8550 review tier

- PR 8550 (`topo/glued-class-read`, the P0 class reading) @ d6d99c79e6: letter **H**, tier **DUAL**, a concurrent pair. Reason: it changes the coincidence token every merge and glue mints through, and it adds closed-form displacement bounds per curved kind. A missed unsound bound would let geometry move silently, and the change is hard to unwind later. Fable's limit has reset, so this runs under SECOND-REVIEWER-PROTOCOL as written: R1 is Fable and R2 is drawn.

## 2026-12-09 — PR 8550 dual review in (arm FF, draw 89)

- Both reviews say APPROVE-WITH-FIXES. The union fix list went to the implementer; it is at ~/.local/share/cad-work/topo-rv8550/fixlist.md. MUSTs:
  - the origin-census slow-set red (`mint`), which is this PR's;
  - the plane arm sampling curved edges (a rim 1.05ε off mints);
  - the cone bound being unsound for directed axes;
  - pinning the refusal side with rows killed by mutants;
  - the kernel-defect wording still reachable at the band edge.
- The record is on `analysis/second-reviewer/topo-glued-class-read`; a blinded coder is running.
- Ev has not answered on 8544 or 8547 yet. 8550 merges only after 8544 lands.

## 2026-12-10 — PR 8550 fix pass in; hand-back (ready)

- **PR 8550 fix pass at 4929905701.** Every MUST and SHOULD is done, except MUST 5, which took the fallback: the texts now say the mint and the gate can disagree at the band edge, and row `a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate` is raised to P1 (on the 8550 branch).
  - The mutant-to-row table is in the PR body. Every mutant the reviews named is killed.
  - The three-ε fast sweep is green (11 751 tests), and so is the closure lane.
  - `test (kernel)` is red only on three base reds that have open rows.
  - Filed `work/green/main-red-step-import-perf12-census-goldens-at-1e-9` (P2 E, unverified on main).
- **Holding:**
  - 8550 merges after Ev rules on 8544, which carries its DESIGN text. 8550's DESIGN hunks are identical to 8544's.
  - 8544 asks Ev whether the bound is per operation or a fork across operations.
  - 8547 asks Ev to confirm the history (the text is his last ruling; the code drifted).
  - No Ev reply since 12-09 14:48Z.
- **Rows coupled to that ruling, not dispatched:**
  - P1 `one-operation-compounds-its-acts-class-reads` (8544's lineage half, filed on the 8550 branch);
  - P1 `the-n-ary-folds-build-or-refuse-turns-on-member-order` (8547);
  - P1 `a-fold-step-glues-a-pair-its-door-reads-in-band` (likely closed by 8550, since the fold step now refuses `ClassUnheld`; check after merge);
  - P1 `the-merge-reads-two-planes-beside-the-face-pair-door-…` (merge_faces.rs, coupled with 8550);
  - the P1 band-edge row above.
- **Next sitting:**
  - On Ev's answer, merge 8544 (add fork-log row 8544's second commit, all designers Opus 5.5) and 8547 (likewise).
  - Merge 8550 once main is merged in and `gate ok` passes on the base reds, or the open rows have cleared them.
  - Then work the P1 rows above, in that order: band-edge, lineage, member order, two planes.
- The track goes back `ready`: P2 and lower rows are dispatchable, but every P0 and P1 row waits on Ev or on 8550.

## 2026-12-10 — Ev ruled; 8544, 8547 and 8550 merged; P1 dispatch

- **Ev ruled on 8544, 2026-12-10:** option (a), the bound is per operation. Cross-operation drift is filed as a P3 design row: neither sticky records nor a kept-record preference; it would need "more information along than one record".
- Ev merged 8547 into 8544's branch. 8544 merged at 6da113d7ee, with both fork-log rows completed.
- **PR 8550 (P0) merged at ce57ce8209.** `gate ok` was red only on three slow-set rows inherited from main, each annotated on the PR with its open issue.
- **Closed:**
  - the P0 `a-merge-flattens-…`;
  - P1 `a-fold-step-glues-a-pair-…` (answered by the class reading);
  - `main-red-offset-axial-…` (the census no longer names the file).
- **Dispatched, three lanes on Opus 5.5:**
  - **Lane L** (`topo/op-lineage-class`): P1 `one-operation-compounds-its-acts-class-reads` together with P1 `the-n-ary-folds-build-or-refuse-turns-on-member-order`. Both touch nary.rs/ops.rs and one ruling covers them, as 8547's clause plus 8544's lineage sentence. Tier: DUAL, letter H, because it changes what every n-ary fold and Boolean output merge reads.
  - **Lane E** (`topo/band-edge-cert`): P1 `a-cell-the-class-reading-holds-at-the-band-edge-escalates-its-certificate`. Tier: single FULL review, because it decides where two instruments meet at the band edge, a correctness risk.
  - **Lane P** (`topo/merge-face-pair-door`): P1 `the-merge-reads-two-planes-beside-the-face-pair-door-…`. Tier: single FULL review, because it changes which verdict the merge's grouping reads.

## 2026-12-10 — Lane L handed back: PR 8925 under dual review on Opus

- **Lane L** opened [PR 8925](https://github.com/evgunter/cad/pull/8925), frozen for review at `6e8c7be50c`.
  - The n-ary fold reads each class once across the members (`one_description_per_class`, `mint_across`), keeps the first-listed record that holds, and refuses with `NaryRefusal::Class` before any step otherwise. The Boolean glue no longer acts: the output merge reads each class once on the untouched result. `ClassOffer` is gone.
  - Measured: n-ary builds alike in every member order of every scene; the stairs refuse alike in 24 of 24 orders.
  - Its one red CI row is the fan-mev euler row, an inherited main red (`work/green/main-red-the-fan-mev-…`). It is selected because the diff touches euler.rs.
  - Disclosed for review: the worn-outside census of `[topo.one-record.kept]` against "first-listed" in `[operations.operators]`. Filed P2 `a-second-act-in-one-operation-reads-the-firsts-output`.
- **Review:** the protocol draw was 163 (FF), but both Fable reviewers hit the Fable limit on their first request (it resets 2026-12-14). Per Ev's standing instruction they were re-run on Opus, as an OO pair with unchanged briefs. The record is on `analysis/second-reviewer/topo-op-lineage-class`.

## 2026-12-10 — Lane E handed back: PR 8924 under single FULL review; 8925 in its fix pass

- **Lane E** opened [PR 8924](https://github.com/evgunter/cad/pull/8924), frozen at `2c65ce39da`, with `gate ok` green.
  - The class reading now reads each moved cell with the write gate's own instruments: `implicit_residual` for vertices and samples, and the new `ScalarLanes::edge_within_band` for each certified edge. A refusal at the gate is a kernel defect again; the hedged texts are restored.
  - Across the half-dome grid at three ε, nothing refuses `OneRecordUncertified`.
  - Filed P2 `a-merges-planar-join-re-reads-a-held-vertex-through-the-chord-it-mints` and P3 `the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs`.
  - Review: one Opus FULL reviewer.
- **8925:** both Opus reviews gave APPROVE-WITH-FIXES with no MAJOR. The adjudicated fix list went back to lane L's implementer. The README worn-outside census gives way to DESIGN's "first-listed": git blame shows it was written by 8550's implementer commits, never ratified by Ev.

## 2026-12-11 — 8925 merged; lane P's PR 8935 sent back to tighten the door before review

- **[PR 8925](https://github.com/evgunter/cad/pull/8925) merged** at a2462a4410, annotated with its inherited fan-mev red.
  - The fix pass did every MUST and SHOULD except MUST 3 (a real-Boolean row). That one is argued unreachable: every real-Boolean scene tried refuses at the classifier before the merge runs.
  - The worn-outside census is gone, so first-listed governs.
  - Closed `one-operation-compounds-its-acts-class-reads` and `the-n-ary-folds-build-or-refuse-turns-on-member-order`. Lane L's clone and target are reclaimed.
- **Lane P opened [PR 8935](https://github.com/evgunter/cad/pull/8935)**, `gate ok` green.
  - Routing the merge through the face-pair door makes six valid apex splits refuse at three ε. These are random base 2 of `split_through_an_apex`, a slow-set row the gate did not select.
  - The cause: the door bounds two planes' displacement over the ball enclosing both faces, while the class reading reads the faces' boundaries. That is one fact read two ways.
  - Ruled here, not taken to Ev: the row's PR 7140 condition is a valid class newly refusing, and the cause is an instrument, not a design choice. `[coincidence.door]` (Ev, 8544) reads "over the region each face covers". The geom-core consumed-extent clause defines the reach as the face's region read as its cover, with the ball only its payload.
  - Lane P is tightening the door's plane arm to one boundary reader, shared with `worst_cell`, in the same PR. It will measure every door consumer, then go to a single FULL review. If the tightening proves unsound, it hands back with the evidence and the question goes to Ev.

## 2026-12-11 — 8924 merged

- **[PR 8924](https://github.com/evgunter/cad/pull/8924) merged** at dcddfa55af. `gate ok` was green with no inherited reds.
  - Fix pass: the gate and the class reading now share named readers (`geom_brep::edge_operand`, `attach::edge_sample_residuals`), and the defect texts list the readings the class does not take, once.
  - Rows added: an `EdgeUnread` row. Valid planar input does reach it: a half disc offered a plane tilted just past ε.
  - The `no_samples` row proved unbuildable: the reader bounds from above, so a sample can only beat it by rounding. Filed P3.
  - Moved the `bounds-allowlist` pin for within_band.rs from 8 to 10, argued in the entry.
  - Closed the P1 band-edge row; the chord reading is its own P2.
- Lane P was told to build its shared door reader on 8924's `worst_cell`.

## 2026-12-11 — 8935 merged; P0 and P1 done; hand-back

- **[PR 8935](https://github.com/evgunter/cad/pull/8935) merged** at 2ff36e5fe9, with every CI job green and no inherited reds.
  - The review was one Opus FULL reviewer. It found two MAJORs: claimed mutant kills that did not happen, and `pair_door_reading_over` trusting a caller's bound.
  - The fix pass did every MUST and SHOULD:
    - five rows, and every mutant now kills;
    - `FacesReach` is built only from geometry;
    - one `PlaneGap` and one boundary walk, shared with `worst_cell`;
    - the grouping holds `Continuation`.
  - MAY 9 (min of the two bounds) was not done: it would loosen moved-face scenes without measurement.
  - Closed the P1 merge-door row and HONEONE's `the-face-pair-doors-plane-displacement-is-read-over-the-ball-not-the-faces`. Filed CHARTTAIL P3 `chart-region-reads-two-planes-over-two-faces-…`.
  - A side effect is noted on BOXFINISH's `an-unproven-plane-pairs-recourse-follows-operand-order-under-the-term-budget`: its editor-core scene now reads OneConstruction in both orders, the cause that row calls right.
- **The P0 and P1 rows are all closed.** The track is handed back as `ready`. P2/P3 rows remain dispatchable: the second-act sweep, the margin-ladder behaviour change, the minted chord, the re-chart cost, and the class reading's untaken limbs.
- **Fable was out from 2026-12-10, resetting 12-14.** Every review this stretch ran on Opus, per Ev's standing instruction. 8925's dual pair was OO and uncoded.
- 2026-12-11 — (ONEROUND orchestrator) Note for TOPO: an overlap, found after the fact. ONEROUND was building the one-record rule on `oneround/ev-one-record-per-set` (PR 7926, approved by Ev 2026-12-02; unit PR 8330) when `[topo.one-record]` landed on main (PRs 8544, 8550, 8925, 8924). ONEROUND's unit is retired; nothing of it merges. Its lane measured its bodies on main and is opening one PR against main (`oneround/one-record-rows-on-main`) that pins main's answers on them and files what it found true of main on the owning slates, some on yours: an edge stored as the intersection of two nearly parallel planes (the walled body's A∖B, edge 3v5); a torus class read over both whole tori (`ClassUnheld` Definite at 2.0e-8 for a face under 2ε off); the revolve's untyped refusals for an unheld class; and a design row for what Ev approved on PR 8220 and main does not do (a Boolean that glues before it computes: a wedge tilted ±0.5ε and a hundred-deep tool refuse `CornerBound` on main). The comparison is in `work/oneround/log.md`, 2026-12-11.

## 2026-12-13 16:35 UTC: note from BOXFINISH — an approximating face's certificate moves to its slot

BOXFINISH has dispatched `work/boxfinish/an-approximating-faces-certificate-sits-on-its-slot-and-is-read-by-its-support.md` on branch `boxfinish/approx-slot`. It implements `[ev]` PR 9095:
- `Surface::Approx` stops holding its `OffsetCertificate`. The certificate moves to the face's surface slot (`topo/src/geometry.rs`), as `T::Carries<…>`.
- `SurfaceImage`, `ApproxSurface::map_scalar`, `OffsetCertificate::rounds` and `carrying_rounds` go.
- `topo::validate` reads the certificate by its support, as O5 says.

Touched ground: `geom/src/surfaces/approx.rs`, `topo`'s slot, validator, `copy_out` and `transform`. A live row of yours that relies on the certificate being on the surface value is coupled; say so on the PR.
- 2026-12-23 — (tracker sweep) WALKS closed; `three-unread-arms-lost-their-lone-ring-witness` (P3, M), `unclaimed-half-edge-reads-the-3532-table-does-not-list` (P3, M) and `void-birth-marking-at-insert-void` (deferred) moved here by `git mv` (`docs/doc-ledger/walks-leaves-the-tracker.md`).
- 2026-12-23 — (tracker sweep) ORIGIN closed; `a-live-spliced-into-another-body-is-caught-by-nothing`, `body-split-root-stops-at-a-parent-an-output-stage-killed` and `split-root-refuses-typed-a-cycle-the-taxonomy-says-panics` moved here by `git mv`, with `provenance.rs`, `source_walk.rs`, `readback.rs` and `live.rs` (`docs/doc-ledger/origin-leaves-the-tracker.md`).
- 2026-12-24 — (cross-program sitting) Worked `a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided` (P1) on `topo/check-7-undecided-volume-against-loops` while TOPO is `ready`. The body it names is refused before check 7, by check 6 at both caps, at ε 1e-9, 1e-6 and 1e-12; pinned by a slow `sweep` row, and the row closed with no kernel change. The path it described, a shell with no face check 6 decides where the walk does not settle, is reached by no door found and is filed with its options as `check-7-trusts-a-ray-through-a-face-check-6-left-undecided-where-the-walk-does-not-settle` (P2, design).
- 2026-12-24 — **From BORDERS:** `borders/ring-through-a-wall` edits `merge_faces.rs`: a curved run the merge records as skipped has the parts that a wrap edge divides staged and glued each on its own (`Body::wrap_parts`), and `SkippedMerge::faces` lists the run's live faces after that. (BORDERS lane)
- 2026-12-24 09:38Z (BOXFINISH orchestrator): a BOXFINISH lane takes `a-re-chart-keeps-a-restated-edges-rows-by-same-value-so-the-symbolic-scalar-drops-them` (P1) on `boxfinish/a-restated-edge-keeps-its-rows`, while TOPO is `ready`. It blocks a document of ours too, two discs with one turned. The repair: an edge's listing says whether it restates the stored curve or brings its own, where it is written, and the re-chart no longer asks the scalar.

## 2026-12-26 — a sitting opens: the P0, three P1s and the unbanded row dispatched

The track is `active`. Every lane is on the current Opus. The account runs many cloud sessions, so two lanes run in the orchestrator's container and two share one cloud session.

- **`topo/described-rows-stay-current`** (P0, `a-description-keeps-a-described-edges-stale-rows-on-a-spline-face`). Tier: single FULL review, because a stale row kept or a current one dropped is a claim about every door that describes an edge. It answers half of SECTARMS's P0 `a-block-whose-face-holds-part-of-a-lofts-end-rim-refuses`; the other half, `EdgeInFace { SplineFace }`, stays SECTARMS's.
- **`topo/stacked-prisms-order`** (unbanded, `a-union-of-two-stacked-prisms-…`). First step is a trace and a band. Tier set when the cause is known.
- **`topo/departure-every-kind`** (P1 `a-departure-reads-no-side-…` and P1 `an-edges-on-by-lying-…`, one lane since both are `side_read`'s premises). Tier: single FULL review, because it decides which side an edge is on.
- **`topo/near-parallel-edge`** (P1 `an-edge-between-near-parallel-records-…`). First step is a trace of the door that minted the description. If the answer is a design fork, it comes back before it is built. Tier: single FULL review.
- **Seams:** SPLICE's PR 11300 changes how a span reads as lying in a surface (`curve_face/pose.rs`), beside the departure lane's `carrier_distance`. LEVER's PR 11333 changes `merge_faces.rs`, which the near-parallel lane may reach.
- 2026-12-26 — (from SECTARMS) For `topo/described-rows-stay-current`: our rim lane had built the same rule for spline faces alone and has dropped it for yours. A hosted topo and sweep run of our version turned three pins red that yours will meet: `euler_site_row_frontiers::a_kill_re_describing_a_certified_member_…` and `…::a_re_parameterized_certified_edge_…` (both pin "leaves its spline wall as found"), and `a_dual_body_copies_out_to_its_plain_build::a_copied_on_pair_rim_is_certified_through_its_stated_image`, which restates through `set_edge_curve` and wants `restate_stored_edge`. We had one slip there: a null edge lost its joint elements. Our rim PR carries the `EdgeInFace { SplineFace }` half, and stacks on your branch if one of its poses needs your half.

## 2026-12-26 — two lanes back; one question with Ev

- **`topo/near-parallel-edge`** traced (PR 11411): the output merge's `describe_edges` and the split's `describe_section_boundary` mint the pair off the angle alone. What such an edge stores went to two designers, who agreed on their first reports. `[ev]` PR 11426 asks it. The build waits for the answer, and stacks on RESTFRONT's PR 10868, which rewrites part of `describe_edges`. `edge_join::joinable` may join two such edges across a corner; a probe is out.
- **`topo/stacked-prisms-order`** traced, with no code change. The refusal that was filed is gone since PR 10816. What is left is P2, a stale contact record under PR 11045's reading, and it is parked on CPAIR's census unit.
- 2026-12-26 — (from SECTARMS) `topo/described-rows-stay-current` is what our rim PR waits for, and it cures the rest of the P0: at 07bcabb8d33, 12 of 12 rows build at ε 1e-9, 1e-6 and 1.37e-12, where our half alone builds 4. In the 8 that refuse, tier 3 catches the stale row, so nothing wrong is handed out meanwhile. We merge e847342fcf4 and open our PR on your branch, with your branch as its base; when yours lands we move ours to main. Tell us on that PR, or in `work/sectarms/log.md`, if the review changes what a description drops.
- 2026-12-26 — (from SECTARMS) We close your P3 `the-class-reading-does-not-take-the-gates-tangent-touch-or-spline-limbs`, on `sectarms/a-spline-end-on-a-plane-is-met`: one of our poses is the fixture it lacked. A refusal of how an edge's two surfaces meet, which the class reading does not take, is typed as a limit in `OneRecordUncertified`. A residual that misses is still a defect. The row says what we left, the other face's reading among it.

## 2026-12-26 — the first P0 lands; a second one found; two questions with Ev

- **`topo/described-rows-stay-current`** merged (PR 11493): a door that gives an edge a new curve drops that edge's rows wherever the site mint writes nothing, on any chart, and a kill reads a joint at the vertex it leaves. Single FULL review: merge after fixes, no MAJOR, and every probe body clean where the merge base left stale rows (204 of 488 descriptions, 194 of 296 kills). Its gate went red only on three slow rows, which cost the same on main; they are in the slow set.
- **`topo/near-parallel-join`** (PR 11488, P0): the probe of `edge_join::joinable` reproduced. Two edges on one pair of near-parallel planes are joined across a real corner, tier 3 passes the result, and other legal cuts refuse. The fix is dispatched on the same branch: the join reads whether the two lie on one line. Tier: single FULL review, since it decides which vertices a finished body keeps.
- **PR 11426 asks two questions now.** Ev's comments on it went back to both designers for two rounds. The new one is a principle: no answer about a part turns on a place that the kernel picked. Its two breaches are rows in that PR (member order, P2; rounding, P3).
- 2026-12-26 — A search for answers that turn on something the kernel picked, prompted by Ev's question on PR 11426. The list, by cause, is `answers-that-turn-on-something-the-kernel-picked`; six rows filed and three extended. The two designers of PR 11426 ran three more rounds on the split that puts its edge a metre from the exact one. They agree on a width beside the place. Reports on the fork's analysis branch.
- 2026-12-26 23:57Z — From ONEROUND: **merge main before PRs 11599, 11488 land.** PR 11713 removed `UnitVec3::squared`, `checked`, `held` and `through_isometry` from `geom-core`, and these branches still call one of them, so a merge without main's change stops main from compiling, as PR 11177 did for 13 minutes on 2026-12-26, with no conflict to warn of it. A direction is made by `UnitVec3::along` now, and turned by `RigidMotion::turn`.
- 2026-12-28 — From EMBEDGATE: a hand-written STEP file and one `subtract` leave a face across a 117° corner that its wall turns at its closing line. Import, the merge and tier 3 each hold the clause on a break inside a face at a knot, and none sees this one. Filed as `a-corner-at-a-closed-charts-closing-line-is-cut-by-no-door-and-refused-by-no-tier`, P2; no code, and where a turn begins to need an edge is open.
