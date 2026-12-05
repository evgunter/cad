# Review of PR 8242 (`oneround/verdict-use`) at `87b91da01839c5aaa7baa3ecdd0dd973069fa881`

Unit change read: `git diff d64513badbbc 87b91da018` (36 files, +1648/−344).
Review branch: `oneround/verdict-use-review-X` (probes under
`crates/topo/src/boolean/carrier_pair/verdict_rows.rs`, the `probe_` rows;
`review/probes/`, `review/mutants/`).

## Verdict: APPROVE-WITH-FIXES

I found no input that answers differently on base and head, and no input
that reaches one of the new `unreachable!`s. What does not hold is the
evidence that the new checks are there to stay: **seven of the ten mutants I
planted survive the whole of topo's `ci` profile**, among them every actor's
check and one half of the key check itself. One MAJOR (rows), the rest MINOR
and NOTE. The PR body states one thing that is false of the frozen head.

Counts used below and what each is judged against:

- **4664 tests** in topo's `ci` profile on my branch = the frozen head's
  4660 + my 4 `probe_` rows. Judged against the PR body's "4652 tests": the
  frozen head runs 8 more than the body says; I did not find which 8.
- **10 mutants**, each alone, each against all 4664; "survives" = 4664 pass.
- **4 probes**, each a row that passes on the frozen head and asserts the
  behaviour its name states.

## Executed, and only read

**Executed** (this container, 4 cores, the frozen head unless said):

- topo's whole `ci` profile, `CAD_FUZZ_SEED=20261204`: 4664 passed, 78 s.
- Ten mutants, each alone against that profile (`review/mutants/*.patch`,
  `results.txt`, the definitions in `apply.py`).
- Four probe rows on the key check (C2, C6).
- `scripts/gates/unread-carrier-use.sh` and its `--selftest`, then the gate
  again over three planted reading-less spellings that compile
  (`review/probes/p5-gate-bypass.patch`; `cargo check -p topo` clean but for
  three dead-code warnings on the planted functions).
- The compile-fail doc tests of `verdict.rs` and `tables.rs`
  (`cargo test --doc -p topo -- carrier_pair::verdict tables::`): 8 pass.
- Hosted run 47444057212 read through the REST API at the job and step
  level, and the `test (kernel)` job's log (43 839 lines).
- The two hosted-red rows on the head and on a base worktree
  (`d64513bad`, its own target directory), at the run of record's seed:
  red on both, alike (C12).
- `git merge-base --is-ancestor ce5c177e96 87b91da018` (C12).

**Only read**: every converted actor's diff; `verdict.rs` and
`one_record.rs` whole; `glue.rs`'s `decided_glue` and `GlueCensus`;
`OneRecordTokens::of_result`; `nary.rs`'s lineage; the meter's three scripts
and `tallies.txt`; the README clauses at base and head; PR 7926's and PR
8242's bodies; the row.

