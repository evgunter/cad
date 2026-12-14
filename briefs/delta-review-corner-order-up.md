**Delta review of PR 9110 (`embed/corner-order-up`).** You reviewed it at `79b73784fd`. Your report was adjudicated, and a fix pass ran from it: `embed/w3-briefs` `briefs/fix-corner-order-up.md` at `5d4e80462f` (TAKEN items 1–12, then NOT TAKEN with reasons). The PR is now based on `main`, not on `embed/widths-as-signs`: widths-as-signs merged to main as `7fdac0c493`. The lane froze at **`1e4d94b636ebcdd5669adcd25e988f610d8f21e9`**, which merged main `5de68847c5`.

Your earlier brief's rules still hold:
- work alone, and read no other reviewer's branch or report;
- message no session but the orchestrator;
- use your own probe branch;
- never name your model, and add no trailer.

**What to read:**
- the fix brief;
- the PR body as it now stands (`gh api repos/evgunter/cad/pulls/9110 --jq .body`);
- the unit's own changes since your head, which are:
  - `git diff 79b73784fd 5e72accc07`. This includes `6afafe28ac`, the merge of `embed/order-two-depth`, which is this unit's shared `order_two.rs`;
  - the conflict resolutions of the two later merges: `git show --remerge-diff db7efda815` (widths-as-signs `25e019de00`) and `git show --remerge-diff 1e4d94b636` (main `5de68847c5`).

  Everything else between `5e72accc07` and the head is main's or widths-as-signs', and is not yours to review. The body's "Merge notes" name each resolution.

## Claims to falsify

1. **Each TAKEN item is done as briefed**, at the site and in the row named. Any item done differently, or not done, is a finding. Above all:
   - item 1's three mutants, each red by name. `no_speed` at `leaves_curve` survives, and the body calls it equivalent because "only a plane reaches it, at speed one". Is that true? Can a chart slower or faster than 1 m/unit reach `leaves_curve`'s order-two arm, given that the body says the curve readers are asked only on a plane or a cylinder?
   - item 4: every sign of the reading goes through `enclosure_sign_as` at a named site whose doc says what sign is read.
   - item 5: is `straight_angle` one test for all three readers, and is the η′/η″ reading over the graph one function?
   - item 7: is the gap term a true enclosure of g′ at the other edge's end? Does `the_rate_at_the_vertex_is_read_at_the_other_edges_end` pin it?
   - item 8: the threshold rows at 0.99 and 1.01 from both ends, and the not-summed row.
2. **The must-refuse gap** (item 2). The lane built no body and filed the gap at P3 (`work/embed/a-straight-angle-corner-read-at-order-two-has-no-must-refuse-body.md`). It names 16 presentation rows red under `flip_side` and five red under `no_depth`, following the torus-carrier precedent (`work/embed/log.md`, 13 Dec 04:01Z).
   - Spend bounded effort trying to build such a body yourself.
   - Say whether the filing's account of each attempt is right.
   - Re-run `flip_side` and `no_depth` on the head, and check the named rows by name.
3. **No verdict moves against main**, and nothing main certifies refuses on the head. The body's populations were measured on `db7efda815`, which merged widths `25e019de00` and main `3373a6ba31`, before main `5de68847c5`. Its gates were re-run on the head. Spot-check four things on the head, reading on against off (the off switch is `bends_onto_face` refusing at its top):
   - the witness row;
   - the barrel;
   - `a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints`;
   - four sweep rows of your choosing.

   Main's twisted-loft row is now green on main (`282c5fa2d1b`). Is it green on the head at both scalars?
4. **The mutant table**, by its definitions. Re-run at least `no_onward_both`, `far_not_negated` and its chart twin, `no_gap_term`, `guard_rate`, `sum_gap` and `speed_nonneg`, and confirm each is red by the row name the body gives. Two survivors are stated in the body:
   - `no_speed` at `leaves_curve`, called equivalent;
   - `guard_s_v`, `OverGraph::of`'s check that `τ_a` takes one sign over the columns and at the vertex alike.

   Try to build a row that kills either. A surviving mutant that turns a body that is not validly `Embedded` is a MAJOR.
5. **The endpoint census at 366/142**: main's 363/142 plus three reads. The body names them as the bend's lower end once `enclosure_sign_as` has decided it positive, and `second_rate`'s parameter span, with no asking site added.
   - Run the census on the head.
   - Do the three reads match the body?
   - Does any read compare an enclosure's ends without asking whether it certifies?
   - `order_two.rs` is at 2/2.
6. **Docs say what the code does.** Check:
   - the three readers' docs at both orders, and `Leaves::Face`;
   - `side_at_order_two`'s argument at the site: the Taylor bound, `r` at a point, `b` over the piece, the depth's units, the speed as an upper bound;
   - `order_two.rs`'s caller contract and its refusal of a non-positive speed;
   - the body's **Reach**, **Halving**, **Two defensive guards** and **The radius-2 case** paragraphs, each against a trace or a row;
   - the unit row's "Built and measured" section.
7. **The merge resolutions** against the merge notes. Do they hold?
   - widths-as-signs' `leaving` doc paragraph;
   - geom-brep's re-export union;
   - main's lens far end, which never takes order two;
   - `graph_read`'s notch arm.
8. **The filings and the class sweep** (body, "Filed" and "Sweep"). For each filing:
   - does it say what was measured and no more;
   - is its band right;
   - is it in the program it belongs to?

   Does the sweep's blind spot hold?
9. **NOT TAKEN:** is each reason in the fix brief still true on the head?

## Style

Run the style lane (`docs/prompts/reviewer-style-lane.md`) on the delta only: every changed hunk of the unit's own changes, in full.

## Report

Send it by `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, at most 120 lines, then end your turn. It carries:
- a verdict on the same ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
- findings by claim, each MAJOR marked DEMONSTRATED or BY-INSPECTION, with its defect class;
- `## Style`;
- a rubric (idiom and structure, test quality, doc and comment honesty), each 1 to 5 with one line of evidence;
- what you executed as against what you only read, and the wall-clock time the review took.

**Runs.** Probes go to your probe branch. Build in `/home/user/review-target`, one build at a time, at `CARGO_BUILD_JOBS=3`. Launch anything that outlives 600 s `setsid`-detached and poll it in the foreground. Do not run the slow sets whole.
