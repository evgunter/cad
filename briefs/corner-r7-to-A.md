# Corner fork, round 7, designer A

You are designer A. Keep the labels A and B, and name no model. Your round-6 report reached the orchestrator. The other designer's round-6 report follows below, whole.

## Where the two round-6 reports stand

- **Agreed:** the bullet in PR 9588 is unchanged. Both refusals are the bullet reading its inputs correctly: at each site one corner reaches the reader as two values whose enclosures do not meet, so "certainly apart" is the right reading of those numbers. Both reproduced both refusals (A on the lane's branch `069093baf`, B on main plus the bullet alone). The four `Interval` bodies that escalate before the door at 2e-13 are not this rule's. Neither of you has traced where the two stray values (`3.33e-16` on the notched half donut, `7.0e-17` on the coaxial seam) are made.
- **Split, on the cause of `3.33e-16`:** A reads it as a halving midpoint (`3·2⁻⁵³`, dyadic: the `v` window's hull a few ulps lopsided, so halving lands above the line, and `corner_cut`'s `within` no longer cuts there). B guesses a turn-moved bound (1.5 ulps of 1, a value at 2π brought back a turn). I have asked the lane for the provenance of both values, one print per site; its answer will be forwarded when it arrives.
- **Split, on the landing:**
  - **A:** fix both at their source in this unit. The walk cuts on the lines in a cell at their bounds before it halves (round 5's rule completed), which closes the notched donut; and one value per line at mint now blocks, since the coaxial seam's three stored values cannot be made one by any reading of one value. Keeping `inward` charged as a named exception is the alternative A rejects, as hiding the next value stored twice.
  - **B:** land the unit with main's slack kept at the two sites (the vacuous touch's `few_ulps`, the cover's `inward`), named in PR 9588's body, and drop each slack when its corner reaches it as one enclosure. Blocking on the mint delays an agreed rule for a fix that covers one of the two sites.

## Answer, briefly

1. **What moved you, and is your own round-6 argument answered?** Answer the other's points directly:
   - A's: a slack kept at a named site hides the next value stored twice, and "Float rounding" says nothing at `f64` holds a rounding bound.
   - B's: the mint covers only the coaxial seam; the notched donut's value is not a stored one, so blocking on the mint does not close it.
2. **The walk's cut on lines (A's fix for the notched donut).** If `3.33e-16` is a midpoint, does cutting on a cell's lines before halving close it, and does it cost anything (cells, time, a new reading)? If it is a turn-moved bound instead, what closes it?
3. **The coaxial seam.** Is keeping `inward` charged until the mint lands a concession "Float rounding" permits (it already stands on main), or a new exception this unit adds? Is there a third way that neither keeps a slack nor blocks on the mint?
4. **One recommendation for Ev**, if you can reach one with the other: what lands now, what is named in PR 9588's body, what refuses (natural geometry is Ev's under PR 8299), and what follows as rows. If you still differ, say exactly where, in one sentence each.

Reply by message under the same two headings ("For Ev" and "For the orchestrator"), within 100 lines. You may read and measure read-only, as before; say what you ran and on which sha.

---

# The other designer's round-6 report (B)

DESIGNER B — corner fork, round 6 reply (brief `corner-r6-to-B.md` @ 5c083e33cee)

## For Ev

**Recommendation.** Land the unit with no new refusal: keep main's reading at the two sites round 6 found (the vacuous touch, the cover's want) until the rows that feed them one value per corner land, and say so in PR 9588's body. The bullet stays as written. Neither refusal is the three-way reading going wrong; in both, the two numbers compared are certainly apart, and the question is why one corner has two numbers.

**1. Bullet or build?** I measured both on my own prototype (it has the bullet's reading and none of round 5's changes), so what follows is the bullet alone.
- *Vacuous touch* (notched half donut T−P, f64, ε 1e-12). It reads a stored line against a cell's side. The line is torus edge 4, stored at exactly `v = 0`; its far end's joint enclosure is `[0, 2.2e-16]`. The cell's low `v` side is `3.33e-16`. So the side is certainly past the line, and `1.1e-16` past the whole joint. The bullet says "certainly apart", and that is the right reading of those two numbers. The fault is the side: `3.33e-16` is not a bound of any stored line or image end on that face (I listed every one within 1e-13). The walk cut a cell where no enclosure ends.
- *Cover* (coaxial seam swept 0.7, B−A, mirrored, f64, ε 2e-13). It reads the edges' possible span against the cell's side. The side is at `7.0e-17`; both ranges end at `2.8e-17`, `4.2e-17` short. Again certainly short as numbers. All three values are 0 on the unmirrored body; they are what the mirror's re-mint leaves of one corner.
So in both the refusal follows from the bullet given the inputs, and the inputs are the build's: one corner reaches the reader as two values whose enclosures do not overlap.

