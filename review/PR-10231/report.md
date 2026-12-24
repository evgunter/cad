# Review of PR 10231 — every finding of the import's at-rest gate ends at the file's door

Head `65ca86b17`, merge base `84b4e6235`. Full review: claims falsified, and read for style.

## Verdict: APPROVE-WITH-FIXES

The door plumbing does what it says. In about 12,500 corrupted STEP texts, `TierInvalid` was
raised some 390 times and never named the kernel, and nothing panicked. No words moved at the
run doors. Over my samples of every refusal family an import can hold, the texts at the import door that
blame or suspect the kernel fall from 828 on the merge base to 120, and 118 of those are the "may indicate" note. No MAJOR. The fixes asked for are three sentences or rows that overstate what holds:
the instruction to the at-rest panic (M1), the reach of the new test (M2), and what the sweep
left unlisted (M3). M4, M5 and M6 predate the PR and want tracker rows, not changes here.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | No import refusal blames the kernel | **Holds for `TierInvalid`** (demonstrated). **Falsified for the crate**: M3, M4, M5 |
| 2 | What a user sees | `render()` names the file; `{}` still says "a kernel defect or a damaged file". Python and `demos/wild` use `render()`. The viewer and `editor-core` have no STEP import. `demos/tour` prints `{e:?}` in a panic, with no door |
| 3 | No verdict or word moved | **Holds**, demonstrated twice. 1,985 sampled refusals, each as `{}`, at rest and at a build, and 792 standings: byte-identical to the merge base (one sha256). 3,449 corrupted STEP texts run on both commits: the same body counts, or the same refusal with the same findings and standings, in all but 396, which overflow. Those were refused before too, and now refuse at their record. No text that imported before is refused now |
| 4 | `fault` is right in every constructor | Holds, by inspection of each production constructor. No reader in the tree lost anything (N1 for one outside it) |
| 5 | Every lever is kept, none that cannot work | Holds for the gate. My strongest suspicion failed: findings between two parts are not ended by ε_in (96 two-box placements, none with an ε_in ending, and `{}` equal to `render()` wherever one refused). **Falsified next door, in text the PR did not touch**: M6 |
| 6 | An overflowing real refuses at its record; no legal number is refused | Holds for every real the importer reads, with two edges: N2, N3 |
| 7 | The new test can go red for a new variant or nested error | For a new `ValidationError` variant, yes. **For a nested one, falsified**: M2 |
| 8 | What the at-rest panic needs is true and complete | **One sentence is false**: M1 |
| 9 | "May indicate a kernel bug worth reporting" at the import door | Right by `[tolerance.recourse]` where the kernel approximated: 102 of 118 sampled uses are that last resort, and 6 are the torus ray whose crossing count came apart, which is the kernel's own arithmetic and not a stored fact. **Wrong where it is the note on an unreadable margin** (10 uses): M3 |

## Findings

### MAJOR

None.

### MINOR

**M1. The row for the at-rest panic names a place where the panic would be wrong.** `sure`, DEMONSTRATED.
`work/encl/at-rest-stored-contradictions-…-everything.md:43-52`.
It says the panic belongs where a finding is read at a run door, and that "`SizedDecision::words`'s
at-rest arm is such a place". `words` (`crates/geom-brep/src/recourse.rs:899`) runs before the margin
is looked at, for every arm that carries a margin or a certain sign, and `standing` calls it as well as
`recourse`. So a panic there also fires on an undecided reading, which clause (iv) does not make a
defect, and on a caller that only ranks a refusal. I planted it: 5 tests of `validate::` and 12 of
`certify` fail, among them `the_floor_sentence_is_said_once_on_the_undecided_route`, whose reading is
undecided. The place that knows the reading is a defect is `Shows::ending`
(`crates/geom-core/src/predicate.rs`), which the same row already lists. This matters because the row
was opened by this PR and is the next implementer's instruction.
The rest of the bullet stands: I found no at-rest *rendering* of an `f64` import's finding beyond the two it lists.

