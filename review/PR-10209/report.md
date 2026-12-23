# Review of PR 10209: STEP import gathers the records of one surface first, then keeps one

Reviewed commit: `2f811ea11f1242a2ba8fd2a458217677c896f535` (merge base `4008f4f284`). Full review.

## Verdict: APPROVE-WITH-FIXES

The one-record pass does what PR 8221 ratified. I could not make the outcome
turn on the file's order, move a face onto a record it was not read against,
or get a wrong body from an undecided pair. No MAJOR.

The fixes are to text and to one refusal's words, and one question that is
the orchestrator's to route (MINOR 1). Nothing below needs a change to the
pass's logic.

## Claims

| # | Claim | Result |
|---|---|---|
| 1 | Outcome does not turn on entity order, apart from which record is kept | **Held.** 744 whole-file imports matched an independent oracle (below). |
| 2 | No face moves onto a record it was not read Zero against | **Held**, by inspection and by a whole-file body with a plane worn both ways. |
| 3 | An undecided pair on faces sharing no edge stays two records; the kernel's own exports re-import within ε | **First half held. Second half is false as a general statement** (MINOR 1). It holds for the pair the PR is about. |
| 4 | An undecided pair on faces that share an edge never becomes a wrong body | **Held.** It refuses, except in the top tenth of the band, where it builds a correct body (NOTE 6). |
| 5 | A set no record holds refuses, and the refusal's words and number are true | **Refuses in every order; the number is true. The words are partly untrue** (MINOR 3). |
| 6 | `first_that_holds` and `class_roots` are one rule shared, no behaviour change in topo or `snap.rs` | **Held**, by inspection. The rule for which record is kept is shared; what "holds" means is still read twice (Style 1). |
| 7 | The tests can go red | **Held.** All four named faults are caught. Three are caught by one unit test each and by no whole-file test (MINOR 5). |
| 8 | The two edited tests and the closed bump row follow right behaviour | **Held.** The bump row's evidence reproduces, but nothing in the suite pins it (MINOR 4). |

## Findings

### MINOR 1. The kernel's own exports do not all re-import, the PR's own test pins one that does not, and `import_step`'s doc states the promise without the exception

- `crates/step-import/tests/one_record_forms_its_sets_first.rs:290-320`, `crates/step-import/src/lib.rs:966-971`
- Confidence: sure. DEMONSTRATED.

`a_chain_no_record_holds_refuses_in_every_order` builds four posts with
`topo::union`, tops at 0, 0.8, 1.6 and 2.4 ε, exports them with
`step_string`, and asserts that the import refuses. That is a finished kernel
body whose export does not import at the tolerance it was built at. DESIGN
`[tolerance.boundary]` says such a file imports. PR 8221's decision 1 says a
set no record holds refuses the file. The two ratified texts disagree on this
body, and the PR follows decision 1 without saying so.

This is not a regression. The merge base refuses the same file (as an
in-band ambiguity at the third top). What is new is that the test fixes the
refusal as intended, the row's finding 4 is closed as "the posts export and
import back", and `import_step`'s new doc says an export "is to import ... to
a body within ε of it" with no exception and no *Not yet*.

Two more kernel exports refuse on import, at another stage, at the merge base
and at the head alike: an extruded prism whose top is two planes folded by
6 ε or 20 ε over a 1 m half-run refuses at `VertexBuilt` (6 ε) and
`EdgeOnDescription` (20 ε); at 100 ε it imports. I found no tracker row for
either. PR 8221's body said that whether the posts were the only break "is not
known until that test runs"; these are two more.

I propose no change to ratified text. The orchestrator decides whether the
chain case is a question for Ev and whether the folded prism gets a row.

### MINOR 2. The crate doc still says a one-record reading refuses in band

- `crates/step-import/src/lib.rs:136-138`
- Confidence: sure. BY-INSPECTION.

"a structural act (one record, a vertex at the seam) acts at Zero, keeps apart
past the band, and refuses in it". The PR corrected this sentence in
`interpret.rs:13-17` and left its copy in the crate doc. After this PR a
one-record reading in band refuses nothing at that stage.

