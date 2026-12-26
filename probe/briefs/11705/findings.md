# Review of PR 11705, frozen head 45541b22c76 plus the one line of ba29368c8dc

**Verdict: APPROVE-WITH-FIXES.** The rule held against everything I drew or drove: no finding moved, and no box was certified past a touch. The one MAJOR is a compile error in the tests, and ba29368c8dc fixes it. What is left is false text about "on record", one row that cannot fail for the reason it gives, and three guards that no row holds.

Line numbers are those of the frozen head.

## Findings

**1. MAJOR, DEMONSTRATED, sure. Fixed in ba29368c8dc.** topo's unit tests did not compile at the frozen head.
- The error is E0308 at `crates/topo/src/census/solids_apart_rows.rs:126`: `Predicate` against `Option<Predicate>`. It comes from the merge b0efe262a92.
- ba29368c8dc changes that line and nothing else. The same line in my tree made the tests build.
- **No hosted test has run on either commit.** On ba29368c8dc every test, lint and slow job is `skipped`, the sweep/editor-core probe is pending, and "gate ok" is green. Do not read that gate as a test result. The body's Checks section is still "Running".

**2. MINOR, DEMONSTRATED, sure. "A pair with anything on record of it is never clear here" is false.**
- `recorded()` reads only vertex-face, vertex-vertex and face records. An edge-edge record is not seen by `on_record` (`census.rs:16160`), and by inspection neither is an edge-face one.
- Pose (`rv1705_ridge_on_a_tooth`): a pin hangs in a hole, and its ridge crosses the edge of a tooth of the hole. The two touch at one edge-edge crossing, and every corner is outside.
- In the census that holds the records, main leaves `census_edge_edge` and `census_backstop_solids`. The head leaves only `census_edge_edge`: two solids that touch are "shown apart".
- False because of it: the body's sentence above, and the comment's "disjoint, and not only free of interference … a finding would name it" (16235-16241). A recorded touch leaves no finding.
- The body's "no pair of solids is cleared here on a pair of faces that 11219's rule let pass" rests on the same premise. I did not test it by itself.
- No wrong certificate seen: the touch keeps its own name, and the slide certifies whole in 8 leaves under both rules. Main's gate already clears such a pair where it separates them (a ridge lying across a block). Either the text or `on_record` has to change.

**3. MINOR, DEMONSTRATED, sure. The "wall left unread" row does not fail where it says it does.**
- `a_sunk_post_whose_wall_is_left_unread_keeps_its_name` (`solids_apart_rows.rs:167-172`) says "Red where every corner outside is enough for the pair to be clear".
- With both `on_record` and `errors.len() == told` left out, corners outside are enough, and the row still passes. It also passes with my other readings left out as well.
- So the probe does not read `AllOut` in that pose. By inspection (likely), the post's own corners are 5 eps off the hole's wall, so the probe refuses them.
- The body cites this row for "a meeting left open keeps the name", so nothing holds that claim.

**4. MINOR, DEMONSTRATED, sure. Three of the new guards are held by no row.** I ran each mutant over all 724 census and `solid_contain` rows. All 724 pass on the head.

| left out | rows that fail |
|---|---|
| `errors.len() == told` (the same as taking `told` after the probe) | none |
| `every_shell_seen` | none (the body says it has no pose) |
| one ordering's `AllOut` | none |
| a passed corner no longer counts against all out | 2 |

