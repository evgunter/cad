# The ux program's state, 2026-12-24 04:00Z

The account's weekly limit stopped the first lane at about 03:55Z (it resets
2026-12-27 16:00Z). Every lane's branch is on origin. Reviews are under
`reviews/`, briefs under `briefs/`.

| PR | Branch | State | Next |
|---|---|---|---|
| 10160 | `ux/outline-held` | landing: main merged, tracker commit in, out of draft; hosted run on 1f579416a4c | read the run, merge, tell the pick's lane |
| 10277 (asked for by the user) | `ux/crossing-read-back` | review B's findings 3, 4, 5 are in (3ed6ad8edbd), the text too. Open: finding 1 (account for three `coincidence_door` rows), finding 2 (does any scene need `Stands::under`; probes in `wip/10277-probes.patch`), 6 (the PR body). Review A is not in | finish those, land, close `heldrecords/a-flat-cut-across-a-curved-edge-...`, tell the user |
| 10323 (asked for by the user) | `ux/axis-line` | reviewed; fix pass out at 03:35Z (rulings: `reviews/10323.md`, one major M1, then S1 and S2 as one fault) | merge main once, land, close `selfref/a-revolves-axis-line-...` |
| 10292 (asked for by the user) | `ux/axis-pick` | reviewed, fixed, accepted at b92daca2323; base is `ux/axis-line` | once 10323 is in: merge main, "not closed" words for an unfinished profile (10160), land, close `the-revolve-axis-is-not-drawn`, tell the user (old files need `scripts/revolve_axis_lines.py`) |
| 10305 (P0) | `ux/unrelated-edits` | both reviews in, no major; fix pass out at 03:55Z (`reviews/10305-a.md`, `-b.md`) | read the delta, land; then `ux/checks-off-the-window`, which gets one full review |
| 10272 | `ux/combine-offers` | reviewed (`reviews/10272.md`), fix pass under way at b1dbad56314 | read the delta, land; closes three rows named in its body |
| 10309 | `ux/blend-size` | under review; tests on `ux/review-blend-size-tests` | adjudicate, land |
| none yet | `ux/space-names` | gate running | PR, one full review |
| none yet | `ux/copys-names-on-delete` | gate running | PR, one full review |
