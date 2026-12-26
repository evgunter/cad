# Review of PR 11262, full

Head read: `de712d1441`. The present head `9ef6a1c362` adds a merge of main and tracker rows, and no line of `crates/viewer`.

**Verdict: approve with fixes.** What the PR's table measures is right. Two presses that main answered now do something wrong (M1, M2), the third claim fails in both directions (M3), and the second fails for a feature of each member made one at a time (M4). M1, M2 and the denial in M3 are new here.

**How.** Fresh documents of three boxes: 18 sets of features (shell, split, cut, union, a shell of each, patterns, features of features), five lists, in a group, alone, and in the world, with the product empty, the group, or a feature. Then each press on the pattern, its members, each feature and its members, told in a line and compared with the same press on main `8cbdcbd95a`. About 2,490 adds that land and 890 that are held. Then the same with a bolt mated on. "Boxes" are volumes, and a shell is 0.616. Probes: `review_11262` at the end of `crates/viewer/tests/rows_in_lists.rs`; the name of the probe is in brackets.

## MAJOR

**M1. A member asked for comes in with its own shells on top of it, where the shells were patterned.** Demonstrated [t_gn2, s_count]; new here. A group, not in the product, lists the whole pattern; a shell of each; a pattern of those shells, two of each. Add member 0:

| The group lists | Main | Here | Right |
|---|---|---|---|
| the pattern | 3.696, member missing | **4.696** | 3.464 |
| the pattern less member 1, and member 1 is pressed | 3.696, member missing | **4.696** | 3.464 |
| the pattern less member 1, and then member 1 | – | 3.464 | 3.464 |

4.696 is the member and all six shells, its own two among them, one of which stands where the member does. Cause, by inspection: at the second level `but` is set, and `of_some` (`group.rs`, `AsNow::read`) reads `entry.reads`, which does not know of it (the key went into `entry.written`). So the entry is taken for a whole one, goes to the last branch, and `but` is dropped. "Nothing else in the table moved" does not hold for features of features.

**M2. The button says that it places the pattern, and only the bolt arrives.** Demonstrated [s_mated]; new here. A pattern, a shell of each, a bolt mated to a member of the pattern, no group, no product. Add the pattern: "Place the pattern of Extrude and the copy of Extrude into the world and add to the product". The product is then 0.040, the bolt alone: neither the pattern nor its shells. Main held this press (with the wrong words). `used_up` now goes on to `Group::of`, which makes a list of the pattern less all its members, and the bolt. With no bolt the same press is refused, as it should be.

**M3. "In the product already" is still said where it is false, and is now denied where it is true.** Demonstrated [s_partial, s_advice, t_af, t_al2, t_wf].

- *Said falsely* (as on main). A shell of each, and only shell 0 added: the product is 0.616 of 1.848, and the pattern is "in the product already". The same with two of three shells, and with one copy out of a pattern of the shells. `made_into_the_product` answers "in whole or in part".
- *Denied falsely* (new). A pattern of three, a pattern of that, and a shell of each; the pattern of the pattern is in the product, so each box of the first is there. Main says that it is in the product. Here: "each member of the pattern is used by Shell, which the product does not have: add that instead". Doing so gives 7.848 from 6: three shells over three boxes. With one shell of member 0 in place of a shell of each: 6 to 6.616.

`took_outside_the_product` asks of each *feature* whether the product shows it. The question is of each *member*: whether something that the product shows stands for it. That one question answers both halves.

**M4. One shell on each member, made one at a time, still drops the member asked for.** Demonstrated [t_gn1, t_gn3]; the same on main. A group that lists the whole pattern, not in the product:

| Made | Press | Gives | Right |
|---|---|---|---|
| a shell of 0, a shell of 1 | member 0 | 2.232 | 2.616 |
| a shell of 0, of 1 and of 2 | member 0 | 1.848 | 2.232 |
| a union of 0 and 1 | member 0 | 3 | 4 |

The button names the pattern "beside Shell, which uses it", the member does not come, and the same press is offered again. With the list less member 1, and shells of 0 and 1, the button says "Place Shell and [1]" and [1] does not come (2.232, where 2.616 is right). A list of the pattern less 1 and then 1 gives 2.616, so the lists differ still. `made_of_each` wants every taker to be of each member, and otherwise the whole entry is replaced. This is what the PR's title and claim 2 say is done. If it is not to be fixed here, it needs a row, and claim 2 "a feature that is one node".

## MINOR

**m1. The refusal's sentence with more than one feature.** Demonstrated [t_an1, s_named]. "Each member of P is used by Shell and Shell and Shell, which the product does not have: add that instead."
- Each member is used by *one* of them, and "that" is three things.
- With one of the three shells in the product it names the other two, and still says "each member".
- A split is named, and the split's own node has no "Add to the product": only its halves do. So the feature named is not always one that can be added.
- Every other named feature could be added. Of a feature of a feature it names the inner one, whose press lands; a group that lists the features comes whole, and its button says so.

