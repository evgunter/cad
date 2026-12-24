# Review of PR 10667

## 1. Verdict

**APPROVE-WITH-FIXES**, at `dfdefbe8bfcba7bb4ae508af76f860171e98dc81`.

I found no wrong body, no wrong name and no silent misplacement. `in_order` is identical to main on everything I compared. The fixes to make before merge are finding 1 (a gate this PR turns red) and findings 2 to 5. No finding is a MAJOR.

## 2. Findings

### MAJOR
None.

### MINOR

**1. The PR turns the lint job red: two doc links point at a function it deleted.** `crates/sweep/src/skin.rs:728` and `:1803` link to `side_curve`, which this PR replaced with `stretch_curve`. Sure. DEMONSTRATED.
- Ran `cargo doc --no-deps --document-private-items --lib --all-features -p sweep -p editor-core -p pncad` with `-D warnings -A rustdoc::private_intra_doc_links`: two `unresolved link to side_curve` errors, and `sweep` could not be documented. `editor-core` and `pncad` were clean. I set those flags by hand and did not run `scripts/doc-gate.sh` itself.
- `ci.yml`'s lint job runs that gate (`:468`). It has not run on this head: the PR is a draft, and every CI job but the filter and `gate ok` was skipped. The PR body lists clippy, check and `scripts/gates`, and not the doc gate.

**2. An edit that keeps a step but drops one of its pieces strands a strut and does not report it.** `crates/editor-core/src/edit.rs:8571` (`stranded_struts`). Sure. DEMONSTRATED by a red probe, `a_piece_a_kept_step_drops_strands_its_strut`.
- `circle_split` 6 to 4 with the step id kept: struts 5 and 6 lose their pieces, and the edit reports no `StrandedStrut` (expected `[4, 5]`, got `[]`). A rectangle redrawn as a circle under a kept id does the same, from Python.
- Evaluation does refuse typed (`strut_not_drawn`), so nothing is misplaced.
- The function only looks for steps that no profile holds. The same `SetProgram` arm already knows about dropped pieces: `Reshaped::took` gives `Took::Piece`, and its comment names "a `circle_split` count dropped". A name on that piece is reported and a strut is not.
- `StrandedAxis` has the same shape, by inspection only.

**3. The refusal for a missing piece is untrue when the piece never existed, and neither door catches it.** `crates/editor-core/src/eval/mod.rs`, the `StrutFault::NotDrawn` arm; `edit.rs` `loft_structure_fault`. Sure. DEMONSTRATED by a red probe, `a_piece_never_drawn_is_not_said_to_be_gone`.
- A strut on piece 7 of a rectangle inserts, saves and loads. Then the loft says that it ends "at a piece 7 that "Q" **no longer draws**". `Role.Leg` on a rectangle gives the same.
- A revolve's axis on such a piece is refused at the edit door (`LineFault::NoSuchPiece`, `pose2.rs`, by inspection), so the two features hold a `DrawnPiece` to different rules.

**4. A strut that ends on an edge two sections share refuses as a "kernel defect".** Sure of the behaviour. DEMONSTRATED from Python.
- Two or three 2 × 2 squares hinged about their bottom side (stations `spin("x", 30°)`, …), with one strut part way along that side at the same fraction on each. The refusal: "two edges meeting at a vertex lie on one curve and are one edge … There is no way through: this is a kernel defect or a damaged file; report it".
- The same loft with no extra strut, or with the strut on another side, builds.
- **It is probably older than this unit**: a station on the hinge under `in_order` refuses with the same words here, and `in_order` matched main wherever I compared them. I did not run it on main. The unit makes it reachable from any strut, and the text tells the author that a legal match is a defect. I found no row for it, by a quick search.

**5. Four guarantees have no test that can fail.** Sure. DEMONSTRATED. I planted all four faults in one build. The fast set of `editor-core::all` (3,048 run) and the 8 match tests, slow ones included, stayed green apart from my own probes.

| Planted fault | What it breaks |
|---|---|
| the pieces of a match not fed to the loft's content key (`eval/mod.rs`, `feed_drawn_piece`) | a rewritten match is answered from the previous run: a stale body |
| `StrutFault::LoopsApart` never raised (`eval/wire.rs`, `kernel_match`) | a strut from an outline to a hole is taken for a strut of the first loop |
| a carried strut keeps its source's index id (`refactor.rs`, `piece.member`) | a split of a loft matched on a repeated hole refuses |
| a loop numbered canonically and not as written (`say_match_site`) | the refusal names the wrong loop where a hole is written first |

