# EMBEDCORNER — which-end (implementer brief)

Branch `embedcorner/which-end`. Common terms: `briefs/wave2-common.md`
(binding; the trace and census sections do not apply: this is a refactor
whose output should not move). Review tier: **single STYLE review** (a
spelling unified, no reading meant to change).

Unit: `work/embedcorner/which-end-of-an-edge-is-the-vertex-and-its-away-sign-is-spelled-at-six-sites.md`
(P1, E). One home for "which end of an edge is a corner's vertex, and the
sign of its parameter away from it", read by the six sites the row lists
and the three nearby readers it names; where a site genuinely asks
something else, name the difference at the site. Argue in the PR body
that no reading moves; run `injective::`'s rows and the embedding suite
at both scalars and the tour walk before and after (byte-identical walk
output is the expectation; say what moved if anything did). Keep it small
and fast: the sibling lanes `embedcorner/short-other-edge` and
`embedcorner/shared-walls` touch the same file.
