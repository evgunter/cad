# designer-7 report: a read that an edit elsewhere leaves with nothing to read

## Recommendation (likely)

**One state, the stranded read, for every kind of reader, and one rule for the four places that meet it.**

- **Definition.** A read is *stranded* when no values of the document make it resolve. Its variable is gone, or what it reads no longer has the member, piece, rank or written form that the read names. This is `[recipe.doors]`' own criterion ("no values of the document make valid"), and DM7's for names ("at generic values").
- **The edit that writes a read** is refused if the read is stranded as written. It wrote the fault.
- **An edit that strands a read it did not write** lands, and reports each such read, typed, on `Applied.maintenance`. This holds for delete, redefine, re-list and refactor alike.
- **Save and load** admit a stranded read. Of a read they ask only what no edit can change: its ids were minted, the graph is acyclic, and the kind stored on the variable is one the seat admits.
- **Evaluation** refuses at the reader, typed, with the same reason the edit reported. It poisons only what descends from it.

The reason, in one sentence: the stranded state already exists and is ratified for a deleted variable (VR7), a deleted node's reader (DM6) and a name (DM7). The five cases are the readers where the load check was never taught it, so the fix is to finish that rule, not to add a second treatment beside it.

This needs Ev: it extends DM7 and sharpens `[recipe.doors]`. The question for Ev, in a sentence: *when an edit leaves another's read with nothing to read, does the edit land and the read stand stranded (reported by the edit, saved, refused at evaluation) for every kind of read, as it already does for a deleted variable and a stranded name?*

## Premise check

1. **"The edit door and the load door disagree" is a symptom.** The cause is structural (sure). Both doors share their read predicates (`selection_body_fault`, `pick_fault`, `Node::input_fault`, `member_rank_fault`, `written_count`, `index_seat_fault`). The edit door asks them of the read being written, at that moment. The load asks them of every read at rest. Any predicate that a later edit elsewhere can falsify is therefore one the load refuses and no door guards. "Same predicate at both doors" does not give "same documents".
2. **The rows' two-way choice ("door refuses, or check admits") hides that the choice is already made for most of the class.** `persist/check.rs` says a dozen times that a read of a variable "minted and since deleted is legal… stranded, refused at evaluation". That covers the slot, payload, operand, definition, source, selection-body, appearance and product walks. Cases 3 and 4(delete) are walks that missed it: `index_seat_fault`'s `AfterNoIndex` treats a deleted predecessor as a wrong one, the pick walk does the same, and the selection and seat-role paths likewise. Those are defects against the standing rule, not a fork.
3. **The real fork is narrower.** Does a read whose referent is *live but reshaped* (cases 1, 2, 4(piece taken out), 5) join the same state, or is the reshaping edit refused? Two fixes built so far took the second road locally: `check_left_out` (PR 10573), and `check_source_readers`, which runs the whole `validate_document` inside an edit door. I found no ruling behind either, and did not search PR 10573 or the source door's PR for one.
4. **What the code lacks is a concept: resolving a read.** There is no single function from "a read as written" to "what it reads, or why it reads nothing". Each door, walk and evaluation path re-derives a piece of it. That is why each review round finds another reader. `check_source_readers`' own comment says "a list of them here would miss the next kind as each review round found".

## The design as a final state

- **One resolution** (`[one-way.readings]`). A single function takes a read as written (variable, index list, pick path, left-out key, side index) and answers `Resolves(referent)` or `Stranded(why)`. The reasons are roughly `Gone`, `Rank { found, rank }`, `NotWritten { k }`, `NoSuchPiece { step }` and `NoSuchKey`. Every static consumer goes through it and must handle the stranded arm: the mate member walk, split/inline/flatten, the viewer, Python. The compiler then finds the next consumer. Today `mate::member::head_of` returns `None` and split skips the crossing silently (AQ8 SKIP, per the rank row). That would become a typed refusal of the refactor.
- **Written and resolved are two types.** This is Ev's condition on PR 10075: "if there's a whole separate type for unfinished profile then that isn't an issue". Here the document stores reads, and only resolution makes a referent from one.
- **The report is derived.** An edit's stranded reads are `stranded(new) − stranded(old)`, from one total function over the document. No edit arm lists them by hand, so a new edit or a new reader kind is covered without anyone remembering it. The existing `Maintenance::StrandedRead` already says "DM7 generalised from names to reads".
- **The same function serves the lint** (a stranded read nothing evaluates, such as an unread named pick) and the viewer's pre-flight. A gesture can try the edit on a scratch copy and say "this strands 3 readers" before it is pressed, or offer the repair. That is PR 6353's split: the kernel edit never infers, the gesture offers.
- **The load door** keeps only invariants of `apply`: minted ids, mint-log order, stored kinds, name uniqueness, cycles, stored-form shapes. `SelectionShape(IndexRank)`, `SideIndex`, `PickPath`, `IndexSeat::AfterNoIndex` on a deleted predecessor, `InputList(IndexRank / LeftOutRank)` and `SourceReadRank` stop being load refusals and become stranded reasons.
- **Retired:** `check_left_out`, and `check_source_readers`' reader re-check with its `validate_document` call.
- **A standing property test pins it for future readers.** After every landed edit of a random sequence over every `DocEdit` variant (census-welded), `save` succeeds and `load(save(d)) == d`. This is the `review_10254_unread.rs` row made permanent.

