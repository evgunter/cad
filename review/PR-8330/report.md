# Review of PR 8330 (stage 1 of `one-record-per-set-of-faces-is-built`)

Frozen head `f028d897f3be5600d45a1a7f063d9b30735fa5e6` (checked: `git rev-parse HEAD` gave it).
Base `877b48a052`. No other review of this PR was fetched, opened or seen.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR. Ev's condition (C7) stands on everything I
built: 996 bodies, planar and curved, base against head, and none that built on
the base refuses on the head. 204 planar bodies that refused on the base now
build, and the ones I measured are the right bodies. The fixes are test gaps
(two surviving mutants, one of them on a branch no input reaches), a torus
reading that reads over more than the moving face, and text that no longer says
what the code does.

## Findings

### MAJOR

None.

### MINOR

**1. A ∖ result's sense restatement is never reached, and it carries part of the
deviation's argument.** `crates/topo/src/boolean/ops.rs`,
`OneRecordTokens::of_result`, the `Seed::Acted` arm (`charts_agree = !(subtracts
&& turns_chart(..))`, l. 6584). With an `eprintln!` on that arm, 184 named rows
and my 708-body planar census reach it 423 times, every one with
`subtracts=false`. Replacing the line with `true` (mutant Mk2) leaves every row
and every census line unchanged. The cause looks geometric: under ∖, a B face of
a set never bounds the result, and where B's record is kept, the graft carries no
B record for the token. So C5's "each moved face's material side is unchanged
under ∖" is true but never exercised. The PR body's case for the deviation ("under
∖ the reverted B copy of a plane is not bit-identical") rests on this same branch.
Confidence: **sure** for unreached on these inputs, **likely** for unreachable in
general. DEMONSTRATED: `review/PR-8330/probes/mutants.sh` (Mk2), then the reach
probe (counts under "Executed").

**2. Nothing pins the door's closure reading.** `crates/topo/src/boolean/glue.rs`,
`Set::kept` (l. 634). Mutant Mk1 replaces `moved_closure(body, &moving)` with
`moving` itself. All 184 rows of the one-record, glue, merge and carrier-pair
filter stay green, and so does the 708-body census. A finished planar body's
faces are maximal, so the closure of a plane face is the face itself. Only a
curved set (deferred, interim 3) or a body below tier 3 has a larger closure. The
PR's mutant table has no closure mutant. `[topo.one-record.kept]`'s "with the
faces that move with it" is therefore unpinned at the pair door. The same holds
for `one_record_of_run` and `one_record_across`. Confidence: **sure**.
DEMONSTRATED (Mk1 survives).

**3. The torus reading reads over the record's face as well as the moving
face.** `crates/topo/src/record_reading.rs`, `zero_against` through
`torus_pair_witnessed`. Where the ring reads apart, the witness takes the farthest
distance over the points of both faces: `on(a, fa)` against `cb`, and `on(b, fb)`
against `ca`. So the face that names the record (`fk`) is read over too. The rule
reads the moving face alone, over itself. Take a short moving torus face lying in
the band of the candidate's torus, where the candidate's own face reaches far out
to where the two tori diverge. That candidate is ruled out by a **definite**
reading it should not get. The result is a wrong `NoRecordHolds`, or a pair sent
to the distinct lane. The module doc says "`on` names the record … and is not read
over", which the torus arm contradicts. Confidence: **likely**. BY-INSPECTION (no
torus body built).

**4. The `[topo.one-record.merge]` re-wording leaves out interim 2 and adds two
decisions.** `crates/topo/README.md` l. 2108–2128. It says "The Boolean's own
output merge joins only runs on one record … and refuses a run on more than one".
A fold step's output merge still keeps by the rule on value runs
(`finish_output`, `glued.given`). The same text also decides two new things: a
new typed refusal of an unheld run "under both regimes", and the output merge's
refusal `OutputRunOnRecords`. Those are clause decisions, not re-wordings of moved
code, so they are Ev's (CLAUDE.md, "changes what it decides"). They reach Ev
through PR 7926's branch, but the PR body does not flag them as decisions.
Confidence: **likely** (the history is shallow: `git log -S` on the clause
reaches only a graft).

