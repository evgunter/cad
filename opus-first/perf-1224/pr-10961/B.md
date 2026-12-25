# Review of PR 10961 at `14bc8ce03` against merge base `f56da9d33`

**Verdict: NOT-MERGEABLE-AS-IS.** Most claims held under attack. Three things stop it: a row red on this head and green on the
base (MAJOR 1), and two demonstrated silent picks of one of an edge's two stretches (MAJOR 2, 3), which falsify claims 2 and 3.

## Findings

**MAJOR 1. `Copy` and `PastStrut` share content-key tag 65** (`eval/mod.rs:10849` from main's `d2718ed27e3`, `:10882` from the
branch's `8674dccb225`; the merge of main joined them). `eval::tag_vocabulary_tests::seg_content_tags_are_injective` is **red on
the head and green on the merge base** (demonstrated: both lib test binaries run). The row's own doc (`eval/mod.rs:11526-11533`)
calls it a memo hazard: "a content key that collides serves one node's cached geometry for another's". The PR body says of
this head that "nothing is red but what is below", and this row is not below.
**MAJOR 2. Past a union, the line picks one of an edge's two stretches** (`names/table.rs:897-918`, `denotes` → `by_line`;
`names/emit_union.rs:441` `name_union` publishes no record; `names/README.md:442-452`). *Demonstrated* (probe 1): plate →
cut(hole) → union(with a far block); select the plate's top front edge at the union. Put a notch (x 5..6) in before the cut:
the selection refuses and offers both pieces, as claimed. Then fillet anything that trims the near piece (the plate's
front-left upright, its top-left edge, or the notch's mouth: three variants): the union's body holds `[0.1..5]` and `[6..12]`
of that edge and the selection **resolves to `[6..12]`**, while the same edge's name read at the cut just below still
refuses. `BandCut` took the near stretch off the line, one row is left on it, and no record reaches the union. N4 states
this hazard ("it shows one row of an edge that is in two stretches, where … a blend named it") and its next bullet reads
by the line past a gather all the same.
**MAJOR 3. A split half's record forgets a stretch that the plane divides** (`names/table.rs:1000-1008` `keep_left_of_kept`,
called at `names/emit_topo.rs:331`; class: every `carry_left` whose `at` answers `None`, `table.rs:1014-1029`). *Demonstrated*
(probe 2): a notch (5..6) divides the plate's top front edge; at the cut its name refuses. Split at x=9: the lower half holds
`[0..5]` and `[6..9]`, and the name **resolves to `[0..5]`**. Split at x=3: the upper half holds `[3..5]` and `[6..12]`, and it
resolves to `[6..12]`. Only stretches that the half holds under their own name are kept, so one of two reads as "the one
that is left". Shown by `resolve` at the half; I found no single edit that leaves a whole-edge selection there, so its
reach is narrower than MAJOR 2's.

