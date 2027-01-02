---
id: main-red-a-drilled-rod-read-back-refuses-its-import-at-1e-6
kind: issue
title: Main red: a drilled rod read back refuses at the import at the default eps, one row of three
status: closed
opened: 2026-12-27
priority: P1
closed: 2027-01-02
pr: 12424
branch: importgate/region-bounds-the-search
---

**At 1e-6 the rows stand down now**, and print it: `common::read_back` admits these
two refusals at an ε over 1e-7 alone. What is red is
`a_corner_nearer_the_far_side` at the default ε, below.

All three rows of `crates/step-import/tests/a_drilled_rod_read_back_shells.rs`
refused on main at `CAD_TOLERANCE_EPS=1e-6`, at the import, before anything is
shelled:

- `a_corner_nearer_the_far_side` (45 degrees, a hole of 0.0015, by 0.0025):
  "the length 9.999999997953053e-6 m (step_import::Reading::EdgeSection) lies
  in the band the file is read at".
- `a_tip_that_outruns_its_edges_middle` (25 degrees, 0.003, 0.0005): "whether
  the march of the section of an edge's surfaces has gone past the edge's own
  end is undecided", margin 6.79e-6.
- `an_end_between_the_loops_two_sides` (28 degrees, 0.0015, 0.0025): the same,
  margin -2.29e-6.

Run on 2026-12-26 on `origin/main` as fetched that evening, optimised, and on
the branch of PR 11709 with the same three refusals. They came with
683d1fd882c and a2be9cc4f8c (2026-12-26). The rows are in the slow set, which
the ε rows of `.github/workflows/ci.yml:623` leave out (`--profile ci`), so a
pull request's gate does not show them.

**It refuses at the default ε too.** `a_corner_nearer_the_far_side` is red there
on main, hosted run 52435829990 at 0ae19f465d6 (2026-12-29): "whether the march
of the section of an edge's surfaces has gone past the edge's own end is
undecided", margin -8.8e-9. It is a class and not one pose: the review of PR
12102 wrote 200 random drilled rods out and read them back at the default ε, and
7 refuse at the import in those words, with margins from -2.3e-9 to -9.4e-9.
They shell before they are written.

The two refusals are the ones that
`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`
describes, and its cure is this row's.

**When it turned at the default ε.** `a_corner_nearer_the_far_side` passes at
1e-9 at 0395ab8a0e8 and refuses at 2db5e2c2fe7, the merge of PR 11224.

## Closed

With PR 12424 a march ends where its curve crosses the ball and decides no
margin there, so `a_corner_nearer_the_far_side` reads back and shells at 1e-9,
and the second refusal above is gone.
