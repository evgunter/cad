# Fix pass: PR 10970, a spline face whose side is not read is refused

The review is in: **APPROVE-WITH-FIXES**, no MAJOR. Read it whole:
`briefs/reports/review-pr-10970.md` on `scalar/briefs`. Its rows are on
`scalar/review-spline-side-unread` @ `8099b70fed`; merge that branch. Merge main
first (it has moved). Push to the PR's own branch again, not to `-fixes`.

## What to do, by finding

1. **The cup with a vertex at its point.** Keep the refusal. A side that is not
   read is refused by the door that asks check 6, and `topo::geometric` is such
   a door. No finished body is lost: `validate_geometric` refused that body
   already, at check 7. But the two sentences are false, so correct them: the
   PR body's "No body that passed is refused", and the RESTFRONT row's last
   section. Say there what the reviewer built, that `geometric` passed it and
   now refuses it, that this reaches construction state only (`draft.rs`,
   `shell.rs`'s cavity, `clearance.rs`), and that reading the collapsed side as
   the run that closes the chain is what ends it. Say in the row whether its
   priority still fits.
2. **"The one door that a dual can ask"**: correct it in the body and in the
   closed row. Name the doors, and claim of a dual only what was run.
3. **`RanOut` has no row**: take the reviewer's.
4. **The cap charges the first piece of each edge**, so a sound face of more
   than 65,536 edges is refused for its size, and its recourse cannot help. It
   should bound the refining and not the face: charge a piece where it is cut
   from a longer one (`stands_clear`, `closing_off`), and give each edge's first
   piece for nothing. The number of candidates is bounded, so the reading still
   ends. If you find that it does not, or that something else rests on the
   first pieces being counted, say so and leave it, with a line on the row
   `a-reached-cap-has-no-typed-refusal-of-its-own`. A row at a small cap of its
   own is enough; do not commit one that takes 20 s.
5. **A face too thin gets no hint that widening helps.** New recourse words are
   Ev's to agree, so change none. Add the finding to
   `the-search-for-a-spline-faces-point-is-not-proved-to-find-one`: what the
   refusal says at 1.5ε, what the planar twin says, and that the search must
   tell "too thin" from "missed" before the kinder sentence is true.
6. **Check 9 reads a refused face again.** Keep both findings: the second often
   says more. Say so in one sentence at `orientation_refused`, so that it reads
   as weighed.
7. to 9. Nothing.

**Style.**

- `ChartSideUnread` and `SplineSideWhy`: five variants under the same names, the
  docs twice, and a map by hand. Let the private one hold the public one
  (`Refused(SplineSideWhy)` beside the variants that are another's to say), if
  that comes out shorter. If it does not, say why in the PR and leave it.
- `CurvedSenseInverted`'s doc and the check's comment: say why the analytic
  kinds keep the older posture, or name the row that asks it. If no row does,
  file one (`work.py new`, `scalar`), and do not change those kinds here.
- `SIDE`: use the constant in the arm below it.
- The `Chain` sentence: say which gap it is where the gap has plain words. For
  loops whose windings do not sum to zero, "is of a form that is not read" hides
  the cause. This is the description and not the recourse, so it is yours.
- `side_reader.rs:50`: add the exception (`Unencoded`).
- `one_region_on_a_spline_sheet.rs:326`: no `remove` inside an assertion.

## Before you report

The gates, clippy on what you touched, `topo`'s fast set, and the `sweep` rows
that the PR changed. Your slow runs can go on after the merge. Report the head
and the delta by finding to `@parent`. The unit's row
`a-mean-width-or-thickness-is-not-a-distance-margin` closes with this PR if its
"Done when" holds: set it on the branch, last (`work.py set … status=closed
closed=<date> pr=10970`, and a "Closed by" section), and say so.
