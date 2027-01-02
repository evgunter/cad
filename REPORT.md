# Review of PR 12543, the viewer makes and changes a thread's size

Frozen head `b3e283399ce8`. Probes: `newverbs/review-viewer-sizes-khzurn-probes`
(`crates/viewer/src/app/drive/sizes_probes.rs`, and mutants chosen by the environment variable `MUT`).
Line numbers are the frozen head's.

**Verdict: APPROVE-WITH-FIXES.** The gesture does what it says: M6 to M8 is one step, what reads it
follows, and "written out" keeps every bit. Nothing here is a MAJOR. Four things are worth mending
before the merge: a field that says "refused" over a value that a drag has changed (m1), a pitch of
zero taken without a word (m2), a size stuck for good when its table is gone (m3), and a panic that
does have a sibling (m4).

## MINOR

**m1. A drag over a refused text changes the length and leaves the refusal standing.** DEMONSTRATED.
Write M6 out, type `5 deg` at the pitch, then drag that field. The pitch becomes 1.25 mm, and the field
still reads `5 deg` with "a thread's pitch is a length, and this one is an angle" under it. The person
has no way to see that the number moved. A plain variable's row does this right: the same drag there
takes the text away and shows the new number.
- Cause: the drag is the gesture of the unnamed variable behind the field, so its release settles
  `EntryField::Variable` of that variable (`session/op.rs:1899`, `drafts.rs:1661`), and the text stands
  under `EntryField::SizeLength` of the size.

**m2. A diameter or a pitch of zero, or below it, is taken, and nothing is said.** DEMONSTRATED. `0`,
`0 mm`, `-1` and `-1 mm` at the pitch all land. The row reads `pitch = -1 mm` and "of threads", and no
more, while everything that reads `screw.diameter` or `screw.pitch` now refuses. Even the good diameter
refuses. `1 mm / 0` lands too, and shows a `?`.
- `size_row` (`sizes.rs:174`) says why a size has no lengths only for a row of the table. For one
  written out it says the table's name alone, so the pane is silent in the case where a person typed
  the mistake.
- The kernel takes the edit by design, so saying it on the row would do. The body's "a text it refuses
  stays in it with the reason" leads a reader to expect that this is refused.

**m3. A size whose table is gone cannot be mended in the window.** DEMONSTRATED by the operations. Every
door refuses: another row, written out, and any text at a length, even of a size that is already written
out. Only a bare number over a bare number still works.
- The row says "of an unnamed variable: ... has no binding in the evaluation environment ... Recourse:
  point the reader at a live variable". No control here does that.
- New thread size… then brings a second coarse table, and the old size cannot move to it.
- The window has no button that deletes a table, so this comes from a script or a file. That makes it
  rare, and it does not make it clearer.

**m4. The panic in `begin_variable_gesture` has a sibling: a table of threads.** DEMONSTRATED.
`BeginVariableGesture` on `threads` panics at `session.rs:5705`, "a free, defined or index variable reads
at a dimension". The mended arm names `ThreadSize` alone. No control sends this today, so nobody meets
it in the window; a driver of the session does. Any other kind with no dimension goes the same way
(BY-INSPECTION).

**m5. A refused text outlives its field, out of sight, and comes back.** DEMONSTRATED. Type `5 deg` at a
pitch, then choose M8, or undo the writing out. The field is gone. The text is still held: it is among
the typed texts that **New…** warns will be lost, so a person is asked about a text that they cannot
see. Choose "written out" again and `5 deg` stands at the new size's pitch.
- `drafts.rs:1944` keeps it while the variable is any size, and not while it is one written out.

**m6. The keyboard is let go at each step.** DEMONSTRATED. New thread size… puts it in the name. After
the size is picked it is nowhere, so Enter does not create, and the pointer has to go to **Create size**.
After **Create size** and after **written out** it is nowhere again. New variable… goes on to the value,
which the README names as the way of that form.

## NOTE

- **The form does not say which table a picked row is of.** With two tables that both have an M6, the
  button reads "M6" for either, before and after. The list has a heading for each table, and the made
  row says "of inches".
- **New thread size… offers no link to a name that is taken.** New variable… offers "edit w".
- **Going back from written lengths to a row drops them without a word.** Undo brings them back. A
  formula such as `twin.diameter * 2` goes too.
- **A size cannot be moved to another table** in the window, with the table there or not.
- **Nothing in the window deletes a size**, as it deletes no variable. This is main's, and the form makes
  it easier to meet: a size with a wrong name is undone or renamed.
- **The wording at a length is the kernel's**: "splice in an expression whose dimension fits its place",
  for a person who typed `5 deg`. Also main's.
- **A drag over a formula says nothing in the window.** The body says that it is refused in the value
  door's words. That is so of the operation. After such a drag in the window the document is unchanged
  and no message is on the screen.
- `1e-12` typed at a pitch trips the driver's check on tags painted outside a hover, over the text
  "0.000000000001 mm". I did not look further.

## The claims

1. **Held, with m6.** From an empty document by the window: New thread size…, a name, M6, Create size,
   M8, written out, the table opened. The words lead well ("name the size", "pick a size first"). The
   list is in the table's order, M1.6 to M24, with "written out" last, and all of it fits at a height of
   1000 points.