### MINOR 3. The unheld-set refusal misdescribes an exact file and omits the way out that works without flattening

- `crates/step-import/src/one_record.rs:276-287`, `:20-23`
- Confidence: sure on what it prints, likely on severity. DEMONSTRATED.

For the four posts the refusal reads: "entity #613: the file's statements miss
each other by 2.4000001985768904e-9 m (OneRecord), in the band it is read at
..., where whether they agree is undecided. Recourse: re-export the file, or,
if the file is less exact than it declares, import with ε_in ≥ 2.4e-9 m".

- The number is true: it is the farthest face's distance from the first
  record stated.
- The larger ε_in works: importing with ε_in = 2.4e-9 joins all four tops.
- "Re-export the file" is no recourse for a kernel export, and "if the file is
  less exact than it declares" is false of it.
- The clause the PR cites, `[topo.one-record.refusal]`, asks for two ways out:
  a smaller tolerance, or other geometry. A finer tolerance does work (run ε
  and ε_in both at 1e-10: the file imports with the four tops as four
  records), and the refusal does not name it. `Refusal::Ambiguous`'s ending
  names both levers; this refusal goes through `file.agree`, whose ending
  names one.
- The module doc says the refusal names "the face farthest off the first of
  them". It names that face's surface record (`face.record`, line 279). The
  test asserts a `PLANE` id.
- A 13-post chain at 0.9 ε steps prints "miss each other by 1.08e-8 m, past
  the band": the two records that "miss" are the chain's ends, which the file
  never states as one.

### MINOR 4. The bump row is closed on a measurement that nothing in the suite repeats

- `work/importgate/import-one-record-refuses-an-under-eps-faceted-bump-in-band.md:14-23`
- Confidence: sure. DEMONSTRATED (the measurement), BY-INSPECTION (the gap).

I fetched the probe from `origin/topo/merge-flatten-probe` and ran it at the
head. The row's figures reproduce exactly: the 0.45 ε crest imports with one
top face and every top vertex within 0.450 ε; crests of 1.25, 2.45 and 5 ε
refuse naming 1.25e-9, 2.45e-9 and 5e-9 m. The closure is right by
`[topo.one-record.token]`: the ring's record holds every face, each read over
its own region.

The probe is `#[ignore]`d on another branch and asserts nothing, so a
regression in this behaviour turns no test red. The row was also filed as
"unjudged", and it is closed here as "it was an over-refusal" by the
implementer's reading.

### MINOR 5. Three of the properties rest on one unit test each, and one branch of `undecided` on none

- `crates/step-import/src/one_record.rs:256-270`, tests at `:577-650`
- Confidence: sure. DEMONSTRATED.

Planted faults and the tests that went red (subset run: the crate's
`one_record` and `a_crease` unit tests, and the `one_record*`,
`two_records_of_one_round*`, `records_follow_the_file*` and
`a_relation_the_file_band*` integration tests):

| Fault | Red |
|---|---|
| An in-band pair refuses when met (the old walk) | 7, unit and whole-file |
| A joined record links nothing more (kept group never grows) | 3, unit and whole-file |
| One-way reading (`all` to `any` in `linked`) | 1: `a_pair_reads_one_locus_only_both_ways` |
| Other-facing faces unread in `unheld` | 1: `an_other_facing_face_moves_only_onto_a_record_it_reads_zero_against` |
| Keep the first regardless of holding | 3, unit and whole-file |
| A face's own plane unread | 1: `two_planes_apart_are_not_one_for_boundaries_between_them` |
| An unheld set left unjoined instead of refused | 2 |
| `undecided` never consulted | 2 whole-file |
| Sense not restated | 1 whole-file |
| Last that holds instead of first | 8 |
| Refusal names the first unheld face, not the farthest | 1 whole-file |
| `undecided` names the earlier record | 1 whole-file |
| Only same-facing faces moved | 1 unit |
| Link read over one facing only | 3 |
| **`undecided` ignores which way the faces face** | **0** |
| `round_gap`'s arguments swapped | 0 (not a fault: the two readings agree to first order) |

