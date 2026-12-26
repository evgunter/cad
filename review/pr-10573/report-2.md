# Second look at PR 10573, at cce605c7f5

**Verdict: land it**, once main is merged again and that delta is read. Nothing I found stops it. One new consequence (A) belongs on the next unit's row, and one line of the Python stub is wrong (B).

**A correction to my first report.** m1 said that after an index is nested, `save` works and `load` refuses. That was wrong: I misread my probe. The edit lands and **`save` refuses**. Nobody was left with a file that does not open; the person could not save until they undid the edit.

Probes: `y1` to `y3` are new, on `doors/one-member-of-a-listed-family-review`, which now has this head merged in.

## Findings

**A. MINOR, demonstrated (`y1`): combine every member, delete the combines, and the product is empty and says it is not.** This comes from the ruling on m4. Three boxes in the product, each united with a body of its own, and the three unions deleted, in either of the two orders that I ran:
- the product lists `[…xs less xs[0], xs[1], xs[2]]` and gathers to an empty body, while the three boxes are drawn outside it;
- **Add to the product**, on the family or on a member, is refused: "the pattern … is in the product already";
- at a count of 4 the product holds the fourth box alone.

"Take out of the product" and then "Add" brings all three back. By inspection, before the fix the last union took the entry's place, so nothing would have blocked the add. The body discloses the gap for one member; for a used-up family it is worse. Please add this to `the-product-door-and-pane-do-not-tell-a-familys-members-apart`, which is P1 and next. I would not undo the ruling for it.

**B. MINOR, demonstrated: `SplicedRead`'s doc names the wrong refusal.** `pncad.pyi` and `crates/pncad-py/src/py/doc.rs` say that a key outside the family refuses `member_out_of_range`. It now refuses `member_left_out`.

**C. NOTE, by inspection.** `[…xs less xs[0], …xs less xs[1], xs[2]]` shows any member that a larger count adds twice, since both entries list it. The author wrote that, and the group's tidying leaves both entries standing.

## Your questions

1. **M1 as a class: closed.** My first case now keeps 24,000 mm³. So do two and three entries of one family, and member 0 added to `[…xs less xs[0]]` comes in (`w2`, `y3`).
   - I searched every use of a list's entries again. What still reads variables: `body_picked`, `outermost`, `copies_in_world`, `Door::of`, `taken_out`, `pick_fault`, and the pick's walk in `coincide.rs`. The door and `taken_out` are m5 and A, on their row. The others ask which list or piece a variable is in, and I found no wrong answer from them.
   - **Evaluation and `Spell::lists` agree wherever evaluation gives a body** (by inspection). They differ only for a key with no value, out of range or repeated. Evaluation refuses all three, so there is no body to disagree about.
2. **m1: what is left is that question, and it is no worse than on main.** Nesting the index under a plain `xs[0]` lands and `save` refuses, on b8dfdab275 and here, in the same words. With one or two keys left out, the edit is refused.
3. **m3, m4: right for features in any order.** Chamfer three members and delete them first to last or last to first: 24,000 mm³, the family listed whole, and 32,000 at a count of 4. With the chamfers in place a count of 4 gives 31,940, as the body says. A pattern of one follows its count too. The leftover `⊔` is as the P3 row describes. **For combines, see A.**
4. **The rest**

| | |
|---|---|
| m2 | closed: in the body, and the message names the button |
| m6 | closed: each refusal says that the member is left out, and no recourse puts it back |
| m7 | closed for `union`, `subtract` and `set_members`; B is a new slip |
| m8, p20 | closed: the row is red with the `LEFT_OUT` feed off |
| N3 | closed: the clause is out of `REFERENCES.md` |
| p21 | the row is there; I did not plant that fault again |

   Six earlier survivors planted again, and all six turn a row red: `listed` in the pieces check, the `left_out` test in `split`, the `LEFT_OUT` feed, `leaving_out_as`, `takers`, and `world::reads`. I did not repeat the lane's other 22.
5. **Files: hold.** Main at b8dfdab275 wrote three documents from Python: a union of a whole pattern, a `⊔` of one, and a `⊔` of two members. Each opens here, gathers, and saves to the same bytes. The same `⊔` of a whole pattern built here differs from main's file only in its document id. With `less`, saving, opening and saving again gives the same bytes. Main refuses that file: "unknown field `less`, expected `All`".
6. **Rows: true, and in the right band.** P1 to P2 for the group's walk is fair, since what is left loses nothing that I could find. The rank row at P1 is fair: it blocks a save. The P3 and P4 rows are right.
7. **The gesture**, through the session's ops and not the window: union both ways round, intersect, subtract both ways. The union: 24,000 mm³ → 26,000 → 34,000 at a count of 4, 18,000 at 2 → deleted 16,000 → undone 26,000 → redone and reopened 16,000. The at-rest badge is clean throughout.

## Suites, in my own target directory

| Run | Result |
|---|---|
| `editor-core`, fast set | 3619 passed, 2 failed |
| viewer with `app`, fast set, lavapipe | 2680 passed |
| viewer's list rows, slow included, at the default ε and at 1e-6 | 39 passed, each |
| viewer's product, takeover, combine and `review_9783` rows, slow included | passed |
| list rows of `editor-core`, at the default ε and at 1e-6 | 15 passed, each |
| Python | 1141 run, OK, 2 skipped |

The totals include my probes. The two reds are the two that the body names, `a_wide_leaf_keeps_the_witness_record_…` and `the_certifying_filter_moves_the_witness_key_…`. **I did not run them on main**; I take that from the body and its `work/green` row.

**The commits after `8ee499b00a`: confirmed by the diff.** One re-export in `pncad/src/document.rs`, its census line, a lambda in `test_pattern.py`, and the green row.

**Not run:** Clippy, the gates script, `editor-core`'s slow set, ε 1e-12, and the window itself. The hosted checks on this head skipped every test job, since the PR is a draft, so "gate ok" says nothing about the code.

## Style

Q1 to Q4 over the fix pass only.

1. **Q1, likely.** `lists.rs` gained `family_read`, `member_at`, `members_shown`, `with_members`, `less_met`, `unmet` and `holds_a_body`, and `group.rs` `Member::shows`. The last works out "a family less these keys" by its own steps, beside `lists::shows`.
2. **Q7, likely.** The `whole` test in `lists::left` is hard to follow: a closure over reads, a count above one, a zip of two ranges, then `hold`. It decides whether an entry stays, which is what A turns on.
3. **Q1, unsure.** `with_members` drops keys by zipping with `reads.left_out()`, which relies on `kept` and `afresh` holding them in the same order. Nothing checks that.
4. **Q2, sure, small.** `with_members`' doc comment has an overlong line.