**Worked example (case 1).** `{k in 0..4: xs = …}`, `f = fillet(xs[2], e)`. The edit redefines `k` as within `j`.
- *Today:* it lands. Evaluation refuses `f` (as `MemberOutOfRange`, per the row). Save refuses `SelectionShape(IndexRank { found: 1, rank: 2 })`, so the work cannot be saved.
- *Under the recommendation:* it lands. `Applied.maintenance` holds `StrandedRead { f, xs[2], Rank { found: 1, rank: 2 } }`. `f` is red with that same sentence. The document saves and reopens identical. The repair is one `SetParam` writing `xs[0, 2]`, or undo.
- *Under "refuse":* the edit is refused, naming `f`. `xs[0, 2]` cannot be written first, because the write door refuses the rank. So each reader must be deleted, or parked on some other body, before the index can be nested.

## Why it is right

- **`[recipe.doors]`** (Ev, PR 7075, "yes this is good"): "no edit is refused for a fault it did not write"; "what a person writes in several edits is not judged between them". Restructuring an index and then fixing its readers is several edits. PR 7075 accepted the cost: the edit lands, the node goes red, the fix is the next edit or undo.
- **`[one-way]`, `[simple]`**: one stale-read state, one report, one refusal vocabulary. "Refuse" cannot remove the stranded state, since deletion needs it. It only adds a second treatment, with no principle saying which staleness gets which.
- **`[loud-failure]`**: the author is told at the edit (the report) and at the evaluation every client runs after it. Today's lateness is the save refusing, which goes away.
- **`crates/editor-core/README.md`** already has the sentence for mates: "What is wrong with a mate on its own is refused where it is authored… What… comes to be wrong later, is met at evaluation." `[repetition]` Containment has it for binders: "refused when written, and on load is unresolved and typed".
- **Ev's rulings point one way.** PR 6353: a delete re-points nothing, and the gesture offers. PR 7075 and PR 10075: the document holds what is not yet coherent. PR 4691: the diagnosis of a failed reference names the edit that broke it, which a typed stranded reason serves.
- **PR 6555 is not against it.** "Form 1 shouldn't type check" is about a spelling, which Rust types can exclude. A read's fit to its referent is relational and changes with edits elsewhere. The types can only force every use through resolution, and this design does that.

## The alternatives and why each lost

- **B. Refuse the stranding edit** (the general form: `apply` ends by running the load check and refuses, naming the reader).
  - For: doors agree by construction, and no document holds a red node from structure alone.
  - Lost: that guarantee is false anyway, because deleted reads strand. It leaves two treatments of one state. It forces the detour in the worked example. It contradicts the two `[recipe.doors]` sentences above. And if extended to deletion for uniformity, it reverses VR7, DM6 and D10's "never re-pointed".
  - Defensible if Ev values "a document at rest has no statically broken live read" over edit freedom. It is easy to reverse into: the checks are post-conditions.
- **C. B plus an atomic compound edit**, so the restructure and its re-points land together. Lost: a new mechanism bought only to route around B's refusal, and still two treatments.
- **D. Type stability for rank only**: an index's seat is fixed at mint, as `DefineVar` keeps a kind, and restructuring means building a new family, re-pointing and deleting the old. Coherent, in DM6's spirit, and it removes case 1 entirely. Lost: it does nothing for cases 2–5, so the recommendation is needed anyway, and it makes nesting an index a rebuild of the whole binder body. This is the one alternative I would call close. It could be added to the recommendation later without undoing it.
- **E. Cascade or auto-repair the readers.** Lost: DM6.
- **F. Leave as is, widening checks case by case.** Not coherent: the next reader kind repeats it.

