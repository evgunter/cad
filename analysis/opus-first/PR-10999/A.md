# Review of PR 10999 at `f27812262f6db668f59a79966a5bec3609eb8642` (merge base `da49fa7410`)

## Verdict: NOT-MERGEABLE-AS-IS

The design works on the PR's own fixtures and on most of what I tried. Three defects are shown by runs:
- A split now refuses a document that main builds.
- A real touch that main reports is now neither recorded nor said.
- One touch can be recorded three times and then also reported as "could not look".

Method: random documents of blocks (convex) and of two-block unions (non-convex) were assembled and split through the public API. Each was compared with the answer computed from the shapes, and many with the merge base. Named scenes ran at f64 and at Interval on both trees. MAJOR 1 stops many scenes, so for the scenes after it I used a local one-word patch (body index `0` in `reading_made`). It is not on the pushed branch.

## Findings

**MAJOR 1. A touch on a split's below side refuses the whole split.** `crates/editor-core/src/eval/wire.rs`, `OpOut::reading_made`. DEMONSTRATED, sure.
- `reading_made` names the rows' cells with body index `u32::from(port)`, but each half's table is minted at body 0 (`names/emit_topo.rs`, `name_split`: `ent(0, …)`, "each in its own table"). Any row on port 1 therefore fails.
- The PR's own crossed-bars corner split, with the plane's normal negated, gives `Naming(Emission { "a coincidence row names a cell its input's table does not name" })`. Both sides are lost, at f64 and at Interval. The merge base builds it.
- A slab with a pegged lid, split across, refuses too. It leaves touches on both sides.
- Probe: `a_touch_on_the_side_below_builds`, red at HEAD, green on the merge base, green with index 0.
- With index 0 the below side's records also use the above side's row offset (`splitting/mod.rs`, `own + above_made.rows.len()`), which no test covers: a planted fault there stays green.

**MAJOR 2. A real touch is lost in silence when the split removes the overlap beside it.** `topo/src/made.rs` (`MadeCells::reads`, "What two carried cells do to each other, the operand's cells already did"), with the discard in `product.rs` `gather_into`. DEMONSTRATED, sure.
- The premise fails where two pieces overlap in one place and touch in another. `record_at_rest` deliberately records no touch between an overlapping pair, so the `⊔` holds no record of that touch and says only the overlap.
- When a split parts the overlap from the touch, both touching cells are carried. The door reads nothing, and the product discards the finding because the groups differ.
- Scene: a slab and a bridge, with one foot sunk into the slab and the other resting on it, split between the feet. On the resting side:
  - merge base: one finding, `InsideArrival(UnrecordedContact ConformalPatch)`;
  - HEAD: no record, no finding, and nothing about the touch at the `⊔` either;
  - the full census over that body still finds the area touch unrecorded.
- Probe: `a_rest_beside_an_overlap_is_said_once_the_overlap_is_split_away`, red at HEAD, green on the merge base.
- By inspection, a shell that hollows an overlap away has the same hole for a carried touch elsewhere (likely).

**MAJOR 3. A touch that is part made and part carried is recorded several times, fails the gate, and is also said unreadable.** `census.rs` `census_of_made` with `record_at_rest`. DEMONSTRATED, sure of the symptom, likely on the cause.
- Scene: two prisms sharing a corner line, wedges overlapping by 20°, split by the plane through the line that leaves the overlap below. The above side is a pure line touch. HEAD gives:
  - one edge–edge record citing `[Decided(0), Decided(1), Decided(2)]`: three rows, so three `unproven-coincidence` findings for one touch;
  - an at-rest "could not look" for the same edge pair, though both edges are straight;
  - the line's two end vertices neither recorded nor said, where the merge base reported both;
  - a full census over the body with its records that still finds all three meetings unrecorded.
- Likely cause: the vertex pairs are both carried, so they are filtered out. The edge record does not settle without them, so each pass mints it again until `MINTING_PASSES` runs out.
- It is not exotic. With index 0, the pegged lid split across gives 18 at-rest rows, four false "could not look" findings, and no record of the area touch. In 40 random unions the pattern (one pair cited by several rows, or straight-edged pairs said unread) appeared in 3 cases, all with an operand that both overlaps and touches.
- Probe: `a_shared_corner_line_is_recorded_once`.

