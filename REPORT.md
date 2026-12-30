# Review of PR 12183, r1

**Verdict: APPROVE-WITH-FIXES.** Frozen head `6bb4dae90`, merge base `06d86624f`.
I found no wrong body and no body that main shells and the PR refuses. The fixes are to tests, text and one unused door. Document names (claim 5) were not run: my build of them was killed for memory.

## MAJOR

None.

## MINOR

**M1. The case that `is_there` is written for is held by no row.** `Trace::cells`, `crates/topo/src/moved_cells.rs` (the comment "whoever has its key").
A used-up face whose key now belongs to another part must still be listed as gone. Mutant `kept` puts back `after.get_face(k).is_some()` for wall faces. The five new rows of `shell_pipe_tee` all stay green, as does my `wall` probe, which has the PR's used-up body in it. On those bodies the used-up keys are not reused, so the mutant changes nothing there. The PR's own "a used-up face is said to be kept" mutant was another edit, and it is red there. So the gap is this branch, not used-up faces in general.
DEMONSTRATED (survival). That a body with a reused key exists is BY-INSPECTION; I did not build one. Confidence: sure of the survival, unsure that the case is reachable.

**M2. `Trace::side` and the "every part" in the search for corners are held by none of the new rows.** `moved_cells.rs` `side`; `cuts.rs` `move_without` (`moved.became(f)`).
Mutant `side` (return `old` unmapped) and mutant `joinends` (first part only) leave the five new rows green. Run over all of `shell_pipe_tee`, they had 33 and 35 rows green and none red when I stopped them. `side` also changes nothing on four of my own bodies, or on `plain 13`. Either a row is missing, or the code does less than its comment says.
DEMONSTRATED as far as run. Confidence: likely.

**M3. `WhichFace` is a stated limit that the design page does not mark.** `crates/geom-brep/README.md`, the paragraph on cuts laid again.
The page now says that the moved wall has "the faces that its cuts and loops then bound", without exception, and lists its *Not yet* cases. The refusal for a part that no cut bounds is not among them, and it has no tracker row. The project's rule is to mark such a gap beside the rule. The PR body does disclose it, and says that no row holds it.
BY-INSPECTION. Confidence: sure.

**M4. The doc of `Qualifier::Keeps` is stale.** `crates/editor-core/src/names/role.rs:1258` still opens "A Split's same-side face piece or vertex copy". The names README (about line 485) still says "`Keeps` at a split". The shell now makes these too, and only the README's table and new paragraph say so.
BY-INSPECTION. Confidence: sure.

**M5. The premise that `keeps` rests on is not always so.** `crates/editor-core/src/names/emit_shell.rs`, doc of `keeps`: "each of the piece's edges holds a stretch of an edge that the face had". The README says the same in other words.
On `plain 13` the inset carries the line where two holes meet past the through hole's own cut. The edge that comes from `34v11` then bounds the twin of `24v7`, a face that `34v11` never bounded. There that twin is whole, so no `Keeps` is made. On a parted twin the qualifier would cite an edge that the face never had. The name would still tell parts apart, so this is about the text.
The edge is DEMONSTRATED, the reach to a parted face BY-INSPECTION. Confidence: likely.

## NOTE

- **N1. `origins_stand` is red on bodies that are right.** On `plain 13` and `joint 132` it says an edge "is between" other faces than its origin was. Volume against the drawing, tier 3 and mesh all pass there, and **main gives the same red on both**. It allows a changed neighbour for `PartOf` but not for `Edge`. The map (`Edge(34v11)`) looks defensible to me: it is still the line where those two holes meet. This is neither a wrong body nor this PR's doing, but the oracle is stricter than what `EdgeOrigin::Edge` promises.
- **N2. After any cut has come off, the refusal returned is the last one, not the first** (`move_past_cuts` overwrites `last`). The PR body discloses one changed message. The comment in `may_turn_on` speaks only of a wall with no cut beside the used-up face. On my 91 same-seed cases no refusal that stayed a refusal changed its kind. DEMONSTRATED for those.
- **N3. The PR's mutants were run before `WhichFace` and two merges.** I re-ran three of its kinds at the frozen head: `search` (three rows red), `whole` (two) and `firstpiece` (two). They still bite.
- **N4. The hosted gate has run none of the test jobs on this head**: every job but the filter, the merge ref and `gate ok` is skipped, because the PR is a draft. The body says so. The `gate ok` tick is no evidence about the code.
- **N5. The names README and the geom-brep README are design pages, and this PR adds to both.** I read the additions as the existing N2 applied to a new case. Whether they need Ev's sign-off is the orchestrator's call.

