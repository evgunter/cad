# Review: the cover census for the torus

Common brief: `briefs/reviewer-common.md`. Implementer's brief: `briefs/the-torus-is-claimed-once.md` (this is the first of its two PRs), with its last section. Row: `work/scalar/check-6-passes-an-analytic-curved-face-whose-side-it-does-not-read.md`. Size M, a single full review. **The PR number, the frozen head and the merge base are in your prompt.** The code is `crates/geom-brep/src/props/curved.rs` (`sphere_region_cover` and beside it), `crates/topo/src/props.rs` (`read_seam_regions`) and `crates/topo/src/validate.rs` (check 6). Ratified: `crates/geom-brep/README.md`, C12 item 7, "Which side of its loop a sphere's face lies on": a region has to be claimed exactly once.

**What it is for.** A torus is closed both ways, so a loop that winds neither channel bounds a patch and the rest, and both are sound faces. A body whose torus faces all took the wrong one passed the gate and measured `2W − P`. The only thing wrong with it is that its faces overlap.

## Claims to falsify

1. **The count.** With the bits agreeing, a turned region reads `n` times over, or `n − 1` where nothing bounds it, and a region claimed once reads once. Prove it again on paper, with a hole, with an edge that both sides of one face use, with a face whose loops wind a channel, and with a region that is all of the torus. Then draw random regions (cuts of a donut by planes and rods, many faces) and turn all of them: every one is refused, and no true one is.
2. **Bits that disagree.** One face turned in a region of several: what says so? If it is `MixedSense`, show that it is reached; if another check is relied on, name it and show it red.
3. **A face's area "up to whole tori" is right for every face**: loops that wind the azimuth, the tube, or neither; images stored a turn or more away; a face over the seam of the tube or of the azimuth; and a face that is all of the torus but a patch. Which number does it answer for a face of exactly the whole torus, whose area is nothing up to whole tori?
4. **A thin face is left out, and the others settle it.** The bound is said to be at most `W` against at least `(d − 1)·W`, for `d` faces that read. Look at `d = 2`: the gap is then the thin face's own area, or the hole's. Is what reads `Unresolved` there ever a body that a user would make? And is a thin **complement** (a face that is nearly all of the torus) handled as a thin face is?
5. **The area becomes a length as its mean width, `2A/P`.** A long thin face has a mean width far under what its area suggests, and a face with a long frilly rim too. Find a sound body of everyday size that is refused for it, at ε 1e-6 and 1e-9.
6. **The measurement door asks the same question** and gives the same answer: `mass_properties` and `finish` on each of your bodies. Is there another door that measures a torus face and does not ask (a volume by parts, `point_in_solid`, a section's area)?
7. **A torus loop that winds neither channel states no side**, and nothing reads one from it any more: the notched donut (its face is the rest round a loop of arcs) finishes. Grep for whoever still asks the closed form for a torus face's side.
8. **A region of one face** cannot be caught by a count. Say what a turned notched donut gives, and whether the PR body says the same.
9. **Nothing moves for the sphere**: the rows of `sphere_region_cover_rows` and the doc's proof. If one census serves both now, is its proof true of both, with the sphere's 2 and the torus's 0?
10. **The four errors' words** were widened from "sphere". Read them as a user who has a donut.

Known and accepted: two regions of one torus that share no edge, each turned, are not seen (there is a row); no Boolean builds a loop that winds both channels today; the merge waits for a mend in `chart_region.rs`, on another branch.

## Style lane

As the common brief. In particular: is the count one function with one proof, or two that say nearly the same?

## Running things

The rows of the PR, then `topo`'s and `geom-brep`'s rows about seams, regions and check 6, then your own bodies in `sweep`. The fast sets run in the lane, so do not repeat them. Slow rows want `--ignore-default-filter`. `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, a target directory for each worktree. ε by `CAD_TOLERANCE_EPS`; 1.37e-12 is the least admitted. Start long runs in the background and end the turn, so that messages reach you.
