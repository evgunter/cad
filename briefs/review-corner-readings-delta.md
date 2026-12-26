# Corner readings: the read of the delta

You reviewed this unit twice. The rules of your first brief hold: your own clone and target directory, no push to the unit's branch, no trailer, no model named, and you do not look for another review of the unit.

**Read `oneround/corner-readings-main` at the FROZEN head `4f111f1a35151cbd7ec3e28deced8f02c052d570`** (main `e75c82f958` merged in; the last commit changes only `analysis/oneround/corner-readings/BODY.md`, so the code is `bcc8ae5d8b`). Your last read was of `83a679031f`. To see the unit apart from main, compare each head with its own merge base with main, in `crates/topo/src/injective.rs`, `crates/topo/src/injective/`, its tests, `crates/geom-core/README.md` and the rows under `work/embedchart/`.

**What changed**

1. What a reader may concede inside an enclosure is now held by types, in `crates/topo/src/injective/joint.rs`: `JointEnd` (an end's box measured in metres), `ThinLine` (a line at most 4ε across), `Cover` (what a side is read covered by) and `CornerAt` (what names a vertex). BODY.md lists all eleven places that name, cover, empty or run on, and what each holds.
2. `sides_are_the_faces` left a side open inside a line's enclosure of any width. It asks a `ThinLine` now.
3. `vacuous` asks a line's width too, and keeps a few roundings past a cell's side, disclosed with a body that needs them.
4. `turn_start` asks the near end against the strip too, and starts past the farthest of a seam's edges. The cover starts its whole turn by the same function.
5. Texts and names.

**What to answer**

1. Your last findings: for each, cured, cured in part, argued down or not addressed, and how you know.
2. **Can any place still name, cover, empty or run on from an enclosure wider than a joint?** Try to write one through the types, and check BODY.md's list against the code by a search of your own. `CornerAt::built_at` checks nothing: look at each of its six uses, and say whether the corner is the vertex at every value. `Cover::across_vertex` and `Cover::past_corner` say that they concede nothing: is that so?
3. Run again every random check of yours that found something in an earlier round, on this head and with the same draws, and put each one's source on your branch. Where you never had one, a check of your own choice that is aimed at a corner enclosed wider than a joint.
4. Is any right answer of main, or of `83a679031f`, lost by the narrower concessions?
5. The README's section on enclosures ("A boundary line against a cell's side", and the *Not yet* list after it) and BODY.md: is every sentence true of this head?

One thing may still change: the concession that `ThinLine` makes (two uses, items 2 and 3) is withdrawn if no body needs it. The implementer measures that now. So do not spend long on it, but if you find a case where it hides something, that settles it.

A short read, and not a third full review. The report is `review/corner-readings/delta.md` on your own review branch, pushed once when final: a VERDICT (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT), your last findings with what became of each, new findings (MAJOR, MINOR, NOTE, each with its confidence and whether you demonstrated it), what you ran and what you only read. Then send me the branch, the sha, the verdict, each MAJOR in one line and the counts, and delete your build directories.