**Not done**: I did not re-run any tally (topo's, or sweep's and
step-import's first-meter figures). I ran nothing in `sweep`, `editor-core`
or `step-import`, and did not compile `demos/`. No mutant was run against
any crate but topo. I did not read `census.rs` or `boolean/mod.rs` whole;
the whole-file read (style Q8) was `verdict.rs` and `one_record.rs`, which
are the unit's own two files, not the largest it touched.

**Glimpses to disclose**: none. I fetched `oneround/verdict-use`,
`oneround/ev-sector-bound` and the brief's branch, and read PR 8242's and PR
7926's bodies once each; no PR comment, no other review branch.

One slip of my own: a `grep` early in the session printed about forty lines
of `.config/nextest.toml` (profile headers and one long filter line), not the
file whole. Nothing in the report rests on it.

## Findings

### MAJOR

**M-1. No row pins any actor's check, the second seat of the key check, or
"a failed check never skips".** DEMONSTRATED (surviving mutants), `sure`.

Each of these, planted alone, leaves all 4664 tests of topo's `ci` profile
green:

| Mutant | What is removed | Site |
|---|---|---|
| M1 | `fan::meeting` returns the use without `on(fa, fb)` | `boolean/fan.rs:250` |
| M2 | `recl_sectors` takes `Coincident::Glued(verdict)` without `on` | `boolean/recl.rs:329` |
| M4 | `of_result` checks the use on the decided pair only, never on the other faces its census moves | `boolean/ops.rs:6531` |
| M7 | `used_on` checks the first seat only (`read(b, fb, …) \|\| true`) | `boolean/carrier_pair/verdict.rs:152` |
| M10 | `glued_use` answers `None` on a failed check instead of panicking | `boolean/mod.rs:2637` |
| M9 | `face_alignment` drops its `star.vertex`/`sector.face` check | `splitting/parallel_face.rs:207` |
| M6 | the record lineage takes the accumulation's key for the member's | `boolean/nary.rs:319` |

Red, as claimed: MG (the glue's re-read forced true →
`a_glued_verdict_is_a_use_on_every_face_its_glue_moves`), M8 (the key check
ignores the record → `a_verdict_is_a_use_only_…`), M11 (a run's token gives
every retired record the first one's reading → `a_run_retires_each_record_…`).

What follows from the survivors:

- `a_use_minted_on_one_pair_is_no_use_on_another` calls `CarrierUse::on`
  directly. Its doc says "Red where an actor takes a use without checking it
  names the faces it acts on"; M1 and M2 are exactly that and it stays
  green. It pins `on`, and no actor.
- The row's evidence line "what an actor does on a failed key check is a
  typed refusal or a panic, never a skip" has no row: M10 turns the panic in
  `glued_use` into the `None` its callers (`recl::require_same`,
  `vtxfac::read_vertex_on_face`, `pair_search`'s closure) read as "not glued".
- `a_verdict_is_a_use_only_…` has three negative cases and every one fails
  on seat 0 (another face of the lower body; the seats swapped, where the
  upper's bottom is no face read on seat 0; the lower's top re-keyed). None
  fails on seat 1 alone, so half the check is unpinned (M7).
- MG is red on the new row and on **nothing else**. With MG planted every
  glued pair holds a verdict read over its two faces alone, so `of_result`'s
  `unreachable!` would fire on any Boolean of the profile whose glue moves
  more than its decided face. None fires: no Boolean in topo's `ci` profile
  exercises `of_result`'s check over a moved closure. That is why M4
  survives, and it means the fragment path the PR body lists rows for
  (`crosslap_rest`, `boolean_covered`, `pierce_strut_at_a_pinch`, …) runs
  the check on one operand face per pair only.
- The class: a check added as `unreachable!` whose only row is on the
  primitive beside it. I would look the same way at `GluedPairs::settled`'s
  panic (`boolean/mod.rs:2602`, not mutated: it and M10 share one argument)
  and at `face_alignment`'s apex `unreachable!` (`parallel_face.rs:213`,
  no row names its message; by grep).

### MINOR

**m-1. The reading-less spellings are not two, and the gate passes at least
three more.** DEMONSTRATED (gate green over planted code that compiles),
`sure`. `review/probes/p5-gate-bypass.patch`:

- `OneCarrierGlue::Given { aligned: true }.used_on(a, b)` from anywhere in
  `crate::boolean`: the wrapper the gate counts once is itself a reading-less
  mint, and its variant is a struct literal open to the whole engine
  (`boolean/mod.rs:1705`). The gate counts the call inside the wrapper, not
  the wrapper's callers.
- `let mint = CarrierUse::restated_unread::<T>; mint(true, a, b)`: the
  matcher wants `restated_unread` followed by `(`. The header names "a
  function pointer taken of it" as a blind spot; the turbofish is another
  spelling of the same hole and the ordinary one for this generic function.
- `.map(crate::one_record::Reading::Unread)`: the variant as a function, no
  `(` after it. Not in the header's list.
- And outside the gate's subject altogether: `Reading::Used(vec![ReadOn {
  faces, records }])` from anywhere in the crate. `ReadOn`'s two fields are
  `pub(crate)` (`one_record.rs:70`), so a token that says "a verdict the
  door read, used on these keys" is writable with no verdict and no use.
  `Reading::Across { edge, margin }` likewise needs no `SmoothAcross`.

The gate does red on a removal (a stale register entry is a selftest case,
and I read the two-way `diff`). "Minted only from a use" is the other row's;
what is this unit's is the claim that the two counted sites are the only
ways, and the `ReadOn` it built with open fields.

**m-2. The key check does not know which body it is handed.** DEMONSTRATED
(`probe_a_verdict_is_a_use_on_another_bodys_face_with_the_same_keys`),
`sure`. A verdict read on the stacked pair at `z = 1` is a use on the top of
a brick at `z = −5` that the reading never saw: its face key and its record
key are the read ones, because two bodies built alike number their arenas
alike. `used_on` compares `FaceKey` membership and `SurfaceKey` equality
(`verdict.rs:146–151`) and nothing identifies a body. In this kernel the two
operands, their clones and the carved copies share key values as a matter of
course, so the mistake the check exists to catch, an actor handing it the
wrong body or the wrong operand's face, is the one most likely to pass. I
found no caller that does it. Where else: `glued_use`'s `(o1, b1, f1)`
triples, which nothing ties together; `FaceReach`, which now holds a face
and a vertex key and no body (`parallel_face.rs:54`).

**m-3. A use outlives the record it was checked on, and `on` lets it
through.** DEMONSTRATED (`probe_a_stale_use_is_acted_on_after_its_record_moved`),
`sure`. `CarrierUse` is `Copy`; `on(fa, fb)` compares faces
(`verdict.rs:214`). After the face is re-keyed the verdict is no longer a
use on it, and the use minted before still passes `on`, holding a record
the face does not wear. Today every use is minted and consumed inside one
reduction with no record move between, so I do not think an input reaches
it; `SettledPair` and `ShellVerdict::On` do hold uses across the whole
operation.

**m-4. Four readers still act on glued faces from the glue's key set, with
neither a verdict nor a use, and the PR's table does not list them.**
BY-INSPECTION, `sure` that they exist, `likely` that they belong in the
claim. `GluedPairs::verified_one_carrier` is `contains_key` on the map of
verdicts (`boolean/mod.rs:2487`); it is read by
`reduce::on_declared_shared_carrier` ("an edge bounding a face on that
carrier lies on it", `reduce.rs:4059`), `reduce::gate_operand_pairs`
(`reduce.rs:640`), `sectors.rs:1786`; the one-sided cover is built
`CoverSide::On` from the same keys (`mod.rs:2390`), and `rest_contacts`
filters on them (`mod.rs:7866`). None checks that the faces wear the record
read. They are unchanged from the base and move no decision; the body's
"nothing that acts on glued faces takes the verdict: it takes a use" reads
as if the sweep were complete. My sweep was `one_carrier` and `aligned`
over `boolean/`; it cannot see an actor that reaches a verdict through a
differently named accessor, and I did not sweep `sweep` or `editor-core`.

**m-5. A shell is kept or dropped on a use that names one pair of its
faces, and the tables take any use for any faces.** BY-INSPECTION, `sure`.
`ShellVerdict::On.verdict` is the first settled pair's use
(`shell_witness.rs:319`); `on_kept` hands it to `tables::surviving_copy`
(`shell_witness.rs:355`), which decides for the whole shell. Nothing calls
`on` there and nothing could: the faces acted on are the shell's. The same
is true of every call of `tables::{surviving_copy, lump_keeps_one,
eq15_3_lump}` and `LumpPosture::of`: they read `aligned()` and never the
faces. So of the actors in the body's table, two check the use against what
they act on (`fan::meeting`, `recl_sectors`), three mint it on the keys they
act on (`glued_use`'s callers), and the rest take the type. The body says as
much for the shell under "Corrections to the row"; the table's "handed a
checked use" for the tables is true of the mint and says nothing of the
faces. The orientation comparison itself is the base's (`SameCarrier` was
one bool), so no arm moves.

**m-6. Item 0's reading cannot be used or recorded by what this unit
built.** DEMONSTRATED for the use
(`probe_the_rules_reading_with_an_empty_kept_seat_is_no_use_on_anything`),
BY-INSPECTION for the token, `likely`. `SameCarrier<T>` can hold "the kept
record's seat with no faces"; `used_on` then answers `None` for every face,
because it wants a face read over on each seat. `CarrierUse.faces` is
`[FaceKey; 2]` and `ReadOn` is "two faces … the first on the kept record's
side" (`one_record.rs:66–75`): under PR 7926 the kept side has no face that
was read. The body says the use's mint is provisional and the other row's.
`ReadOn` and `Reading::Used(Vec<ReadOn>)` are this unit's token shape
(item 3), and they are the pair-shaped reading with the rule's words on
them: they will be rebuilt, not filled in. One region per verdict is fine
by me: the rule's "region per moved face" is one verdict per moved face.
Also by inspection: no door can mint the item-0 verdict, since `read`
always seats both decided faces (`verdict.rs:360–369`), so the sentence in
`SameCarrier`'s doc ("one record read against another over the faces of one
seat alone is a verdict of this type as well") describes a value nothing
makes.

**m-7. The record lineage's row cannot tell a member's key from the
accumulation's, and the lineage answers a set where the row asks for a
function.** DEMONSTRATED for the row (M6 survives), BY-INSPECTION for the
shape, `likely`. The fixture is three cubes built alike, so every member's
top record and the accumulation's have one key value; replacing
`worn.surface` by the accumulation face's own key passes. Its doc claims
"Red where the lineage … takes a member's record for another's by its key
or its plane". On the shape: after a glue the kept record is worn by faces
of two members, and `records()` says it "is" both `(0, k)` and `(2, k′)`
with nothing to say whose description the accumulation holds, which is the
thing "the first candidate in written order" needs. It also inherits the
face lineage's declared superset ("holds no area of", `nary.rs:160–170`).
Whether unread production code with one row should land: I would not land
`RecordLineage` before its reader; its only test passes under a wrong
implementation, and its shape is a guess at a consumer that is not written.

**m-8. `[topo.one-record.token]` now says something the head makes
false.** BY-INSPECTION, `sure`. Sentence by sentence:

| Base | Head | Kind |
|---|---|---|
| "It holds the record kept, the record left, how their charts face, and the moved set" | "It holds the record kept and each record it retires onto it, each with how their charts face, its moved set and the reading that decided it" | describes the code, with one clause that is false: a run's token holds `Reading::Unread`, whose own doc says "restated with no reading behind them" |
| "The moved set is each decided face that wears the other record…" | "A record's moved set is each decided face that wears it…" | follows the code |
| "The verdict is read once, over the decided faces and every moved face." (unchanged) | same | left standing beside "each … the reading that decided it": a token of several retired records has several readings or none, and no one verdict |

The clause's heading, "The deciding reading mints a token", is also untrue
of the head in the plain sense: `OneRecord::retiring` and `Retired::read_by`
are `pub(crate)` constructors that take any keys and any `Reading`, called
from four places. None of this decides anything new. "Several retired
records" was already the base's code (`others: Vec<…>`); "the token carries
its reading" is item 3 of a row whose list Ev's answer on PR 7926 covers.
I see no sentence that needs a sign-off of its own. `[topo.homes]` holds:
the token names `ReadOn`, a root type; the one new cross-reference runs
from `boolean/` to the root.

**m-9. The PR body says the branch has merged its base; the frozen head has
not.** DEMONSTRATED (`git merge-base --is-ancestor ce5c177e96 87b91da018`
is false; 113 commits of `oneround/ev-sector-bound` are not in the head),
`sure`. The body: "The branch has since merged `oneround/ev-sector-bound`
at `ce5c177e96` (main `53807c4ce8`), which brought no reader or mint of a
one-carrier verdict". So the tree that would land is GitHub's merge of the
two, which the hosted run read and which no tally, no mutant run and no
local run of the author's or mine has read. The brief has this right.

### NOTE

**n-1. What the meter cannot see (C1).** BY-INSPECTION, `likely`.
- It counts classifications through `geom_core::k_stats`'s one body. A
  decision by keys is not one: the key check, `kept_of`, the census, a
  `match` on `aligned`, an `unreachable!`. Every line this unit adds decides
  by keys, so the meter measures the neighbourhood of the change and not
  the change.
- `tally.py` sums each crate into one counter per (predicate, scalar,
  outcome) over the tests both sides name. A difference in one test that
  another test cancels is invisible; so is an equal sign read over another
  region, other faces or another order. The per-test table in `tallies.txt`
  exists only for the two rows already known to differ.
- A thread name one side lacks is dropped from the sum and printed. That
  includes any `"<test> (workers)"` bucket; `tallies.txt` lists none alone,
  so nothing was dropped that way in run 2.
- A worker still running when its test's thread ends tallies into the
  shared map after it was drained, and a nextest process then exits: lost,
  in run 2 as in run 1, only more rarely.
- A test only one side runs is listed, not compared (the five new rows).
- **`sweep` and `step-import`, first meter.** Equal totals to the unit
  (104 325 528 both sides) are real evidence for decisions made on test
  threads: a meter that drops tallies cannot manufacture equality except by
  dropping the same ones on both sides. They say nothing about decisions
  made on a rayon worker that outlived its test, and I do not know how many
  of sweep's are. I did not re-run them.
- The `sector_*` readings: production's only change at the split is that
  `apply_rule_a` passes `(star, k)`, the star it already walked, where it
  passed `n_face` (`splitting/rules.rs:270`); `parallel_face.rs` reads no
  star. The extra walk is the test helper `reading`
  (`splitting/rules.rs:1019`), which walks at `Band::linear(Tol::witness())`
  whatever band the row passes. The arithmetic in `tallies.txt` adds up
  (146 + 138 + 8 + 8 = 300, the difference of the totals).
- Independently of the meter I read each converted actor for a moved arm
  and found none: `shell_witness` compares `aligned()` where the base
  compared a one-bool `SameCarrier`; `recharted_onto` reads `kept()`,
  `moved()`, `charts_agree`, `retires`, which for one retired record are the
  base's fields; `run_token`'s union of per-record sets is the base's
  closure; the census's three readers drop a dead `_ => {}` arm.

**n-2. "No input reaches it" (C4).** BY-INSPECTION, `likely`; not reached.
A decided pair's verdict is minted by `decided_glue` on the operands the
same call chain acts on; the kept side is stored in the pair
(`Glued::OneCarrier { kept }`), so `of_result`'s census recomputes the same
moved closure on the same body; the carved copies are clones and I found no
record move in `boolean/` before `OneRecordTokens::act`
(`ops.rs:6601`; grep for `set_face_surface`, `one_record(`, `add_surface`
over `mod.rs`, `reduce.rs`, `sectors.rs`, `vtxfac.rs`, `recl.rs`, `ops.rs`,
`nary.rs`: production hits only after `of_result`). A fold step's pairs are
`Given`, whose check fails only where a face does not resolve. On the
author's correction that glued faces are not split before `fan::meeting`:
it does not need the census. A split keeps the old key on one piece and
mints a new one for the other; the new key has no glue record on base or
head, and the old key still wears its record, so a split cannot fail the
check either way. What the argument does not cover is m-2 and m-3: the
check passing where it should not. `face_alignment`'s panic: its one
production caller builds the reach from `star.vertex` and `sector.face` of
the sector it passes, and takes the apex arm before the call.

**n-3. Scalars the generic verdict admits (C9).**
- `f64`: the region is the ball as rounded; the Zero stands at the margin.
- `Interval`: the region is an enclosure of the ball; the Zero is over the
  enclosure.
- `Dual<_>`: the region carries derivative parts nothing reads; the
  verdict is of the primal.
- `Sym<T>`: the region is symbolic over `T`; the mint exists
  (`ScalarLanes for Sym<T>`); I do not know what a symbolic ball means to a
  reader, and there is no reader.
- `k_stats::Probe` (behind the `probe` feature): **no sentence.** It is
  `Real` and `ScalarLanes` (`within_band.rs:365`), so the door mints a
  `SameCarrier<Probe>`; I read only that it wraps one value, and cannot say
  what a one-carrier verdict or its region means at a metering scalar, or
  whether a use of one should be an actor's input. `unsure`.
- The struct's bound is `T: Real` and the mint's is `ScalarLanes`: any
  `Real` scalar outside the five above names a verdict type that nothing
  mints.
- The margin is `MarginDiag` at every scalar, so the region is generic and
  what decided it is not.
- `SameCarrier::region()` has no reader anywhere, production or test (grep
  over `crates/` and `demos/`). The field is stored and never asserted; a
  wrong ball there passes everything. BY-INSPECTION, `sure`.
- Forging: no public constructor, `Default`, `From` or public field on
  either type; the two literals fail to compile. `SameCarrier` is `Clone`
  and `used_on` is `pub` taking `&self`, so one verdict gives any number of
  uses, each `Copy`. An outside crate can mint a use from a verdict it read
  through `carrier_pair_decided` and hand it to the public tables, which is
  all it can do with one. `used_on` being public looks deliberate and I
  have no objection; see m-2 for what it will accept.

**n-4. The compile-fail rows (C10).** BY-INSPECTION, `likely`. All three
pass. `E0451` fires for any private field of the struct at that path, so a
literal row stays green while one field stays private; a wrong path would
be `E0433` and red, which is right. The `E0308` row would stay green on a
mismatch at the first argument as well as the second. No row here or in
`tables.rs` has a compiling twin (the same call with a `CarrierUse`), so
none shows the call is otherwise well-formed.

**n-5. What it stands on (C11).** BY-INSPECTION, `likely`. The unit changes
no lever, so it leans on PR 7634's sentences in one place only:
`of_result` uses a Zero read over whole operand faces on their fragments.
"A verdict used over more or less reads the extent it is used over", as it
stands on this base, forbids that; PR 7926's body says so and replaces the
clause ("A Zero stands over any part of the extent it was read over"). The
fragment lowering is sound under the replacement and contradicts the
sentence it is stacked on. The split's mint and `sectors.rs` change no
reading.

**n-6. `one face on both seats` (C2).** DEMONSTRATED
(`probe_one_face_read_against_itself`), `sure`. The door reads a face
against itself as one carrier, aligned, and the verdict is a use on
`[top, top]`. `decided_glue`'s in-body reads do this by construction
(`face == glued ||`), and take no use; I found no actor reached with it.

**n-7. The brief's premise that `[topo.one-record.token]` is ratified.**
PR 7926's body calls the `[topo.one-record]` clauses "agent text that
landed with PR 6505's code and was not put to you". I did not run the
`git log -S` check (a shallow checkout). If that body is right, m-8's
re-wording waits on nobody.

**n-8. Times.** `a_records_lineage_…` 0.219 s and 0.222 s;
`a_use_minted_…` 0.191 s in the whole profile and 0.685 s in a filtered
run of 77 tests. Judged against the 0.25 s bar for an added row: the first
is inside it with little room on this box, the second crossed it once.

**n-9. `engine-leaves.counts`.** `boolean/mod.rs` crate-visible 143 → 142:
`VerifiedGlue::one_carrier` went from `pub(crate)` to
`pub(in crate::boolean)`. Down, the right way.

**n-10. `analysis/oneround/verdict-use/`** (four files) would land with
the PR. The base branch already carries 36 files under `analysis/oneround/`,
so there is precedent on this stack; whether main wants them is not mine.

## C12: the hosted run

Run 47444057212, `pull_request`, head `87b91da01`, conclusion failure. Of
the jobs that ran, every one is green but `test (kernel)`, and `gate ok`
which follows it. In `test (kernel)` the three whole-profile passes are
green (13 987 passed each; one row slow past 60 s in the third). The red
step is "test (the slow-set tests this diff adds or edits)": 68 selected
("6 spelled on an added line, 62 more in a file the diff edits"), 66
passed, 2 failed:

- `boolean::refusal_routes::offer_rows::every_offered_tolerance_passes_just_below_it`,
  `offer_rows.rs:1975`: "neighbours_lifted_in_band: quotes margin
  Some(5.500000010982831e-9), computed -5.5e-9".
- `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`,
  `square_search.rs:703`, seed `0xe9458757271d7d24`, 3 mismatches.

The body's "two slow-set rows this diff does not touch" is true of the
diff's files and is not how the step chose them: it chose them as rows of
the diff. The body compares the fuzzer on the base at another run's seed
(`0x7b80ef009e1b52bd`), not at this run's.

Run here, both rows on the frozen head and on a worktree of the base
`d64513bad` (its own target directory), `CAD_FUZZ_SEED=0xe9458757271d7d24
CAD_FUZZ_EFFORT=1`: both red on both. `offer_rows` gives the hosted line
word for word on each. The fuzzer gives 3 mismatches on each, and the three
"a strip crossing at a tube circle's top" lines (compared by their `R` and
`r`) are the same three on the head, on the base and in the hosted log. So
both reds are the base's at this run's seed: DEMONSTRATED, `sure`. I read
no cause for either and name none. I did not read runs 47427545093,
47421652949 or 47439876293.

## Spec deviations

**Reported by the author**: glued faces are not split before the actors;
`carried` became a use's mint; `VerifiedGlue::one_carrier` is a record, not
an actor; the shell holds one pair's use; `sweep` and `step-import` tallies
are first-meter figures; the use's mint, "minted only from a use" and item 5
are the other row's.

**Silent**:

- The row's evidence "what an actor does on a failed key check is … never a
  skip" is argued and has no row (M-1, M10).
- Item 2's "checked by keys against the faces acted on" is met by two
  actors; the tables and the shell take the type (m-5).
- Item 4 asks for "a function from accumulation record to member record";
  built is a relation to a set (m-7).
- Item 6: "used at exactly its sites and counted by a gate". The gate
  counts two spellings; the reading-less mint has more (m-1).
- The row's cost note names about 30 fixture sites in `recl`, `reduce`,
  `offer_rows` and `refusal_routes` needing "a stated verdict with faces".
  Rows state `CarrierUse::fixture(relation)` on default keys and no
  records, or `OneCarrierGlue::Given`; no fixture states a verdict.
- The body's statement that the branch merged its base (m-9).

## Ratings

- **Idiom and structure: 3.** The verdict and the use are small and
  private where it counts; beside them sit `ReadOn` (a use with its fields
  open), `OneCarrierGlue::Given` (a class as a bool, built by hand) and two
  crate-wide token constructors that undo the mint discipline one module
  over.
- **Test quality: 2.** Seven of ten mutants survive, including every
  actor's check; three of the five new rows pin less than their docs say.
- **Doc and comment honesty: 3.** The reasoning is stated and mostly true;
  five doc sentences say what the code does not (below), and the PR body
  has one false statement of fact.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7 in part, Q8 on the unit's
two own files only (not the largest touched).

- **S-1 (Q1). `ReadOn` is `CarrierUse` without `aligned`, with its fields
  open.** `one_record.rs:69–75`, `verdict.rs:226`. The dependency runs the
  right way (`boolean/` builds the root's type), and the cost is that the
  root's twin can be written by anyone: `run_token` and
  `merge_coplanar_faces_glued` do. The private mint stops at the module
  boundary. `sure`.
- **S-2 (Q1). `OneCarrierGlue<T>` beside `Origin`/`Glued::OneCarrier`.**
  `boolean/mod.rs:1705`, `1806–1820`. `Read(verdict)` is a clone of the
  verdict the pair already holds, so each glued pair's verdict lives twice
  (the `Glue`'s pair and `VerifiedGlue::one_carrier`), cloned again per
  pair in `of_result`. `Given { aligned }` is `GivenDecision::{Rest,
  Continuation}` respelt as a bool by a hand-written three-arm match, and a
  fourth arm for test rows. `likely`.
- **S-3 (Q1, the fix mints the defect).** The unit closes "a verdict
  restated by a bare constructor" (`SameCarrier::carried`) and adds
  `OneCarrierGlue::Given`, `ReadOn { … }` and `Retired::read_by`, each a
  bare constructor of the next thing down. It closes "`one_record_of_run`'s
  struct literal" and adds `OneRecord::retiring(kept, Vec<Retired>)`, which
  takes exactly what the literal took. `sure` on the facts, `likely` that
  it matters before the other row lands.
- **S-4 (Q3). `a_glued_verdict_is_a_use_on_every_face_its_glue_moves`
  asserts `is_some()` on a use for faces it has just asserted are in
  `read_over()`.** The second assertion cannot fail where the first holds
  and the records are untouched; the row's teeth are the `read_over`
  comparison. `likely`.
- **S-5 (Q3). `CarrierUse::fixture` states a use on `FaceKey::default()`
  twice and `SurfaceKey::default()` twice.** `verdict.rs:277`. Every row
  through it exercises the tables with a use that names no face, which is
  how the tables come to be untested against faces (m-5). `likely`.
- **S-6 (Q5). `CarrierUse`'s doc says a merge's run is restated through
  `restated_unread`.** `verdict.rs:166–169`. It is not: the run builds a
  `ReadOn` literal (`one_record.rs:594`). `sure`.
- **S-7 (Q5). `run_token`'s `# Errors`.** `one_record.rs:537–540` promises
  `Stale` where a face of the run does not resolve; `record` calls
  `proven_face` on every face first (`one_record.rs:542–549`), which
  panics, so the `worn(..)?` arm (`:586–596`) cannot be taken. `likely`.
- **S-8 (Q5). "a use restated with no reading"** at `one_record.rs:535`
  and `:578`: what is built is a `ReadOn`, not a use. `sure`.
- **S-9 (Q5). The module doc of `verdict.rs` still says the verdict "is
  decided over a ball enclosing both faces"** (`:4–8`) while the type's
  doc, forty lines on, says the region is "as read" and a seat may be
  empty. `likely`.
- **S-10 (Q2). `on`'s panic doc**, "an actor is handed the use of the pair
  it acts on, minted on that pair's own keys, so a miss is a kernel defect"
  (`verdict.rs:209–212`), asserts an invariant only two call sites keep.
  `likely`.
- **S-11 (Q2, Q6). Six `#[expect(dead_code)]` on `one_record.rs` and three
  on `nary.rs`, each naming a rule's unit as the reader.** A measured
  "nobody reads this yet" with a named future reader is a deferral; the
  named unit is in a row, which is a schedule. What has no guard is that
  the data is right when the reader arrives (M6; the unread `region`).
  `likely`.
- **S-12 (Q7). `census.rs:7002–7044`: `if !verdict.aligned() { { … } }
  else { { … } }`.** The doubled braces are the old `match` arms left in
  place. `sure`.
- **S-13 (Q7). `read` clones `sides` inside a closure that runs once**
  (`verdict.rs:395`), and builds the faces sets before it knows the ladder
  says One. `sure`, trivial.
- **S-14 (Q7). `OneRecord::charts_agree`'s `record != self.kept`**
  (`one_record.rs:174`) guards against a token that retires its own kept
  record, which `retiring` would accept. The guard is the base's; the
  constructor that could refuse it is new. `unsure`.
- **S-15 (Q4). `settled(a, b)` now takes the operands**, so a
  `GluedPairs` can be asked for uses on bodies other than the ones it was
  built from; `build` takes the same two bodies and keeps neither.
  Together with m-2 this is the place I would expect the wrong body to be
  passed one day. `unsure`.
- **S-16 (Q6). The gate's header lists what it cannot see** and so is
  honest about two of the three bypasses in m-1; a blind spot written down
  is still a count that can go stale without a red. No register re-measures
  it. `likely`.
- **S-17 (Q4). The split test helper walks its star at the witness band**
  while taking the reach at the row's band (`splitting/rules.rs:1019–1037`).
  The rows that pass a short band (`Band::new(1.1, 1.3)`) now read the
  normal at one band and lever it at another. The value is the same on a
  cube; the helper no longer reads what rule (a) reads. `likely`.
