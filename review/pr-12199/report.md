# Review of PR 12199 at 1887752ff4b4

**Verdict: changes needed.** The first press from a list that holds only the pattern does what the body says. The second press often does not. It can bring a body that nobody asked for instead of the asked one, or change another member while the asked one stays put. An add of a union of each box now also puts a box in twice, which main did not do.

M1 and M2 share one cause. The add says what becomes of one listed ancestor family (`made_of_a_listed`, a `find_map`, group.rs:1615) and of the asked body. Every other entry in `AsNow::read` still takes the old sweep, "give way to all that was made of it". The PR's own first press creates lists with a second entry.

"Main" below is merge base 8f40a367d4, run with the same probes. P = pattern of 3 boxes, S = shell of each. "Held group" = a placed group that lists P whole and is in the product.

## MAJOR

**M1. A press brings another member's body, and the asked one does not come.** Sure, run.
- Scene: P; Q, a pattern of P (2 up); S, a shell of each Q. Held group. This is the scene of the PR's table, last row.
- Add Q[0,1]: right, 4 boxes. Then add **Shell[1,1]**. The button says "Place Shell[0, 1] into the world and replace the pattern of the pattern of Extrude with Shell[0, 1]". Q[0,1] becomes Shell[0,1], and Shell[1,1] is not in the product (3.616, not 4.616).
- From an empty product by the door alone: add P[0], Q[0,1], Shell[1,1]. Same result.
- With `EachMember::Split` in place of the shell, made by the window's own op: same result.
- A second form: the held group lists P less 1, with S and a chamfer C of each shell. Add S[0], then C[1]: C[0] comes, C[1] does not.
- Main: these states are not reached, because the first press sweeps. Main is wrong there too, on the first press. The words do name the wrong body, so they match the press but not the request.
- Likely cause (read): S enters `now.held` through the swept entry, so `one_made && !now.holds(body)` (group.rs:375) is false and the asked member never joins.

**M2. A second press changes other members, also where the asked body is already there.** Sure, run.
- Scene: P, S, and C, a chamfer of each shell (the case the body lists as not measured). Held group.
  - Add S[0]: right. Then press **box 1, which is in the product**. It is not held: it lands and turns Shell[0] into Chamfer[0].
  - Add S[0], then C[1]: Shell[0] also becomes Chamfer[0]. The button names both.
  - Group less box 1: add S[0], then S[2]. Refused with "no one press brings Shell into the world", under a label that says it would.
- A shell or a split of each shell behaves the same. From an empty product with a split of each shell: add P[0], S[1], P[0] again. Shell[1] is swapped for its halves.
- A group that lists two things: P and its images, with shells of both. Add S[0]: all three images become shells. P and a bolt, with a shell of the bolt: add S[0], and the bolt is swapped too.
- This contradicts the body ("the one that is asked for comes") and the README ("is held, and leaves each member of the family as the list has it", "leaves the others").
- Main: given the same document, the press on box 1 does the same, and so do both two-entry groups (there S also sweeps P). New here: ordinary presses now reach the mixed state. Main accepts S[2] in the refused case, but leaves box 2 under it.

**M3. An add of one union puts its box in twice. Regression.** Sure, run.
- Scene: U = union of each box with one other body (a lug), held group that lists P. Add U[0]: "Place Union[0] into the world and add to the product". The product then lists P[0], P[1], P[2] and U[0]. The words do not say "beside".
- "Add the rest of Union" next gives three boxes and three unions.
- With a union of each box and its own copy in Q, by volume: 5, where 4 is right.
- Main, lug case: all three unions come and P goes. Too many, but nothing twice. In the Q-copy case main also doubles.
- Cause (read): `member_under` gives `None` "for what is made of several". `made_of_a_listed` turns that into `Keeps::All`, the same answer as for a copy that stands on nothing. This breaks two rulings: a result takes its operand's place, and nothing stands twice by an add.
- Reach: the window offers only split, mirror and subtract of each member (`EachMember`), so a union of each comes from text or Python. I did not run a subtract of each; by reading it is safe, since `made_of` leaves tools out.

## MINOR

**m1. From the second press on, the button names a body that is there already as coming.** Sure, run.
- Held group, a shell of each. Add S[0], then S[1]. The button: "Place Shell[1] into the world and replace the pattern of Extrude[1] with **Shell but Shell[2]**". Only Shell[1] comes; Shell[0] was there.
- Adding P or S whole after one shell says "with Shell" and has the same fault. Splits too.
- The body says that no button's words are wrong. The PR's own `said_wrong` reports these labels. `an_add_of_one_made_body_is_of_its_own_member` calls it on the first press only.
- Source: `added_as_one` names by `shown`, not by what comes (product.rs). That line is older, but the state is new.

**m2. A list inside the group's list doubles a box** (the case the body lists as not measured). Sure, run.
- Inner list P less 0, outer Shell[0]. "Add Shell[1] to the product" leaves box 1 under its shell. Main does the same there.
- New by presses: inner box 1, outer boxes 0 and 2. Add S[0], then S[1]: box 1 is there twice.
- `would_double` asks `listed_by_list(list, family)`, which reads that list's own entries. `made_of_a_listed` walks nested ones.

