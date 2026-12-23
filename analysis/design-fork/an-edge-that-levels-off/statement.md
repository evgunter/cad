# The problem

The text is `crates/topo/README.md` on origin/main, the embedding question's design (about lines 1520 to 1730, moved there from DESIGN `[topology.tiers]`), with DESIGN `[tolerance.recourse]`, `[tolerance.measure]`, `[topology.census]` and `[topology.records]`. ε is the document's tolerance; the band runs from ε to K·ε (default ε = 1e-9 m, K = 10).

An unshared edge that meets what two faces share leaves the other face at the shared vertex. It can leave decidedly, at an angle or by bending, and then level off and run on at a height far under ε for a long way before it lifts clear.

**Question: what, if anything, in the embedding question should such an edge answer to, and what should the design text say about it?** Consider whether such a body is one the kernel should call embedded at all.

## What was measured (ε = 1e-9)

Bodies are a six-faced horn whose roof has one edge running along the floor for 3 m, then lifting by (x−3)²/10.

| Body | Main (`embedded` called directly) | Order-two branch, at the gate |
|---|---|---|
| leaves at slope 1e-2, levels off at 0.3 ε, lifts at 3 m | refused, pair budget spent | same refusal |
| the same at 30 ε | embedded | embedded |
| leaves by a bend, then 0.3 ε for 3 m | refused, pair budget spent (main reads no order two here) | **embedded** |
| the same at 29.5 ε | refused, the same way | embedded |

- The branch is `origin/embedgate/pinned-two-face-pair` (489c12dc60). Main's gate does not ask the question yet.
- On all four bodies another check then stops import (`UnrecordedContact` or `CensusUnsupported`), on the clear bodies as well as the hugging ones, so those stops say nothing about the hug.
- Cell pairs that certify on the branch at order two: an edge `z = c·x²` up to x = d and its tangent line beyond, over a 0.5 m cell, with d from 1e-5 to 1e-2 m and greatest height from 0.001 ε to 0.15 ε; also a convex quartic whose bend dies toward the far end.
- At order one the pose levels off exactly, so its slope has no sign and the pair splits. A slope that falls to nearly nothing and stays positive has not been run.

## What the parts of the question say about the hug

- **Parts.** Every part cleared on all four bodies.
- **Head and rest.** Not asked by the gate or main today; the reader exists (`part_distance.rs`, `split` and `within_band_from`; row `work/embed/the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band.md`). Run by hand, the head of both 0.3 ε hugs is 3.0003 m long and the rest clears. The 30 ε body's head is 1.2e-6 m, and the 29.5 ε one's is 1.15 m.
- **Neither face wholly inside the other's band.** Passes, on the parts.
- **The pair of cells.** The text says no length gates the proof, that it answers for no part of a boundary, and that no rate in it is multiplied by a length. The side is read by signs, and what is conceded within ε.
- **Tier 3.** Keeps the vertex's tie or turn, read at the vertex. For a tie it decides a sagitta: the relative curvature at the vertex over the lesser of the two edges' extents.

## What Ev has ruled on nearby

Read the PRs for the reasons, with `gh api repos/evgunter/cad/pulls/<n>` and `issues/<n>/comments`: 8059 (tier 3 decides, the question reads), 8408 (distances between faces that meet), 8533 (no rate multiplied by a length; the depth), 8624 (orders of contact), 9753 (a body's tangency tier 3 has not read refuses), 9909 (one rule for what is conceded).

PR 9753's body told Ev that "With a tie present, tier 3 refuses the same hug". That holds only where the bend at the vertex is itself small. A bend that is large at the vertex and then dies keeps its tie.

Existing code that does multiply a rate by an extent, as measured on main and the branch: `injective::parts` (a sine at the pair's extent), `injective::tied_parted` (a bend at the arm).

## What a good answer covers

- Whether a hug under ε, and one inside the band, is the same case, and what a valid body with a long gentle departure (a horn, a thin wedge, a shallow fillet run-out) then gets.
- Orders one and two alike, and the same body at other scales.
- Which check owns it, what it refuses and what the refusal names.
- What changes in the text and in what is built or being built, on main and on the branch.
- Must-refuse and must-certify neighbours.
