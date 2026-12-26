# Second review: PR 11325, whose rule is new

Tier: **single, full**. The first review (`briefs/reports/review-pr-11325.md`; read it, there is no blinding between
the two) found a turned body that passed. The rule was replaced, and main with PR 11343 has been merged in, so
neither has been read. The PR loosens a refusal that stands between a body and a wrong volume.

- Branch `scalar/a-torus-face-whose-loop-passes-a-wrap-edge-twice-has-a-cover`, frozen head
  `c094458ded0`, base main `1810063dd01`.
- The rule: `rim_closes` in `crates/topo/src/props.rs`, asked by `torus_region_cover`
  (`crates/geom-brep/src/props/quad/rotational/torus_cover.rs`) where the areas leave the region's side open.
- **`sweep`'s rows have not run on this head**: neither the PR's, nor PR 11343's `a_torus_is_claimed_once` and
  `a_tube_over_a_box_leaves_no_reading_undecided`. The lane's machine is crowded and yours is not, so
  **run them first**, slow ones as well, at the three ε, and send me the result by message at once.

## Claims to falsify

1. **No turned body passes tier 3 that main refuses.** The first review's body (keel, two seamless bands, two blind
   rods), and others that you make, all three ε. The generator's numbers in the body compare *rules* in one build of a
   head before PR 11343; you compare builds: main and this head.
2. **`rim_closes` is true only where nothing lies between the rim's sides.** Attack it: a rim of two touching circles
   with a hole's circle elsewhere; two rims that each run back along the other for most of their length; a rim edge
   covered by two others with a gap in the band between them, and with a gap past it; three edges on one curve, two
   one way and one the other; a rim edge that is covered from both sides; two members whose shared edge is
   not the same edge of the body, so that both count as rim; a pair of edges a fraction of ε apart along all of it.
3. **It is false, and never true, where something is undecided**, and a missing span or a loop that does not
   flatten is no "closes".
4. **It is asked only where the areas leave the side open**, and its cost there is small: the pairs of the rim are
   quadratic. Time a donut with many rods beside a keel, main against head.
5. **PR 11343's rule still holds after the merge**: the area is the closed form's where it reads the face, with
   the enclosure at a rounding scalar; `EnteredFaces::counted` still says what check 7 may skip; the boxed bend decides.
   Two conflicts were resolved by hand (`torus_cover.rs`, `quad_lane.rs`): read both against both parents.
6. **The gap that the body states** ("Two torus faces that close the torus across such a rim claim it once under either
   bit"): with the two checks that it names, is every such turned body refused by tier 3? Try coins at the poses where the
   pinch check has no pinch. The raw door measures one: does its doc say so, and does the tracker?
7. **What main builds builds here**, with its volume.
8. **At `Interval` and `Sym`**: the rim read over a box, right and turned.

Mutants: `rim_closes` always true; the "own way" arm dropped; `runs_along_whole` dropped; an undecided pair as none
shared; the zero remainder as Once again. Style lane on the whole diff and the PR body.

Report as `reviewer-common.md` says; a turned body that passes is sent at once, before the rest.