**5. Prose still describes the census as what keeps a record.**
- `crates/topo/src/boolean/tables.rs:127`, `surviving_copy`: "The face it keeps
  ends on the record the glue's census keeps (`GlueCensus`)". For a read pair it
  is now the rule at the door.
- `crates/sweep/tests/a_peg_in_a_two_segment_bore_moves_only_its_wall.rs` l.
  13–18: "The bore's record is also worn by `X` … so it is kept … A first-written
  rule would keep the peg's record". The rule is now first-written. The bore is
  kept because the peg's candidate reads `X` undecided.
- `work/oneround/a-given-glues-checks-run-through-the-actor-in-no-row.md:18`
  still lists `used_on_every_moved_face`, which this PR deletes. The PR body
  disposes of the four checks, but the row is not updated.

Confidence: **sure**.

**6. The bodies that newly build are checked only loosely.**
`crates/topo/tests/wedge_flush_on_a_block_top.rs` (the k = ±0.5 arm) and
`crates/topo/tests/a_face_a_hundred_deep_…_reads_flat.rs`. Both accept
`Ok(_) => {}`, so an empty union passes. The wedge arm asserts tier 3 and nothing
else: no volume, no record, and not which ops are empty, although the PR body
states which are. The bodies themselves are right (C8 below, measured). The rows
just do not pin that. The hundred-deep row's name now says the opposite of what
it asserts ("is not one carrier" while every op lumps the two faces on the slab's
record). Confidence: **sure**.

### NOTE

**7. A `Held` is `Copy` and proves no particular record.**
`crates/topo/src/one_record.rs` `Held`. `Retired::new` takes any keys and faces.
So a `Held` from one set can mint a token for any record. `KeptSet::act` reuses
`self.held` for both operands' tokens, and each `Seed` carries a copy to the
result. The "only `first_held` makes one" guarantee is about provenance, not
content. Confidence: **sure** (read).

**8. A lead for the open torus case (C4).** On the base, the two half-dumbbells
are built by the same calls, so their arenas very likely number A's and B's torus
records alike: the row measures B's waist record as `3v1` before the act. A
reader that compares a B key against an A key across arenas would then see one
record on the base and two after the re-key (copy `1v3`). That would admit pairs
on the head that the base excluded by accident. The section table's `PairKey` is
ordered (A, B) and is safe. I did not find the reader. Confidence: **unsure**.

**9. Curved readings go through the door unexercised on the head.** The curved
census (288 bodies: cylinders overlapping, end to end and nested, radius and
centre perturbed 0 to 3ε) is byte-identical base against head, because curved
sets defer to the result. Not a defect, but nothing here tests the curved door's
own reading. Confidence: **sure**.

## Claims

| | Status | |
|---|---|---|
| C1 | stands (read; with NOTE 7) | `first_held` is the one chooser and `Held(())` is built only there (grep). But the candidate build and the closure-reading loop are spelled three times (Style S1). |
| C2 | stands (executed) | The written order is pinned by M1/M11 and by my Mk3 (the merge's order reversed goes red on 2 rows). The closure part is unpinned (MINOR 2). |
| C3 | partly falsified (read) | The reading is over the moving face's ball: Mk6 (read over the record face's ball) goes red on 4 rows. The torus witness reads both faces (MINOR 3). Ev's sentences look sound as written. The defect is in the code, not the text. |
| C4 | stands (read) | No by-value reader found among the listed ones. The torus admission stays open (NOTE 8). |
| C5 | stands, with MINOR 1 | No value is read. The moved set is exactly the copy key's wearers. The ∖ restatement is never reached. I judge the deviation acceptable (the edge-chart argument holds), but its ∖ half is moot. |
| C6 | stands (read) | Production uses are minted only via `GluedPairs` (`settled`, `glued_use`). `used_on` re-reads the live record. The P3 row states the limit honestly. |
| C7 | **stands (executed)** | 708 planar and 288 curved bodies, base against head: 0 newly refuse, 204 newly build, 8 base `OneRecordUncertified` now build and 16 now `RunUnheld`. A member with two adjacent faces on two records in one set is not a finishable input (`finished` refuses it, 4/4 poses). |
| C8 | stands (executed) | Inclusion–exclusion on certified volumes holds to 1e-9 for the 20 wedge poses × 6 ops and the hundred-deep row × 6 ops. Standing ∩ = 0, sunk B∖A = 0, union = block + wedge. Building is right; the row's name is wrong (MINOR 6). |
| C9 | stands (read) | One caller each for `GlueCensus::of`, `kept_of`, `worn_outside` and `of_given_census`, reached only through given pairs (`decided_glue` returns before acting under `Verdicts::Given`). One predicate, `acts_at_door`. No fourth interim found. The README hides interim 2 (MINOR 4). |
| C10 | (a) read, partly executed; (b) executed; (c) holds; (d) stands (read); (e) falsified (MINOR 6) | (a) 184 rows run, all green. (b) My Mk3 and Mk6 red; Mk1 and Mk2 survive. (c) The revolve reading, the undecided-or-apart split and `OutputRunOnRecords` are reached by none of my inputs, consistent with their reasons. (d) The ten `flat_wedge_*` poses are all inside the wedge row's k = ±0.5 sweep. |
| C11 | falsified (MINORs 4, 5) | `.merge` adds decisions; stale census prose in tables.rs, the peg row and an open work row. |
| C12 | stands (executed) | Run 47543137935: the doc-tests step passed. The only red step is 15 (slow-set tests this diff edits): the offer row (the false offer `neighbours_lifted_in_band`, reproduced on the base) and `square_search` with seed **0x40d3a28754bb088a** (not 0x6c9ed2c06f13a5df as briefed), reproduced red on the base with the same seed (2 mismatches). Demos tour and wild pass `clippy --all-targets -D warnings`. The slow walks are 28/30, and both reds reproduce on the base. |

