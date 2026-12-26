# Review: PR 11332, a spline wall's seam closes where its two rows are one curve

Tier: **single, full**. It closes a P0: a body torn open along a seam passes
tier 3, finishes and is given a volume, and a STEP file with one imports as a
solid. The change makes the kernel refuse more, so it can also refuse sound
bodies, and that is where the last four changes of this kind went wrong.

- PR 11332, branch `scalar/a-seam-closes-as-a-curve`. The frozen head and its
  merge base are in your prompt.
- Row: `work/scalar/a-wall-torn-at-its-seam-by-its-weights-alone-finishes.md`,
  and beside it
  `work/pcert/chart-u-period-folds-an-in-band-net-closure-into-no-period.md`.
- Code: `sides_apart`, `sides`, `spline_net_closes`, `spline_net_opens` in
  `crates/geom-brep/src/pcurve_cache.rs`, and `laps` in `chart_cover/laps.rs`.

## Claims to falsify

1. **No wall whose two boundary rows part by more than the band, as curves at
   equal parameters, builds, imports, or passes tier 3**, whatever makes them
   part: one weight, several, weights and points together, a tear in the first or
   the last span, in `u`, in `v`, in both; and whatever holds the seam's second
   use (an edge used twice, two edges on one carrier, a face split along the seam).
   Try to get a torn body in by each door: direct construction, STEP import, a
   transform of a sound one, a boolean whose operand is torn, the saved document.
2. **The bound is a bound.** Check the algebra by hand in the doc of
   `sides_apart`, then by numbers against dense evaluation at `f64` and at an
   interval: high degree, repeated interior knots, weights a thousand times
   apart, sides that nearly close by luck of the points. Is it right at a scalar
   where `max` and `abs` are over enclosures?
3. **No sound body is newly refused.** This one matters as much as the first.
   A net with rows that are one curve but whose weights differ by a rounding, or by the
   digits that a STEP file keeps (6, 9, 15), at metre, millimetre and
   kilometre scale, at ε 1e-9, 1e-6 and 1.37e-12. Every way that the kernel
   itself makes a closed rational net: a full turn as a spline, a swept closed
   section, an offset's fit, a refit, knot insertion on one side, a transform
   with a scale. Which of them store the two rows' weights apart at all? A
   generator over poses, and not a list of cases by hand, and each new refusal
   read one by one.
4. **`closes` and `opens` both false.** A net torn by its weights alone is now
   neither. Follow each reader of either (`carrier_image`, `ssi/certify` twice,
   `chart_cover`, `mint`, `census`, `chart_region`, `merge_faces`) and say what it
   does with such a net. Is there one that skips a check because the net does
   not close, or that takes "not decided open" for "closes"?
5. **Every reader that asks the closing for itself, by points alone, is gone.** Look
   by the data and not the name: comparisons of the first and the last row of
   a net anywhere in the crates (`dihedral_side`'s station test is one, and its
   comment says why it stays; is that so?), `mesh`, the exporters, `editor-core`.
6. **The rows that changed lost nothing.** `a_seams_jump_is_not_the_steps_length`
   is deleted, since its net no longer closes: is what it held still held by
   a row on a net that does close, whose sides stand up to the band apart?
   `a_weighted_wall_whose_knots_round_refuses` has another net now.
7. **The refusal says what is wrong.** Read the whole message that a user
   sees for a torn STEP file and for a torn wall. Does it name the seam, and is
   its advice something that would answer it?

Run mutants of your own: the share left out; the pairs a degree apart cut to
neighbours; the share of one side alone; the early return taken always.

Also the style lane. The PR body's prose is part of what you review.
