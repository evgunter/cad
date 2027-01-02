# Review of PR 12418 at `e06df24a1ca`: a document claims release and least draft

## Verdict: APPROVE-WITH-FIXES

No claim I asked gave a wrong `Holds` or a wrong `Violated`. What needs fixing is what is said and drawn about an answer, and three holes in the tests. F1 is the one to fix first. All `file:line` are at `e06df24a1ca`.

## Findings

### MINOR

**F1. A failed release of one member of a pattern has no body name, no line and no lit face in the viewer.** `crates/viewer/src/nodes.rs:1462` (`seat_said`), `mould_failure` in the same file (`evaluation.read_port(body)?`), `session.rs` (`assert_mould`, which offers this path: "a pattern's by the member the picked faces are on").
DEMONSTRATED, probe `p_the_worst_member_is_the_one_marked`: three notched blocks from one indexed extrude, the tool's own pick of member 1's side, commit. The verdict is right. The row reads "asked **an unnamed variable** releases, found an undercut of 0.0003728437 m ...", `mould_failure` is `None`, and the site marks 0 faces. A claim over every member (`Node::releases` of the indexed read) reads the same way, "broken on 3 of 3 members", and also draws nothing. A least draft of the same member is named, lit and marked. So `crates/viewer/README.md` ("the picture draws the undercut's line") and the PR body are untrue for these.

**F2. Nothing in the viewer says which pull a claim is along.** `crates/viewer/src/nodes.rs:1045` (`asked`).
DEMONSTRATED, `p_two_releases_of_one_part_are_told_apart` and the scripted window: releases of one part along z, y and x read "asked Extrude releases" three times, one broken and two holding. The `Reads` fold says only "pull: Extrude", and no face. An author with two claims on a part cannot tell which one failed without re-picking its pull.

**F3. The undercut's size on the row is a witness's, not the part's, and reads as the part's.** `crates/viewer/src/nodes.rs:1067-1073`; `crates/pncad-py/pncad.pyi:7009` and `crates/pncad-py/src/py/value.rs:1435` ("How far apart the two are").
DEMONSTRATED: a V-notch 1 m wide at its mouth reads "found an undercut of 0.0559016994 m", an eighteenth of it; the author's own screenshot says 0.000559 m for a 10 mm notch and draws a tick at the fold. `mould.rs` says the gap is "at least" that; neither Python nor the row does. Someone who edits the part by that number will still be held fast.

**F4. Python's docs say `short` is "the face that falls the farthest behind", and it need not be.** `crates/pncad-py/pncad.pyi:3259`, `crates/pncad-py/src/py/doc.rs:4414`.
DEMONSTRATED (`pyprobe4`): two upright walls 1.24 m and 1 m tall, asked 2°. Told: the 1 m wall, behind by 0.0349 m. The other alone is behind by 0.0433 m. The kernel's own doc says it stops within a quarter ("Which face is told", `topo/src/least_draft.rs`).

**F5. Python's docs say a claim of no faces fails its node, and it is refused at the insert.** `crates/pncad-py/pncad.pyi:3261-3262`, `crates/pncad-py/src/py/doc.rs:4415-4417`.
DEMONSTRATED: `Node.least_draft(part, [], pull, 1*deg)` raises `EditError` `selection_shape` from `Doc.insert`. A caller who catches `EvaluationError` `least_draft` as documented never sees it. The guide has it right.

**F6. `if verdict:` passes for a claim that failed and for one not decided.** `crates/pncad-py/src/py/value.rs` (`Verdict`, no `__bool__`).
DEMONSTRATED: `bool(v)` is `True` for `Violated` and for `NotDecided`. Older verdicts do the same, so the class is not the unit's, but the brief asks for it by name, and `assert verdict` is what an author writes first. `v.holds` is right, and `v == True` is `False`. Two equal verdicts do not compare equal.

