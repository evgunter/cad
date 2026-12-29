# Review of PR 11262, second look

Head: `b8e8614bfd`. Compared with `9ef6a1c362` (the head of the first report) and with main at `3feec25154`, the main that this head has merged.

**Verdict: approve with fixes, two of them MAJOR.** M1 to M4 and m3 are cured, each by its own scene. What is left of M3 is one case where the new sentence names a member whose shell is there, and its advice puts that shell in twice (D1, new). And the PR's third press is still not held where the family has one feature more (D2, as on main). Two buttons lost true words (d1, d2).

**A correction to the first report.** Three of its tables in the world (`t_wn1`, `t_wla`, `t_wl1`) stopped at "split a member", by a fault of my own set-up. I gave their totals and did not notice. The later rows of those three had never been run. They are repaired and run here. And D2 below stood in the first report's own tables, and I overlooked it.

## The table on this head

About 3,780 presses, 3,224 of them comparable with the last head and 3,422 with main.

| Against | Other volume, or held where it was not | Other words only |
|---|---|---|
| `9ef6a1c362` | 38 | 363 |
| main | 162 | 353 |

I read every kind of change of volume. All 38 against the last head are what M1 to M4, m3 and "one member comes as itself" ask for. Of the 162 against main, three are d3, and ten are worse than main (corrected after the verdict: I had counted them as right, reading by kind and not one by one). There a placed group that is not in the product lists the pattern, a second pattern repeats it, and there is a shell of each copy or of box 0: an add of the pattern places it again beside its group, where main refuses. The author had found it too.

Every landed add was undone bit for bit, and saved and opened to the same volume. The second pass has a stricter check, corners of the product that stand on each other, so that a body there twice is found even where the volume looks right. It covers the group, alone and world tables but for `t_wl2`, `t_wl3`, `t_wn2`, `t_wf`, `t_gla`, which ran in the first pass only. Where a press on a *feature* doubles a body (a shell added over its box in the world, a pattern over a shell), main does the same.

## The first report's findings

| | Before | Here | |
|---|---|---|---|
| M1, whole pattern, shells, a pattern of them, member 0 | 4.696 | 3.464 | cured |
| M1, less member 1, member 1 pressed | 4.696 | 3.464 | cured |
| M2, a bolt, a shell of each, no group, the pattern | 0.040 | held, names Shell; followed, 1.888 | cured |
| M3a, one shell of three in | "in the product" | "member 1 … and member 2 … are used by member 1 of Shell and member 2 of Shell" | cured |
| M3b, a pattern of the pattern in | "add that instead", doubles | "in the product already" | cured |
| M3, a cut's tool | "in the product" | the same | open, d4 |
| M4, shells of 0 and 1, member 0 | 2.232 | 2.616 | cured |
| M4, shells of 0, 1 and 2 | 1.848 | 2.232 | cured |
| M4, a union of 0 and 1 | 3 | 4 | cured |
| m1, the sentence | one feature for each member | names members and what has them | cured |
| m2, in the world | "Add the pattern" | "Add the rest of the pattern" | cured |
| m3, the bolt on the second layer | 3.040 | held | cured |
| m4, unseen faults | 5 of 9 | 1 of 9 | below |

## MAJOR

**D1. A shell that is in the product is said to be missing, and the advice adds it again.** Demonstrated [`s_stories`, `r_a3` seed 30]; the words are new here. A pattern outside the world, a shell of each member, nothing in the product. Four presses:

1. Add shell 1: 0.616.
2. Add member 0: 1.616.
3. Add the pattern: "Place Shell into the world and replace the pattern with Shell". 1.232: shells 0 and 1.
4. Add the pattern: "member 0 … and member 2 … are used by member 0 of Shell and member 2 of Shell, which the product does not have: add those instead".

Shell 0 is there. Followed to its end, the advice gives 2.464, with shell 0 twice; 1.848 is right. Main says "in the product already" at step 4, which is wrong of member 2 and harms nothing.

Cause, by inspection: the product has two groups of this family by then, one with shell 1 and one with shell 0. `shown_of` (`group.rs`) asks `listed_by`, which answers from one group alone (`groups.into_iter().next()`). In the world, where all is one list, the same presses are answered rightly. The question needs every group that the product has.

**D2. A box that the group in the product shows is added a second time, where a second pattern has a shell.** Demonstrated [`t_gl2`, `t_gl3`, `s_grid`]; the same on main and on the last head. The PR says "The third press is held". With only a second pattern it is. With one feature more it is not:

| In the product, by a group | Made | Press | Gives |
|---|---|---|---|
| the pattern, 3 | a pattern of it, a shell of each of that | member 0 | 4.000, "Place [0] into the world and add" |
| the pattern, 3 | a pattern of it, a shell of member 0 | member 0, 1 or 2 | 4.000 |
| a row of a grid, 2 | a pattern of the grid, a shell of each of that | [0, 0] | 3.000 |

