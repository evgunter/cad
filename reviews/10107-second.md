(second review of PR 10107)

Reviewed at c2ddcc4d158, still the PR's head when I last looked. I read the three commits and the merge's hand-made parts, drove release builds of this head and of main at 41e77190d8e, and wrote three new rows.

**Verdict: the design is right and my first three MAJORs are fixed. One MAJOR remains, and it is on main too, so whether it holds this PR is yours to rule. The missing name tables (my old finding 3) are still missing in three places a person reads.**

Tests: `ux/review-part-version-tests-2` at 052f5a148e3, one commit on the head. **Its three new rows fail at the head.** My three old rows and the lane's 11 `part_version` rows pass.

## Findings

**1. MAJOR (sure; driven, red row; same on main, not a regression). With colliding ids, deleting the host's feature breaks a fillet on a copy.**
- Host saved from pin, with a fillet on pin 2's edges. Select the host's Extrude 1. Its button says "Delete and 1 dependent feature, stranding 2 names". Both names are pin 2's.
- After the press, the notice says "Fillet 1 selects the end rim edge … of Extrude 1; this edit deleted Extrude 1, which minted the name, so Fillet 1 refuses".
- In that session Fillet 1 still reads Ok, even when the file is reopened in the same app. Save it and open it in a **new process**, and it fails: "this fillet's edge 0 is stranded: a node not in this document was deleted".
- Causes: `stranded_references` (`edit.rs:6617`) compares `carrier.name().node == deleted`, and `ResolveError::part_name` (`resolve/mod.rs`) asks the mint log, which a shared id passes. Neither asks where the name is read.
- Likely the same class, read but not run: `edit.rs:~6856`, where a dropped profile step is matched against every carrier's name.
- The tracker row lists the sentences the mint log gets wrong. It does not say that a delete, or an evaluation, gets it wrong.
- Row: `a_deleted_host_feature_strands_no_name_of_a_copys` (editor-core).

**2. should-fix (sure; driven on both, red row; a regression). A committed clearance does not say which faces it measures.**
- The tool says "pin 2's copy of the end cap of Extrude 1" and "…of the side wall over piece 1…". Once committed, the assertion reads "asked clearance(pin 2's copy of a face, pin 2's copy of a face) ≥ 0 m".
- Main names both faces, though not whose they are.
- Cause: `cleared` (`nodes.rs:1012`) builds `Speaker::of(doc)`. Its caller `requirement_readout` holds `evaluation`, and uses it for the answer only.
- Row: `a_committed_clearance_says_which_face_of_a_copy_it_measures`.

**3. should-fix (sure; driven). "Assert that this holds" does not say what it asserts.**
- Its hover reads "Assert Gap(the side wall over piece 0 … of Extrude 1, pin 1's copy of a face) = 0", beside a row that now names the wall.
- Cause: `finding_offers` (`recourse.rs:399`) builds a speaker with no tables, for the quieting, the recount and the pair offer. I drove the first only, and wrote no row for it.

**4. should-fix (sure; driven on both, red row; a regression). A part's own finding does not say which face of its own copy it means.**
- "asm 1: in its part, the side wall over piece 0 … lines up with pin 1's copy of a face". Main named the wall.
- Cause: `of_the_part` (`checks.rs:909`) starts a new `Speaker::of(part)` and drops the tables `self.by` carries. `checks.rs:858` and `:990` do the same, read only.
- Row: `a_checks_row_in_a_part_says_which_face_of_its_copy_it_means`.

**5. nit (likely; read only).** `placement.rs:1815` says `by.unread()` because "the draft says no read either". Where the operand is a `Select` over a variable, the draft does hold `body.read` (`:1732`), and `through` could say it. I did not find a press that reaches it.

## Not this lane's, but worth a row

**On main, an idle frame of the 100-copy assembly takes about 120 ms. It took 4 ms at my first review.**
- `spaces::name_of` names every unnamed space by walking all the others, on every frame. Stack samples all land there.
- The lane does not touch `spaces.rs`; it came in with the mate-sense work (86be5159e, 81a6b7887).
- With every space labelled it is still about 38 ms.

## Claims

1. **No copy's name read as the host's: broken by 1 only.**
   - Held when driven with colliding ids: a held face over its delete, undo and redo; the tie; the Checks rows; the assertion tool's seats and its two greyed reasons; the split and mirror tools' plane line, with the plane on the body's own copy and on another; a combine and a mate refused over a copy.
   - A coincidence's cells are right in the document's own findings.
   - Not driven: the drawn preview of a cutting plane on a copy's face.
2. **Tables wherever one is at hand: broken** by 2, 3 and 4. I searched by constructor.
   - Judged right without tables, since they say nodes, variables or spaces and no entity: `spaces.rs`, `relations.rs`, `session/range.rs`, `frame.rs:2798`, `:2941`, `:3370`, `:3528`, `pickindex.rs:3735`, `viewport.rs:3132`, `create.rs:3507`, `:3982`.
   - Right, since the refusal carries its own words: `create.rs:2711`, `:3551`, `app/page.rs:169`.
   - Not settled: the Python bindings' check sentences (`pncad-py/src/py/checks.rs:707`, `:716`), which have a document and no run beside them.
3. **"Read nowhere" only where nothing knows: held but for 5.** The `TAG` uses are true: they compare spellings, or say a name with no document. `minted` is used at two places, `spoken_name` and a crossing's `outer`, and the tracker names both. It is honest about words, but see 1.
4. **The strip: held.**
   - At 700, 1280 and 1800 wide with a notice up, both the sentence and Accept are in view and the press works. At 700 both are cut short.
   - With the pointer resting on the row, the reads after the strip stayed put when it went, and closed up once the pointer left. The lane's row covers the strip arriving; it passes, and I did not drive that myself.
5. **The cost of a held face: not back to main's.** Release, 100 copies, spaces labelled, median ms, two alternated runs, nothing else building:

| | main 41e77190d8e | head |
|---|---|---|
| pointer moving, nothing held | 37.7 / 37.3 | 38.1 / 37.3 |
| a copy's face held | 39.2 / 40.1 | 42.6 / 43.4 |
| hover on that face | 40.1 / 40.3 | 42.3 / 44.0 |
| Checks open | 43.7 / 46.0 | 45.7 / 45.6 |

   - A held face is still about 3 ms over main; Checks is within the noise.
   - `marks::focus` no longer looks like the cause: it was in 1 of 60 stack samples. The Properties pane's slot rows were in 3. That is few samples, but it fits: the pane now draws the copy's slides and spins, which main did not. If so the cost is the feature's own, and I would not hold the PR for it.
6. **Old findings.**
   - 6, done: a failed copy "holds another version than the one this document asks for", and the offer stays.
   - 8, done, both halves, each with a row.
   - 9, done: `document_replaced` clears `pending_added`.

I found nothing wrong in the merge's hand-made parts. The PR body is out of date: it still says the strip is drawn last on the row, that a failed instance does not say this line, and that clearance, resolve and naming errors are "not done". I pushed only the test branch and posted nothing to GitHub.