**m3. Two groups in the product double a box.** Sure, run; main does the same.
- Held group less box 1. Add P (gives shells 0 and 2), P[1] (its own group), then S[1]. "Add Shell[1] to the product" gives 2.848 with box 1 under its shell, and does not say so. `would_double` asks one list only.
- With boxes 0, 1 in one group and box 2, S[0] in another, adding S whole lists S[0] twice. Main does this on the add of S[0].
- Not the known row `a-group-that-comes-in-brings-both-shells-of-one-box`: here the group is in the product.

**m4. A union with a copy of the same source body still sweeps.** Sure, run.
- U = union of each box with one member of another pattern of the same raw box. Add U[0]: all three come. Main does the same. By reading, it goes by the `version` branch, which does not ask `keeps`. Text or Python only.

## The four claims
1. *One made body is of its own member*: holds for the first press on single-family lists, and for any order of up to 3 presses with one feature of each (shell) in one group. False with a second feature in the chain, a second listed body, or a union (M1–M3). "Then a second one" holds for the bodies, not for the words (m1).
2. *An image takes no place*: held in all my scenes, with splits and shells of images.
3. *One made body that is there is held*: true for the made body. False for a box that is there, in the state the first press makes (M2).
4. *The advice to its end has no body twice*: the PR's row passes; I tried no other advice chains.

Undo restored bit for bit after every press that landed. Button and press agreed on held or live each time.

## Style
Asked: Q1, Q2, Q3, Q4, Q5, Q7. Q6: only the body's "Not measured" list. Q8: `group.rs`, `product.rs` and the README sections.

- **[matters most] `Keeps::All` stands for two answers** (group.rs:1627): "a copy that stands on nothing, so it goes beside" and "made of several, cannot say". M3 is that conflation. Sure. (Q7)
- **[matters most] The rule is said for one family, and the walk applies a default to the rest** (group.rs:1276, 1599). `keeps` is a list, but only ever holds the ancestor and the asked body. Nothing in the type says that other entries get swept. Sure. (Q7)
- **[matters most] The rows cannot see the second press** (rows_in_lists.rs, `an_add_of_one_made_body_is_of_its_own_member`). Sequences are checked by volume, on one feature of each, and words only after the first press. Sure. (Q3)
- **`is_made_from` (1693) beside `made_from` (2281)**: "is this made from that", once upward through `takers` and once downward through `takes`. They differ on a subtract's tool: `made_from` asks `keeps(…)`, the new one does not. Likely. (Q1)
- **`would_double` and `Shows::stands` / `Group::doubles`** are three answers to "would this stand twice", with different reach (one list; all lists; all but the group). m2 and m3 fall between them. Likely. (Q1)
- **The "is this ⊔ in the product" test is written twice**, in `of_beside` (359) and `lists_each_body_once` (1561). Sure. (Q1)
- **`Keeps::AllBut` is handled in an early branch of `read` and again as `=> false` in `stays`** (1304), reached only when `shown` is `None`. Then the entry silently takes the full sweep. Unsure whether it can happen. (Q7)
- **`named_once` edits a finished sentence** (product.rs:454): it counts `[` and replaces after "with ", "add ", "and ". A user's name with a bracket, or a change of wording, defeats it quietly. The two "but" sorts also read meaning out of text (`contains(" but ")`), under one comment written twice. Sure that it is fragile; I saw no wrong output from it. (Q7, Q2)
- **`listed: bool` on `Door::of_listed`** is a mode flag that its doc comment has to explain, and it switches off one of the held checks. Likely. (Q7)
- **README, new sentence**: "takes that one's place in the group that the product has, and leaves the others" is not true of the code (M1–M3), and has no *Not yet* mark. Sure. (Q5)
- **`keeps` is now four things in one file**: a function (2309), a field, a local and an enum. Sure, small. (Q7)

## Ran
- 28 scenes on the PR's head, about 2,500 presses, 1 to 3 deep, each against a rule I wrote separately and against volumes I computed. Covered: whole / less one / one by one; shells, splits, shell of shell, split of shell, shell of a half, chamfer of shell; unions of each; images with shells and splits; patterns 2 and 3 deep; nested lists; two groups; a bolt; empty product to start.
- Main: the scenes behind every "main" statement above, on a binary built from the merge base's `crates/viewer/src`. The base run of the later nested, three-deep and chamfer scenes was not read to its end.
- The 31 rows of `rows_in_lists.rs` on the head: all pass.
- Volume is not a check for chamfers, shells of shells and lug unions (no expected value); those rest on what the lists show.

## Not run
The rest of the viewer's tests, clippy, the source gates, the author's random documents and the 13 planted breaks. Grids only through the PR's own rows. Counts changed after an add, and take-outs between adds. The window itself: presses went through `DocSession`.

## State of the machine
- Nothing pushed or posted. After your message I built outside the queue; I stopped only my own waiter.
- Target directory deleted. The worktree is kept at `/root/.local/share/cad-work/review-12199`, uncommitted: probes in `crates/viewer/tests/rv_12199.rs`, a trimmed `all.rs`, two lines in `rows_in_lists.rs`; `src` is as in the PR.
- Logs are in `/tmp/claude-0/s/830063305417/scratchpad/review-12199/` (`head_*.txt`, `h2_*.txt`, `h3_i.txt` for the head, `ba_*.txt` for main). 3.8 GB of test binaries (`all_*`) are still there and can go. My first cleanup command was blocked by the permission check: it also held a mistaken `mv` onto `/dev/null`, which never ran. I then deleted only the target directory.