**MINOR 4. A divided edge is never "carried", so carried edge pairs are read again.** `lineage.rs` `on_carrier_of`, `made.rs` module text. DEMONSTRATED for the re-reading, sure.
- `split_edge` mints a new curve key for both pieces (`topo/src/split.rs`, `first_curve` and `second_curve`), so the `Edge` arm of `on_carrier_of` cannot hold after a split.
- "A piece of a divided cell on that cell's carrier" is thus false for edges, and so is the README's "a cell that lies within one cell of the operand is *carried*".
- Consequence: a second split of the pegged side says the same edge pair unread again over the second split.

**MINOR 5. The "said once" note does not say that false unread pairs are possible between flat pieces.** The PR and DESIGN mark only curved cells as *Not yet*. MAJOR 3 gives `NoLane` for straight edges on planes. DEMONSTRATED, sure.

**NOTE 6. Touches are now recorded between solids that still overlap.** `record_at_rest`'s doc says "Two groups that interpenetrate have nothing recorded … a record would erase the evidence". `census_of_made` drops overlaps before `record_at_rest` sees them, so that rule is silently off for these doors. DEMONSTRATED by a shell scene, "on one wall and through another", which holds a face–face record beside the overlap. The rule's text allows it, but the two doors now differ and nothing says so. Sure of the fact, unsure that it matters.

**NOTE 7. `MadeCells::reads` answers false for a solid whose descent does not read**, and nothing at the kernel door says so. The editor falls back to the product, but a kernel caller sees only an incomplete `descent`. BY-INSPECTION; I found no document that reaches it. Unsure.

**NOTE 8. Seen, and the same on the merge base:** three `ContactCarry Unread` split refusals, one `UnsupportedJoin` naming refusal, and a split's own vertex–face record between a solid and one buried in it.

## The claims

1. **Falsified.** Made or moved cells classed as carried: none found. But "carried" does not imply the meeting was dealt with (MAJOR 2, 3).
2. **Held** where tested: split and shell of a hollow block `⊔` a bar through it (four planes, one flush with the cavity floor), the U-shape whose split leaves several parts, nested `⊔`s. A hollow block's two walls after a shell trace to one solid. I read this from the solids and findings, not by printing `descent`.
3. **Falsified for a split** (MAJOR 1, 3). It held for:
   - all convex-block cases that built, f64 and Interval alike;
   - a shell whose cavity comes to touch the other piece on one, three or six faces (face records, clean at the gate);
   - a later split, shell, cut and placement of the crossed bars' line touch.
4. **Held.** No overlap contradicted it. The thickness gate admits only a positive size, and open faces become rims. Open shells were read, not run.
5. **Falsified** (MAJOR 2 and the two vertex touches of MAJOR 3). Everything else I saw go away was the `⊔`'s own overlap said again: nested, split of a split, U-shape parts, shelled nest.
6. **Falsified.** Pairs are said more than once (MINOR 4), said falsely (MAJOR 3), and the reading can refuse the node (MAJOR 1). A curved pair beyond the PR's fixture: not tested.
7. **Held.** A one-solid U-shape split alone gave the same findings as the merge base. Times on a debug build, HEAD against merge base: 40 separate blocks split 1971 against 1969 ms, shelled 2008 against 1707 ms; one block 55 against 59 ms. Single runs. A dense, touching assembly was not timed.
8. **Partly falsified.** Solid descent has one home, and made against carried has one reader. Pair scoping now has a second mechanism, and the census a second driver (Style 1, 2).

## What using it showed

- The false-finding cleanup is a real gain. The shelled nest of three blocks went from many dozens of findings to the two real overlaps.
- A split with a touch inside a part, instanced in a host, reports its touches as the part's. A family of splits works too.
- The gap that matters in practice is an operand that touches and overlaps, such as a press fit with a shoulder. That is an ordinary assembly, and it is where MAJOR 2 and 3 sit.
- A line touch costs the user three long `unproven-coincidence` findings (the line and its two ends), each saying "the row is not replayed", so no edit but an assertion can settle it. That follows precedent, but it is heavy for one touch.
- "Could not look" is a poor sentence for two straight edges the kernel did read.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. The first three matter most.

