# The problem: a sign between two directions out of a corner

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree.

**Where to look.** The tree is `/root/.local/share/cad-work/lever/defsign`,
a checkout of `oneround/ev-definite-sign` (PR 7948's branch, which holds
main as of 2026-12-22 and the claim types). Do not change it.

**What the contract says today.** `crates/geom-core/README.md`, "Levers and
extents", read in full, its "Open" section included. A verdict over an
extent is one of three claims (`AllZero`, `AllNonzero`, `SomeNonzero`),
each held with what proves it, and where none is proved the reading is
refused. Its "*Two directions*" bullet says a verdict on the turn between
two directions out of one point is levered at the lesser of the two far
distances, read from below and from above. It does not say which claim that
proves.

**What is wrong.** On straight edges the lever from below times the tilt is
a point's stand-off. On a curved edge the lever from below is a chord to a
point off the tangent ray, and the product is nobody's stand-off. Signs
decided this way are false on real bodies; the measured cases, with their
probes and the branches holding them, are in
`work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`
in `/home/user/cad`. Read it in full, then
`the-bound-side-reading-takes-the-departure-record.md`,
`sector-bounds-pack-a-direction-and-its-lever-into-one-vector.md` and
`two-both-bounds-doors-and-two-edge-reaches-are-in-flight-on-two-units.md`
beside it: each is work that waits on your answer. Parts of all four are
older than the tree; check what you lean on.

**What needs deciding.**
1. What a definite sign, and what a Zero, between two directions out of a
   corner means where either edge is curved: what each reader does with it,
   what it therefore has to be true of, and what proves it.
2. Which reading, over which extent, is owed at a pinch (one loop passing a
   point twice), at a cone's corner in the split, and where the census
   compares two solids' corners at a common point.
3. Whether a dihedral along a curved edge (the README's first Open item) is
   the same question, a related one, or separate.

**Bounds on the answer that Ev has already set.** Nothing at `f64` holds,
combines or decides a rounding bound (PR 8299). A class of valid bodies
that newly refuses goes to Ev only if someone would write such geometry
naturally (PR 8299). PR 9594: an arm read as where geometry stands is a
claim; one that only lets a formula divide is a licence. PR 9596: a point
decided to lie in a face is known on it. All of it is open to challenge
under section 2 of `designer.md`.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your
final message. Do not name your model anywhere in it. Give, for each kind
of body in the evidence, what your answer would decide there.