The real code is right in all four. The deleted `a_loft_refusal_asks_for_what_the_loop_can_take` held the fourth, and held the memo for its own wording. Four probes on my branch go red under the four faults and are green without them.

**6. The Python stub does not mention `stranded_strut`.** `crates/pncad-py/pncad.pyi:7604` (`class Maintenance`). Sure. DEMONSTRATED: a Python edit returned `variant == "stranded_strut"`, and the stub's closed list for `variant` and its account of each kind both leave it out. `stranded_axis` is in both.

**7. A deleted test was red on main, and the PR body does not say so.** Sure. Checked against CI and the tree.
- `three_sections_of_different_counts_come_to_one` failed in the nightly on main (run 51517239357, `b5f71c32d3`), and `work/green/main-red-three-slow-rows-of-topo-and-editor-core-at-3c43114.md:20` tracks it. Deleting the file ends that red without settling what it showed.
- That row still cites the test with no note, against the body's "The rows that cite them now say where they are".
- `work/loftmatch/cap-plane-refusals-end-as-typed-kernel-defects.md:39` and `work/encl/a-typed-kernel-defect-ending-may-launder-a-bug-d2-forbids.md:275` still say that `validate_loft` refuses mismatched sections first, by `SectionShapeMismatch`. It no longer checks counts across sections.

**8. Three places still say that a loft pairs position `k` of every section.** Sure. BY-INSPECTION. `crates/editor-core/REFERENCES.md:270`, `crates/editor-core/src/program.rs:3295`, `crates/profile/src/validate.rs:1564`. That is now `in_order` only. The body's sweep searched for symbol names, which could not match prose.

**9. A circle its author split in two is called "(a circle, read as two arcs)".** `crates/editor-core/src/eval/mod.rs`, `say_match_site`. Sure. DEMONSTRATED by a red probe, `a_circle_split_in_two_is_said_as_written`. The test for it is "two pieces, the first of role `Piece`", which `circle_split(n=2)` also meets. The refusal this PR removed told the two apart.

### NOTE

**10.** `EndNotWithin` advises "or end the strut at the vertex". In an otherwise complete match that vertex already has a strut, so following it gives `EndsShared`. Sure. DEMONSTRATED: fraction 0.0, then the vertex.

**11.** `EndUndecided` and `EndsUndecided` say "section 1" where every other match refusal names the profile, since they do not go through `MatchSite` (`strut.rs`, `write_naming`). Sure. DEMONSTRATED.

**12.** `NODE_ERROR_KIND` lists `LoftStrut` twice (`crates/editor-core/tests/refusal_concision_chains.rs:713` and `:714`). Sure.

**13.** Inserting a corner in a side moves the strut of an untouched corner. `Vertex { piece }` is where the piece starts, so if the kept id goes to the second half, the strut that stood on the old corner now stands on the new one. It cannot build silently, since the old corner then has no strut, but the refusal asks for a strut at a corner that had one. Following it in the obvious way gave me `StrutsCross`. Sure. DEMONSTRATED.

**14.** A strut 2e-8 m from a vertex is accepted, and measuring the body then refuses because a face's area is undecided. Two struts 2e-7 m apart build and measure. Sure. DEMONSTRATED. I did not check whether other verbs do the same with such a sliver.

## 3. Spec deviations

| Deviation | Reported? |
|---|---|
| `wrap`, and a wall that comes to a point, are not built | Reported, with rows |
| A station and each joint of a `circle` count as vertices, so `in_order` joins two circles, where the row said a whole circle refuses | Reported in the README and the row |
| An ellipse arc refuses before the match is asked | Reported |
| Two test files deleted | Reported, but not that one of their tests was red on main (finding 7) |
| A lost piece is reported only when its step is gone (finding 2) | The doc of `StrandedStrut` says it. The PR body does not say it is narrower than what names get |
| "A strut on a repeated side" is not possible from Python | Reported, with a row |

I found no default match at any door. `sweep_body` uses `InOrder` internally, where every section is one profile.

## 4. The claims

