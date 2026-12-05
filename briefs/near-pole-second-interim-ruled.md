# The near-pole circle — second interim, ruled (10:36Z 2026-12-05)

Go on. The shape is right: an exact search, a counted work bound whose
exhaustion is a sound schedule, the plateau row, the budget and its variant
retired by name. Seven things, in the order they matter.

1. **The rod at gap 1e-6, δ 2e-2 drew and now folds. That does not ship.**
   Explain it first (which triangle, between which chords, why the uniform
   schedule did not make it: a long chord beside short ones?). Then try main's
   fold point without committing a merge: a scratch worktree, your head merged
   with `origin/main` (now `4dfc86c898e`; resolve `.config/nextest.toml` and
   the row file any way that builds, it is thrown away), and re-take every
   cell of "what refuses now". If the fold point cures it, say whether as a
   cure or a cover (does the mesh it gives pass volume and winding, and at
   what count), and the final waits for the real merge. If it does not, the
   schedule owes the cure, and a bound on how unlike two neighbouring chords
   may be is the first place I would look; tell me before building one.

2. **"The fallback IS today's uniform schedule, so most edges' points do not
   move."** Read `memories/output-stability-as-justification.md`: stability
   may choose between equal spellings and may never be why a second
   implementation is kept. So say which this is. If the uniform schedule is
   the zero-cut member of your family (one piece per sub-arc, minted by the
   same expression), there is no fallback: the search returned the uncut
   partition, and the doc says that and nothing about what does not move. If
   it is a separate path (the settled count, the crease multiple of m), it
   needs a reason of its own, and "the coarser of two schedules that both
   meet the premise" is one only if you show a case where the uncut family
   member is finer than today's uniform. Prefer one family. Either way: a
   tie goes one stated way, and a row sits on the switch (a pose where the
   least partition is one chord under the uniform count, and one where it is
   equal).

3. **The cells that got slower** (rod gap 1e-2 and −0.05, +0.1 to 0.2 s for a
   saving of 3 or 45 chords). The search should cost next to nothing where it
   cannot pay. A bound on the gain before the first ask (the span's sup
   against its mean, from the readings `speed_reader` already took) is the
   kind of thing; you know the code. Then the `spline_section_trims` rows
   against the fast-set bar, as you say.

4. **`MAX_PIECE_ASKS` = 2¹²** states what it rests on in its doc, with no
   measured number no test holds (the 1,615 goes in the PR body, or in a row).

5. **A public variant went** (`SphereTrimCause::ChordBudget`, `types.rs`).
   Sweep its readers outside `mesh`: the viewer, the Python binding and its
   stubs, the demos, any doc or tracker text that tells a user what
   `ChordBudget` means. List them in the report.

6. **The cells pinned as `FoldedTriangle`** (1e-7 ×3, tilted 1e-5 at δ 1e-1,
   the ringed tube, the rod at 1e-4): keep them pinned as what they are and
   list them; at the closing I decide whether this row stays open for them or
   a row of their own carries them. Re-take all of them on the scratch merge
   of item 1 and report both columns.

7. **The geom-brep red** (`curve_pair::pose::window::oracle::
   a_window_reading_the_dense_distance_contradicts_is_pinned_red`): run it on
   your base `24cb41990c5` alone, same ε and profile, and tell me which it is
   on. Do not fix it.

PR 8033's head and PR 7615's are still not up. PR 8301 merged (notes in
`briefs/PR-8301-merged.md`). The rest of your "next" list stands.
