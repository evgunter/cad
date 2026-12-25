# Review: `geom-brep`'s integer constants say what happens when they are spent

Common brief: `briefs/reviewer-common.md`, except where your prompt says otherwise. The frozen head and the PR are in your prompt.

Row: `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, unit 6. Implementer's brief: `briefs/a-bound-on-a-loop-says-what-it-is-geom-brep.md`. Rules: DESIGN `[failure]`, "A cap decides whether there is an answer, never which"; the gate's own header and `help_text` (`scripts/gates/work-bound-says-what-it-is.sh`). The review of the first PR of this kind, `briefs/reports/review-pr-10935.md`, shows which mistakes were made there.

**In one line.** The gate covers `geom-brep` now, and its 210 integer constants each carry `// work-bound: CLASS — REASON`: 102 `unspendable`, 54 `construction`, 48 `cap`, 5 `unsettled`, 1 `floor`.

**Decided, and not to be opened again:** the subject is the constant and not the loop; the five classes and the tie rule (what can't be split is `construction`); no type is exempt; no bound is changed or moved onto `Cap` here.

## Claims to falsify

1. **No `cap` picks.** This is the costly mistake: a `cap` invites a factor onto a number that picks geometry, and 36 of the 48 are bare integers which somebody will move onto the counter by this word alone. Read **all 48**, each to its reader's end: what does the caller do with the refusal, the `None`, the wider enclosure? A caller that swallows it and takes another route, another seed, another reading or a coarser bound that is then *stored or told* makes it `construction`. The body's last table line (seven `cap`s whose reached state is "a wider enclosure of the same thing") first.
2. **`unspendable` is so.** All of those that rest on another bound ending the loop first: is the other bound really the smaller at every input that the caller admits? For those that always run in full, does the reason say that the result turns on the number, where it does?
3. **The one `floor`** (`SAMPLED_DEPTH`): that no more work changes anything, at every span that reaches it. `GAP_FINEST` was called a floor and was not.
4. **The reasons are true.** Read a third of the 54 `construction` markers and check what each says is taken.
5. **`unsettled`**: five on one row. Does the row say of `PAIRINGS` what the code does? Is there a sixth site that reaches the same arm of check 4?
6. **Nothing moved.** The code in the diff is one constant split at its own value and eight named loops. One is not only a name: `props/curved.rs` `off_surface_or` spells its step with `T::integer(8)` where it had `T::from_f64(8.0)`. Is that the same number at every scalar, `Sym` and a dual included, and does any gate or list count that spelling?
7. **What left the docs.** The bold phrase is gone from the crate. No doc says less than before, and none says now that a constant's type settles its class.
8. **The table against the older list**: spot-check six rows of it, `NODE_GRADE_LEVELS`, `SIDE_SIGN_HALVINGS` and `WITNESS_HALVINGS` among them.

The style lane is the other half. A marker is read by whoever changes the number: are the reasons plain, short, about the constant beside them, and free of words that only this program knows?

Rows are hardly wanted here. Where a class is wrong, the finding is the path from the constant to the thing that it picks, with each `file:line`.