The whole-file test for the two-way reading (`the_locus_is_read_both_ways`)
was removed, so one-way reading, an unread other-facing face and an unread own
plane are each held by a single unit test on a hand-built `SolidSpec`. I ran
the removed test's inputs at the head: both still refuse (the `#126` tilt at
`EdgeOnDescription`, the `#224` tilt as a one-record ambiguity), so removing
it hid no wrong body; it could have stayed as "refuses".

### NOTE 6. The crease that builds is a narrow window, it builds correctly, and the PR body's reason for keeping it is not shown

- `crates/step-import/src/build.rs:614-619`
- Confidence: sure on the measurements. DEMONSTRATED.

Whole-file check: prisms whose top is two planes folded at their shared edge,
built at ε = 1e-10 and imported at ε = 1e-9, so each top stands `g` off the
other's plane over a 1 m run.

| `g` (ε) | Head | Merge base |
|---|---|---|
| 1.1 to 4 | refuses, one-record ambiguity, names ε_in | same |
| 5 to 8.9 | refuses at the edge's certification ("crossing angle escalated", lever: tighten the tolerance) | refuses, one-record ambiguity |
| 9.0 to 9.98 | **imports**: 7 faces, tier 3 passes, volume equals the exact value, re-export re-imports to the same volume | refuses |
| 10.02 to 12 | refuses at `VertexBuilt` | same |
| 40 | refuses at `EdgeOnDescription` | same |

So no wrong body. The window where an undecided crease builds is about a
tenth of the band, with refusals on both sides of it, the far side included.

The PR body keeps the crease because "refusing it would refuse the export of a
finished body with such a crease". I could not get the kernel to finish such a
body: the profile door escalates for lifts of 0.8 to 4.9 ε, a union of two
wedges escalates at `VertexOnFace`, and the creases the kernel does build just
past the band (6 ε, 20 ε) do not re-import (MINOR 1). The reason may still be
right; nothing here demonstrates it.

Between 5 and 8.9 ε the refusal no longer says that the two records might be
one, which the merge base's did. The PR body's "can refuse at a neighbouring
edge or at the snap" covers this loosely; here it is the same edge.

### NOTE 7. `undecided` replaces whatever `analytic_pair` refused with

- `crates/step-import/src/build.rs:617-619`
- Confidence: likely. BY-INSPECTION.

Every error of `analytic_pair` is replaced where the pair is in band: an
escalation at the run's band, a printed curve off its description, an
unbuilt verdict. The comment says the pair has "no edge the build can
describe", which is one of those cases. A file whose printed edge is a
millimetre off the section, on a pair that is also in band, is told only that
the two might be one.

### NOTE 8. Import time

Release build, 4 cores, least of 3 runs, machine otherwise idle.

- **Tracked corpus, 131 files, ε = 1e-9:** 5.16 s at the merge base, 5.17 s at
  the head. Largest files: `nist_ftc_09_asme1_rd.stp` 0.090 / 0.076 s,
  `b123d_nema17_bracket.step` 0.048 / 0.047 s, `dm1-id-214.stp` 0.065 /
  0.071 s, `TAIL_TURBINE.stp` 1.78 / 1.86 s. No file moved by more than noise.
- **Outcomes:** identical at ε = 1e-9, 1e-6 and 1e-12 for all 131 files:
  import or refusal, the refusal's full text, the joins and the count of
  normalizations. This confirms the PR body's corpus claim independently.
- **Synthetic, no tracked file is near this size:** a 2000-gon prism (2002
  plane records, none joining) 65.7 s base, 68.0 s head. A faceted disc of
  3938 faces with about 3700 coplanar records in one set: 51.9 s base, 72.3 s
  head.

It does not matter for any tracked file. For a faceted mesh-style file with
thousands of coplanar facets it adds about 40 %, on top of an import that is
already quadratic elsewhere.