**M2. The new sample test does not see most nested arms, including arms this PR moved.** `sure`, DEMONSTRATED.
`crates/topo/src/validate.rs:15300-15366`.
I put the old constant back at the import door in two places, each switched on by an
environment variable in one build:
- `MassPropsError::NoOutline` (`crates/topo/src/props.rs`, one of the arms the PR changed): the test
  stays green, as do the 375 tests of `props`, `validate`, `merge_faces` and the ending rows. The variant *is* in the roster,
  but under `VolumeUncomputable`, which writes its own words for it; `ShellRoleUndecided`, which
  prints the nested text, samples only `RingOnCurvedFace`, `Corrupt` and one `Face`.
- `MergeCoplanarError::Op` (`crates/topo/src/merge_faces.rs`): also green, since
  `MergeUndecidedAtRest` is not sampled with it.

So the PR body's "what catches one is the sample test, once the new variant has a sample" is not enough:
the sample has to sit under each holder that prints it. The test also covers `ValidationError` alone, so it
says nothing of `StepImportError`'s own texts, `EulerOpError`, `BooleanError`, `TransformError`
or a merge refused outside the gate; and it looks for four phrases, which "a kernel fault" and `internal:` pass.

**M3. An unreadable margin still says "may indicate a kernel bug" at the import door, in four arms.**
`sure` of the text, `unsure` that a file reaches it. Text DEMONSTRATED from samples; reach BY-INSPECTION.
`crates/topo/src/euler.rs:1783` (`SplitSmoothEscalated`), `:1802` (`SplitSmoothBendEscalated`), `:1827`
(`RestJoinUndecided`), `crates/topo/src/merge_faces.rs:1566` (`KeptBoundaryOffFace`).
They end through `diag.ending(lever)` or `lever_ending`, which take no door, so on an invalid margin they print
`UNREADABLE_MARGIN_NOTE`. geom-core's page says that note "follows the same choice" as the culprit, and
the import door has its own (`UNREADABLE_FILE_MARGIN_NOTE`). Two are on import paths:
`crates/step-import/src/adopt.rs:493` builds `RestJoinUndecided` itself, and `StepImportError::Merge`
carries `KeptBoundaryOffFace`. Nested in `MergeCoplanarError` the three `EulerOpError` arms say it again,
which makes 10 sampled texts. The PR changed the neighbouring `SplitSmoothRefuted` and
`RestJoinMixed` and left these. The body's sweep searched for constant endings and door spellings, and a
doorless method is neither.

**M4. A kernel fault met while building a vertex is told to the file's reader as one.** `likely`, BY-INSPECTION.
`crates/step-import/src/build.rs:2600`, surfacing at `:2283`.
`RootRead::Fault` formats "…: a kernel fault: {what}", and the import wraps it as `NotYetSupported`, so the reader
is told both that the kernel is at fault and that a feature is missing. This predates the PR. None of
my mutants reached it, and the PR's sweep could not match it.

**M5. Damaged files get `internal:` messages, more widely than the tracker says.** `sure`, DEMONSTRATED.
Predates the PR. The crate uses `internal:` for a state no file reaches. Of about 12,500 mutants, 84 reached one:
- "a built vertex with no built fan anchor" (`crates/step-import/src/assemble.rs:324`, `:451`, `:534`), 69 times.
  `work/importgate/a-two-strut-cone-apex-…` tracks it for a cone with two struts. It is not only that:
  `freecad/box_hole.step` with one reference changed gets it, and `occ/side_cut.step` with its senses
  flipped gets "(assembly invariant broken)".
- "a wrap edge's meridian minted inside a face meets none of its boundary"
  (`crates/step-import/src/normalize/singularity.rs:693`), 15 times, for example
  `wrap-tip-review/hole_grazing_the_pole.step` with `0.0 -> 0.01` at byte 1227. I found no row for it.

There are about 50 such texts in the crate. None says the file is damaged.

**M6. An interpretation refusal offers levers that cannot work when its distance is not finite.** `sure`, DEMONSTRATED.
Predates the PR. `crates/step-import/src/interpret.rs:590-612`.
Finite numbers whose products overflow, or a degenerate direction, still give: "the distance NaN m … lies in the band …
Recourse: re-export the file, or, if this distance is intended, , or, if it is not, import with ε_in ≥ NaN m"
(`freecad/box_hole.step`, `1. -> 1.E160` at byte 3875). The middle clause is empty. Others say
"import with ε_in ≥ inf m". `work/importgate/a-nan-distance-reaches-a-band-read-on-a-tilted-axis-sphere.md` covers one
producer, a tilted sphere; this is reached from a box, a cylinder and a sphere, and its text is not in that row.
It bears on this PR because `entities.rs`'s new comment says "no infinity reaches a construction", which is true of
what is parsed and not of what is computed from it.