## Claims

1. **No wrong body; nothing that main shells is refused or changed: held on what I ran.** Same seeds, both sides: 91 cases. 55 ok on both, 17 refused on main and right on the PR, 16 refused on both, 1 refused on main and shelled here but with no drawing to check it by, 1 red on both (N1), 1 not buildable. None went from ok to refused. The kinds covered: unlike arcs, several cuts, one cut through two holes, leaning walls, two lengths of rod, leaning holes, uneven moves. Cuts within 1e-5° of a moved hole's edge refuse as undecided on both sides. Opening the round wall itself refuses, as documented. The two-round-wall "thin tube" fixture is refused on both sides for a fault of my fixture, so **two round walls as one tube is not settled**.
2. **The map is true for every cell: held on what I ran**, by `origins_stand` on every shelled fuzz case, the two reds of N1 apart. Not proved: the oracle samples.
3. **A used-up face is really used up: held on the PR's bodies.** Its three used-up rows pass. My fuzz never drew a used-up face, so I add no body of my own. `faces_lie` samples both ways and would see area that lived on.
4. **`WhichFace`: I found no body, and I think a finished one cannot reach it by the doors I tried.** On a wall that goes all round, a line of cuts runs from rim to rim, so some stretch is always laid. That leaves a wall that does not go round, with a cut it does not need. I made one with `split_edge` and `mef`, at seven sets of cuts: `finish` refuses each as `MergeableFacesAtRest`, and `shell` takes only finished bodies. Boolean, extrusion, split and STEP read-back all rejoined the cut. Two ways stay open: the offset doors, which take an unfinished `Body` (I wrote that probe but it did not get built), and a pair of faces that the merge records as skipped. The advice in the message reads as right to me; no body has tested it.
5. **Names: not settled.** By reading: equal `Keeps` sets on two parts would be a loud tie, and I see no way for a constant-angle cut to give two parts one set while the wall is connected. `emit_shell.rs` sorts by name and not by key. My document probe did not build.
6. **`may_turn_on`: held**, with N2. The loop takes a new line each time, so it ends. With the search put back (`search`), all three used-up rows go red.
7. **Cost not quadratic: held on one series.** One closed shell, opt 2, machine shared: 6 arcs 13.1 s, 12 arcs 25.4 s, 24 arcs 36.4 s. On the 91 shared cases the PR took 354 s in all and main 328 s, though main refused 17 that the PR built.
8. **The rows can go red: partly.** Red: `search`, `whole`, `firstpiece`. Green on the five new rows: `kept` (M1), `side`, `joinends` (M2), and four more: `which` (no row, as the PR says), `firstrefusal` (N2), `seen` (two opened faces that are one on the cavity), `opens` (the sign of an opened cavity). `seen` and `opens` are guards that no new row pins either.
9. **Other tolerances: held on two bodies, with one refusal.** A parted and a joined one at 1e-9 and 1.37e-12: right. At 1e-6 the parted one is right and the joined one refuses (`DescriptionUncertified`), loudly. I did not run main there, so I cannot say whether that is new. STEP read-back, 39 seeds: 25 right, 9 refused, 5 not read back, none wrong. Two of the refusals are `ArcsUnjoined`, the documented limit; both bodies shell when not read back. **A second shell or another verb on a result was not run.**
10. **Callers: held by reading.** The readers of the new origins that I read (`shell.rs`, `emit_shell.rs`, the test oracles) handle all three kinds. I did not walk callers in other crates.
11. **Text: fell in small ways** (M3, M4, M5).

