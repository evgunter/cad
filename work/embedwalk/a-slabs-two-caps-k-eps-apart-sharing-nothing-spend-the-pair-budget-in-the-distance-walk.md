---
id: a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk
kind: issue
title: Two plane faces of a slab Kε thick that share nothing (by the build, its two caps), spend the pair budget in the distance walk once the slab's side strips are read
status: closed
opened: 2026-12-13
priority: P1
cost: M
refs: [a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget]
closed: 2026-12-15
---


## Finding

From `embedcorner/strip-middle` (PR 9056), traced 2026-12-13 through the
gate's ask logged and passed (`embedcorner/strip-middle-measure`,
MEASUREMENT ONLY): each touching pair's departure outcome and each
other pair's distance visit tallied by face pair.

`sweep` `review_blend_k_rk_probes::a_tilted_sketch_plane_moves_nothing`
runs `print_rk_probe` on a tilted sketch plane: `rect(2, f·Kε)`
extruded by `u·ε + n·Kε`, a slab `Kε` thick (the file's module docs).
Two of its asks refuse `Budget(Pairs)` on `1v1`/`2v1`, two plane faces
that share nothing. Per ask:
- `1v1`/`2v1`: 64,839 pairs the distance question does not decide,
  and 27,040 it decides apart. The pair is never touching.
- The touching pairs cost little: `1v1`/`3v1` and `2v1`/`3v1` 142 near
  pairs each (93 split at the departure), `1v1`/`5v1` and `2v1`/`5v1`
  277 each (186 split, 88 certified).
- 672 strip-middle cells refuse at the cap's lean, in band.

Before the strip-middle unit the same asks refused `Budget(Pairs)` on
`1v1`/`3v1`: its side strips spent the budget first. Read as strips,
they cost a few hundred pairs, and the walk reaches `1v1`/`2v1`.
Which faces these are was not read by key; a pair of plane faces of
this slab that share nothing is its two caps, `Kε` apart, the band's
own width. Whether they part at
that distance is the band's question, not a presentation's.

## Asked first

Whether a pair of faces sharing nothing and standing the band's width
apart should refuse typed (in band) rather than on the pair budget.

## Measured on the gate's landing census (2026-12-15)

The EMBEDGATE landing census of the at-rest gate covered the `sweep::all`
tests that PR 9341's closure run (run 49464544852) never reached. Each
test below is green on main `adb627477f` and red on `embedgate/gate`
`9c2e89f274`, run in CI's closure config (`--profile ci`, opt-level 1).
So each one is a **gate-landing blocker**. The pair was read off the
refusal. Kinds and edges come from a probe that was measurement only,
at the gate's refusal, on the first refusing body. This row's priority
is left as it is.

- `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`
  (`crates/sweep/tests/review_fillet_h6_r1_probes.rs:57`), at the extrude
  with f = 1.002 and K = 10: refused `Budget(Pairs)` on `1v1`/`6v1`.
  EMBEDCORNER's strip-middle row lists the same test on `1v1`/`3v1`.
  Since the strip-middle unit, the budget lands on the pair
  `fillet_h6_cap_rim::the_cap_rim_arm_is_unreachable_on_both_sides_of_the_crossover`
  also spends it on: `1v1`/`6v1`, at its K = 3 extrude. This row's
  shape is a slab Kε thick whose two caps share nothing. Placed here by
  shape; not traced.

## Built (2026-12-15, `embedwalk/slab-caps`)

The decided reading (`[topology.tiers]`, `[tolerance.measure]`'s floor
exit) is built. At the injectivity question's root, a pair of distinct
faces that share nothing, left undecided below, has its least distance
read as one bracket (`clearance::least_distance`), refined against the
band over the pair's own cells, in `min_separation`'s walk and bracket.
The bracket has a budget of its own (`DEFAULT_MAX_BRACKET_PAIRS`) and
stops on `geom_brep::descent`'s stall. It reads the three outcomes of
`[tolerance.measure]`, and none of them spends the walk's pair budget:
- a bracket wholly past the band parts the pair;
- one wholly in the band, or with its lower end in the band when it
  stalls, refuses typed as `EngineRefusal::BandGap`, carrying the
  bracket;
- one still straddling the edge with its lower end in the band when
  its own budget runs out is undecided at the budget, and refuses
  `EngineRefusal::BracketBudget`, carrying the bracket.

Pinned by `topo` `share_nothing_rows` and `clearance::bracket_rows`.
The upper end's slow narrowing, which leaves some pairs in the band
at the bracket's budget or with a loose upper end, is
`the-share-nothing-brackets-upper-end-narrows-only-with-its-cells-so-in-band-pairs-refuse-at-its-budget-or-a-loose-edge`.

What the three witnesses read on `embedgate/gate` `9cc11090d2` with the
bracket carried onto it (`embedwalk/slab-caps-probe-gate2`, MEASUREMENT
ONLY; runs 49662947567 and 49665968745, default ε):

- `review_blend_k_rk_probes::a_tilted_sketch_plane_moves_nothing`: the
  caps `1v1`/`2v1` now refuse `BandGap` with a bracket across the edge,
  no longer `Budget(Pairs)`. The probe expects the extrude to pass:
  `the-tilted-rk-probe-slab-a-billionth-over-k-eps-refuses-at-its-caps-in-band-where-it-expects-to-extrude`.
- `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`
  and `fillet_h6_cap_rim::the_cap_rim_arm_is_unreachable_on_both_sides_of_the_crossover`
  still refuse `Budget(Pairs)` on `1v1`/`6v1`. A per-root trace of the
  first one finds `1v1`/`2v1` the body's only pair that shares nothing.
  `1v1`/`6v1` shares an edge: it is a cap and a thin face along one
  edge, the shape of
  `a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget`,
  not this row's. It was "placed here by shape; not traced" above. Now
  traced, it is not here.

Any other bracket reads `Open` and the pair goes to the walk, as on
main. The commonest is two curved walls each over a whole turn, whose
lower end is still zero when the bracket stalls: a share-nothing
cylinder pair in the band still spends the walk's pair budget. That is
`share-nothing-curved-walls-over-a-whole-turn-keep-a-bracket-lower-end-of-zero-so-they-spend-the-walks-budget`.

This row's shape, two faces that share nothing at the band's width, is
closed for plane pairs and the revolved notch the rows build; curved
walls over a whole turn are the row just named. Its witnesses are each
carried by the rows named above.
