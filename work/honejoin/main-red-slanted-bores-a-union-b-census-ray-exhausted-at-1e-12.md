---
id: main-red-slanted-bores-a-union-b-census-ray-exhausted-at-1e-12
kind: issue
title: Main red: the 3° slanted bores' A ∪ B reads tier 3′ CensusUnsupported RayExhausted at ε 1e-12, outside its pin
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P2
cost: M
---

Found by SPLITDOOR (`splitdoor/cone-apex-boolean`, PR 6266) running its
edited rows at three ε. Red identically on main `3a672b604`.

## What

`CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E
'test(slanted_bores_build_every_operation_one_difference_pinched_to_itself)'`
fails. The row (`crates/sweep/tests/bisector_nodes.rs`) is pinned red
at 1e-12 on one finding only, the 3° pose's B ∖ A exhausting its probe
ray (`work/tang/main-red-slanted-bores-b-minus-a-exhausts-its-probe-ray-at-1e-12.md`).
It now stops earlier, at `bisector_nodes.rs:1287`:

    3° (A, B), ∪: 3′ Err([CensusUnsupported { subject: Entity(Face(FaceKey(7v13))), cause: Containment(RayExhausted) }, … FaceKey(8v9) … FaceKey(9v3) … FaceKey(11v3) …])

## Where to look

The same ray exhaustion as the tang row, read by tier 3′'s census on the
union instead of by the pieces probe on the difference: likely one root.
Add the union's finding to that row, or widen the pin, once the root is
read.

## Behind a volume refusal (GREEN, 2026-11-14)

From PR 6466 (`sectarms/cylinder-node-listing`, merge `c053873aa`) on,
every cell of the 3° pose refuses its volume at ε 1e-12 (`ResultInvalid
{ NotFinished { VolumeUncomputable } }`, `props_chart_junction_closed`),
A ∪ B included, so its tier-3′ census is never reached. Its first parent
`6775be78c` still stops at this row's census finding. Whether the census
finding stands is unmeasured behind that refusal, not gone. The volume
refusal is NEARPOINT's
`work/nearpoint/a-cylinder-circle-and-a-chart-junction-escalate-in-band-at-1e-12.md`.

Moved from FLUSH to HONEJOIN on 2026-11-20, by `git mv`, when FLUSH merged into HONEJOIN: FLUSH held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Closed (2026-12-24, tracker clean-up): fixed

PR 8835 took away the volume refusal that hid this finding, and `slanted_bores_build_every_operation_one_difference_pinched_to_itself` then passed at ε 1e-12 with its pin lifted, every cell of every pose built, A ∪ B included. The measurement is recorded in `work/nearpoint/a-cylinder-circle-and-a-chart-junction-escalate-in-band-at-1e-12.md` ("The junction half closes"). The row carries no 1e-12 pin today.