Not built, "owed with stage 2": the merge's one-key surgery after the act. It is
scheduled only in the PR body. The unit row's stage-2 bullet does not name it, so
a successor would not find it. Confidence: **likely**.

## Spec deviations

- The one-key surgery is not built: reported, but scheduled only in the PR body
  (above).
- `Seed::Acted` instead of a seeded graft: reported (C5, MINOR 1).
- A use does not tie which body it is taken on: reported, and filed as its own
  row.
- The three interims: reported.
- **SILENT:** the half revolve falls back to reading the start cap against the
  end cap's record. The spec names only the end cap read against the start cap's.
  The PR body mentions it in passing, but not as a deviation. Minor.
- **SILENT:** `Retired::new` keeps its open callers (the spec says it "loses"
  them). `Held` gates only `retiring` (NOTE 7).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (glue.rs read to l. 1100 of
1342).

- **S1 (Q1).** The "read every face of the closure, fold the ruling" loop is
  written three times: `one_record.rs:483–494` (`one_record_across`),
  `one_record.rs:568–584` (`one_record_of_run`) and `glue.rs:623–651`
  (`Set::kept`). The glue copy updates the ruling before returning on `Definite`;
  the others return first. The "dedupe the records, keep the first face as
  witness" candidate build is written twice (`glue.rs:613`, `one_record.rs:556`).
  The `BTreeMap<SurfaceKey, (bool, BTreeSet)>` retirement build is written twice
  (`KeptSet::retirements` and `one_record_of_run`). This is the fresh-copy trap: a
  unit closing "one rule written several times" leaves one chooser and three
  readers. **sure**.
- **S2 (Q7).** `verdict::Over` is now a one-variant enum (`Over::Pair`), kept
  only as a parameter. **sure**.
- **S3 (Q2).** `GlueDoor` carries `Cow` operands, plus a `Mutex<[Option<Body>;
  2]>` slot (`acted`, `keep_acted`) that clones both whole operands on the first
  pass so the holdings can read them later. A side channel through `Glue` for one
  reader. **likely**.
- **S4 (Q3).** `a_run_of_three_walls_keeps_the_record_that_holds_every_wall`
  asserts which record is kept only at a = 0.7. At a = 0.3 the order is
  unasserted, so a reversed order passes it (Mk3 was caught by two other unit
  rows, not this one). **sure**.
- **S5 (Q5).** The `record_reading.rs` doc says "`on` names the record … and is
  not read over"; the torus arm reads it (MINOR 3). **sure**.
- **S6 (Q4).** The README's `.merge` describes the end state, while the code
  carries interim 2. "No status scaffolding" explains why the text omits it, but
  as written it promises what the code does not do. **likely**.