### NOTE

- **N1.** `crates/topo/src/validate.rs`, `CensusUndecidable.what`: it no longer carries its ending. It is a public
  field, so a caller outside the workspace that printed `what` alone loses the culprit. `FindingFamily::recourse` (public,
  `crates/topo/src/finish.rs:2459`) also gained a parameter. The body mentions the first and not the second. `sure`, BY-INSPECTION.
- **N2.** `crates/step-import/src/entities.rs:465-500`: a token is refused before its unit scales it, so `1.E310` in
  millimetres, which is 1e307 m, is "a number too large for the kernel to hold". No real file states it, but the sentence is false of it. `sure`, DEMONSTRATED.
- **N3.** An uncertainty that overflows only once scaled (`1.E306` km) is not `MalformedReal`: it refuses as
  `InvalidRoot`, "it reads inf m". Its record is named and the refusal is right; only the wording differs from the other lengths. `sure`, DEMONSTRATED.
- **N4.** Overflows in a spline section end as "which the kernel does not yet construct", with the lane that would build it,
  though the cause is the file's number (20 mutants, for example `m7-8-cube/m7_8_cube.step`, `0.0 -> 1.E160` at 3419: "the domain's half-extent reads inf"). `sure`, DEMONSTRATED, predates the PR.
- **N5.** `crates/topo/src/solid_contain.rs` and `props.rs`, `BaseUncopied { OrphanCurve }`: rendered through
  `PointInSolidError` or `ContainError` at the import door it says "a kernel defect or a damaged file". Only a dual scalar builds it, so no import does. `sure`, text DEMONSTRATED.
- **N6.** Two topo lib tests fail on the head **and on the merge base** in the dev profile at default features:
  `live::tests::the_public_surface_door_is_read_only_outside_the_crate` and
  `boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`. Not this PR's. The body's topo
  counts are for the `ci` profile with all features, which I did not repeat. `sure`, DEMONSTRATED.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **The first three matter most.**

- **S1 (Q1, Q7). Five helpers for one idea.** `crates/geom-brep/src/recourse.rs:178-220`: `at_build`, `at_rest`,
  `build_door`, `rest_door`, `own_defect_ending`. All five say "the import door wins; otherwise this one". The first four differ only in
  whether `None` stays `None` or becomes the default, and nothing in the names `at_rest` and `rest_door` says which is which. A reader has to open the
  file each time, and a wrong pick compiles. `sure`.
- **S2 (Q1). `own_defect_ending(Stored(KernelOrFile), at)` is `defect_ending(rest_door(at))` spelled out.** It
  appears in `props.rs` (4), `euler.rs` (2), `merge_faces.rs` and `chart_region.rs`, while `PropsError`, `FindingFamily` and
  `ValidationError` use the other form for the same words. The table from door to culprit now lives in `ReadAt::culprit` and
  again at each of these sites. When rest starts to panic, one spelling will follow and the other will not. `sure`.
- **S3 (Q7). The door can still be forgotten, and a type could have carried it.** `write(&self, f, at: Option<ReadAt>)` accepts an arm
  that writes a constant ending, and `None` means both "payload only" and, through `rest_door`, "at rest". That second meaning is why
  `{}` of an import refusal still says "a kernel defect or a damaged file". M2 and M3 are two instances of the class. A `write` that returned its
  words and an ending *kind* would leave no arm able to choose a culprit. `likely`.
- **S4 (Q1, Q3).** `scripts/gates/display-payload-only.sh` requires a `reads-at` marker for `rest_door` and `build_door`, and not for
  `own_defect_ending`, which fixes the run-door reading just as much. The sibling left out is the one with the most call sites (12). `sure`.
- **S5 (Q4).** `crates/topo/src/euler.rs:1580` still says "Every other arm ignores `at`". `SplitSmoothRefuted` and `RestJoinMixed` now read it. `sure`.
- **S6 (Q4, Q5).** `crates/topo/src/census.rs`, `TouchUnread::NormalFault` and `fault`: "in either row" describes two rows,
  and `NormalAbort` has one variant. `NormalFault(_)` would take a second one silently as the kernel's, in a crate that elsewhere writes its matches out in full. `likely`.