2. **Held.** One step. `screw.diameter`, `screw.pitch`, a named `hole = screw.diameter + screw.pitch / 2`,
   a formula over `hole`, and another size written by `screw.diameter` all follow. A second size of the
   same row stays at 6 mm, and a number stays. Undo restores all. A part and an assembly that holds it I
   did not run through the window; main's `a_part_carries_its_sizes_and_their_table` and
   `a_pinned_part_reads_its_own_table` are about them, and I did not run those either.
3. **Held for the lengths, broken for a table that is gone (m3).** An inch row 1/2-13 written out keeps
   its pitch to the bit, in inches. A renamed table is followed. A table redefined without M6 says so,
   names M8 as the nearest, and withholds "written out" with a reason. A size that reads another size
   works, and one that reads itself is refused and its text stays. A table from another document: not
   built yet, so not reached.
4. **Broken**: m1, m4. Held for the rest: 27 texts typed at a pitch, each either taken or left standing
   with a reason (two empty ones change nothing). During a drag, a size's operations, a declaration and undo are refused. A new size over
   a taken name records nothing.
5. **Held.** One table is used where there is one. With several, the list shows them all under their
   names and picks none. A size named `threads` gets its table as `threads2`. Taken, empty and misspelt
   names are refused before the click, in words.
6. **Held for the operations**: every roster in the diff has both, and a written size was saved and read
   back bit for bit. In the README, the files table (`README.md:563`) lacks `src/sizes.rs` beside
   `src/props.rs`, from which the code came. The rest of what it says is true.
7. **Broken in part.** 22 mutants, 16 alive in the rows that I ran. Caught: a named variable overwritten, the unit lost, a
   second coarse table, the text kept for no size, the form left open, the refused text dropped. Alive:
   - a name for the new table that is taken, or that is the size's own;
   - the size made of the first table and not of the picked one;
   - a choice of the row that it has, or written out twice, recorded as a step;
   - a number over a number made a new variable, which the body says does not happen;
   - a literal `0` refused, and the check on a number's text removed;
   - "written out" offered where the table lacks the row; a pick kept after its table is gone;
   - the reason under a refused text not shown; Escape not taking the text away; Enter not creating;
   - the tables not last, the rows in reverse, and the typed name not counted as typed.

   The one about a number matters most, since the test's "the number is written where the last one was" counts variables, and a new one replaces the
   old with the count the same.
8. **Mostly.** `sizes::declared` gives the table and the size as declarations by name, which a
   `Thread…` can put in its own step, and `tables_offered` is ready. Two things are missing. The choice
   itself is written inside `add_size_ui` (`properties.rs:562`), so a second form has to copy it. And
   nothing lists the sizes that the document already has, which is what that tool offers first.

## Deviations

- Disclosed: no cut of a thread from a rim; a table's rows are shown and not edited.
- SILENT: no way to put a size on another table; a length that is not positive lands unsaid.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. Q6 is under Deviations. The first three matter most.

- **The sentence that a test reads is not the one on the screen** (`sizes.rs:190`, `:203`, and
  `tests/named_source.rs:1421`, `the_pane_says_what_a_threads_size_is`). For a size the pane now draws
  `after` and the fields, and `ThreadsRow::said` is read only for a table. So the test named for what
  the pane says holds text that no one sees, built beside the text that they do. (Q3, sure)
- **Two identities for one field** (`drafts.rs:1661`): the field is the size's, and its number is another
  variable's. Each door has to know both, and m1 is the door that knew one. The same split decides
  between a gesture on the number and one on the size in `size_length_ui`. (Q1, sure)
- **The choice of a table's row is written twice** (`properties.rs:438`, `:562`), with one list over the
  held table and one over all. The next tool would be the third. (Q1, likely)
- **`row_of` finds the row by evaluating the pitch, throws the number away, and looks the row up again**
  behind an `unreachable!` (`sizes.rs:254`). The sentence in that macro is the only thing that ties the
  two lookups. (Q2, sure)
- **`with_length` returns a row unchanged when it is handed one** (`sizes.rs:323`). Its callers never do,
  and if one did, a typed length would be lost in silence, in a code base that fails loud. (Q7, likely)
- **`(VarId, Option<ThreadLength>)` as the key of a refused text** (`drafts.rs:130`) means "a variable, or
  a length of a size" by a `None`. `EntryField` says the same with two names. (Q1, likely)
- **The two doors are drawn in two places** (`properties.rs:379`): on one line while both are shut, and
  each by its own form once either is open. So opening one moves the other. (Q7, unsure)
- **`thread_size_edit` looks up twice what it may refuse**: `size_text_refusal` runs it again each frame
  while a text stands, and applies the edit to the whole document. A plain variable's row does the same,
  so this is the house's way. (Q7, unsure)

## What I ran

Release build of the viewer's library tests, with the app feature.
- **Viewer rows:** `app::drive::sizes`, and every library test whose path has `drafts::`, `pane::`,
  `sizes::` or `session::refuse`: 357 of 357 pass, the 6 of `app::drive::sizes` among them.
- **Mutants:** 22, each over those 357.
- **Probes:** 13, over the walk, 27 texts, inches, deleted, renamed and redefined tables, two tables,
  names, every door that takes a variable, drags, saving, and what follows a size.

**Not run:** the whole viewer suite, by instruction; `crates/viewer/tests` (so `gesture_table` and
`named_source` were read only); editor-core's tests; the gates, clippy and Python. The hosted jobs on
this head were all skipped but the change filter, so the author's own table is the only suite result,
and it is from before the last merge of main. No pictures: no GPU adapter here.
