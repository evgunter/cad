(9792 reviewer) delta 9ea260636a..2030ab228f

**Verdict: do not merge yet. Two things must change first: findings 1 and 2.** Each is a one- or two-line fix. Finding 3 needs your ruling: change the code or correct the README. Findings 4 and 5 can wait. The new design is right: one stored row and one reader. Every round-1 finding of mine that has a test here now passes.

## Findings

1. **should-fix, sure. Two new rows can have the same key, and then one double-click on `remove` takes both.** `placement.rs:4414`: `landed` reloads the draft, which sets its count of new rows (`made`) back to 0 (`:3331`). The kept incomplete row still has its old number, so the next new row gets that number again (`:2077`).
   - Steps: `add a mate`, change mate 1's sense (it lands), `add a mate`. Mates 2 and 3 now both have key `Err(1)`. Double-click mate 2's `remove`.
   - `RemovedPlace::held` (`create.rs:362`) finds a live row with that key and takes the removed row as put back. The place is not held, mate 3 moves up under the pointer, and the second click removes it.
   - An incomplete row's picks are not in the document, so Undo cannot bring them back.
   - The two rows also share their hold-block keys.
   - In the driven app, after such a removal the lower row stands directly under the pointer. Without a landing in between, the empty place is held correctly.
   - Fix I tried locally, not pushed: keep `draft.made` across the reload in `landed`. The test then passes.
   - Test: `new_rows_either_side_of_a_landing_are_told_apart`.

2. **should-fix, sure. The new "not known yet" sentence has 22 spaces in the middle of it.** `placement.rs:2456`: "…so how a direction mate reads                      it is not known yet". A line continuation was lost. Test: `the_unknown_entitys_sentence_is_spaced_as_one`.

3. **should-fix, sure of the behaviour; the ruling is yours. Undo of any change drops an unused offset and the line that said so.** `placement.rs:4786`: `follow` reloads from the bundle, which never held the offset.
   - Steps: plane mate with a 2 mm offset, choose `direction` ("…is not used"), change the sense, Undo. The sentence is gone, and `plane` comes back with no offset. Undo then Redo of the kind change itself does the same.
   - The PR body says Undo keeps only what the bundle says. `README.md:3193` says the row keeps the offset "while the editor is open", which is false here.
   - Either carry it across a reload by constraint id, as `landed` does, or correct the README.
   - Tests: `an_unused_offset_outlives_undo_of_another_change`, `an_unused_offset_outlives_undo_and_redo_of_the_kind_change`. If you rule for the body, drop both.

4. **nit, sure. A body that stands is said not to evaluate.** `placement.rs:4930`: every missing carrier is worded as "the body … does not evaluate".
   - Steps: edit a pattern's own placement, then give a direction mate a face of one of its members as `on`. The body stands and is drawn.
   - Nothing that worked is lost. The plane mate on the same two faces is refused at the door too, with "what the placement reads does not evaluate".
   - Test: `a_standing_bodys_face_is_not_said_to_have_no_value`.

5. **nit, sure of the behaviour, unsure it matters. A sense nobody gave counts as given once the mate has landed.** Two faces picked as a plane, sense untouched, then `direction`: opposed if the plane mate had landed, same if it was held. The body describes both cases, but a person cannot see why they differ. I would leave the landed case alone, because it keeps the copy from turning. Test: `the_sense_nobody_gave_is_the_same_landed_or_held`. Drop it if you accept this.

Older than this PR, not a finding against it: `README.md:3155` calls the axis sense `reversed`; the button says `opposed`.

## Your five claims

1. **The derived row equals the stored one: held for what the document stores, broken for the offset it does not store (3).**
   - Kind back and forth: the lane's table test passes. It covers every pair of kinds and every shape.
   - Undo and Redo: 60 generated steps in the app (kinds, `opposed`, Undo, Redo). Whenever the row had landed, its kind, sense, offset, sentence and picks line equalled those of an editor opened afresh on the document.
   - A body failing and then healing: passes.
   - A pattern member as the target, picked and as written: passes.
   - Save and reopen to a file: not run. The fresh editor above reads the document in memory.

2. **Direct picks: held.** I gave every drawn face and edge of five scenes to a direction mate and a point mate: a pin beside a block, a row, a split, a mirror and the part-instance bench. None was called unknown, except the pattern's own members in 4. `Carrier::has` has the same lists as the kernel's old match arms, read line by line. The refusal for a known shape says what to pick.

3. **The four edited tests: held.** All four pass, and I read each against main's version.
   - The two "would not stand" tests still send the same unreadable bundle to the door and check the same fault. One also checks that the editor refuses it.
   - The typed-number test still types on a freedom that the later kind takes.
   - The empty-seat test still checks that the draft is held, under the new refusal.
   - I did not mutate the code behind them. The edits to `mate_kinds`, `rv_matehead_probes`, `datum_review_a` and `face_offset` only follow changed signatures.

4. **A sense kept under a point mate: held by reading, not driven.** Changed back, the row has the sense the person left, and the radio shows it. I see no surprise there. After an Undo the bundle's sense is what counts, as the body says.

5. **An offset is kept and said: held** for a held or landed kind change and for later landings. Broken by Undo (3).

## Also checked in the app
- Removing two rows in turn removes both.
- A removal undone while the pointer is still on the empty place shows the row again.
- A double-click takes one mate, whether or not the first removal has landed.

## Style
- Second copies: `at_site` and `datum_reads`' own list are gone. One reader and one carrier table remain.
- Doc against code: the README sentence in 3.
- `work.py lint` is clean.

## Not run
The rest of the viewer suite (your lane's job is on it), editor-core's tests, and clippy on my new tests.

## Tests
Branch `ux/mate-rows-reviewer-tests`, one commit on the head: `21b0a9cf7ac3482248e56f54913ae955d738c4b1`. It adds 11 tests. **Six fail at head**: the six named under findings 1 to 5. The other five pass.

