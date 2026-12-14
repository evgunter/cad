---
id: the-tours-certified-run-holds-twelve-gigabytes-in-the-one-link-chains-sym-evaluate
kind: issue
title: The tour's certified run holds 12 to 13.6 GB in the 1-link chain's Sym evaluate
status: open
opened: 2026-12-12
priority: P2
cost: M
---


Measured by probe 6 (M31b, 2026-12-06, alone on a 4-core 15 GB box; dev
build, opt-level 1; peak = VmHWM sampled from /proc), on `f0f65e15e3`, a
tree with no read-door code:

- `demo-tour certified` (feature `probe-box-arm-off`): peak 13.59 GB, 584 s.
  The plate study stays under 0.84 GB; the chain table's 1-link `Sym` row
  alone takes it to 12.3–12.9 GB, the later rows hold 11.1–12.4 GB, and
  the peak falls in "the drive at 1 link over the whole study".
- `demo-tour probe6 1` (one arm-off `Sym` evaluate of the 1-link chain,
  then the pins): 11.78 GB, evaluate 62 s. `probe6 4` (the 4-link chain):
  6.96 GB, evaluate 44 s. So the memory is in the arm-off `Sym` evaluate of
  the 1-link chain document and does not grow with links; nobody has
  traced why one link is heavier than four.
- The read door (PR 8459 at `a34ecfd3fc`) adds 0.63 GB at 1 link and
  1.02 GB at 4 links; it is not the cause.

On a box with 13 GB available the certified run dies wherever its RSS
crosses the limit; three lanes read that as an OOM in their own change.
Wanted: where the 1-link evaluate's memory goes (what is retained, and
whether it is retained per node, per leaf or per session), and then
either the fix or a statement of the run's floor.