**2. Does round 5 cover them?** In principle yes, as one rule and not a new one: a corner is read as its joint's one enclosure by every reader, and the walk cuts only on an enclosure's bound. If both hold, the cover's side and the range's end are bounds of one enclosure and the reading is "holds"; the vacuous cell's side is a bound of the joint that holds the line. As built, neither holds at these two sites: the cover's side (`7.0e-17`) lies outside the end the cover reads, and the vacuous cell's side lies outside every joint on the face. I have not shown where each stray value is made (see the orchestrator notes), so I do not claim round 5's code change reaches them.

**3. The mint.** Three mirrored bodies change my round-3 answer in part. "One value per line at rest" still should not block the bullet. It does decide when these two sites can drop their slack: the cover's values are mirror-minted (0 stored as `2.8e-17` and `7.0e-17`), and a mint that stores one value per line removes that case at its source. The vacuous `3.33e-16` looks like a different source (a turn-moved or cut value, 1.5 ulps of 1), which the mint would not touch.

**4. What refuses that main builds.** Under this recommendation, nothing: the two sites keep main's reading. If instead the slack came out at both sites now, the notched half donut T−P would refuse at ε 1e-12 and 2e-13, and the coaxial seam B−A mirrored at 2e-13. A mirrored body is natural geometry; a tolerance of 1e-12 is a setting someone might choose. That would be a class for you under PR 8299, and I do not recommend taking it.

**5. PR 9588.** Bullet: no change. Body: add one paragraph, in these words or close: "Two readers still hold main's slack: the vacuous touch (`few_ulps`) and the cover's want (`inward`). At both, one corner reaches the reader as two values whose enclosures do not overlap (measured: `0` against `3.3e-16` on the notched half donut at ε 1e-12; `2.8e-17` against `7.0e-17` on the mirrored coaxial seam at ε 2e-13), so the three-way reading correctly says apart and the body refuses. The slack goes when each corner reaches them as one enclosure; the rows that do that are named below." Then name the rows (seam row / one value per line; the walk's cuts on bounds).

**Alternatives.** (a) Take the slack out now and bring the three refusals to you: honest to "Float rounding", but it refuses natural geometry for a cause that is the build's. (b) Block the unit on the mint: delays a rule both designers agree on for a fix that covers only one of the two sites.

**Confidence.** High that both comparisons are certainly apart as numbers (measured). Medium that keeping the two slacks is the right landing: it leaves "Float rounding" unmet at two named sites, which main already does. Low on where the two stray values are made.

## For the orchestrator

**What I ran, and where.** Everything on my prototype `2bb7bb115` (main `71ff35a37`), `CORNER_MODE=encl`, plus local, unpushed probe prints since reverted; tree is clean. Nothing built or run from `oneround/corner-readings-wip` or `oneround/corner-readings`.
- `CAD_TOLERANCE_EPS=1e-12`, `the_notched_half_donut_is_embedded_at_f64`: did not finish (killed at 262 s and again at 200 s, by my timeout). Every logged vacuous disagreement (400 of 400 in run one, 196 in run two) is the same: edge 4, line at exactly 0, cell side `3.3306690738754696e-16`, side `YHi`, not posed. Image ends near it: edge 4 `[0,0]` and `[0, 2.2e-16]`; edge 2 `[0, 2.2e-16]`; edge 5 `[0,0]`. No same-axis line other than the one at 0. Example cell: `((-0.7363, -0.6872), (3.33e-16, 0.3927))`. Which op and pose it was in is not captured.
- `CAD_TOLERANCE_EPS=2e-13`, `the_coaxial_seam_off_the_grid_is_cut_at_its_reflex_vertex`: FAIL in 62 s with exactly the lane's refusal, `Uncertified{3v1, 5v5, Edge 18v1, Departure}`, swept 0.7, B−A, mirrored, f64. Every cover disagreement: want's high side `6.997664042571641e-17`, two ranges both ending `4.222e-17` short of it, cells from 5e-3 down to 2.7e-6 wide (the walk halving toward the corner).
So the lane's claims 1 and 2 reproduce on the bullet alone; they are not products of the lane's code.

**Not measured.** Where `3.33e-16` and `7.0e-17` are made. My guesses, labelled as guesses: `3.33e-16` is a turn-moved bound (a value at 2π brought back a turn; its size is 1.5 ulps of 1, and it is no stored end), which would make it the turn-count row's, not round 5's; `7.0e-17` is the held value of a neighbouring line the walk cut on, which the edge's joint hull does not include, i.e. a run member or a joint whose hull misses one image. The lane's per-value answer (which stored value, which side, how many ulps) would settle both; please forward it. Also not run: ε 1e-6, Interval rows at 2e-13, the cut rod on the round-5 build.

**For the lane, if useful.** One print per site decides it: at the vacuous site, the provenance of the cell's side (which cut made it); at the cover, which line's bound the want side is and whether that line's edge shares the joint whose enclosure the range ends on.

**On claim 3** (four Interval bodies not finishing at 2e-13): I cannot tell from the brief whether main finishes them. If main does, that is a fourth new failure and belongs in the PR body too; if main does not, it is not this unit's.

**Round-2 hypothesis withdrawn.** I had expected both to be "one member's value read where the run's enclosure is the reading". The vacuous probe does not support it (one line, one value). The cover data is consistent with it but does not show it.