1. **Q1, `census.rs` `census_of_made` beside `census_with`.** A near copy of the driver: snapshot, index, candidates, planar and curved pairs, `confirm`, `add_unread`, `sweep_pairs`, `drop_shadows`, `report_found_pairs`, `sweep_conformal_patches`, `name_unread_areas`, plus the inside of `sweep_cross_solid_backstop`. A new arm in one will not reach the other, and here a missed arm is a silent missed touch. Sure.
2. **Q1/Q7, `Candidates::made`, `Class::cells` and `reads_faces` beside `PairScope`, `Class::arrivals` and `OwnPairs`.** Two ways to say which pairs a run reads, each with parallel index vectors that are "empty where it does not". The made scope is applied once in `PairCandidates::meeting` and again by hand at four face-pair arms (planar, curved same-side, conformal, backstop). That is a hand-written list, and it fails silently in the direction of re-reading. Sure.
3. **Q3, `ops_over_an_overlapping_assemble.rs`.** The touch test asserts records on port 0 and none on port 1, so the case that breaks was never tried. The class is any two-sided door tested on one side. Sure.
4. **Q3, planted faults that leave that suite green:** no `grown` removal; `on_carrier_of` always true; parts of one solid read as apart; the below side's row offset dropped; groups dropped by a mirror; groups dropped by a placement; the bar kept at 3′ with pairs unread. (Dropping either overlap filter does go red.) I ran only that suite. Sure.
5. **Q7, `Lineage::grown`.** With it removed, the same 9 fault cases came out of 32 random unions. A grown held face already fails `holds_as` on its boundary, so the removal can matter only for a divided cell. Either a case needs it and no test shows it, or it is not needed. Unsure.
6. **Q1, `coincide.rs` `name_made` beside `checks/at_rest.rs` `arrival_cell`.** Both turn a `topo::Cell` into an `EntityKey` and look it up in a table. `arrival_cell` uses body 0; the new one takes the index from its caller and got it wrong. Sure.
7. **Q1, `product.rs` `gather_into`.** Two `census.retain` passes in a row, one by `Carry::censused` and one by `Framed::groups`. `censused` is the case where each solid is its own group, and `grouped_past` translates between them. Two spellings of "decided" on two carriers. Likely.
8. **Q4, `checks/at_rest.rs` module header.** It still says only a body a door censused (a `⊔`'s or an instance's copy) has findings discarded. The split and shell groups are missing. Sure.
9. **Q4, the parent work row, fact 4.** The edited paragraph says split and shell now say what they decided, and still ends "what the op made is read by nothing … the crossed-bar stubs get no record". Sure.
10. **Q2, `AtRestPolicy::finish_made` and `census_of_made`.** "The door added no material" is a condition on the caller, stated in three doc comments and enforced by nothing. The blend is the next caller and breaks it. A type or a parameter naming the kind of door would hold it. Likely.
11. **Q5, `Made::of` is public with a panic on `rows_before`**, and `Made` is public with private fields, for in-crate doors. The surface looks wider than its use. Unsure.
12. **Q6, disclosed deviations.** The "said both by the door and by the product" case is in the PR body with no work row that I found. Likely.
13. **Q8, unwrapped lines in new doc comments** (`census_of_made`, `finish_made`, the README's "well as" line). They read as edits not reflowed. Sure, trivial.
14. **Q8, `census.rs` is 31,096 lines**, and this adds a third entry with its own driver. Worth mentioning only.

## Ratings

- **Idiom and structure: 3.** `made.rs` is small and clear, and the split's private descent reader is gone. The second census driver and second scoping mechanism pull it down.
- **Test quality: 2.** The fixtures now read every finding, which is a real improvement. But one sign flip of the headline test refuses, and seven of nine planted faults stay green in the suite.
- **Honesty of docs and comments: 3.** The body states its limits and corrects an old claim. The central sentence of `made.rs` is false in two ways (MAJOR 2, MINOR 4).

## Branch, and what I did not get to

- **Branch:** `<reviewer branch>`, commit `<commit>`. It holds `crates/editor-core/tests/<probe file>.rs` and its line in `tests/all.rs`, with no source change.
- **Expected red at HEAD:** the three least probes named above, and `scenes` (it panics building on the refused split). The union fuzz and `a_shell_records_what_its_cavity_comes_to_touch` are red partly by strict expectations: they count any record between still-overlapping solids as a disagreement. The block fuzz passes at its default size.
- **Before adopting any of it:** `scenes` takes minutes and is a printer, so it should be trimmed.
- **Gate:** on this commit most hosted jobs, the tests among them, are `skipped`, and the PR's Verification section was empty when I looked. So no suite evidence existed for this HEAD, and my verdict does not rest on any. The author's branch had moved past this commit; I did not look at it.
- **Not done:** curved pieces beyond the PR's rod, open shells, duals, kernel-only callers, a dense assembly's cost, and the mutants against the rest of the suites.
- **Isolation:** I saw no other reviewer's branch or text.
- **Cleanup:** I deleted the build target directory. My logs are in `<path>`, and a merge-base worktree is at `<path>`.

