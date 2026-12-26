# Review of PR 11540 (`doctail/slot-role`)

**Verdict: the slot door is sound. One MAJOR is left in `flatten`, and it predates the PR.** That bug is in the function this PR rewrote, and the PR body says "All three are fixed".

I probed 3c808e2d7db. The branch is now at 4c512b0c3ac, and the diff between the two is two files under `work/` only, as the author said. "How it was checked" in the body is filled in. The PR has no comments.

I had to add `pub` to two private helpers and env-switched faults for the probes. The clone is restored and the target directory deleted. Probe scripts and logs are in `/root/.local/share/cad-work/review-slot-role/review/`.

## Findings

**MAJOR 1. `flatten` drops a member's index in a union or a `⊔`, and says nothing.** `/home/user/cad/crates/editor-core/src/refactor.rs:6448` (`seat_write`; the drop is at 6477, `BodyRead::plain(read)`).
- Input:
  - `xs`: three slabs over `k`.
  - `p1 = {k: place(xs[k]) into a new space}` and `p2 = {k: place(p1[k]) into the world}`, both yielded, all bundles the identity.
  - The reader is `union[p2[1], other]` or `assemble[p2[1]]`.
- `flatten(p2)` succeeds. The union now reads `[…p1, other]` and the `⊔` reads `[…p1]`: all three members instead of member 1. Nothing is refused or reported.
- The built `⊔` changes with it: its dump grows from 23221 to 63467 characters.
- Cause: `seat_write` tests whether the new read is a family and never whether the entry reads one member by index. It then rewrites the entry as a splice.
- The same input under a subtract's `from` or tools, a mirror, a split and a placement keeps index 1 correctly. So does a splice with its `less`.
- The faulty branch is unchanged from the base by reading; I did not run the base. The PR body's sibling sweep covered this function for the role only.

**MINOR 2. Python `set_param` does not take "whatever the node's constructor takes there" at a placement's source.** Text at `crates/pncad-py/pncad.pyi:4425` and `crates/pncad-py/src/py/doc.rs:5267`.
- `Node.place(other, …)` accepts a body. `DocEdit.set_param(place, "source", other)` and `(…, "source", fam[1])` are refused with `placement_reads_no_source`.
- The refusal's recourse is "write one in place at the source slot", which Python has no way to write.
- What works is declaring `VarDecl.source(b)` under a name and writing that variable.
- `selection` (fillet) and `open` (shell) raise `TypeError` for the name list their constructors take. I expect the same of `walls`, unprobed.
- The pydoor row asks only about pose slots, and those are met.

**MINOR 3. The stub names a slot word that the door rejects.** `pncad.pyi:4424` and `:4430` offer `cut` to `set_param`. `set_param(sub, "cut", b)` raises `ValueError: not a slot: "cut"`. This is older than the PR, in the paragraph that it edits.

**MINOR 4. Three behaviours of the new code have no test that can go red** (planted faults, below).
- **The index carried through split, inline and flatten.** Dropping it in `repointed` leaves everything I ran green.
- **The index's value.**
  - `seated` in the new test file compares only `at.len()` (line 84). With every written index replaced by 0, both delete tests stay green and `the_slot_door_writes_a_read_whole` does too.
  - Only `a_member_written_reads_the_edits_fresh_table` failed.
- **An unread fresh entry.**
  - The assertion at `a_slot_is_written_as_an_insert_writes_it.rs:425` ("an entry nothing reads") writes the split's own output onto its own target. That is a cycle, so it is refused whatever the table holds.
  - Removing the `finish` check left it green. The behaviour itself is right (see "The author's list").

**NOTE 5. `SeatRead { part: Member(vec![]) }` applies as a whole read but does not read back.** It serializes as `{"read":…,"at":[]}`, which its own deserializer refuses ("invalid length 0"). `BodyRead` with no index writes the bare form. `SeatRead`'s fields are public, so a caller can build this. The `From` conversions never do.