- **S7 (Q6).** "Measured instead: no test … reaches" the one-key surgery case is
  a measurement standing in for code, with no guard at the claim site. **likely**.
- **S8 (Q7).** `Set::chained` is a hand-rolled union-find, O(n²) over held pairs.
  It is the second union-find in the crate's history (DR-466 noted one). **unsure**.
- **S9 (Q1, gate).** `scripts/gates/unread-carrier-use.counts` counts call sites
  (a name), not the property that a given use checks no record. It predates this
  PR. **likely**.
- **S10 (Q2).** `OneRecordTokens::act` silently skips a token whose kept record
  the body lacks (`continue`), and `of_result`'s `Acted` arm has three silent
  `continue`s. Fail-loud is the house style, and each of these is a skip, not a
  refusal. **unsure**.

## Rubric

- **Idiom and structure: 3.** One chooser with a proof type, which is good. The
  closure readers and candidate builders are triplicated (S1), there is a
  one-variant enum, and the acted operands travel through a mutex side channel.
- **Test quality: 3.** The probe rows pin the order and the refusals well, and
  M1–M12 are real. But two mutants of mine survive (closure, ∖ restatement), and
  the newly-building rows accept any empty result.
- **Doc and comment honesty: 3.** The PR body is unusually candid, and the
  interims and deviations are disclosed. But the README hides interim 2, the
  torus doc contradicts its code, census prose survives in three places, and a
  row name is inverted.

## Executed

- **Census, planar** (`probes/review_one_record_census.rs`): 708 lines, on the
  base and on the head (separate worktree and target). The families: slabs side
  by side and overlapping (8 leans × 4 lengths × 6 ops); a block resting on a
  tilted top and a block flush across it (8 × 3 × 6 each); a member with two
  adjacent walls (not finishable, 4/4); merge runs of 3–6 walls × 8 leans.
  Outcome classes, base → head: 106 ok→ok, 204 Escalated→ok, 366
  Escalated→Escalated, 8 OneRecordUncertified→ok, 16
  OneRecordUncertified→RunUnheld, 4 Merge→Merge, and **0 ok→refusal**. Six
  `L = 100` unions now hold 6 faces where the base held 7, with the volume
  unchanged.
- **Census, curved** (`probes/review_one_record_curved_census.rs`, in sweep):
  288 lines, identical on the base and the head.
- **Volumes** (`probes/review_one_record_volumes.rs`): 22 bodies × 6 ops, held to
  inclusion–exclusion at 1e-6 relative; they agree to about 1e-9. Green on the
  head. A row the fix pass can lift.
- **Mutants**, each planted alone against the head and run over 184 rows plus
  the census:
  - Mk1, the door reads no closure: survives.
  - Mk2, no ∖ restatement at the result: survives.
  - Mk3, the merge's candidates reversed: red on
    `an_undeclared_merge_on_distinct_keys_returns_no_strand` and
    `a_run_retires_each_record_onto_the_kept_one`.
  - Mk6, read over the record face's ball: red on 4 rows, among them
    `a_slab_pair_keeps_…` and `a_set_no_record_holds_…`.
  - Unmutated control: 184/184 green.
  - Reach probe: the ∖ branch is reached 0 times out of 423.
- **CI**: the run's jobs and step list read. `square_search` (seed
  0x40d3a28754bb088a) and the offer row were rerun on the base: both red, and the
  same.
- **Clippy** (`-D warnings`, all targets): demos/tour and demos/wild pass.
- **Slow walks** of topo and sweep: 28/30 pass. The 2 reds were rerun on the
  base: red there too.
- **A process slip, disclosed.** A cleanup glob in my script moved the tree's own
  tracked `review_*.rs` probe files aside while it ran the walks. The first walks
  run is void. The files were restored (`git status` clean) and the walks rerun;
  the figures above are from the rerun.

## Read only

The PR's differential (11,475 → 11,480 tests), M1–M12, the hosted run's other
jobs, and the `germ_torus_doors` measurements.

## Probe code

The fix pass can lift these:
- `review/PR-8330/probes/review_one_record_volumes.rs`: asserts; mount it in
  `crates/topo/tests/all.rs`.
- The two census files: they print only, and are meant for a base-against-head
  diff.
- `review/PR-8330/probes/mutants.sh`: the mutant driver.
