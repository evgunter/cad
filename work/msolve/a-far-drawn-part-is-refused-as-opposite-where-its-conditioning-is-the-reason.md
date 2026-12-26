---
id: a-far-drawn-part-is-refused-as-opposite-where-its-conditioning-is-the-reason
kind: issue
title: A mate on a part drawn far from its origin is refused as opposite to its target where it could be placed
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**Run** through the Python API at ε 1e-9: a 10 mm block mated by its top
face to another's, opposed, with the orientation left at the identity, so
that the mated directions stand δ from opposite. `x0` is how far from its
own sketch's origin the block is drawn.

| `x0` | refused at | places from |
|---|---|---|
| 0 and 1 m | δ ≤ 1e-8 | 1e-6 |
| 500 m | δ ≤ 1e-4 | 1e-3 |

Two things follow.

- **Parts are refused that could be placed.** The block is 10 mm wide
  wherever it is drawn, and a turn about the mated point moves it by what
  its own size is worth. The arm is the part's reach from its *origin*
  plus the poses' distances from theirs (`mate::coset` `Arm::lever`, the
  crate's `// Unsourced lever:` pin), so 500 m of drawing offset is counted
  as if the part were that long.
- **The refusal names the wrong reason.** It says that the orientation
  "puts the copy's mated direction opposite to the mated one, where no
  least turn is decided". At δ 1e-4 the directions are decidedly not
  opposite. What fails is the conditioning: how far the turn's rounding
  moves what it carries, against the run's rounding reach. The recourse
  (write the orientation `x: +x, z: -z`) does work: with it the 500 m block
  places at δ 1e-4 and 1e-6.

**Which way it errs.** The arm bounds the part from above, so nothing is
placed that should be refused.

**Wanted.** The arm read about the point that the mate turns the part
about, over the part's own region, and a refusal that says which of the
two decisions it failed. The turn's image is stored as a motion about the
part's origin, so what the far origin costs the stored translation has to
be settled first: that is a length the motion does carry.