**NOTE 6. Two delete refusals come from the door instead of the plan.** Take `zs`, a family of fillets each on `xs[1]`, and delete `zs`.
- `union[…zs, …]` and `subtract(…zs)` refuse as `IndexedRead/SplicedMember`.
- A placement of `zs[1]` refuses as `SlotVarKind: Body where Bodies`.
- The gesture is refused whole each time, but neither message says that the delete would make a member of a member. The same cases elsewhere give `MemberAtSeat` or `MemberOfAMember`. I believe this is older than the PR.

**NOTE 7. A splice's left-out keys survive a "whole" write.** Writing `ys` at the entry `…xs less xs[0]` gives `…ys less ys[0]`. The `SetParam` doc says that the read held is replaced whole, and does not mention `less`.

**NOTE 8. Possible second index drop, from reading only.** `own_source` (`crates/viewer/src/session/product.rs:1732`, 1746) builds the new source from `through_sources(shared).read` and drops its `at`. For a source `m = xs[1]` shared by two placements it would write `xs` whole. I expect the group press to be refused by kind. Older than the PR.

**NOTE 9. A re-pick tool opens empty on a plane read through `yz` or `zx`**, at all four plane seats. Such a read can now be written by the API and Python. No pick writes it, so this fits the tool's stated rule.

## Claims

1. **SetParam equals insert: held.**
   - I ran about 57,000 random writes over the corpus (35 documents) and one rich document of families, roles, splices, measures and placements. Each was compared with an insert of a twin node.
   - Every write that both doors accept stored the same read, except at mate sides, where my comparison could not find the twin's re-numbered constraint. The mate probe below covers those.
   - The remaining differences have four causes:
     - Cycles, which only a live node can close.
     - A binder-scope refusal (`Yields`), once.
     - An anonymous variable that the node already reads, which a twin may not share.
     - The order of two faults (`MateRefused` or `SpaceMismatch`).
   - An index at a seat that takes none is `UnknownSlot`; the insert cannot spell it.
2. **Changed meaning: held.** `ys` over `xs[1]` is refused where one body is wanted. By reading, I found no caller that relies on the old meaning in the crates, demos or Python, and no ratified text against it.
3. **No stale state: held.**
   - After every accepted write, the saved and reloaded document equals the live one in reader counts, binders, spaces and outputs, with no unread anonymous variable left.
   - After 51 writes that changed a role alone or an index alone, evaluation over the prior matched a fresh one.
4. **Undo, redo and serialization: held.**
   - Undo and redo were run in the viewer for bodies, planes and pulls. Every accepted edit in claim 1 was serialized and replayed to the same document.
   - A whole read is written as the bare operand, as before. That is by reading and the PR's own test; I did not diff against base bytes.
5. **Delete gesture: held, with NOTE 6.**
   - I ran chains of two deletes in both orders, one reader reading the deleted node under two roles, list seats, selections, a placement's source, a member of a deleted family, and a member of a member. Hand-overs matched, and refusals deleted nothing.
   - A cut's `from` stays stranded, as you said is known (PR 11560).
6. **`refactor.rs` carries both at every seat: falsified for the index (MAJOR 1).**
   - The role is carried: the PR's test holds and goes red with the role dropped.
   - A split of a family of copies was refused by the cut rules, so I did not see an index carried through split or inline.
7. **Viewer: held.**
   - 320 combinations of seat, first plane, second plane and pull sense: 200 re-picks wrote what a first pick writes, and 120 were refused by both with the document and history unchanged.
   - The dry run agreed with the commit for each datum and variable. A face of the node itself is held and refused only at commit, as its comment says.
   - I did not probe family-member re-picks beyond the PR's own tests.
8. **Python: falsified as worded (MINOR 2); the pydoor row is met.** `PoseDef`, `RoleRead`, a datum node through a role, and `xs[i]` all write. Kind refusals are typed.
9. **Tests go red: held for the role, partly for the index (MINOR 4).**

| Planted fault | Result |
|---|---|
| `set_operand` drops the role / the index | 3 red / 3 red |
| Slot door keeps the old role | 1 red |
| `Seat::over` drops the role / the held index / the new member | 1 red each |
| `repointed` drops the role | 1 red |
| `repointed` drops the index | **none** |
| Written index values become 0 | 1 red (the fresh-table test) |
| Unread fresh entries accepted | **none** |
| `repick_write` drops the role / the index | 3 red / 2 red |
| Python suite with the door dropping the role / the index | 1 red / 1 red |

