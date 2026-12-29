# Review of PR 10573 at 82965bf062 (diff from 27d26d421b)

**Verdict: APPROVE-WITH-FIXES.** Fix M1 before merge. The core form, its evaluation, names, files and the main gestures hold.
Probes: branch `doors/one-member-of-a-listed-family-review` (`crates/editor-core/tests/review_10573.rs`, and `mod review_10573` at the end of `crates/viewer/tests/lists_keep_their_entries.rs`). Most print and do not assert; `p20` and `p21` assert and are worth keeping.

## MAJOR

**M1. The group's door drops a member that a list shows, in silence** (demonstrated, `w2_group_door`). This is the next reader that ignores `less`.
- `group.rs`, `AsNow::read`: `held` is a set of variables, so an entry `…xs less xs[0]` counts as holding all of `xs`. A later entry `xs[0]` is then taken for a repeat and removed.
- Steps: a pattern of three in its own space; a `⊔` `[…xs less xs[0], xs[0]]`; a world copy of it, not in the product. Add member 0 or 1 to the product. The list becomes `[…xs less xs[0]]`, the product holds 1.6e-5 and not 2.4e-5, and no refusal is given. `[xs[0], …xs less xs[0]]` is unharmed.
- By inspection, `[…xs less xs[0], …xs less xs[1], xs[2]]` loses its second entry the same way.
- Reach: I found no gesture that writes such a list. Python or a file can (`doc.assemble([xs.less(0), xs[0]])`).
- Same cause: with the list `[…xs less xs[0]]`, "Add to the product" on **member 0** lands, and adds the list without member 0.
- `work/doors/the-groups-walk-a-lists-variables-and-not-what-its-entries-show.md` (P1) predicted this. The unit taught `less` to `taken` and not to `held`, `bodies_listed` or `lists_in`.

## MINOR

**m1. An edit lands and saves a file that does not open** (demonstrated, `p1`). With `[…xs less xs[0]]` in a list, nest the index `k` under another (`DefineVar`, `after: i`). The edit lands, `save` works, and `load` refuses with `LeftOutRank`. With **two** keys the same edit is refused, because the new check in `edit.rs` `door` runs only for `less.len() > 1`. A plain `xs[0]` read has the same hole (`IndexRank`); I ran that only at the head, and this diff does not touch its check. The unit adds a new way in.

**m2. A delete that the base accepted is now refused, and the PR does not say so** (demonstrated on both commits, `v3`). A pattern outside the product; fillet member 1; add the fillet to the product; delete it. The base deletes it and leaves the product "reads a body that is gone". The head refuses with `MemberAtProduct`: "…the product reads a whole body; set the product first". The refusal is better than a broken slot. But it is missing from "Behaviour that changed besides", and the window's own words are "Take out of the product".

**m3. "A delete gives the document back" fails with more than one feature** (demonstrated, `v5`, `w1`). The volumes are right each time.
- Feature 0, then 1; delete 0, then 1: the slot is left reading a `⊔` `[…xs]` and not the family. The reverse order restores the slot's read. The cause is `written_for_it` (`at < n`), which takes the list for the person's own.
- Feature all three members, then delete all three: the product is left as `[xs[2], xs[1], xs[0]]`, written out. At a count of 4 the new member stays outside. That is the written-out list that PR 10515 argued against.

**m4. Once every member has been taken, the list no longer follows the count** (demonstrated, `v5`). Chamfer all three, then raise the count to 4: the fourth member is drawn outside the product. By inspection, a pattern of one does this at its first fillet. The viewer README asks for it ("an entry whose bodies were all read gives way"), while DESIGN says a list "can go on showing the rest of it, whatever its count becomes". This wants a decision or a row.

**m5. "Take out of the product" on the member left out takes out the others** (demonstrated, `v1`). Combine member 0, delete the combine, then `TakeFromProduct { family, body: 0 }`: the product is emptied. The filed row says such a press "is refused, and takes nothing", which is true only of members written out. Add this case to it.

