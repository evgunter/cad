# EMBEDCORNER — review of PR 8056, which-end (single STYLE review)

PR 8056, branch `embedcorner/which-end`, **frozen head `3731f265f`**
(main `fc72ab7fb` merged in). Unit
`work/embedcorner/which-end-of-an-edge-is-the-vertex-and-its-away-sign-is-spelled-at-six-sites.md`.
Read `docs/prompts/reviewer-style-lane.md` in full: it is this review.
Read the PR body (the record, with the sweep's hit list) and the diff
against main.

The change: one `End` (`Start` / `Finish`; `End::of`, `pick`, `away`)
answers which end of an edge is a corner's vertex, read by the six sites
the row lists, three nearby readers and two more the sweep found. It
claims no reading moves (`injective::` 295/295 at two ε, the embedding
suite 134/134, the tour walk byte-identical), and that two mutants that
survive (`End::of`'s `None` → `Finish`; `ends[1]` checked first) are
unreachable by construction (every corner comes from `corner_of`, closed
edges refused before an end is read).

Check, and say which of the style questions you exercised:
1. Each converted site computes what it did (in particular the Interval
   arithmetic in `away_product`, kept unmultiplied at the start).
2. The two surviving mutants are unreachable as claimed, or one is a
   guard owed a row.
3. The one site that asks something else (`present_vertex_corner`'s
   "which end the use leaves first") is truly different, and no other
   site was left with a private spelling.
4. The CI red (`ruled_region::…a_cones_circle_legs…`, 30 against 29) is
   main's: red on other branches' runs, not touched by the diff.

Local runs: unique signal only. Release builds of `sweep`'s `all` crate
OOM in a cloud container. Foreground rule: never end your turn while a
build or test of yours is unfinished. Push only to
`embedcorner/review-which-end`. Report ≤100 lines: verdict, findings
(MAJOR / MINOR / NOTE), the `## Style` section; commit it as
`review/which-end.md` there and push. Do not name your model.
