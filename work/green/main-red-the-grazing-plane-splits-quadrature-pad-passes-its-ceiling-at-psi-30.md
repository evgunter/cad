---
id: main-red-the-grazing-plane-splits-quadrature-pad-passes-its-ceiling-at-psi-30
kind: issue
title: Main red: a_vertex_on_a_grazing_plane's split at φ 0.9 ψ 30° reads a quadrature pad of 5.6e-6 over its 4e-6 ceiling
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-02
pr: 8086
---


Found by TANG's `tang/circle-locus-arm` lane (PR 7987), running the slow
rows of every file that pins a refusal its diff can move. It is red on
main's sources too, so it is not that PR's.

## Measured

`sweep`'s `a_vertex_on_a_grazing_plane::the_split_reads_a_grazing_vertex_against_its_section`,
debug, default ε, on `origin/main` `c3953a7e76`'s sources built in the
lane's tree (A/B against the branch: the same output). It fails in
0.48 s at `crates/sweep/tests/a_vertex_on_a_grazing_plane.rs:194`:

```
φ 0.9 ψ 90° on the plane: volume pads 0e0 above, 0e0 below
φ 0.9 ψ 90° δ ±0.4ε: volume pads 0e0 above, 0e0 below
φ 0.9 ψ 30° on the plane: volume pads 6.229681727698555e-7 above, 5.014931258114549e-6 below
φ 0.9 ψ 30° on the plane: the quadrature's pads 6.229681727698555e-7 + 5.014931258114549e-6 pass 4.000000000000001e-6
```

The split builds both sides; only the volume enclosure's pad passes the
row's `pad_ceiling()`, by 1.4x, and it is the side below that carries it.
Not run at opt-level 1 or at the other ε. No open row names this test's
pad (`heldrecords/a-split-side-whose-census-escalates-in-band-refuses-as-not-at-rest`
names the test, for its census, not this pad).

## Owed

Whether the pad grew on main (bisect the ceiling's last pass) or the
ceiling was set on a profile where the quadrature reads tighter; then the
fix or a re-measured ceiling with its reason.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Held: `test_utils::pinned_red::row` at ε = 1e-9 around
`the_split_reads_a_grazing_vertex_against_its_section`
(`crates/sweep/tests/a_vertex_on_a_grazing_plane.rs`; its body is now the
fn `the_split_reads_a_grazing_vertex`). The pin is main's text,
`φ 0.9 ψ 30° on the plane: the quadrature's pads 6.229681727698555e-7 +
5.014931258114549e-6 pass 4.000000000000001e-6`. At 1e-6 it passes
(nightly run 46817639255).

The cause is not bisected. Filed on QUAD with cert5's two pads, as
`work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps` (P1).

At 1e-12 the split passes its ceiling at `ψ atan 0.1` (`6.0887e-10 +
4.8795e-9 pass 4e-9`, probe run 47094980035), and the pin holds that too.
At 1e-6 the test is red on another stop: the ψ 3° split refuses, `2 section
ends found no partner`. That is the straddle GREEN's
`main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb` names for
the boolean, and it is not held here.

## Resolved (2026-12-15, `quad/pad-ceilings`)

Bisected to PR 7884 (`93f574113e`): its first parent passes, and 7884
reads the pads above to the last digit. Each half's pad is honest
against its closed form at every resolution down to `ε`. `pad_ceiling`
asked less than `pinned_resolution` promises, so it is gone, and each
half is read through `pinned_volume`, which panics unless the reading is
met. The 1e-12 pin is out
(`work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps`).