## Deviations

Reported in the PR: `WhichFace` held by no row; one changed message; mutants not re-run; two reds of main; other ε and the hosted gate not run. Silent: M3 (no *Not yet*, no tracker row). The new tracker row for main's red is right to file.

## Rubric

- **Idiom and structure: 4.** One map, read both ways, takes the place of a refusal; exhaustive matches; one door with no caller.
- **Test quality: 4.** Volume, tier 3, mesh and origins on every body, and they bite; but several branches that the code argues for are not pinned (M1, M2, `seen`, `opens`).
- **Doc and comment honesty: 4.** The PR body is candid about what it does not know; two docs are stale or too strong.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5.

- **S1 (Q1, matters most).** `crates/topo/src/shell.rs`, `ShellNaming::became`. A new public door that nothing calls and nothing tests, beside `MovedCells::became`, which answers the same question and has both callers. Its only mention is the doc of `inner`. The class is a second reader of one map. Confidence: sure (searched `crates`).
- **S2 (Q4, matters most).** `role.rs:1258` and the names README at about 485: M4. The class is a list of who makes a qualifier, kept in several places, one of which was updated. Confidence: sure.
- **S3 (Q5).** The geom-brep README states the new rule with no exception while the code has one: M3. Confidence: sure.
- **S4 (Q3).** The `is_there` comment names a case that no test tells from the simpler code: M1. The class is a guard whose removal is silent; `side`, `seen` and `opens` are of it too. Confidence: likely.
- **S5 (Q2).** The comment in `may_turn_on` on used-up faces covers only a face with no cut beside it, and leaves unsaid what the reader most needs, which refusal comes back when cuts did come off: N2. Confidence: likely.

## Executed

- Fuzz at the frozen head, default ε: plain 44 seeds, lean 53, joint 33, moved faces 43, STEP read-back 39. Each shelled body was held to a drawn one by volume, and to tier 3, mesh and `origins_stand`.
- Reds in those: none is this PR's, one is not explained (`lean 52`). `plain 10` and `37` were my drawing's fault, right once it was mended. `plain 42`: the closed form gives the shell's volume, so the drawn reference is off. `lean 52`: the PR and main give the same volume to the last digit, no wall face changed; which of shell and drawing is off I did not find. `plain 13`, `joint 132`: N1.
- Main against the PR on 91 cases. The binaries' checksums differ, and main's holds no mutant switch. (My first "main" binary was the PR's, from a shared target directory; the checksum caught it and none of its output is used.)
- `sweep`'s `shell_pipe_tee` and `shell_rounded_box`, in a reduced test target: 61 of 61 of the rows named `shell_`, in the mutant tree with no mutant on.
- Ten mutants over the five new rows; two of them over part of `shell_pipe_tee`.
- Named bodies, split rods, opened walls, opened holes, thin collars (all refused for thickness before the new code).

## Not run

- `editor-core`: the recut-seam rows and my name probe. The library's build was killed (signal 9) at about 00:15Z, when memory ran out. Wanted from CI: `a_shell_names_the_parts_of_a_recut_seam`, expected green.
- `topo`'s own unit tests, on the orchestrator's instruction. Wanted from CI: its cuts, moved-cells and face-replacement rows, expected green.
- The offset doors on an unfinished body (claim 4), a second operation on a result (claim 9), the full suites, clippy, any gate.

Probes: `crates/step-import/examples/r1_probe.rs` and `r1_side/`; `crates/editor-core/examples/r1_names.rs` (never run); mutants in `r1_mutants.patch`. The final `r1_probe.rs` has a small edit (an `OFFSET` switch) made after the PR-side binaries; it was compiled against main only.

Start 21:32 UTC 2026-12-29, end 01:50 UTC 2026-12-30, over the normal length, mostly in the build queue. Tokens: missing. I opened no other review and nothing on the closed list; the slot's queue showed the file names of another reviewer's batches, and no contents.