**m6. The refusals give the wrong advice** (demonstrated, `p5` and Python).
- The door's refusals end "name each member left out once. Recourse: **read the family whole**, or spell its members in a list with one index each". That puts back the member just left out. They also open "cannot read that member".
- `LeftOutRank` reads "left-out member 1 of the family at its member 1 is not keyed as the family is, by 1". It omits how many indices were found, which `IndexRank` gives.
- A key out of range says "Place … has no member at [7] … Recourse: read a member each index's count holds". It never says that a *left-out* key is at fault.
- The slot label breaks inside a sentence: "the expression at slot entry 1 leaves out failed to evaluate".

**m7. The Python stub does not lead a person to `less`** (demonstrated). In `pncad.pyi`, `Node.union` still says that a family beside single reads "refuses at `Doc.insert`", with no mention of `xs.less()`; `subtract` and `set_members` are silent too. Only the Rust doc comment was updated. The refusal of `[xs, b]` says "splice it, `…#30`", which Python cannot write.

**m8. A test claims a guard that it does not have** (demonstrated). `a_moved_key_rebuilds_the_list` says "Red if the content key does not hash what is left out". With the `LEFT_OUT` feed switched off, the fast set stays green. The feed does matter: moving a key from one splice to another then returns a stale body. `p20` goes red for it.

## NOTE

- **N1.** An index that is a variable is written into the list as its value: a union of `xs[which]` gives `less [[0]]` (`v9`). By inspection, the two part when `which` moves. The row on re-picked combines should cover this.
- **N2.** The indexed branch of `pick_of` looks unreachable. The door refuses an indexed pick (`p5`), and a panic there reddened nothing in the fast set. So "`pick_of` finds a member by its key" is untested. The `PieceShape` recourse, "read one member of it by index", was refused when I tried it.
- **N3.** `REFERENCES.md` DM4 gains "a key named twice is refused". I do not find it in what Ev approved in PR 10515. It seems right, but it is new text in a ratified page: say so in the body, or ask.
- **N4.** `MemberAtSeat`: "deleting this would hand Split one member of a family at a seat that reads a whole body, which no edit can write; delete or re-point Split first". The last clause does say what to do, though re-pointing it at the member is what no edit can write. "Hand" and "seat" are our words.
- **N5.** There is no gate run on this head. The only check is a failed "merge ref"; the PR is a draft and conflicts with main. The body still says "Running now".

## Claims

1. **As ratified:** yes, but for N3 and m4.
   - "a family less members it names by key": `Spell::All { family, less }`, read by `family_less` at every list seat.
   - "A left-out key is read as a member's is … unresolved and typed": `MemberOutOfRange`.
   - "the members that stay keep their own keys and names": `family_of`; checked on a row and on a grid (`p6`).
   - "a feature takes the place of exactly the bodies it reads": `lists::left`, `Plan`.
   - "A member handed back … rejoins the family": `rejoin`, subject to m3.
2. **Every reader reads `less`:** false (M1). These hold: evaluation, names, picture, product, at-rest badge, mate walk, split and inline (a variable key too), undo, redo, save. I did not run STEP or STL export (they take the gathered product), nor copy and paste.
3. **Names:** hold, but for the wording in m6.
4. **Files:** hold. The corpus's text and name digests are identical on base and head, and `less` round-trips. By inspection, main refuses such a file with an unknown field `less`.
5. **Gestures:** union both ways round, intersect, subtract both ways, and two members at once, away from the origin. After press, delete, undo, redo and reopen, the volume, list, picture and at-rest badge agree. The counts 4 and 2 too; where a left-out member is gone, the product refuses. Fillet and chamfer went through create and delete; for shell I rely on the PR's rows. I drove session ops, not the window.
6. **`MemberAtSeat`:** confirmed against the base for a split and a cut's `from`; a mirror was not run. See m2, N4.
7. **Python:** works; see m6, m7.
8. **Rows:** true, and the bands look right. Extend two (m5, N1).
9. **Suites**