## Load-bearing claims

- The stranded state is already the ratified answer for gone variables, and cases 3 and 4(delete) are walks that missed it. **sure** (VR7 text; check.rs `Walk` docs; `first_operand_read_fault`, `source_read_fault`, `selection_fault` early returns versus `index_seat_fault` and the pick walk).
- A stored `VarKind` cannot change under a reader, so the load may keep refusing a live read at a kind its seat does not admit. **likely** (`CarryForwardDoor::Definition`: "keeping the identity, the name and the kind"; I did not audit every door). The property test would settle it.
- **A stranded read must never come to resolve to something else.** **likely, and it constrains future work.** `check_left_out`'s comment says "what was member 0 is not row 0". Today a rank-stale `xs[2]` is decidable only because row reads do not exist (`work/refs/an-indexed-read-of-rank-two-has-no-family.md`). `[repetition]` says "`xs[i]` is row `i`", so when rows land, a positional stale index would silently become a row read, which is a re-point. That row should be designed with this constraint, for example a member read that says which index each count keys, as names already do (`Member { (k, 2), … }`). A note on that row is enough today.
- Under "refuse", no direct order of single edits nests an index that has member readers. **likely** (by reading: the write door refuses rank at write; not run).

## Ratified text I would change

- **`docs/DESIGN.md` `[recipe.doors]`**: add the stranded sentence. Restate "the edit door and the load door admit the same documents" as the principle it serves: every document the edit doors leave saves, and loads to itself, and the load refuses only what no edits leave. This builds on PR 7075; it does not change it.
- **`crates/editor-core/REFERENCES.md`**:
  - §0 and DM7: "a stranded name is reported by the edit that strands it" becomes every read and name, with the definition above.
  - DM3's "One defined by an expression refuses (`SideIndex`)" becomes: refuses where the side is written, and a side whose index comes to be an expression is stranded.
- **Vocabulary, proposed as a clarification of its own.** Ratified text uses "unresolved" (VR7, D10, DM3) and "stranded" (DM7, check.rs) for overlapping things. D10's "unresolved" also covers an index out of range, which depends on values. I would fix *stranded* for the document-level state (no values resolve it) and *unresolved at a binding* for evaluation's.
- **Provenance:** `[recipe.doors]` is Ev's on PR 7075. I did not trace DM7, VR7 or DM3's side-index sentence to Ev's words.

## What the orchestrator needs beyond the design

- **Unchecked:** nothing was run, and no probe worktree was made. Evaluation's `MemberOutOfRange` for the rank-stale read comes from the row, not from me. If true it is the wrong sentence for a rank fault, and the one-resolution design fixes it.
- **Off the question:**
  - `inline` and `flatten` not carrying a named pick's name (case 4.3) is a defect under any answer. It is already in `a-pick-whose-copy-goes-leaves-a-document-no-save-takes.md` and should be split out so it does not wait on Ev.
  - The split's silent skip of a crossing whose side has no head (the rank row) is a silent absorb under today's code. It becomes a typed refusal under the recommendation, and deserves a row if this is not built soon.
- **Assumed:** each viewer gesture and Python call applies edits one at a time, with no transactional relaxation (the `continuation::splice` "one action" is a sequence of applies). If a compound edit exists, alternative C costs less than I said, but still loses.
- **Paths read:** `/home/user/cad/.claude/worktrees/refs-designers/crates/editor-core/src/persist/check.rs`, `/home/user/cad/.claude/worktrees/refs-designers/crates/editor-core/src/edit.rs`, `/home/user/cad/.claude/worktrees/refs-designers/crates/editor-core/REFERENCES.md`, `/home/user/cad/.claude/worktrees/refs-designers/crates/editor-core/VARIABLES.md`, `/home/user/cad/.claude/worktrees/refs-designers/crates/editor-core/README.md`, `/home/user/cad/.claude/worktrees/refs-designers/docs/DESIGN.md`, `/home/user/cad/.claude/worktrees/refs-designers/crates/viewer/src/session.rs`; PRs 4691, 6353, 6555, 7075 (Ev's comments), and fork-log rows 9035 and 10075 for Ev's words there.