**Correction to the dispatch:** "the pass is now quadratic in records" reads
as if it was not. The old walk read each group against every kept group, so it
was already quadratic when nothing joined, and linear only when everything
joined the first. The 2000-gon shows the import as a whole is quadratic at the
merge base (250, 500, 1000, 2000 sides: 0.8, 3.0, 14, 66 s).

### NOTE 9. The local evidence against the gate

No hosted run exists and the PR is a draft. The PR body's list covers lint,
gates, rustdoc, clippy, fmt and the two crates' tests. What it does not cover,
and what I ran:

- **Dependents compile:** `cargo check --workspace --all-targets` at the head
  passes.
- **The fast-set time bar** (`check-fast-set-times.py`, 0.25 s for a test the
  diff adds or edits): not in the PR's list. Alone on this box the new
  fast-set test `a_chain_no_record_holds_refuses_in_every_order` takes
  0.55 to 0.62 s, and three tests of an edited file 0.26 to 0.82 s. The
  repository's speed reference takes 1.08 s here against a nominal 0.20 s, so
  scaled they are about 0.10 to 0.15 s, under the bar. I expect that step to
  pass; I did not run the script's own re-timing.
- **Other ε:** my order and round-trip probes pass at 1e-6 and 1e-12 as well.
- **Not run by anyone:** topo's slow set (the change there is a rename and an
  export), doc-tests, the Python binding's tests (its change is one doc
  comment).

The verdict is conditional on the hosted run once the PR leaves draft.

## Spec deviations

**Reported in the PR body**
- A definite crease between an edge-sharing undecided pair builds, where PR
  8221's body said such a pair "is still refused". It is not scheduled: no
  row, and no question to Ev, though the sentence it departs from is one Ev
  approved the body of. See NOTE 6 and Style 12.
- An undecided edge-sharing pair can refuse elsewhere than on the one-record
  reading.

**Silent**
- A kernel export (the unheld chain) refuses on import, against
  `[tolerance.boundary]` (MINOR 1).
- The unheld-set refusal names one way out where `[topo.one-record.refusal]`
  asks for two (MINOR 3).
- The crate doc keeps the old in-band rule (MINOR 2).

## What I executed

- **Order against an oracle (claim 1).** Posts at random heights on a 0.3 ε
  grid, with far ones mixed in, three or four to a body. Every order of the
  tops' `PLANE` lines, and each again with the whole DATA section reversed.
  The oracle reads the heights alone: sets by ≤ ε, kept the earliest within ε
  of all. 384 imports at 1e-9, 180 each at 1e-6 and 1e-12, all equal to the
  oracle. Round: five collar bodies of three or four coaxial collars, every
  order of their `CYLINDRICAL_SURFACE` lines, all equal to the oracle,
  including a four-collar chain that refuses in all 24 orders.
- **A plane worn both ways, whole file (claim 2).** A step's top and an
  overhang's underside on one record at z = 1, a post top 0.8 ε above facing
  up, a second step-and-overhang 0.8 ε below. The two outer records are
  1.6 ε apart and face-linked only through the middle one; in all six orders
  the middle record is kept and the body imports. With the second at −1.6 ε it
  stays out of the set in every order.
- **Posts round trip (claim 3)** at 0, 0.5, 0.95, 1.05, 2, 5, 9.5, 10.5 and
  50 ε at three tolerances: all import, vertices within the stated ε.
- **Creases (claim 4):** the table in NOTE 6, each import checked for tier 3,
  volume against the exact value, and a re-export.
- **Refusal words and levers (claim 5):** MINOR 3.
- **Planted faults (claim 7):** the table in MINOR 5 (`planted-faults.py`).
- **The removed test's inputs and the bump probe (claim 8).**
- **Merge base against head:** corpus outcomes at three tolerances, corpus and
  synthetic timing, and my generated files through both.
- `cargo check --workspace --all-targets`, and the speed reference.

Not exercised: mixed plane and round sets in one solid (by inspection they
cannot interact: `charts_agree` is `None` across kinds); the C⁰ knot split (it
runs after this pass and mints spline records, which the pass never reads); an
undecided pair whose faces share only a vertex.

## Scope and ergonomics