1. **It builds what was ratified: held**, with the deviations above. Leaving the match out is a `TypeError` in Python and a load error naming `matching` in a file.
2. **The resolver is right: held.**
   - Kernel fuzz: 380 random cases in 19 seeds. Lines, arcs, split circles, loops drawn either way, holes, 2 or 3 sections, extra struts, shuffled lists, v-degree 1 and 2. 82 were invalid profiles, 175 built and measured, and 123 refused at rest as unfinished bodies.
   - For all 298 valid cases, each wall's rims were compared with points I computed from the sections' carriers, to 1e-11: none off. The match refused none of them.
   - All 175 volumes agreed with my own quadrature within the kernel's pad plus 1e-8 relative.
   - The reference takes each segment's carrier and canonical order from the profile door. Everything after that is mine.
   - In-band ends refuse as undecided, and shared, crossed, out-of-range and NaN ends each refuse.
3. **A fraction is by arc length, as drawn, and its cut is exact: held.** On a hole's circle, whose canonical walk is reversed, fraction 0.1 landed at 2(cos 18°, sin 18°). Fractions of 1e-7, 1e-6, 1e-4 and 1 − 1e-7 build. The fuzz did not aim at sub-arc joints.
4. **The bodies are right: held.**
   - v-degree 2: circles of radius 5, 6, 5 with five struts gave 1011.59284 against 322π = 1011.592834, and v-degree 1 gave 952.949773 against 952.949772.
   - `in_order` against the merge base `a21e4c18c0`: 40 random lofts, 18 with identical bodies (the whole `Debug` text), keys and meshes, 22 with identical refusals (first 200 characters).
5. **An edit moves the struts, never silently to a wrong piece: held for the second half, broken for the report** (finding 2).
   - Tried: resize, insert, delete, rotate the start, reverse the drawing, change a split count, change the verb under a kept id, delete the profile, `set_members`, sections added and dropped by `SetLoftSections`, a repeated hole, split and inline. Each built the right thing or refused typed.
   - One case builds without comment by design: a rectangle's step id kept on a `circle_split(4)`, where piece `k` means another side. The author asked for the id to be kept.
   - Undo is the caller keeping the old document, so I ran nothing for it. Copying a part I did not run.
6. **Names: held.** Ids are unique and stable, and survive a slide, a parameter change, a middle section added and dropped, and a save and load. Corner names equal `in_order`'s names. Split and inline map the ids. `lib_g16`'s digests for `loft_prism` are main's.
7. **The file and Python doors: held, except finding 6.** A document reloads to the same text. A missing match, a short strut, swapped ends, an unknown field and an unknown match each refuse; all name what is wrong, except `null`, which says only "expected value".
8. **Refusals are true and their recourse works: broken in places** (3, 4, 9, 10). Followed and built: `VertexCounts` and `VertexWithoutStrut` (rectangle to circle, triangle to hexagon). `StrutPiece`, `NotDrawn` and `StrutEnds` name the right act; the unit's test follows `NotDrawn`. What was lost with the old refusal: telling a split circle from a circle, loop numbering and memo coverage (5, 9), and the warning that `in_order` twists where the starts face apart.
9. **The pins and the reds: held, by run.**
   - Head and `a21e4c18c0`, `editor-core::all`, dev build. On both, the same eight documents are red in all three suites: `axis_projection`, `die_composed`, `die_composed_tour`, `die_pips`, `die_tool`, `kitchen_sink`, `pin_in_bore`, `revolves_on_one_axis`.
   - Between the two trees only `loft_prism` differs, in the two suites the body names, and in none in `lib_g16`.
   - `SAID_DIGEST`: main `0x0c8a91b60e8481ce`, head `0x645948d5125cf85a`. That the difference is the loft's tag alone I did not check.
   - Probe run 51593753552: 9,399 of 9,400, one failure, `every_node_shape_states_its_signature`. Run 51607331511 at `2993c49590`: all 9,451 passed. Both as stated.
   - Not checked: the "124 placed bodies" dump, the two `scripts/gates` reds, the demos' builds, clippy.

## 5. What using it showed

- **It solves the problem.** The guide's example runs as written. A rectangle to a circle, a triangle to a hexagon, and a three-section duct with a hole (one section with the hole written first) all build at v-degree 1. The duct refused at v-degree 2, because faces turn between convex and concave along an edge.
- **Six struts is a lot to write for the first loft everyone tries**, and it takes knowledge the docs do not give: which arc of a `circle` is piece 0, where it starts and which way it runs. `rectangle`'s stub says this for its sides. `circle`'s says nothing.
- **Python cannot read a match back.** `Doc.strut_ids` gives ids and nothing gives the ends, so moving one strut means writing the whole list again from the author's own records. `repr` gives `LoftMatch(6 strut(s))`.
- **The refusals teach well.** From `in_order` I reached a working match by following them, one missing vertex at a time.
- A fraction read from a named parameter works, and slides the seam with no renaming.

