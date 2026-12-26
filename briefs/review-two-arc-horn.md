# Review: `embedcorner/two-arc-horn`, PR 11444

Common terms: `briefs/review-duet-common-1226.md` (binding). Implementer brief: `briefs/two-arc-horn.md`.
Row: P1 `work/embedcorner/a-plane-horn-of-two-arcs-is-read-by-no-corner.md`.
**Frozen head: `af018d4374f5e17426d8c6edce2ced9f270ff961`.** Report branch `embedcorner/review-two-arc-horn`, report
file `review/two-arc-horn.md`.

Claims to falsify: the nine numbered claims in the PR body ("Claims to falsify"), all of them. In addition:
10. The tie's side is read by sign alone (`horn_tied`, the parting in the plane's chart against the shared arc's
    graph slope at the other arc's end), and a tie that does not decide that sign reads no horn.
11. `bends_onto_face`'s depth `η′²/(2·min η″)`, with `η″` including the shared arc's own `g″`, is a sound bound on how
    far the other arc can stand off the face's side within `R`, for any `R` the walk hands it.
12. Mutant M3's survival is an equivalence, as the PR argues, not a missing guard.

Also weigh, and say what you find (the orchestrator decides): the PR builds the shared-arc half; the vertex-alone half
has prototypes on `embedgate/gate` (`present_quadrant`, `HornRay`), and the gate's `horn_beside` reads the same shape
as this PR's, its later pieces at first order. Is the gate's first-order reading of later pieces sound, and does this
PR's reading conflict with it in a way that matters when the gate merges main?