Using it on whole files, the pass behaves as its doc says, and the report
(`OneRecord { kept, joined, moved_by }`) is enough to see what was joined onto
what. Two things a user would trip on. First, a staircase of sub-ε steps the
kernel itself built cannot be brought back in, and the message blames the
file. Second, for an edge-sharing pair the answer changes three times across
one band (ambiguity, certification refusal, builds), then refuses again just
past it.

## Style

Questions exercised: Q1 (both searches, plus a sweep of another shape than
the PR's), Q2, Q3 (by planted faults), Q4, Q5, Q6, Q7, Q8. The three marked
**★** matter most.

1. **★ The shared rule is the small half.** `crates/topo/src/one_record.rs:781`,
   `crates/step-import/src/snap.rs:419`. What is shared is a ten-line loop
   (`first_that_holds`) and a union-find (`class_roots`). What decides the
   outcome, whether a record *holds* a face, is still two implementations:
   topo's write-gate readings and import's `gap`. The PR body says so. The
   row's closing text ("the choice is `topo::first_that_holds`, which topo's
   own class reading calls too") reads as more shared than it is. Likely.
2. **★ `class_roots` lives inside one of its two users.**
   `crates/step-import/src/snap.rs:419`, called from `one_record.rs:104`. A
   set-former for the one-record pass is reached through the snap module. A loose
   search finds about eight files of `topo/src` with a union-find of their own
   (`lineage.rs`, `merge_faces.rs`, `boolean/zip.rs` and others; I did not
   read each), so this is one more of a class, not the one home. Sure on the
   home, likely on the count.
3. `topo::first_that_holds` is `pub` at the crate root for one caller outside
   the crate, with a `# Panics` on `n == 0` that is an `unreachable!`
   (`topo/src/one_record.rs:781-794`). A public function that is unreachable
   by a caller's mistake is not unreachable. Likely.
4. **★ One decision is read three times, and two `unreachable!`s hold them
   together.** `one_record.rs:98` (`linked`), `:109` (`unheld`), `:118-125`
   (`farthest` and `charts_agree` again while moving). The move phase trusts
   that its re-reading agrees with `unheld`'s. topo's act carries a token for
   exactly this; here it is a convention. This is not how I would have built
   it: `unheld`'s success could return what the move needs. Likely.
5. `one_record.rs:233-235`: `let faces = charts_agree(..).is_some();` is a
   bool named `faces`, used as `.filter(|_| faces)` to blank a gap. Two
   different causes (no region, charts not comparable) become one `None`, and
   `refusal` then says "has no region to read" for both (`:281-285`). Sure on
   the naming, unsure whether the second cause is reachable.
6. `one_record.rs:239-242`: "Only the first record's refusal is reported" is
   an early return that is right only because `first_that_holds` discards
   later refusals. A comment stands where the callee's contract is.
   Likely.
7. Shadowing throughout `one_record.rs`: `gap` is a function and a local in
   `unheld` and `undecided`; `farthest` is a function and a closure in
   `plane_gap`; `worn` is a function, a local and the struct `Worn`; `faces`
   is a field, a parameter and the bool above. Sure.
8. The module header is 60 lines for about 330 of code, and its key sentence
   does not parse on first reading: "Two records are linked where some face of
   each face one way and those faces read Zero on both records"
   (`one_record.rs:10-11`). Sure.
9. `one_record.rs:93-95` reads a region for every face of the solid, spline
   faces included, though only faces on plane and round records are ever read.
   Unsure whether it costs anything measurable.
10. `Reading::OneRecord` now ends in three refusal kinds with three different
    rules for which entity is named: the farthest face's record
    (`MissInBand`, `EvidenceMiss`, `:279`), the later record (`Ambiguous`,
    `:268`), and a face id (`Topology`, `:282`). Likely.
11. **The sweep the PR body reports could not match a stop spelled `return`,
    and there is one.** `crates/step-import/src/normalize.rs:538-546`
    (`seam_vertex_on_loop`) walks a loop's vertices, returns the first that
    reads Zero and refuses at the first in band. It is the shape this PR
    removed from `one_record`: a vertex in band stated before one at Zero
    refuses, and after it is never read. `chart.rs:257-260` stops at its first
    Zero or in-band ring as well, where order only picks which refusal. I
    looked at every `Read::Zero` site in the crate; I did not look in other
    crates. Likely for the first, unsure for the second.
12. The disclosed crease deviation owes a follow-up and has none (Q6): "Refusing
    instead is a small change in `build::choose`" is a deferral with no row.
    Sure that it is unscheduled; whether it is an improvement, unsure (NOTE 6).
13. The measured closure of the bump row has nothing that takes the
    measurement again (Q6; MINOR 4). Sure.
14. `one_record_forms_its_sets_first.rs:194-238` (`stated`) is a hand-written
    STEP reader in a test, to find each post's top plane: `refs`, `coords`,
    two levels of dereference. The joins' own report carries the record ids.
    Not how I would have done it. Likely.
15. `orders` (`one_record_forms_its_sets_first.rs:177`) is at least the third
    permutation helper under `crates/*/tests`
    (`topo/tests/a_class_across_members_is_read_in_no_order.rs:62`,
    `sweep/tests/review_closed_chain_junctions_r1_probes.rs:184`), and the unit
    test beside it lists six orders by hand (`one_record.rs:565-572`). Sure.
16. In `an_undecided_pair_over_faces_that_share_no_edge_stays_two_records` the
    tuple is `(off, kept)` where `kept` is a count of records, in a file where
    `kept` everywhere else is a record id. `vertices_apart` measures one way
    only (back to built); the cell-count assertion beside it does the rest.
    Sure, minor.
17. `.config/nextest.toml:1932-1936` records raw local times (1.24, 0.96,
    0.81 s) as the reason three tests are in the slow set. The bar is in
    scaled seconds; by the speed reference on a box like that one they would be
    about 0.15 to 0.23 s. Unsure whether they need the slow set at all.
18. `import_step`'s doc (`lib.rs:966`) says an export "is to import". That is
    an obligation worded as a description, in the one place a reader looks to
    learn what does happen. Likely.
19. `undecided`'s doc says "each other's records in the file's band"
    (`one_record.rs:253-254`); the code takes the larger of the two gaps, so
    one may read Zero. Sure, small.
20. The plane reading takes the face's boundary and its own plane; the round
    reading takes the two records alone over the face's region
    (`one_record.rs:293-303`). The module doc and the row say so. It is still
    two meanings of "how far a face lies from a record" behind one function.
    Likely; the row `step-imports-round-one-record-join-reads-axes-not-cells`
    tracks it.

Where else to look for the class in 11: any loop over file entities that
matches on `Read` and returns or refuses inside the loop, in `step-import` and
in `topo`'s own readers.

## Ratings

- **Idiom and structure: 3.** One pass replaces two near-copies and reads
  cleanly top to bottom. Against that: the triple reading held by
  `unreachable!`, the shadowed names, and a shared helper housed in `snap.rs`.
- **Test quality: 4.** Whole-file tests on the kernel's own exports in every
  order, and every named fault turns something red. It loses a point for the
  three properties that hang on one unit test each, the untested facing branch
  of `undecided`, and the bump closure with no test.
- **Doc and comment honesty: 3.** The PR body is candid about its one
  deviation and its sweep's limit, and its corpus claim checks out exactly.
  The crate doc still states the old rule, the module doc misnames what the
  refusal names, and `import_step`'s doc promises what the PR's own test shows
  refused.

## Files beside this report

- `probes.patch`: the probe tests (`tests/review_10209.rs`) and the timing
  and outcome example (`examples/review_time.rs`), with their `Cargo.toml`
  entry. The crease files are generated by `gen_fine_roofs` under
  `CAD_TOLERANCE_EPS=1e-10`.
- `planted-faults.py`: the fault table's plants and runner.
- `timing-files-dump.patch`: the addition to
  `origin/topo/merge-flatten-probe`'s probe that writes the synthetic timing
  files.
