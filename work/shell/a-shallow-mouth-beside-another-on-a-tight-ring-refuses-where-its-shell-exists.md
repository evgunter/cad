---
id: a-shallow-mouth-beside-another-on-a-tight-ring-refuses-where-its-shell-exists
kind: issue
title: A bar across a ring with a small hole refuses to shell where the inset opens the pocket between them
status: open
opened: 2026-12-29
priority: P2
cost: H
---


Found by `shell/thin-loops` while it looked for a mouth that vanishes. Lengths
are in mm. A ring of tube radius 5 whose spine has radius 5.6, so its hole is
1.2 wide, joined with a bar of radius 2 right through it. The bar's axis passes
`low` above the spine on one side of the ring, and on the other its lower side
goes `bite` into the tube's top, where it makes a shallow mouth of its own.
Walls inset by `t` keep that mouth while `t` is under half of `bite`: the tube
falls by `t` and the bar's side rises by `t`.

| `low` | `bite` | Shells at `t` | Refuses at `t` |
|---|---|---|---|
| 0 | 0.4 | | 0.1 |
| 0 | 1.0 | 0.1 | 0.25 |
| 0 | 2.0 | 0.1, 0.25 | 0.55, 0.9 |
| 1.5 | 1.0 | | 0.1, 0.25 |
| −1.5 | 0.4 | 0.1 | |
| −1.5 | 1.0 | 0.1, 0.25 | |

Each at four places of the bar's seams, two with one seam and two with two. Which
of two refusals comes turns on the seams:

- `VertexDisagreement`, by 2.18 to 4.56: 2.23 at `bite` 0.4 and `t` 0.1;
- `EdgeSection` with `SectionVerdict::BranchesPart`.

A bar of radius 3 with `low` 0 shells at `bite` 0.4, 1.0 and 2.0, up to 0.55,
and at 2.0 and `t` 0.9 refuses `CornerSection`, `NoRoot`. So it is not one ring
or one wall. None of these builds a wrong body.

**Why: the inset joins two loops of the crossing and parts them again
otherwise.** As drawn, the bar's wall is outside the ring in three pieces: its two
ends, and a closed pocket in the ring's hole, beside where the bar bites. So the
walls meet in three loops: the far end's, a long one, and the pocket's. Inset, the
tube is thinner and the bar narrower, and past some thickness the pocket opens into
an end. There are two pieces outside then, and inside the ring a band and an island.
There are three loops still, but the long one and the pocket's have become the
band's and the island's. The offset keeps every edge and gives it a new curve, so it
has no way to this shell, and both refusals are of its trying. No loop is taken for
another.

Known by sampling the bar's inset wall against the inset tube, with no kernel in it,
and counting the pieces, at 0.01 along the bar and a quarter degree round it:

| `r` | `low` | `bite` | `t` | Pieces outside | The shell |
|---|---|---|---|---|---|
| 2 | 0 | 0.4 | 0.1 | 2 | refuses |
| 2 | 0 | 1.0 | 0.1 | 3 | shells |
| 2 | 0 | 1.0 | 0.25 | 2 | refuses |
| 2 | 0 | 2.0 | 0.25 | 3 | shells |
| 2 | 0 | 2.0 | 0.55, 0.9 | 2 | refuses |
| 2 | 1.5 | 1.0 | 0.1, 0.25 | 2 | refuses |
| 2 | −1.5 | 0.4 | 0.1 | 3 | shells |
| 2 | −1.5 | 1.0 | 0.25 | 3 | shells |
| 3 | 0 | 2.0 | 0.55 | 3 | shells |
| 3 | 0 | 2.0 | 0.9 | 2 | refuses |

The parts themselves have three each. A ring and a bar drawn already inset are
refused by the union too, in each pose of the first eight lines that refuses here
(`PairRefusalSite::InteriorLoopGuard`: the island crosses no seam), so those have no
kernel volume to hold a shell to.

**The small half**: a refusal that says so, that the walls' crossing changes its
shape under this wall and a thinner one keeps it. **The whole** is an offset that
lays new edges on a wall, which
`work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md` wants too.
Not measured with whole sections read (PR 12209), which changes which loops are
seen and not how they join.

## Done when

Each body above shells to a volume the kernel does not produce, with a row, or
the row says why its shell does not exist.
