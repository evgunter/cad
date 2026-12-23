# ux/space-names: saying one space must not say every other

Read `briefs/lane-common.md` first. Branch: `ux/space-names`, from up-to-date main. One row: `work/ux/naming-one-unnamed-space-walks-every-other.md` (P1; on main once PR 10194 has landed, and on `origin/ux/deleted-body` before that).

The follow-up to PR 10171, for a shape that its table did not hold: an assembly of many copies of a part.

## What I want

1. **Measure first, on current main**, in a release build with nothing else building: a still frame, the pointer moving, and the picture turning, at 100 and 400 copies of a part, with the spaces labelled and not. The review measured 120 and 38 ms at 100. Say what each is now.
2. The square in `spaces::name_of` goes. What numbers two spaces that read alike is a question about the whole document, so it is answered once for each state of it. Look for where that belongs among what is kept already, before you add a new home.
3. The rest at 100 labelled copies (38 ms) is found and named, and brought down if the cause is one like it.
4. The same for `nodes::name_of` and `called`, which number copies of one body in the same way. Sweep for the shape: something said of one thing by listing all of its kind.
5. A guard that is red if either comes back, without adding anything to the code for the guard's sake. A count of what is derived does not see a plain walk; one that does and is cheap is what I'd like, and if there is none, say so and leave it.

Beware: `ux/part-version` (PR 10107) changes how names are said (`spoken.rs`, `nodes.rs`, `select.rs`) and lands soon. Keep your diff out of its way, and merge it when it is on main. What a person reads must not change by a letter: take every space's and node's name before and after, over the documents in the tests, and compare.