- **S7 (Q3).** `crates/topo/src/census/same_side_undecided.rs:304` derives the expected `fault` by comparing `what` with
  `FLUSH_NORMAL_FAULT`. The test restates the pairing it should pin, and a new sentence with a fault would expect `None`. `sure`.
- **S8 (Q5).** The doc comment of `at_the_import_door_no_finding_blames_the_kernel` says the samples hold every variant, "so an arm added with a
  constant ending fails here". That is true of `ValidationError`'s own variants and not of what they carry (M2), and the comment draws no such line. `sure`.
- **S9 (Q8).** `ValidationError::particulars` and its classifiers now thread a door through a file of 22,764 lines, and `Option<ReadAt>` appears
  in 47 signatures or bindings across the two crates. Each step is reasonable; together it is a parameter that has become ambient. `likely`.
- **S10 (Q1).** `LaminaWedge`, `StaleContactDeclaration`, `JoinDesync`, the unread contact and `mint.rs`'s `builders` closure each branch on
  `is_file()` by hand. That is a sixth way to say "at the import door, say something else", in five local shapes. `likely`.
- **S11 (Q5).** `StepImportError::MalformedReal` now covers a well-formed real that is too large. The `Display` arm tells the two apart by parsing
  the token again, so a caller matching the variant, or Python's `malformed_real` tag, cannot. `likely`.
- **S12 (Q6).** The byte comparison behind "nothing moves" was a temporary test. A claim that rests on a measurement owes something that goes
  red, and this one has nothing; `probes/topo-samples.patch` is mine if it is wanted. `likely`.
- **S13 (off-target).** Interpretation refusals print `(step_import::Reading::BuiltSense)` to the reader of a file. `sure`.
- **S14 (off-target).** `TierInvalid` joins its verdicts with "; " and each now ends in its own full sentence, so an inside-out cube says "There is no way
  through: the file is damaged; report it to the program that wrote it" six times in one line. `sure`.

## Spec deviations

Reported: `RimOffWallBoundary` is gone; the constant endings left elsewhere; `fault` added; the last-resort note kept; the panic not built.
Silent: `FindingFamily::recourse`'s public signature (N1), and the four doorless arms (M3), which the body's list of what remains does not name.
No ratified text changed. The geom-core page's edits re-word what the code now does.

## Ratings

- **Idiom and structure: 3.** The classifiers taking the door as an argument is right, and `DEFECT` is gone. Five overlapping helpers and two spellings of one ending (S1, S2) take it down.
- **Test quality: 4.** Real STEP texts carry the claim, and class 12 now asserts. The sample test has less reach than its comment says (M2).
- **Doc and comment honesty: 4.** The body discloses what no check proves. M1, S5 and "no infinity reaches a construction" are the exceptions.

## What I executed

All in the dev or release profile at default features and ε = 1e-9, on this machine.

- **STEP corrupter** (`probes/step-corrupter.patch`), release: numbers zeroed, negated, nudged, scaled or overflowed, senses flipped, references swapped. About 12,500 mutants on the head, one batch at ε_in = 1e-4. 0 panics.
- **The same 3,449 mutants on head and merge base**, verdicts compared line by line.
- **Sample dump** (`probes/topo-samples.patch`) on head and merge base. My first comparison was void: both worktrees shared a target directory, and the merge base's `topo` had linked the head's `geom-brep`. The result above is from a separate target with the merge base's own crates rebuilt.
- **Planted faults** (`probes/plants.patch`): a panic in `SizedDecision::words`, and a kernel ending in `NoOutline` and in `MergeCoplanarError::Op`.
- **Two-box assemblies**: 12 gaps and overlaps at each of two uncertainties, and 72 offsets, read with `{}` and `render()`.
- Single files for N2, N3 and an inside-out cube.
- I did not rerun the suites the body lists.

## Does the local evidence cover the gate?

Mostly. There is no hosted run, since this is a draft. The body's local runs cover clippy, the five crates' tests, two more tolerances, the dependents and the
gate scripts, on `af197ad3f`. I checked that the head adds only a line wrap in `validate.rs` and two tracker files. Still not run by anyone: the slow set
that the `ci` profile leaves out, and pncad-py's Python tests. The second matters more than usual, because Python shows
`render()` and its texts moved. The hosted gate should run before merge.
