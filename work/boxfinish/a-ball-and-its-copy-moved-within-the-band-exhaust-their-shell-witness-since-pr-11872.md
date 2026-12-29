---
id: a-ball-and-its-copy-moved-within-the-band-exhaust-their-shell-witness-since-pr-11872
kind: issue
title: A ball united with its copy moved within the band exhausts its shell witness since PR 11872, where it built
status: open
opened: 2026-12-28
priority: P2
cost: M
---


## What

`curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` (`crates/sweep/tests/curved_copy_against_itself.rs`, slow set), at every ε: a ball against its copy moved half of ε along `y` (5e-10 at the default ε, 5e-7 at 1e-6, 6.85e-13 at the least), `A ∪ B`, should build. It refuses `ShellWitnessExhausted { operand: A, shell: .., on_boundary: 3, in_band: 0, open: Witnesses(None) }`.

Since BOXFINISH's PR 11872 (`54ac6a5f55e`, "a shell with no point off the other is asked beside its edges"; green at `a02d7165169` just before it). Bisected locally by GREEN lane B over main's merges from the 12-27 nightly's `654cfd53fa`, at the default ε. The PR does not mention the row, so it is not re-blessed; the row is pinned at main's reading at every ε (GREEN lane B, round 13).

## What would close it

The PR asks a shell with no point off the other beside the lines along which it can leave the other boundary. A ball against its own copy a half ε away has every point on the other's boundary and no edge to leave along, so the new ask may find nothing where the old one built. Either the union builds again, or the refusal is the right answer within the band and the row states it with the PR's reason.

## Halves of a torus with themselves (2026-12-29, `splice/torus-halves`, PR 12141)

A half of a torus cut by a plane through its hole, united with itself or met with
itself, unmoved, refuses the same way: `ShellWitnessExhausted`, 12 witnesses on
the boundary and none in band. Read at 1e-9, the torus about `y` cut at `x = d`:

- radii 1.02 and 1 (nearly a spindle), `d` 0.01 and 0.019, both halves;
- radii 2 and 0.05 (thin), `d` 1.94, both halves.

At radii 2 and 1 the same operations build. Main refuses all of them earlier, at
the two copies of the cut edge. At `Interval` the half of the torus of radii 2 and
1 at `d` 0.5 refuses so too, against its copy moved by half of ε along `y`.
