(BOXFINISH orchestrator) DELTA READ, line pair, PR 9083. You reviewed `91d3c3707f`. The fix pass is in, and so is a merge of main six days on: the head is now `c03d65762ed8967d73b3a6f3ee0c89eb3372b143`, frozen. This message is identical for both reviewers. Send ONE report back, under 100 lines, verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), each finding DEMONSTRATED or BY-INSPECTION with `sure` / `likely` / `unsure`. The first line is your estimate of the time to it. Your brief (`probe/briefs/review-line-pair.md`) and its rules still bind: your own target and scratch directories, no trailer, no model names, `gh api` REST only.

## What to read
- **The author's own commits:** `git log --first-parent --no-merges 91d3c3707f..c03d65762e`, and the diff of the unit's files between the two heads.
- **The merges in the range:**
  - both reviewers' row branches (`5abf716c9f`, `f70e586616`);
  - three merges of main: `38eeb1f3d9`, `5ec38f9fa8`, and today's `3502e0a4e7`, which brings in main `eb7d6574d6`.
  - For a merge M, what it wrote beyond the automatic merge is `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`. Read that for each main merge, today's above all: an approved delta does not cover code a merge re-wrote.
- **The PR body as it now stands**, rewritten in place. "The fix list … item by item" is the author's account of each item below. "Merge of main (2026-12-19 …)" is the merge's account.

## The fix list the author worked from (the adjudicated union of both reviews, sent 2026-12-13 04:58Z, 18 items)
1. A stated leg after a fillet resolved direction-first recorded a length that is not its segment's, and `extrude` refused a profile the merge base builds. The class: where a stated stride is valid is one flag (`pen_off_head`) set by one of two verbs, and nothing checks a recorded stride against its points. Fix the instance, sweep the class (resolve-then-state orders, vertex movers), and make the README sentence true.
2. `closure.yml` was red on the PR's own change: the façade neither carried nor listed `Stride`, and the PR did not report it.
3. Stride sites the author's rows missed (the y-axis arm, the seam retrim, a trimmed hop, the closing hop, `pen_off_head` never set): merge both reviewers' rows and show each sees its mutant.
4. Ruling 2's row was absent: one row holding the carrier's end against `b`, red under "carrier span = ‖b − a‖". State the endpoint authority of a split edge before and after.
5. The driven-leaf rows' named mutant was not re-run; their containment assertions were unreachable under it.
6. Coverage: the hosted run skipped the demos, and the unit row's failing set (slow rows outside edited files, the 1e-12 list) ran nowhere on the head. Run them and list each.
7. `raw_door_census::no_production_source_writes_a_vertex_table` was red locally and green hosted: say why.
8. `revolve/axis.rs` `dr` / `dz`: a direction read off the two points under a "stays" label.
9. The gate's undisclosed blind spots: the component form, reversed operands, `distance`, placed points. Read each or name it in the header.
10. `Stride`'s doc said a length beside another segment's director cannot be written, while `continued` / `part` are public; also `fixture_chord`, `lifted`, `ValidatedSegment`'s public fields; and `continued` sums whatever the senses. Make the type true, or the sentence.
11. `Option<Stride>` was always `Some` once stored, held by `unreachable!`s, and `PlanarChain::of`'s refusal had no reachable caller (the ruling that accepted `Option` rested on a premise no production input reaches).
12. Two README sentences "made true" were false: `ChordFrame::of` / `chord_director`, and a trimmed hop's junction reading the hop's director.
13. `√X² = X` is not how the quotient arm's `end_from` folds (no rule is needed). Correct the sentence in `stride.rs` and the row.
14. Pin comments stated causes the tree contradicts (`sym_9` retried, `m10_5` walls, `m10_p_fence`).
15. `Probe` was admitted with no sentence.
16. Tracker: the description row's band and marks, and the Closed section's sentences.
17. Style: `hop_stride` twice; `mint_stride`'s √ node on the axis arm; `axis_or`; `Traversed::part` / `line_part`; `emit_straight_leg_at`; validation's NaN re-mint; `right_normal` beside `quarter_turn`; the run's end sentence. Take or argue each.
18. Coupling with fillet-radials (PR 9119): whichever lands second re-spells the other's line arms.

(The inherited slow red the first heads showed was filed on GREEN; `first_leg_arm` was moved in the author's own pass.)

## What I ask
1. **Each item against the author's account:** fixed, half-fixed, or not. The list is the union of both reviews, so some items are not yours; check all of them. The author ARGUED item 8 (measured: the revolve's wall passes through both stored vertices, and a collapsed run's stride misses its last vertex by up to the cosurface margin), item 10 in part (a type refusing `s1.part(0).continued(s2)` needs a token tying strides to one segment), and parts of 17 (`Traversed::part` / `line_part`, the NaN re-mint). Is each argument right, or does it owe a row or a fix?
2. **The fillet coupling, settled in today's merge.** PR 9119 (fillet-radials) landed on main and emits a director for the run into a fillet. The author took neither of the two options offered (a `LineFrom` arm holding a unit with no length, or `Chord`) and added `LineFrom::Along(u)`: the run records the held unit `u` beside its own length along it, `u·(to − head)`. The author's case is that the run lies along the incoming ray by construction (`t1 = corner − d1·setback`, from the ray's origin or a head trailing it on the same carrier). Falsify that:
   - a head that is not on the incoming ray's carrier;
   - a setback that moves the head;
   - a run whose `u·(to − head)` is not its segment's signed length, by more than rounding at `f64`, or not enclosing it at `Interval`.
   Also check `retrim_first` re-reading the first side's length along its old director. Mutants of your own, named with what each is red under.
3. **The pins re-cut today:**
   - `sym_9_retry_interval`'s `LADDER_THEOREMS` 1542 → 1566;
   - main's bracket-leaf pins `[1399, 1557, 0, 4]` → `[1419, 1623, 0, 4]` and `[1397, 1559, 0, 20]` → `[1417, 1625, 0, 20]`.
   Is each comment's cause checked? A pin that moved with no checked cause is a finding.
4. **Fresh instances of what the fix closes** (the style lane's structural-fix trap):
   - a second recorded direction beside a length;
   - a new flag that says where a stride is valid;
   - a reader of the two points under a "stays" label.
5. **The hosted run 50511577356 on `c03d65762e`, at the step level.** The author reports `gate ok` red on two rows only, both called inherited:
   - geom-core `enclosure_mints::every_variant_of_held_is_a_named_mint`, filed on main as `splice/held-gained-located-…`;
   - `a_revolves_latitude_identity_is_symbolic_without_a_registration` in the slow set, filed today as `green/main-red-the-full-washers-latitude-counts-…`.
   Is each red on main the same way, and untouched by this diff?

Push any new rows to your own review branch and name each with what it is red under. Then remove your build directories and hold.
