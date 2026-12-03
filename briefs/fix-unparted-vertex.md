# EMBEDCHART — fix pass: unparted-vertex (PR 8044)

You are the **fix-pass implementer** for PR evgunter/cad 8044, branch
`embedchart/unparted-vertex`, reviewed at head `69719f2497`. Both
reviewers returned **APPROVE-WITH-FIXES**, with no false certificate
found.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Reviewer probes, take what you need:
- `origin/embedchart/unparted-vertex-review-A` (`3e19b0c30b`):
  `review_a_random_corners_against_curved_circles_never_certify_a_crossing`,
  `review_a_random_corners_against_a_rim_circle_never_certify_a_crossing`;
- `origin/embedchart/unparted-vertex-review-B` (`67f9d26bec`):
  `review_b_probe_random_corners_on_curved_circles`, the pose probe.

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_` names or mutant switches.

## Fixes (all required)

1. **Merge `origin/main`** with a merge commit, never a rebase.
2. **A ground-truth row.** The PR's rows assert chosen fixtures; the
   reviewers' random-corner fuzz with a ground-truth crossing check is
   what went red on an unsound sphere (A's M7). Land one such row
   (fixed seed, a size CI can carry) over the curved carriers and the
   rim circle. Show M7 red on it.
3. **The value-on-the-circle check is the one guard of the sphere's
   construction** (both: M3 and an off-axis centre pass every verdict).
   Keep it, say at the row that it is the guard, and make the
   ground-truth row of fix 2 go red on an off-axis centre if it can be
   made to (bias corners toward the rim); if not, say why.
4. **The tangent-corner case asserts only `Split`.** Pin why: no sphere
   is offered (`sphere_height` gets a zero column) and the wall keeps
   its `Through` zero.
5. **A wrong test comment.** `injective.rs` ~:14029 says the outward
   corner "leaves the vertex on the wall's own side of every sphere";
   the assertion and the arithmetic say the opposite. Fix the comment.
6. **Docs:**
   - `Along::of` (~:1172-1173) still says `zero_of`'s side through a
     vertex is "a line edge on a chart line whose image is a line".
   - `planes_through` now returns a sphere: rename it, or reword its
     doc and `On`'s "(a plane does)"; sweep "`whole` means a plane"
     wording (`sign_on`'s `Through` comment).
7. **One home each:**
   - `sphere_height` (~:8974) is a second Gordan solver beside
     `parting_normal` (~:8738), with its own `1e-9` threshold. Share
     one, or name the constant and tie it to the `1e-7` least-cosine
     with a reason at the site.
   - The circle arm of `planes_through` rebuilds `Psi::Linear` from
     `conic(r)` as the conic-plane arm does, and the two arms are
     exclusive by order alone; `named_edge` is looked up twice. One
     reading.
   - `lean`'s `across` re-derives `Presented::leaving` (~:8878): use it.
   - The mid-circle row rebuilds the wall `Piece` that
     `at_vertex_1_alone_within` builds; give `about_vertex_1` the knob
     its two struct-update callers want.
   - Hoist `iso_is_circle` out of `zero_of`'s `find` closure.
8. **A circle with no frame** (`let Some((q, n)) = conic(r) else { return
   Vec::new(); }`, ~:8868) silently offers nothing, not even the heading
   plane. Offer what is still sound, or refuse typed; a row either way.
9. **The `f64`/`Interval` split** (B, MINOR):
   `rod_on_a_half_rod_at(13.7, 0.9, 0.3, (0.1, 0.9))` mirrored across
   `[0.3, 0.7, −0.2]`, normal `[−0.4, 1.3, 0.55]`, holds at `f64` and
   refuses on budget at `Interval`. Find where. If this PR causes it,
   fix it; if not, file a row (P2, `work/embedchart/`) with the pose and
   the site, and say which in the PR body.
10. **M8 is an equivalent mutant** (the stored axis is unit). Say so in
    the mutants table; keep `n·n` only if a non-unit axis can reach it,
    and say which.

## Done when

- Everything is pushed and CI is run.
- The PR body is updated in place: a "Review fixes" section, and the
  mutants table extended.
- `python3 scripts/work.py lint` passes.
- Your final message lists each fix with its commit and evidence. It
  does not name your model. Commits carry no Co-Authored-By trailer.

Do not merge.