For editor-core I ran the new test file and nine related files (178 tests), not the whole suite. "None" therefore means none of those.

**The author's list**
- **Mate Side, Along and About seats take a role: held.** 60 writes matched the whole-bundle door in outcome and error, except an index, which is `UnknownSlot` at the slot door.
- **A seat whose index reads a deleted variable can be re-pointed: held.** It works at a body seat and a list seat, saves and reloads. The allowance is node-wide: the deleted index can also be written at another seat of the same node.
- **The guard in `hand`: held** for `Members`, `Cuts`, a measure and a clearance (`MemberAtSeat`). Spelled splices go past it to NOTE 6.
- **The `fresh` table: held.** Read entries work, named ones included. Unread and missing entries give the insert's errors.
- **`MemberAtSeat` no longer refuses at a body seat: confirmed.** The mirror is left on `xs[1]` and builds.

**Not run:** the existing suites, other ε values, the app driven by clicks, wasm, `benches` and `tools`, and any probe on the base commit.

## Style

Exercised: Q1, Q3, Q4, Q5, Q7. **S1, S2 and S5 matter most.**

- **S1 (Q1, sure).** `editor-core/src/operand.rs:1445` `SeatRead` beside `BodyRead` and `RoleRead`. It holds exactly what those two hold, so one read now has three spellings, plus `Operand`. The document needs the typed pair, but the authored side now has both forms.
- **S2 (Q1, sure).** `operand.rs:1508–1590`: the third hand-written serializer and "told apart by the first key" visitor, near-copies of `BodyRead`'s and `RoleRead`'s. They have already drifted on the empty index list (NOTE 5).
- **S3 (Q1, sure).** `editor-core/src/edit.rs:1501` `mint_side` repeats the role-to-expected-kind choice and `role_kind` check that `lower_seat` (1426) was made to hold once. `set_operand` and `lower_reads` each compute `expected` from the role as well.
- **S4 (Q1, likely).** `viewer/src/placement.rs:3643` has its own private `enum SeatRead`, and 2153 a `SeatReads`, with other meanings. The new public `SeatRead` makes the name ambiguous in that crate.
- **S5 (Q7, sure).** `refactor.rs:6448` `seat_write` returns early to `repointed` in five places, and its last branch rebuilds the entry by hand without the held read. That is how the index escapes (MAJOR 1). `continuation.rs` has the entry-level equivalent, `written.reading(read)`.
- **S6 (Q7, likely).** `edit.rs:8729` `set_operand` fills `body.at` with placeholder `VarId::new(0, 0)`s so that `seat_kind` answers, then overwrites them. The node is invalid in between, by convention only.
- **S7 (Q7, likely).** `continuation.rs` `Seat { read, at: Option<Vec<Formula>> }` is a `SeatRead` with a "keep" state. It meets the real one in `Seat::over`, and the list branch of `fate` resolves the same `at` by hand.
- **S8 (Q2/Q4, sure).** `edit.rs:8756`, "An index the seat holds already may read a deleted variable": what is allowed is any deleted variable that the node reads. `deleted_reads` says so correctly.
- **S9 (Q4, likely).** `viewer/src/session/refuse.rs:2101`, "a seat that reads a whole body, which no edit can write": the seats left read a body or a family whole, as the kernel's docs now say.
- **S10 (Q5, likely).** `operand.rs`: `SeatRead`'s doc says that it is "every read an insert writes at a seat". A list seat's splice and its `less` are not in it (NOTE 7).
- **S11 (Q3, sure).** The test name `a_split_and_its_inline_carry_a_role` leaves out the flatten that it also tests. No sibling test covers the index.
- **S12 (Q1, unsure).** An index is written by three doors now: `SetParam` with a member, `SetStructuralParam` at `SlotId::Index`, and `SetMembers`. The viewer stopped using the second here. I could not tell whether it keeps a purpose beyond the panel's number field.