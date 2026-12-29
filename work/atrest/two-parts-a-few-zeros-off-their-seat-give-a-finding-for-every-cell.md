---
id: two-parts-a-few-zeros-off-their-seat-give-a-finding-for-every-cell
kind: issue
title: Two parts a few zeros off their seat give a finding for each pair of cells, and none says that the parts are nearly touching
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the reviews of `atrest/seats-that-share-a-rim`, run.

**The scene.** A plate `4 × 3 × 1` with all four corners rounded, and a like one
on it that stands 5 ε off its seat, which is in the band's gap: neither a touch
nor clear. The at-rest check has 63 findings. Each is a pair of cells that is
too close to call, and none says what a person has to know: that the two parts
are nearly touching all over one face, by how much, and that moving one by that
much settles all of them.

Two planes in the band of each other are one finding
(`crates/topo/README.md`, *Pairs that cannot be read*), and that finding takes
in what the sweeps find of the cells of its pair. What is left over is each
curved wall, each arc of a rim and each corner of the one against those of the
other.

What is wanted is one finding for the two parts, which gives the gap and which
two faces it is between, with the rest under it or left out.