The second box stands at the pattern's own place, beside the group's. The README: "An add of a member that the group in the product shows already is held". And an add of a member that the list leaves out lands, and is then offered again. `Group::of` seems not to find the list here, so the door goes on as if there were no group (likely, not traced). If it is not cured here, it needs a row, and the PR's third point the words "where nothing else is made of either".

## MINOR

**d1. "Replace" is gone from a press that takes a box out.** Demonstrated [`t_gl1`]; new against the last head and main. A group in the product lists members 0 and 2 one by one, with a shell of 0. Add the shell: 2.000 to 1.616, box 0 goes. Before: "Place Shell into the world and replace the pattern with Shell in the product". Now: "Place Shell into the world and add to the product". The same for a union, a cut, a split and a pattern of the shell. For a list of the whole pattern main has always been silent here, so now both are. The cause is the block in `Group::of` that adds a body to its own `replaced.now` while another entry has some of it.

**d2. One feature named twice.** Demonstrated [`t_gn3`, `t_gl3`]; new. A list of the pattern less 1 and then 1, a union of 0 and 1: "Place Union and Union into the world". One union comes. `Group::arriving` gathers from two `replaced` entries and does not drop the second.

**d3. A shell asked for comes beside a pattern that has it.** Demonstrated [`s_named`]; new against main. A group lists a shell of each *and* a pattern of those shells. Add shell 0: 4.312, where main gives 3.696. Shell 0 stands twice, as itself and as the pattern's first copy. The pattern's own entry is not asked whether it has the member. A rare list, so MINOR.

**d4. A member that is only a cut's tool counts as in the product.** Demonstrated [`r_a*`, `r_w*`, 10 stands of 82]; as on main. Member 0 less member 1, and a shell of 2, both in: "the pattern is in the product already", and nothing stands where member 1 does. With neither in, the advice names the cut for both members. The first cure left a cut's tool out (`By::Cutting`), and `members_made_into` counts "every one that the feature takes". Claim 3 says "only where it is true". Either leave the tool out, or say in the README that a tool counts.

## The orchestrator's questions

3. *The new parts.* Beside the table: 82 random documents of up to four features, with random adds, the words checked against where the material stands. Found: D1 and d4. Grids (whole rows, less a row, alone; shells of each, of one, of two, with patterns of them): 30 stands, every volume right but D2's. Members' copies in the world: right. Bolts: right.
4. *`an_add_of_a_member_that_is_in_is_held`.* The new sentence is true: "member 0 of the pattern is used by Union, which the product does not have", with members 1 and 2 in. Where adding the union would double a member that is there, it gives no advice, rightly. It then leaves the person with no next step, though member 0 can be added by itself.
5. *PR 11193.* After each of 60 adds (four lists, five sets of features, the pattern or a member), a union of two members was made in both orders of its picks, 177 pairs: the same volume in both, and undone bit for bit. Its own rows pass, slow ones included. I compared volumes, and not which list the result stands in.

## NOTE

- n1. The same as on main, and worth a row: with the shells in and member 1 added beside them, an add of the *pattern* takes box 1 out and puts shell 1 in a second time (2.848 to 2.464). Each member is in the product, and the press is live because the family is listed already (`Asked::AsListed`), which `every` does not ask of. Three boxes added one by one, then the pattern: 3.000 to 1.848.
- n2. N1 of the first report stands: "click the one the bodies mated to it go with", where nothing is mated.
- n3. The README says "Where features have every member, the control says which of them …". The sentence also comes where a list has some members as they are.

## Faults

Nine planted on the new code, one at a time, over the 19 rows of `rows_in_lists.rs` and two others: eight turn a row red. The ninth, in `mated_as_listed` ("not what was made of one that is listed itself" taken out), passes there. I did not try it on `product_group.rs`.

## Checks

- Hosted at `b8e8614bfd`: all green, lint and the slow set among them. I did not run the whole fast set here again.
- Here, slow rows included: `lists_keep_their_entries` 83, `product_group` 38, `review_9783` 22, `placement_target` 21, `pattern_of_a_pattern` 18, `combine_offers` 17, all pass.
- **Not run**: mirrors, two groups made by hand of one family, a cut across spaces, a count changed after the new adds in the world, kernel rows, the web build by hand, the app on a screen.

## Style

- **Q1, likely.** `listed_by` has a comment that it is "the one answer", and it is the answer for one group. Its other callers want one; `shown_of` wants all.
- **Q7, likely.** `Door::of` answers "in the product already" for a used-up family that is not there, and `used_or_there` turns that into the truth afterwards, at two call sites. A third caller would get the false one.
- **Q2, likely.** The block after the walk in `Group::of` mends `replaced` for the words (retains, pushes, sorts). d1 comes from it. The words could be asked of what the list had and has.
- **Q3, sure.** Every row of the refusal has one group at most, and the row of the third press has one feature at most.
