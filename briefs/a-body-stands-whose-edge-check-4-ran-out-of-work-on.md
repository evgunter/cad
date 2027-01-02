# Unit: a folded face does not pass because its edge was not read (P0)

Row: `work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md` (P0, cost M).
Branch: `scalar/an-unread-edge-hides-no-fold`, from today's `origin/main`.
Read `briefs/implementer-common.md` on `scalar/briefs` first. Then, in full, the row, and
`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md` (Ev's ruling, and
SECTARMS' count of 2026-12-29 of what it costs), and `docs/DESIGN.md` `[failure]` and the clauses on
an edge's class and on tier 3.

## The fault

A body whose face is folded back over its neighbour along their flush edge passes
`validate_geometric`, by far more than ε, wherever the contact reader could not read that edge: the
edge ends at `WedgeRung::Span` and check 4 says nothing. Ev has ruled that an edge that is not read is
refused at rest. That refusal is parked, since it also stops sound lofts.

## Others on this ground: do not write a second version

- **PR 12340** (SECTARMS, open): the reader of where a crease turns follows one between any two
  faces, round ones too. It may take the row's "curved analytic neighbour" case.
- **PR 12385** (SECTARMS, draft): a wall that comes to a point is read up to it, which makes sound
  pinned and wrapped lofts read that the refusal would stop.
- **PR 12342** (PERF, draft): check 4 reads the contact that the certificate holds.
- **The SCALAR lane on `scalar/work-is-counted-in-one-unit`** adds counts inside the same covers. It
  changes no answer. Whoever merges second merges the other in.

Work from main. For measuring, merge 12340 and 12385 into a scratch branch that never merges.

## What to do

1. **Reproduce** the row's wrong bodies on today's main, at ε 1e-9, 1e-6 and 1.37e-12: degree 15 and
   more along a line, 8 and more along a NURBS edge, the chart beside a quarter cylinder, the folds
   in every span, and the fold too narrow for a halved piece. Say for each whether 12340 or 12385 cures
   it in the scratch branch.
2. **Read what a fixed limit alone keeps unread.** `Coeffs::times` forms no product past degree 56
   (`BINOMIAL_EXACT_MAX`), and no work would change that. The binomials, or the products, can be held as
   enclosures past the exact ones, or formed another way: your choice, by what is smallest and certified.
   A reading may lose width by it, and never certify a wrong sign. After it an honest face of degree 15
   and more is read, and the folded one refuses `MixedDihedral`. This part is a PR of its own, if it
   can stand alone.
3. **Count what the refusal costs now**, on the scratch branch: SECTARMS' tables again, by cause
   (a cap spent; no reader for the pair; a margin in the band; a norm not bounded off zero), for the
   tour, the wild demos and the sets that they name. For each cause, count the wrong bodies it passes and
   the sound ones that a refusal would stop.
4. **Stop there and report**, with the PR of part 2 up. Do not land a refusal. Which causes refuse now,
   and which wait for a reader, I decide from the table, or take to Ev.

If part 1 shows that the faults are not what the row says, stop after it and tell me.

## Claims your PR makes, for the reviewer to attack

- No product formed past the exact binomials encloses less than the truth, at `f64`, `Interval` and a dual.
- Every folded body of the row's first table refuses at every degree up to the highest that the
  kernel stores, or the PR says where it still does not.
- No sound body that main builds is refused, and no edge that main reads changes its class.
- What a degree costs: the time of the cover at degrees 3, 15 and 20 against main.

## Afterwards, in this session

When part 4's report is in and I have answered, the next unit is the P1
`work/scalar/a-bound-left-out-has-no-rate-in-a-duals-enclosure.md`, on a branch of its own. Nothing of
it before then.