**m2. In the world, an add of the pattern leaves members out and does not say so** (your question 3). Demonstrated [t_wn1, t_wn2]; as on main. A pattern in the world with a shell of member 0, nothing in the product: "Add the pattern to the product" brings two boxes of three, and after that the pattern is held. In a space of its own the same press says "Place the pattern but [0]", and a group's says "the rest of" or names the shell. The decision is sound; this one button hides it. The README asks for more than the decision gives: an add of the family "brings in each member that nothing else **in the product** stands for". The page should say what is decided.

**m3. A held group takes in a bolt without the pattern that it rests on.** Demonstrated [s_mated]; new. The group in the product lists the pattern, a second pattern repeats it upwards, and a bolt is mated to the *second* layer. A press on member 0, in the product already, adds the bolt alone (3 to 3.040), standing on nothing. The filter for `Asked::Shown` drops the second pattern and keeps what is mated only to it. Main brought both, the pattern over itself. Held would be right, or the bolt only where it is mated to what is listed.

**m4. Faults that no row sees.** Demonstrated, one at a time, over all 104 rows of `rows_in_lists.rs`, `lists_keep_their_entries.rs` and `pattern_of_a_pattern.rs`, slow ones included (the first and third over a part of them, enough to go red):

| Fault | Rows red |
|---|---|
| the member is not split from the entry (`apart` always none) | 1 |
| what was made of the family joins (the `Shown` filter off) | 1 |
| no feature counts as missing | 2 |
| an empty slot counts as a whole product | 2 |
| **`but` never set** | **none** |
| **a cut's tool counts as shown** (`By::Cutting` let in) | **none** |
| **the world copies' takers not read** | **none** |
| **`Whole` not turned into `Shown(0)`** in `write_group` | **none** |
| **`now` without the body itself** | **none** |

`but` is a new field of the walk, and at one level `entry.written` does its work. The level where it is needed is M1. The last line but one is the last row of the PR's own table (no group, a pattern of each, the pattern: 3), so that row looks unpinned.

## Your questions

1. *Held where it could rightly be added?* None found. In a held group the only presses that turned into held are those on a member under a second pattern. The second pattern still goes in by a press on itself, 3 to 6.
2. *The feature named*: m1, and the second half of M3.
3. *Less than they see*: m2.
4. *Undo*: every add that landed was undone to the same document, bit for bit, and saved and opened to the same volume. No exception. A held press moved nothing.

## NOTE

- N1. A shell of each and a separate shell of member 0, in a group: all four presses on the pattern are held with "click the one the bodies mated to it go with", where nothing is mated. Main says it for the members too. Demonstrated [t_gn3].
- N2. Beside a pattern of each, the copies are written out one by one: at a count of 4 the product stays 5, and at 2 it is refused. Main does the same (6, and refused), and `a-member-taken-out-by-hand-fails-the-product-once-the-count-is-lower` is the near row. For a shell of each this PR is better than main: 4 gives 2.848 and 2 gives 1.616, where main failed at 2. Demonstrated [s_count].
- N3. The five red gates are main's: each names `crates/topo`, `crates/step-import`, or a kernel payload.

## Checks

- The viewer's fast set with `app`, at `de712d1441`, no probe or fault in the tree: 2797 passed of 2797.
- The 104 rows above, slow ones included, pass with every fault switched off.
- Hosted at `9ef6a1c362`: "test (app)", "slow set" and "viewer app feature" pass; lint is red on N3's five.
- **Not run**: the viewer's other slow rows, any kernel row, clippy, the web build, the app itself on a screen. Mirrors, cuts by bodies of another space, grids in these tables (the PR's rows have them), groups inside groups, and two groups of one family. The faults were not tried against the rest of the viewer's rows.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 not separately.

- **Q1, sure.** The asked member is now kept out in three ways: `entry.written.leaving_out`, `but`, and `stays`. M1 is the place where two of them disagree. If `Entry::leaving_out` changed `reads` and `written` together, `but` could go.
- **Q1, likely.** "Which members does something else stand for" is asked by `stand_elsewhere` for each member, and by `took_outside_the_product` for each feature. M3 is the distance between them.
- **Q5, sure.** `made_into_the_product` says "in whole or in part" in its own comment, and its one caller takes it for in whole.
- **Q3, sure.** `a_used_up_family_is_in_the_product_by_what_was_made_of_it` has one feature, all of it in or none. No row has part of it, or two features. `a_member_asked_for_stays…` has no feature of a feature.
- **Q4, likely.** The README's "The product" has no word of the new refusal, or of what an add of a used-up pattern brings from a group. The sentence quoted in m2 disagrees with "Decided here".
- **Q7, likely.** `(None, [_], Asked::Whole) => Asked::Shown(0)` in `write_group` uses a member's number to mean "leave the family as it is". `Shown(0)` is of no member here, and a variant of its own would say it.
- **Q2, unsure.** `AsNow::read` is one loop of some 200 lines with five exits, and each fix adds a condition to it. The comments inside carry what the shape does not.
- **Q6, sure.** That the leave-out rule stays is right: combining and then adding should give what adding and then combining gives. M4's rows would not disturb it.
