# PR 10104: the last re-read, section 1's change alone

- **FROZEN HEAD** `7eabfa5dc3e0b84990817588950fe9cb5917301a`, branch `scalar/a-run-that-folds-back-is-known-by-its-edges`. You read `ea9289ea5b8` last. What I ruled on your findings is `briefs/fix-3-a-run-that-folds-back-is-known-by-its-edges.md`.
- **What to read:** the branch's own commits since then: `git log --first-parent --no-merges ea9289ea5b8..7eabfa5dc3e`. Merges of main are not yours.
- The author's long test runs go on beside you, and the PR body is not final. Its text is mine to read.

Your MAJOR 1 (two collinear edges closed by one chord, which main builds and the head refused) was taken, in another form than you proposed. Where the area reads Zero, and only there, the run's width is asked: every corner left within ε of the chord means that the run bounds nothing, and the record orders it (`corners_on_chord` in `crates/topo/src/boolean/join.rs`).

## Claims to falsify

1. **What main builds, the head builds**, with the same answer: seeds 5564 and 5333, your public row, and your families again at the default ε with fresh seeds.
2. **No run that bounds something is read as folded.** Two lobes that cancel, a curved edge left over, a corner off the chord past one of its ends.
3. **A run on a cylinder's wall** has no chord yet, and the segment between its ends stands for it. Is that ever wrong?
4. **The order of the corners.** They are read in the run's order, up to the first that is not on the chord. So a corner in band ends the reading even where a later one is definitely off, and the run is refused as undecided and not as before. Is there a scene that main builds, or that built at `ea9289ea5b8`, and that this refuses? Does the answer hang on which end the run is read from?
5. **The question is asked only after Zero**, so no run that wound before asks one decision more.
6. **The new rows redden** under your wider rule (every Zero goes to the record), and with the width question taken out.

Report by the common brief's form, short: the verdict, what is new, and claims 1 to 6. Push rows to `scalar/review-folded-run` as before. Post nothing on GitHub. Aim for about 45 minutes.