**F7. A curved face becomes the pull when the measure is changed.** `crates/viewer/src/combine.rs:2763` feeds the clearance's first face with no evaluation, so the flatness check is skipped.
DEMONSTRATED, `p_a_curved_first_seat_becomes_the_pull`: pick a rod's wall for a clearance, turn to releases, and the wall is held as the pull; the commit is then refused (`CurvedPlane`). The same pick made in the releases form is declined with a sentence. `mouldtool.rs:22` says "it is not taken as the pull". No wrong claim can be made.

**F8. "Neither answer depends on which way the pull runs" is too strong for a release.** `crates/viewer/README.md:1457`, `crates/viewer/src/mouldtool.rs:13-14`, `crates/editor-core/src/measure.rs:626`, `crates/pncad-py/pncad.pyi:3236`, `crates/pncad-py/src/py/doc.rs:4395`.
BY-INSPECTION: main's open row `work/demould/a-pull-is-refuted-one-way-and-undecided-the-other.md` records bodies that are refuted along a pull and `NotDecided` against it, on intervals. I tried to reproduce it in a document with that row's ring and disc (`p_a_release_asked_both_ways`) and stopped the probe after nine minutes with no pose answered, so this rests on the row. The truth does not turn on the sense, and the three-state answer can. It matters because the viewer uses it as the reason not to offer a flip, and a flip is what would decide such a claim. `docs/DRAFT-DESIGN.md`'s table discloses the moved body and not this.