**MINOR 4. The offers leave out a blended stretch** (`resolve/mod.rs:2846`): in probe 1 the name read at the cut refuses
and offers `[6..12]` alone. Demonstrated.
**MINOR 5. The four order rows hold little, and one holds nothing** (`tests/names_pass_through_what_continues.rs:1410-1466`,
rows `:1470-1505`). `hold_in_both_orders` asserts only over names that both orders hold, never that there are any, and
`continue`s where an order does not build, under a doc that says "Both orders build". *Demonstrated* on the head: 5 of the
12 pairs do not build in both orders (all three of `…two_blends`: `UnbuiltEnd`, `FaceClearanceUncertified`; two of
`…a_hole_and_a_fillet`), so `…two_blends` asserts nothing. With the kept body wrapped in `From` again (my mutant 11, main's
behaviour) 17 rows go red and these four pass ("34 and 34 names, 0 in both"). 146 s of the 270 s of new slow rows.
**MINOR 6. No row reads a shortened edge past a gather or in a split half** (by inspection: the new suite has no
`Union`; its two `Split`s are for the mark), the two paths that MAJOR 2 and 3 are on, though N4 cites the suite for them.
**MINOR 7. Two mutants survive the new suite.** (a) A first cut **by a list** that marks nothing of a placed part
(`names/emit_union.rs`, `passed_on`'s `self.kept`): my probe then counts 26 of the part's names bare, and the 18 rows I ran
stay green; the mark rows all cut by one tool. (b) `names/table.rs:961-963` without the `Entry::Unique` filter (a tied
name's edge recorded as what is left): 22 new rows, 328 rows of the take-over, successor, inline, refactor and delete
suites and my oracle pass.
**NOTE 8.** A saved-before name refuses and is spoken in full (claim 9 holds), but the stated cause is false ("Subtract …'s
definition differs"; two wrappers deep, "an edge it derives from vanished upstream first"), and the unwrapped name is not
offered. Demonstrated, with no prior evaluation, as on a load. **NOTE 9.** Evaluated with no prior, a fillet whose edge an
inserted cut divided blames the unchanged plate's Extrude; with a prior, the cut whose `from` moved. Not compared with main.
**NOTE 10.** The PR rewrites ratified N1/N4/N5 text on Ev's "yes, absolutely!" (#10510) and a sentence quoted from a session's
chat; CLAUDE.md has such a change wait for Ev. The head is a draft on which CI ran nothing (22 checks skipped). The work item is
`closed` with its "Done when … costs in proportion" unmet (disclosed, follow-up filed). Unreported deviations from the PR's own statement: MAJOR 1 ("nothing is red") and the "twelve pairs in both orders" of MINOR 5.

## The claims
1. **One name, one entity: not falsified.** 8 adversarial tables (one tool twice in a list, a body cut by a cut of its own
   copy, by its own moved result twice, a union and an intersection of two cuts of one plate): 0 ties, 191 names their makers'.
2. **Never another entity: FALSIFIED** by MAJOR 2, 3. Elsewhere it held: my oracle (it reads no name: vertices, carrier,
   overlap, containment) over 39 random chains of pockets, bars, holes, fillets and chamfers with 162 inserts, deletes and
   swaps: 11,897 selections, 10,284 held, 1,613 refused, 0 wrong on vertices, straight edges and flat faces. Its 4 flags are
   trimmed halves of a hole's wall, which vertices cannot tell apart: pieces trading places on a cylinder is NOT covered.
3. **Record and line: FALSIFIED** as above. The PR's agreement row is true inside one chain, where both answer.
4. **The mark: held.** A fillet, chamfer, shell, list or split-then-fillet first over a placed part, and a part with a hole
   behind nothing, a placement or a mirror: every part name marked once, none bare or twice, the same after a second cut.
   `spelled_at`, words and whose-ids readers: read only.
5. **Paint: held.** Two paints under one name, on the plate and on the cut, each stay on their body (also on a placed part).
6. **Diagnosis: held but for MINOR 4 and NOTE 9**; MAJOR 2 and 3 are selections that move with no explicit step.
7, 8. **Gathered and tool names unchanged, no body moved: held, by my own dump** of all 17,900 rows of the 365 tables of the
   35 corpus documents at both commits, each entity by its vertices. With main's kept-body wrapper and the head's mark off,
   every name is on the same entity (15,742 rows of 335 tables exactly; 2,158 rows of 30 tables whose node digests moved
   with the names in their payloads, digest-blind). 294 tables are byte-identical. The goldens I read moved for that reason.
9. **Saved-before: held** (NOTE 8). 10. **Python, viewer, guide, words: read, not run**; the diffs agree with the rule.
11. **Mutants:** 14 of mine behind a runtime switch. Red in the new suite: wrong seat (5 rows), kept body wrapped (17), mark
    dropped (5), doubled (4), never off (2), wrong half (4), stale stretch (2), line for record (2), lone piece without
    entry (4), piece mint unkeyed (1), paint follows (1). A successor matched by its read alone is red only in a unit row
    of `names::successor`. Survivors: MINOR 7. 18 of 22 rows went red under one of mine, the four of MINOR 5 under none.
12. **Callgrind: direction confirmed at 24 holes only** (my harness, test profile with assertions on): naming the last cut
    19,694,353 → 10,725,759 Ir (×0.54; the PR ×0.49), the whole cut 1,401,497,692 → 1,388,241,288 (×0.99; the PR ×0.97).
    99 holes: not obtained (killed after 2 h 40 min under valgrind).

## Ratings
- **Idiom and structure: 3.** Clear seat/record design, but `left` and `bare` ride beside the rows (MAJOR 3 half-remembers).
- **Test quality: 3.** The maker-row and mark rows killed 11 of my mutants; one row asserts nothing, four cannot see the
  change, two mutants live, and the two paths with the bugs have no row.
- **Honesty of docs and comments: 4.** The body and N4 name their limits, even MAJOR 2's hazard; "the fallback never picks a
  wrong edge" and "nothing is red" outrun the evidence.

## Style
Exercised Q1-Q8. The few that matter most are marked ★. No fix proposed.
- ★ **Q7/Q1** `names/emit.rs:1349,1398-1399,1448,1942`, `emit_union.rs:162,183,305`, `emit_topo.rs:331-336`, `table.rs:1107-1110`,
  `placed.rs:92`. `left` and `bare` are side fields that each function building a table from another carries by hand, each
  with its own filter, and the type stops no builder from dropping one. `renamed_table` (`emit.rs:1921-1944`) carries `left`
  and not `bare`, though `name_copy` sets `bare` just before `finish` can rebuild through it; my closed-edge probe did not
  reach that rename. Class: every table-to-table builder. *sure* (the drop: by inspection)
- ★ **Q4** `names/README.md:442-452`. N4 says "the edge's line cannot stand in for the record" and then stands it in. This is
  code that drifted from what the text means, not a stale sentence. Look at every `denotes` on a table that a gather or a
  projection built. *sure*
- ★ **Q3/Q5** `tests/names_pass_through_what_continues.rs:1410-1466`. A helper that prints its premise ("both build", how many
  names in both) and does not assert it lets a row go empty in silence, under a doc that promises it. Class: every
  `continue` on `Err` and every count that is only printed. *sure*
- **Q6** PR body "The numbers": no committed harness and no register (`ci.yml`, `nightly.yml`), and the follow-up rests on it. *sure*
- **Q1/Q4** `doc.rs:1638,1683,1703,3707`, `resolve/mod.rs:1586,2107`, `coincide.rs:2093`: "does this operation continue a body" is
  matched in seven places inside five walks that stop at slightly different things. `names/role.rs:2900-2975`
  (`never_in_a_boolean_table!`) and `names/nest.rs:3-7` state premises that a cut's bare heads have made stale. *likely*

## Ran, and not run
- Ran, each cargo command through the slot: the 22 rows of the new suite (22 pass); my probes; 14 mutants x the suite;
  the first 781 rows of `editor-core`'s fast set (780 pass, MAJOR 1 red) and 1,018 rows of a names/selection/instance/
  split/union/blend subset (5 red: MAJOR 1, and `a_part_instanced_twice…`, two tilted-cut rows and
  `a_nodes_values_with_no_expression…`, which fail on the merge base too, base binary run, as the PR says).
- **Not run:** clippy on any crate; the rest of `editor-core`'s fast set; `viewer` and `pncad`; other slow rows; the Python
  suite; the demo tour. The slot was contended (25 to 50 minutes of waiting per hold) and the session was stopped with the
  rest queued. Runs were on the head plus my switched-off mutants and probes. The row below was demonstrated as a longer
  probe; as written it was not compiled. The worktree is back at the bare head; nothing committed or pushed.

## Probes worth keeping (red on `14bc8ce03` as longer probes; they use the PR file's helpers; `rd = |n| BodyRead::plain(Operand::Node(n))`)
```rust
#[test] fn a_divided_edge_with_one_stretch_blended_refuses_past_a_union() {
    let mut run = Run::plate(); let hole = run.tool(9.0, 2.0, 0.2); let cut = run.cut(&[hole]);
    let (doc, far) = block(run.doc.clone(), (20.0, 22.0), (2.0, 3.0), 0.3);
    let (doc, far) = fixture::slid(doc, run.space, far, [0.0; 3]); run.doc = doc;
    let union = run.insert(Node::Union { members: Bodies::spelled(vec![rd(cut), rd(far)]) });
    let picked = one_on(&eval(&run.doc), union, EntityKind::Edge, TOP_FRONT);
    let notch = run.bar((5.0, 6.0), (-1.0, 1.0)); let notched = run.cut_of(run.plate, &[notch]);
    let corner = one_on(&eval(&run.doc), notched, EntityKind::Edge, FRONT_LEFT);
    let fillet = run.fillet(&corner); run.repoint(cut, fillet);
    assert_eq!(denotes(&run, &eval(&run.doc), union, &picked), None, "two stretches are left");
}
```
Probe 2 is the same notch, then `Node::Split` of the cut at x=9, and `table(below).denotes(&edge).is_none()`. The probe file, oracle, dump, comparer, perf harness and mutants: `/home/user/lanes/names-lane/` (`my_probe.rs`,
`my_dump.rs`, `cmp_dump.py`, `my_perf.rs`, `mutants.py`).
