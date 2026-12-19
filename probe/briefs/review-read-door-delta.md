(BOXFINISH orchestrator) DELTA READ, read door, PR 8459. You reviewed `2214484da1`. Since then come the author's fix pass (2026-12-13) and two merges of main (2026-12-19). The head is now `674df77ea37ce7ef61b007d9becc8935f55f88db`, frozen. This message is identical for both reviewers.

Send ONE report back, under 100 lines, verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), with each finding marked DEMONSTRATED or BY-INSPECTION and `sure` / `likely` / `unsure`. The first line is your estimate of the time to it. Your brief (`probe/briefs/review-read-door.md`) and its rules still bind: your own target and scratch directories, no trailer, no model names, `gh api` REST only.

## What to read
- **The author's own commits:** `git log --first-parent --no-merges 2214484da1..674df77ea3`. These are:
  - the cost instrument and trace before the fix pass (`09d2dbc32b`, `669ab1f15c`, `0590abd80b`);
  - the fix pass, `bcda967778`, `0592c41208`, `c1b6232488`;
  - then `8a231feb01`, `48e3c57e1f`, `413532daaa`, and today's `41f76c0f8f`.

  Read also the diff of the unit's files between the two heads.
- **The merges in the range:** your two review branches (`ca02fc3bde`, `2c31e0efc8`), and main at `714a7ce2df`, `4e116bc07e`, `6c4ddf3b89`, `18120bec5c`, and today's `96128b7f23` (main `eb7d6574d6`) and `674df77ea3` (main `8239a710bd`). For a merge M, what it wrote beyond the automatic merge is `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`. Read that for each main merge, today's two above all: an approved delta does not cover code a merge re-wrote. The author's account of today's is in the PR body under "On main of 2026-12-19".
- **The PR body as it now stands**, rewritten in place. Its section "The fix list, answered" is the author's account of each item of the one fix list both your reports fed: A1-A3, B and C1-C8, by the ids it uses.

## What I ask
1. **Each fix-list item against the author's account:** fixed, half-fixed, or not. The list is the union of both reviews, so check all of it, not only your own findings. Your rows and probes are merged into the head: say whether each sees what it was written to see.
2. **A2, certified mass.** On 12-13 the head lost main's certified mass on the tilted cut: ±0.05 was refused at the root, and the ±0.4 leaves were refused `FlipCrossing` with empty evidence. The author now reports that on main of 2026-12-19 the cut no longer parts. The head certifies all the cut's mass at ±0.05 to ±0.2, and at ±0.4 it certifies 58 leaves (0.799576) against main's 222 (0.799255). The author did not trace which change on main closed the gap.
   - Find what closed it.
   - Is it a cause, or did a moved bracket or budget hide the parting?
   - Is the ±0.4 head set (Flip 25, Budget 6, Sliver 3) refused for reasons each named, none with empty evidence and no `unreachable!`?
   - Are the re-cut pins (`the_cut_certifies_whole_where_the_door_carries_it_to_the_subtract`; the ±0.4 row's `parted_at_the_subtract(..) == []`) red under the parting put back?
3. **A3, cost.** On the zero-budget bracket document every leaf is refused, door open or shut. There, main takes about 3 s, the head with the door shut about 3 s, and the head about 100 s (12-13: 0.33 s against 16-17 s). The author argues that no count cap is the right bound on per-leaf cost where the door carries leaves far and none certifies (PR body, A3). It also tried and reverted a memo across unread brackets.
   - Falsify or confirm the argument.
   - Say what bound you would put on it, and on what (a cap in counts, a precondition under which the door does not open, a measure taken before the drive), with a document showing where your bound bites.
   - Re-take the four drives' cost table on the head if you can.
   - Main's new zero-budget baseline row now shuts the door on its shipped side: is that the row being honest, or the door being hidden from it?
4. **C1, the point refuter.** The door now builds the normal form for margins the point refuter (`sym::point`) refutes: 4 to 10 forms on its six rows, which therefore run with the door shut. The author offers the alternative of narrowing the normal form back to climbed asks, with a P2 row. Which is right, and does running those rows with the door shut leave any refuter behaviour untested with the door open?
5. **What today's two merges wrote by hand.**
   - `clippy.toml`; `conic_centre_census.py` (taking main's, which makes the branch's value-channel exclusion moot: true?); `drive.rs` docs.
   - `eval/mod.rs`'s `#[expect(disallowed_methods, reason="handoff: …")]` on `replay_leaf`, which still reads `value()`. Is the reason true, and is the handoff filed?
   - `sym.rs` (main's removal of `chosen_point`); `bracket_split`'s `1e4·ε`.
   - `.config/nextest.toml` (the slow set deduplicated against main's 28 entries; one docm9 name dropped).
   - `SymbolicDials` losing `enabled`, and `lanes_at_the_nominal` returning `Lanes`.
6. **The zero-width corpus row split per document (35 rows plus a coverage row).** Does the coverage row hold the corpus whole, so a document dropped from the list is red? `cut_cylinder` and `die_composed_tour` run over 19 min a lane on main itself: is their place in the slow set the repo's rule, or a cost this unit should name?
7. **Fresh instances of what the fix closed:** a sign read in the tier past the door; a value-channel read with no class at its site; an instrument inside the door; a second midpoint.
8. **Hosted run 50527594150 on `674df77ea3`** (closure 50527594190, merge ref 50527591458), at the step level. It was queued at 19:07Z and its slow set is long, so read it when it completes. The author calls two reds main's:
   - `certified_endpoint_census`: seven geom-brep and topo files moved, filed as `work/green/main-red-the-endpoint-census-moved-in-seven-geom-brep-and-topo-files-at-eb7d6574d6.md`;
   - `enclosure_mints::every_variant_of_held_is_a_named_mint`: main's `work/splice/held-gained-located-…`.

   Is each red on main the same way and untouched by this diff? Locally the author ran at `RUST_MIN_STACK=8388608`, as CI does.

Push any new rows to your own review branch and name each with what it is red under. Then remove your build directories and hold.