| Run | Result |
|---|---|
| `editor-core` fast set | 3548 passed |
| viewer fast set, `app`, lavapipe | 2646 passed |
| viewer list, product, takeover and combine rows, slow included | 230 passed |
| Python | 1109 run, OK, 2 skipped |
| ε 1e-6, list rows | 9 and 39 passed |
| `editor-core` slow rows on lists, picks and names (a selection) | 245 passed, **3 failed** |

The totals include my probes. **Correction to the dispatch:** those three fail on 27d26d421b too, and the two digest rows with the same tables: `every_corpus_documents_name_tables_are_golden`, `every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`, and `a_reader_of_a_member_reads_that_members_record_…` (stack overflow). I did not run main itself, the two Revolve rows, Clippy, or ε 1e-12.

**Planted faults.** Core ran against the fast set, the viewer against its list, group, takeover and combine rows.
- Caught: the door's repeated-key check; `rejoin` by value; `written_for_it`; the picture's `AllBut` arm; `AsNow::taken`; `slot_read`.
- Survive, and shown to matter: the `LEFT_OUT` feed (`p20`); `read_by_the_product_alone` always true (`p21`).
- Survive, effect not shown: `checks/pieces.rs` `listed` ignoring `less`; the `left_out` test in `refactor.rs` `split`; `leaving_out_as` doing nothing; `group::takers` reading "all but" as whole; `world::reads` dropping `less`; both uses of `slot_is_the_result`; the `pick_of` branch (N2).

## Style

Exercised: Q1 to Q8. The first three matter most.

1. **Q1, sure.** "Which members does this entry list" is answered five times: `wire.rs` `family_less`, `checks/pieces.rs` `listed`, `mate/member.rs` `left_out`, `lists.rs` `shows`, and `group.rs` by variables. The fifth is M1. `listed` passes over a key that it cannot value, while `family_less` refuses it.
2. **Q1, sure.** Turning a `Covers` into the bodies it covers, by counting and filtering, is written out in `lists.rs` `bodies` and `hold`, in `world.rs` `Picture`, and in `group.rs` `takers`. The unit added the last two.
3. **Q3/Q2, sure.** "Red if" sentences are not checked against a fault (m8). This is probably a class; I would look at the other new rows.
4. **Q1, likely.** `lists.rs` has three ways to add keys to an entry: the free `less`, `Rewritten::leaving_out`, `Entry::leaving_out_as`. The last updates `reads`, `kept` and `afresh` by hand. `write_door` then calls the second on `written` alone, so `reads` and `written` disagree there.
5. **Q1, likely.** `SlotId::LeftOut { entry: u32, key, k: u32 }` stands beside `Index { seat, k: usize }`: two ways to address one list. So `left_out_values` has to turn a seat back into an entry, and it nearly repeats `seat_indices`.
6. **Q1, likely.** Index values are made a `u32` key in `pieces.rs` `key_at`, `edit.rs` `written_key`, and twice in `wire.rs` (`family_less`, `pick_of`).
7. **Q1, likely.** `InputFault` and `ListFault` are one enum twice, with two hand conversions. Each new fault is written in both.
8. **Q5, sure.** `EditError::IndexedRead` now carries faults of keys that nobody reads. The name and its fixed recourse are behind m6.
9. **Q2, likely.** The comment on `written_for_it` is longer than the rule it defends. Order of ids stands in for "who wrote this list", which nothing records (m3).
10. **Q7, unsure.** In Python the whole family is `xs` alone in a list seat and `xs.less()` beside others. "Less nothing" is an odd way to say "all of it".
11. **Q7, unsure.** A split's two halves per member is spelled as `[0, 1]` in `bodies_of_member`, `* 2` in `body_count`, `/ 2` in `member_of` and `% 2` in `port_of_body`.
12. **Q8, unsure.** `Bodies` now has `seated`, `seated_in`, `seated_mut_in`, `entry_in`, `read_in`, `family_in`, `rows`, `rows_mut`, `reads`, `entries`. It is hard to know which to reach for.
13. **Q4, sure, small.** `Spell`'s deserializer still says it expects `{"All": …}` alone, and the DM4 paragraph has an overlong line.