## 6. Rubric

- **Idiom and structure: 4.** Resolving to struts and cutting before the skin let the walls, caps and pins stay as they were, and `cut_at` replaced a copy. The strut-id machinery is a second copy of the section-id machinery.
- **Test quality: 4.** The volume references are independent, and the kernel refusals are pinned exactly. Finding 5 is the gap, all of it on the document side.
- **Honesty of docs and comments: 4.** The *Not yet* list and the pins section are accurate. Findings 1, 7 and 8 are the exceptions.

## 7. Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. The ones that matter most are S1 and S2.

- **S1 (Q1). A strut's id is a second copy of a section's id, at every layer.** Sure. `StrutIdFault`, `StrutIdBreak`, `check_strut_ids`, `strut_ids_recourse`, `NameOnDroppedStrut`, `StrutMap`, `strut_dict`, `strut_id_fault_tag`, and the second loop in `validate_snapshot` each repeat their section twin, and several say so ("as `SectionIdFault` says it of its sections'"). `admit_ids` and `MintedKind` are shared, so the core has a home and its callers do not. A third kind of minted id would make a third copy.
- **S2 (Q1, Q7). One word, two numberings, in one error enum.** Likely. In `LoftError`, `LoopSegment` now counts a section's own segments and `PinnedSite` counts struts (`crates/sweep/src/loft.rs:560` to `:607`). Both print "segment 2". An author who listed struts cannot map `PinnedSite`'s number to anything written, since it is neither the vertex's number nor the strut's place in the list.
- **S3 (Q7). The refactoring's maps are a five-part tuple read by position** (`refactor.rs`, `self.maps.3`, `self.maps.4`). Sure. The maps have distinct types, so a mix-up would not compile, but a reader has to count.
- **S4 (Q5, Q7). `Rim::Point` is public and no match can produce it.** Sure. `Round` is built to hold shared points, a unit test covers that state, and `cut_loop` has an `unreachable!` for it. It is there for the next unit. Until then a reader of `Rim` handles a case that cannot come.
- **S5 (Q2). `Struts::listed` is "empty where the match lists none"**, set by a second constructor step (`listed_at`). Likely. `emit_sweep.rs` then carries `Option&lt;StrutId&gt;` with an `unreachable!` for a strut within a side that has none. The invariant spans two crates in comments.
- **S6 (Q7). `kernel_match` ends with `on.unwrap_or_default()`**, so a strut with no ends would be put on loop 0. Likely harmless, since the edit and load doors refuse it. Elsewhere this code says `unreachable!`.
- **S7 (Q1). The rectangle-to-circle volume is written twice**, in `sweep::test_support` and in `test_loft_sections.py`, with the same six angle pairs. Unsure that it matters: the Python one is there to be independent of the kernel.
- **S8 (Q2). Some reflowed docs read badly.** Sure. `loft.rs`, header: "struts swept per strut and per joint". `skin.rs`, `LoftGeometry`: a line broken after "construction and every". `strut.rs` uses `Struts` for the resolved value and `LoftMatch::Struts` for the author's list.
- **S9 (Q6).** The deviations that owe follow-up have rows, except findings 2 and 4.

## 8. What I did not run

- Interval, dual and symbolic scalars, and any ε but the default.
- The viewer, STEP export, the demos, `benches`, clippy, `scripts/gates`, and the unit's own Python suite and `ty` fixtures.
- A loft through more than three sections, and v-degree above 2.
- An external check of the meshes (admesh), and point membership. "Orientation" rests on the kernel's at-rest gate and on the signed volumes.
- Planted faults in `crates/sweep`.
- Finding 4 on main, and the `StrandedAxis` half of finding 2.

## Isolation, and the branch

I read no other review's branch, message, artifact or comment, and nothing of PR 10577 beyond what PR 10667's body says of it.

Probes are on `<probe branch>`, as `<probe commit>`:
- `crates/editor-core/tests/review_10667_match.rs`: 7 tests. **Three are red on purpose**, for findings 2, 3 and 9. Four are green, for finding 5.
- `crates/sweep/tests/review_10667_match_fuzz.rs`: 1 fuzz test, green, about 0.1 s at effort 1.
