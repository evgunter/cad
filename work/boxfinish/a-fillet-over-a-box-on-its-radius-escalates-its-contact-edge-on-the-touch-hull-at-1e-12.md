---
id: a-fillet-over-a-box-on-its-radius-escalates-its-contact-edge-on-the-touch-hull-at-1e-12
kind: issue
title: editor-core: the lantern's fillet over a box on its radius escalates its contact edge on tangent_gap_hull_sup at 1e-12, where its row wants pcurve_map_residual (red since PR 8496 landed it)
status: closed
opened: 2026-12-23
closed: 2026-12-26
priority: P2
cost: M
pr: 11740
---


Found by GREEN's lane A (`green/four-rows-1220`), from
`work/green/main-red-four-rows-red-before-the-nightly-1220-window-that-no-open-row-names.md`.

## Measured

`a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair`
(`crates/editor-core/tests/a_fillets_spine_token_reads_alike_at_every_scalar.rs:184`)
lets the lantern's fillet over a box on its radius (half-width 1e-11)
at `Sym<Interval>` build, or refuse at the surgery's contact edge on
`pcurve_map_residual`. At ε 1e-12 on main `4a8d1258f4` it refuses at
that edge on `Indeterminate { margin: [-6.78e-11, 6.78e-11], band
1e-12 / 1e-11, predicate: Some("tangent_gap_hull_sup") }` (hosted probe
51172909047). The default ε and 1e-6 pass.

It has been red at 1e-12 since it landed. BOXFINISH's PR 8496
(`boxfinish/plain-box-lane`, merge `5a0ba5e8ca`, 2026-12-13) renamed it
to this row, and its body lists the 1e-12 row as not run. At that merge
it refused at another site, "annulus mate seam split", on an undecided
incidence (local run, opt 1). The 12-15 and 12-16 nightlies read that
site. Some later merge moved the stop to the contact edge's touch hull.
GREEN did not trace that move: the row was red on either side of it.
So this row's owner is assumed: BOXFINISH owns the row and the box
lane it reads, but the merge that moved the stop to the touch hull may
belong to another program.

GREEN pinned the row red at 1e-12 alone with `pinned_red::row`, on the
predicate it reads and the one it wants.

## The question

At 1e-12 the box's half-width (1e-11) is ten bands wide, so is the
touch hull's escalation the box lane's honest answer? If it is, the
row's second arm should name it alongside `pcurve_map_residual`. If it
is not, something in the hull's enclosure should come back to the
box's width. Either way the pin then comes off.

Reproduce:

    CAD_TOLERANCE_EPS=1e-12 cargo nextest run --profile ci -p editor-core --ignore-default-filter \
      -E 'test(=a_fillets_spine_token_reads_alike_at_every_scalar::a_fillet_over_a_box_on_its_radius_passes_the_mint_at_the_pair)'

## Answered

It was not the honest answer. The contact edge's touch is now shown by its circle's two distances
where the enclosure is as wide as the box
(`a-flares-rim-over-a-boxed-radius-refuses-its-touch-hull-though-its-gap-is-an-identity`), and at
ε 1.37e-12 the row no longer stops there. The pin is off.
