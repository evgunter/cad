# Fix list 2: PR 11325, two faces stay undecided

The second review is `briefs/reports/review-2-pr-11325.md` on this branch; read it in full. `rim_closes` holds. What
is done with its yes does not: two torus faces that close the torus claim it once under either bit, and a turned body
of that kind passes tier 3 on your head at all three ε. Main's rule refuses it. This PR may let through no turned body
that main refuses.

## The mend

**A rim that closes gives the count only where that count can tell the bits**: three faces or more, all with a side.
The members' bits agree by then (`torus_cover_by_count` has the mixed ones), and `n` faces that close the torus claim
it once right and `n − 1` times turned, so the count tells from three on. Two stay `Unresolved`, as on main. Say it in
`told` by that reason, and not by a bare 3. Check the reason yourself before you write it.

The keel is what the PR is for, and it has three. If a row that main's tracker names goes red by this, or a body that
main builds is refused, stop and tell me.

## Then

1. **Findings 1 and 2**: take the reviewer's `review_turned_coin.rs` rows (branch
   `scalar/review-2-a-torus-that-a-groove-only-touches`, 04d6df89f4) under names of what they check: the turned coin with
   a section between its faces, and the staggered one. Both must now carry the count's own finding. The coin does not
   build here any more, so the body is made as the reviewer made it, or the rows become unit rows in `torus_cover`
   and a row on the reader; choose the smaller that goes red under your old rule, and show that it does.
2. **Your coin row** now pins that the cut is refused with the count unresolved, as on main.
3. **Finding 3**: unit rows for `rim_closes` in `topo`, from `review_rim_rows`, without making it public. Each of the
   three mutants must go red: the "own way" arm, `runs_along_whole`, and an undecided pair as none shared.
4. **Finding 4**: pin `nearest`, or drop it if it cannot fail.
5. **Finding 5 and the docs**: the paragraph in `torus_region_cover` that ends "the count does not tell which" now says
   that two are undecided and why. `crates/geom-brep/README.md` gets a *Not yet* beside the rule that a region is claimed
   once: two faces that close the torus across a touching rim are refused, right or turned, with a link to a new row.
   File that row (P2, `scalar`): the sound coin that main refuses too, what the count cannot say, and that the material
   about the rim's paired edges might. The reviewer is still looking at that last part; I send you what they find.
6. **Style**: `rim_closes` finds the region's outer edges by a fourth spelling of the mate test. Use
   `SeamRegion::boundary` if it holds what you need. Each pair is asked once.
7. The two-faces-that-nothing-bounds arm is as on main and is not this PR's.

Merge main first. Then the PR body: what changes for two faces, the table of the generator corrected (sound coins are
refused again), and both reviews' findings.

## Run

The rows you add or edit at the three ε, `a_torus_is_claimed_once` and `a_closed_rider_lying_in_a_face` whole at the
default ε, the new rim rows, clippy on all targets of `geom-brep`, `topo` and `sweep`, `scripts/run-gates.sh`,
`work.py lint`. PR 11362's lane has the first claim on the build slot. Push, and report the head. I read the delta.