**F9. The tests do not see the pull moved into the body's frame.** `crates/editor-core/src/eval/wire.rs:3630` (`heading_into`).
DEMONSTRATED by mutant `no_read_into`: using the pull as it was read leaves all 15 of the author's tests green, and Python's 9 too. The code is right: my probe `p_a_turned_copy_is_pulled_in_its_space` (a turned copy pulled along another body's face) passes, and fails under the mutant. The author's copy test reads its pull off the copy itself, so the two frames are one.

**F10. No test holds the datum rule of a claim's pull.** `wire.rs:3625`.
DEMONSTRATED: `twice = true` and no `carries_datums` at all both survive every author test. The PR body discloses the first and not the second. Claim 3 below has the numbers a test could use.

### NOTE

- **N1.** For a release, the tool shows "faces to claim: none picked" beside an enabled Commit, and a wall picked later is listed as a face to claim though the claim is of the whole body (`mouldtool.rs:202`). DEMONSTRATED in the scripted window.
- **N2.** A claim's body and faces cannot be re-picked in the viewer (`combine.rs:1383`). Its pull can. To mend a wrong face the claim is deleted and made again. DEMONSTRATED. Not in the PR body's limits.
- **N3.** With two placed copies, the line is drawn on both and only one copy's faces are lit (`marks.rs`, `parts.iter().find_map`). The PR body says "Both are drawn on each placed copy". DEMONSTRATED (two segments, two lit ids for four faces).
- **N4.** The angle refusal mixes units and says its range twice: "a least draft of -0.01745 rad is not between 0 and 90 degrees. Recourse: ask an angle from 0 to below 90 degrees". 90° is "not between", 0° is accepted. DEMONSTRATED.
- **N5.** `least_draft` is decided at a dual and `releases` is not. That follows from the kernel's bounds, but no page says so. DEMONSTRATED (`p_the_claims_at_a_dual`).
- **N6.** Over a parameter box a notch 0.3 to 0.7 deep everywhere is `NotDecided`, not `Violated`. Sound, and less than one might expect. DEMONSTRATED.
- **N7.** `mc.rs:568` now reads any assertion's `holds()`, so a decided clearance would count in a Monte-Carlo run where it never did. The PR body does not say so. BY-INSPECTION; I did not find a clearance that is decided there.

## The twelve claims

1. **No false `Holds` or `Violated`: held.** 780 release answers and 780 draft answers on random prisms, at home, placed far and turned, and mirrored, four pulls each both ways, agree with an answer worked out from the outline. Two solids in one body, two equal bodies and a turned copy are right too. Curved bodies and instances were not fuzzed. The author's not-decided examples still are.
2. **Not decided is never read as holding: held, but for F6.** Python `holds` is `None`, the window counts "1 requirement broken, 1 requirement undecided" apart, Monte-Carlo counts no reading, a straddling box is not decided.
3. **`twice = false`: held, and the two do differ.** With a datum chart near its pole, at a tilt of 1.76e-6 the draft builds while both claims refuse. Near its conditioning limit, at 5.39e-6 the draft refuses while both claims answer. `false` is right by dimensions: a turn of the pull moves an overhang or a shortfall once, and a drafted wall also turns. The derivative was not checked.
4. **Answered anew when read things change: held** for the pull, its role, the angle, the selection and a variable; an unrelated insert keeps both keys. The tolerance was not reached: one process holds one ε, and another is refused.
5. **What fails is named right: held for faces, points, gap, reach and after a move; broken in the viewer for a pattern's release (F1)**, and see N3. 80 undercuts: each end lies on the face it is named with.
6. **Edits keep a claim whole: held.** Re-picking a claim's pull in the viewer commits and turns `Broken` to `Holds`. A pull at a role is re-asked. Rename, undo, save and load are right. Deleting the body leaves a typed `unresolved_read`; the delete gesture hands both claims the undrafted block. A split refuses to sever a claim from its body, with a way through. An old file was not loaded; the new wire keys are all optional.
7. **Independent of the pull's sense: held as truth, broken as an answer (F8).** Least draft, whole bodies included: held in all runs.
8. **`ReleaseDoor`: held.** It is `DraftDoor`'s shape, with its constructor, `NoLane` and wiring tests. A dual's answer is a variant of its own (`NeedsCertifyingLane`) with its own sentence; through `holds()` alone the two are one `None`.
9. **Refusals: held, but for the texts in F5 and N4.** `no_faces` is reached by no document. I would keep it: the kernel answers that no faces hold, and this is the last guard against that pass.
10. **The tool: broken at F1, F2 and F7.** Otherwise a claim was made, read and undone in the scripted window with no wrong turn.
11. **Mutants:** below.
12. **Guide and design page: held.** The guide's example runs as written. DRAFT-DESIGN's row comes out rightly; F8 is the gap.

### Mutants

Killed: `whole_body`, `no_space`, `gap_reach`, `reach_zero`, `tall_is_short`, `release_undecided_holds`, `draft_undecided_holds`, `dual_holds`, `key_no_names`, `mc_undecided_holds`; viewer `v_no_faces`, `v_undecided_holds`, `v_no_why`, `v_no_map`, `v_one_face`, `v_no_copying`; Python `py_holds`, `py_no_reason`, `py_faces`, `py_behind`.

**Survived:**

- `no_read_into` (F9), `twice`, `no_carries` (F10).
- `swap_faces`: leaves and enters exchanged, in Rust. Python's test kills its own twin.
- `py_points`, `py_at`: an undercut's ends exchanged, and a wrong coordinate in `short.at`.
- `unproven_no_faces`: a not-decided release that names no face. `angle_hi`: a negative angle told by its wrong end, equal at f64.
- `always_supersede`, `never_supersede`: what a claim leaves in the decision log.
- `v_best_member`: a pattern's best member told as its worst. `v_on_pull`: a later face on another body ignored. `v_no_flat`, `v_pull_lost`, `v_arm_zero` (the cross has no arms), `v_no_space`, `v_no_fallback`, `v_no_probed`.
- `no_sort`, `lean_least`, `key_same_kind`, `key_sel_tag`: no probe of mine told these from the original either.

## Deviations

Disclosed: no claim of no faces; the door; seats of their own; no bound shape; answered at f64; `twice = false`; what is not tested.
SILENT: a clearance in a Monte-Carlo run (N7); a claim's body and faces cannot be re-picked (N2); the pull's sense (F8); `carries_datums` untested (F10).

## Scores

- **Idiom and structure: 4.** The claims follow the draft's and the clearance's paths at every layer, and `match`es are spelled out. The viewer's body lookup is the weak spot (F1).
- **Test quality: 3.** Verdicts, keys and the third state are well held. The pull's frame, the datum rule, patterns and the evidence's order are not.
- **Honesty of docs and comments: 3.** The PR body and the guide are candid. Two Python sentences are false and two claims are too strong (F3, F4, F5, F8).

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Not Q8. The ones that matter most are marked ★.

- ★ **S1 (Q1, sure).** `crates/editor-core/src/mould.rs:301`: a third `label` with "Holds" and "Violated", beside `measure.rs:1242` and `clearance.rs:422`. Its doc says "in a clearance's words", which is the sign of a rule with no home. Class: a word list written once per verdict type.
- ★ **S2 (Q5, sure).** `crates/editor-core/src/doc.rs:4701`: `Reader::of` now sorts `Leaning` as observing and leaves `Released` as constructing, though `Released`'s own doc says the claim "does not build from" it. The only consumer ignores the argument (`doc.rs:3269`, `_reader`). So the new arm does nothing, and it disagrees with its neighbour.
- ★ **S3 (Q4, sure).** `crates/viewer/src/combine.rs:1957` and `:1986`: "Feed a draft's pull" and "The pull of the draft" now serve claims too. `set_on` is looked up by a `Walls` row, which a claim has not, so a claim's pull is re-picked with no body known and its plane is not drawn across one. The premise "a pull is a draft's" went stale.
- **S4 (Q2, sure).** `crates/topo/src/props.rs:37`: "beside three of those door values", then four are listed. The same diff replaced "ten", "twelve" and "eleven" doors with "many", so the author saw the class and missed this one.
- **S5 (Q7, sure).** Comments were edited without re-flowing: `props.rs:10595`, `doc.rs:4685`, `viewer/src/nodes.rs:2671`, `viewer/src/pane/viewport.rs:1939`, and the header of the new test file. Each has one line far past the rest.
- **S6 (Q1, likely).** `crates/viewer/src/seats.rs:521`: `Releases | LeastDraft` share "a body or a face at each seat", and a claim about a mould has no such seats. The arm looks unreachable, so the sentence is wrong where nobody sees it. An honest arm would say that it cannot be reached.
- **S7 (Q1, likely).** `ReleaseUnproven` (`mould.rs`) holds the kernel's `Unproven`, face keys included, and the same faces again by name. Two lists of one thing, kept in step by `unproven`.
- **S8 (Q7, unsure).** `ReleaseDoor`, `DraftDoor` and `ShellDoor` are now three near-copies: a struct of one pointer, `Clone`, `Copy`, a sealed `Of` trait, a `NoLane` arm and four wiring rows each. I would have looked for one generic door at the third.
- **S9 (Q3, sure).** `viewer/tests/mould_claims.rs`, the last block of the first test: `failed.is_none_or(...)` passes when the row is absent and when it is unanswered. The assertion after it does the work.
- **S10 (Q6, likely).** What is disclosed as not tested (the re-pick of a pull, `twice`) names no row that will test it, and the unit's row closes with this PR.
- **S11 (Q5, unsure).** `docs/GUIDE.md:1858`: "with a V-shaped notch in its left side, and a unit deep" can be read as the notch being a unit deep, which it also is.

## What was run, and what was not

Run, all in the `dev` profile: the author's tests, 15 in editor-core, 7 in the viewer, 9 in Python, all green; Python's binding census and north-star suites, 107 passed and 2 skipped; the guide's example; `scripts/work.py lint`, ok; 22 editor-core, 14 viewer and 6 Python mutants; my 11 editor-core and 5 viewer probes; five Python scripts; the scripted window over two documents, and both of the author's screenshots read.

Not run: the whole suites, clippy and `scripts/gates`; topo's tests; a picture of my own, since this machine has no graphics adapter; anything at a dual but the one probe.

The hosted gate is green on this head but has tested nothing: of 22 checks, 19 were skipped, and the three that ran are `change filter`, `merge ref` and `gate ok`. So the dispatcher is right that the gate has not run.

Probes and mutants (switched by `MUT`) are on this branch. One mutant table was thrown away: its binary was older than the mutants, so all survived. It was run again on a right one.

## Times

Started 05:20:49 UTC, reported 06:34 UTC, 2027-01-02. Roughly 20 minutes of waiting for the one build slot, all of it behind my own builds, and mostly overlapped with reading.
