REVIEWER lane, PR 7573 addendum at 56f3ec37d0 — INTERIM (runs continue). No MAJOR so far.

Rebuilt: nothing lost again (scratch, scripts and old dumps survived); two worktrees moved to `080fefddfef6` and `56f3ec37d0`, both built fresh with my instrument, the head also with env-switched mutants.

So far:
- **Claim 1 held by reading.** `join::census` is the rule I reviewed plus two things: corners arrive whole, and a face using one id pair past twice returns `Triangulation` before anything else. Nothing of the wider form is in `join.rs`.
- **Claim 4, my class and three-face search on both trees.** Two-face class, 1,520 cells meshed on both: head 0 lost, 0 non-positive, 0 open, least head/base 0.558, least 0.382 of the body's. Three-face family, 1,376 cells: 0 lost, 0 non-positive, 0 open; least 0.014 of the body's and 0.018 of the base's; head below 0.02 / 0.05 / 0.10 / 0.25 of the body's on 3 / 16 / 22 / 86 cells (base 0 / 0 / 0 / 12). The family row's shape and its least are as it says; my cell counts differ from its 1,968 because fewer of my bodies build on this main.
- **Claim 2 mutants** (87 nearest `mesh` rows; baseline 87 of 87): two corners swapped WHOLE: 8 red, every row through `split` among them (the PR's 14 is over the whole suite). Pieces read on another face's row: 4 red, `every_lane_reads_the_pieces_of_its_split` among them. Pieces unread: 4 red, the new natural-body row among them. My delta mutant (chart points swapped, positions kept) still passes 87 of 87; I accept the PR's answer to it: the certificates read a piece's corners as a set, so that swap changes nothing they compute, and `Corner` makes it unwritable by accident.
- **Claim 8.** Hosted on this head: every job that ran is green (`lint`, `test (kernel)`, `test (app)`, python, budget meter, merge ref, `gate ok`); tools, demos, step export, viewer app, corrupt input, interval and the sym instrument are skipped by the filter.
- `mesh` whole with the slow set on the head, default ε: 580 of 581; the one not counted is `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`, which I stopped past 11 minutes (the PR says its runs cap that module at 5 minutes on both sides).

One thing by reading that I will put in the report: the family row and the PR description cite `crates/mesh/README.md`'s "δ does not bound volume". That sentence is on `origin/main` (commit `21835d7f6f`) and NOT in this head's tree: `080fefddfef6` predates it. The ruling it carries is the owner's and I take it as given; the citation points at text the tree under review does not hold until main is merged again.

Next: the base's `mesh` leg and the differential; R-B's two lens rows with the trigger off and on; the lone-ring rows; the loft bodies and one of the three ε 1e-12 reds on the base.
