# Fix pass: PR 10935, each integer constant says what happens when it is spent

The review: `briefs/reports/review-pr-10935.md`, APPROVE-WITH-FIXES at `ae163ddca8f`; its commit `d5e86d136e25` on `scalar/review-bounds-gate` holds the mends of findings 3 and 4. Every finding is taken. It is all comments, sentences and shell, so it needs no build but `cargo fmt --check` and the doc gate's pass over the three crates; do it between the runs of PR 10899. Merge main in first (PR 10927 changed four gates).

1. **Ten of the twelve `unsettled` are `construction`** (finding 1, checked in the code). `question.rs` `asked` runs the same algebra as the drive, and what it does not prove is spelled the other way: `sweep/src/extrude.rs` `spelled` writes a coordinate as computed and not as zero, `profile/src/seg.rs` `axis_of` a quotient and not an axis. So spent there, another spelling is built, and by the tie rule that decides the class, whatever the drive's own ladder does with the same number. `ALIAS_DEPTH` and `ENCLOSE_DEPTH` stay `unsettled`: their rules are off in the question.
   - **Each reason is about its own constant**: what is frozen, or left unreduced, when *this* number is spent; then half a sentence that the symbolic question reads it.
   - The row's `Not settled` entry says what is left: whether more can lose a proof matters now for the two, and for what the drive reports. The `question.rs` and `inversion.rs` phrases that still stand in prose are named there too.
2. **A count that always runs in full takes no factor either** (finding 2): one sentence in the classes' text, and a reason that says what turns on the number at `SPEED_PIECE_SPLITS`, `STRETCH_PIECE_SPLITS`, `CHAIN_SAMPLES` and every other of its kind.
3. **The classes are written once** (style 3, finding 6): in `help_text`, with the tie rule and "no factor may reach it"; the header points there. Say of a `cap` what is true today: a factor may scale it, and only the offset fit takes one yet. The message for a bare loop prints the classes, or the gate's path. "A table, a version" are better examples of no loop than "a seed".
4. **Findings 3 and 4**: take the branch's commit. The words that `gate_row_faults` prints are of a citation and not of a pin, or each gate hands in its own.
5. **An `unsettled` marker names an open issue** (finding 5): neither a plan nor a program.
6. **Test code outside a `mod`** (finding 7) is not a site where the scanner can tell; what it cannot tell, and the rule by file name, are in the header.
7. **Finding 9**: read a `static` and a nested array as well, if it stays one expression; the other spellings go into the list of blind spots, and the sentence on macros is corrected.
8. **Reasons to correct**: finding 8's three; `MAJOR_CYCLES` (the iterate with the greatest floor); `report.rs` `TEXT_BUDGET` (cut off, with a line that says where); `deferred.rs` `LAST` is a `cap`; `MINOR_CYCLES` by what you find, a step and not a point.
9. **A marker and the doc above it are read together, at all 98** (style 2): `nearest.rs:56` says that nothing is answered, and the marker under it that the nearest run is. Correct whichever is wrong.
10. **The three `pub` constants** (`PROJECT_MAX_ITERS`, `INVERT_DEPTH`, `MOST_EDGES`) say in their docs that they are part of the construction, since rustdoc shows no `//`.
11. **A planted case holds the count of bare `cap` constants** that the green line prints.

Then the self-tests of both gates, `run-gates.sh`, and the new table of classes in the body, with the reason why ten moved.