On a smaller set (the PR's topo rows and `every_search_names_…`):

| changed | rows that fail |
|---|---|
| an empty list reads as all out | `a_probe_is_all_out_…` |
| a corner on the boundary counts as out | `a_probe_is_all_out_…` |
| `on_record` left out | `every_search_names_…` |
| `step` keeps the readings | `a_part_that_slides_…` |
| main's rule | 3 |

I found no pose where `told` alone decides, so it may be redundant beside `on_record`. "Both containments are excluded, each by its own ordering" has no row.

**5. NOTE, BY-INSPECTION, likely.** `decided && !probed()` gives `Stands`, which the drive counts as answered, though the probe may have left the question open. A leaf could then be refused as a turn where main would divide it. The hunts did not show it.

**6. NOTE, BY-INSPECTION, likely.** `report_unread_rests` and `confirm_records` push findings after this arm, so `told` and `on_record` cannot see those. A finding refuses the body anyway, so no certificate rests on it.

**7. NOTE, DEMONSTRATED at depths 2 and 3, not this PR's.** A round pin 1.2e-8 off its hole's wall is very costly to drive.
- Alone, at depth 3, it takes about 125 s and 4.4 GB under both rules, with equal receipts.
- At depth 6 main finished in a shared process. The head was killed for memory at 8.1 GB, and I stopped a second run at 10 GB. I did not compare the two rules' memory at depth 6.

## The claims
1. **At every member:** held in the hunts below. Finding 2 is a touch that is on record, not one left open.
2. **Order of the readings:** findings 4 and 6.
3. **All out over a box:** held. No member of a clear, valid box was invalid.
4. **What `step` drops:** in the hunts the head added no turn on the pair's name, and had as many parted records as main (18, 329, 256), all where the box itself had findings.
5. **Shells:** nested voids and a cube in either wall give the same findings under both rules. A shell without a corner has no pose.
6. **Findings do not move:** no difference at a point or over a box.
7. **Documents, main against head:**

| pose (depth 6 unless said) | main | head |
|---|---|---|
| square pin, round pin, notch, flush | 0 | 0.969 |
| square pin, 0.5 mm proud | 0.734 | 0.969 |
| post beside a cut, 0.5 mm proud | 0.734 | 1 |
| the same, ±60 eps, depth 8 (the work row's Done) | 0.016 | 1 |
| square or round pin, wall 5e-9 or 9e-9 off (inside 10 eps) | 0 | 0 |
| square pin, wall 1.2e-8 off | 0 | 0.969 |
| slides that end at a touch or pass one, 24 poses | equal | equal |

 Of those 24, the slides that pass the touch certify nothing. Those that end at it certify up to 0.984.
8. **The new example of a turn** (read, not run): it holds what the old row held, now on `census_planar_face_pairs`. Rows still go red where the name is wrongly left out: a block resting on a face, a cube in the wall, a lump inside.
9. **Mutants:** finding 4.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 were not taken up.

- **Most important. Q2/Q4, `census.rs:16105-16120`, `16235-16248`, `16326-16330`, sure.** The shown-apart argument is told three times, in three wordings, and again in the docs of `Probe` and `SHOWN_APART`. The block at 16161 calls itself "the one statement of the argument". Finding 2 has to be corrected in more than one of them, which is the cost of the class: an argument restated where it is used.
- **Q1, `census.rs:14930-14946`, sure.** `Probe::AllOut` was added beside `Probe::Clear`, whose doc still reads "Every vertex outside or on the boundary, at least one outside". That is true of `AllOut` too. `CandidateRead::Clear` a few lines on means a third thing, and `Probe::Clear` now leads to a pair that is not `Clear`.
- **Q7, `census.rs:16121-16332`, likely.** `read_pair` answers a question, pushes findings, and then learns whether anything was left open by counting its own pushes. The meaning of `errors.len() == told` depends on every push between two distant lines. No row fails when it goes (finding 4), so a later edit can break it silently.
- **Q4/Q5, `census.rs:75-86`, sure.** The module doc still describes the gate as what clears a pair with nothing on record, and says nothing of the probe clearing one, now the main case. It points to the arm for the reason, so a reader starts from the old rule.
- **Q5, the work row `whether-the-backstop-names-two-solids-…`, sure.** It closes with its "Open" question and a "nothing run" reading that says the name cannot simply move to the probe's answer. The PR does move it there, by way of `step`, and the row does not say what replaced the objection.
- **Q2, `census.rs:16108` and `16117`, sure.** Two comment lines run far past the wrap of the rest. The cause is likely an edit that was never re-flowed.

## What I ran
- topo's test binary, built once with both rules and the mutants chosen at run time: the PR's topo rows, 724 census and `solid_contain` rows, and hunts of 150, 2500 and 2500 drawn poses, each a box against seven members.
- One editor-core test file of my own: the drives above, under main's rule and the head's in the same binary. "Main" here is main's rule for this arm in the head's tree, not a build of main.

**Not run:** the PR's own editor-core rows (read only), sweep's tests, the rest of topo's tests, fmt, clippy and the gates, and the body's count of 928 pairs. The head has no result for the round pin 1.2e-8 or either pin 1e-6 off the wall at depth 6. My topo poses for edge-only touches came out interfering, so finding 2 rests on the editor-core pose alone.

Probes are pushed to `refs/heads/review/solids-shown-apart` (63e8c42a330) and are not for merging: `crates/topo/src/census/rv1705_rows.rs`, `crates/editor-core/tests/rv1705.rs`, and the `RV` switches in `census.rs`. The worktree is `/root/.local/share/cad-work/rv-11705`, and the logs are in `/tmp/claude-0/s/634767272870/scratchpad/rv1705/`.
