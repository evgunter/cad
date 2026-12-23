# Problem: a revolve's wall form is decided from values, and the door proves on it

**What needs deciding.** A revolve reads each straight leg of its meridian
from its two ends' values (`crates/sweep/src/revolve/axis.rs`,
`classify_segment`). Where the two ends' distances from the axis agree
within the band, the wall is built as a cylinder whose radius is its first
end's distance alone, while each rim keeps its own end's. `LineAxial` (a plane
annulus) and `ArcCenter` (a sphere, not a torus) are decided the same way.
Nothing records the reading. The coincidence door then reads that surface at
`Sym` (`topo::boolean::carrier_pair_decided`, through
`crates/editor-core/src/coincide/replay.rs`) and can report "structural" for a
bore whose two ends are two variables that only happen to agree. That proof is
wrong for the family: move one variable and the wall is a cone.

Decide what, as a final state, makes the door's answer about such a wall
right, and what the user is told about the agreement of the two ends, if
anything.

**Why it matters.** The `unproven-coincidence` lint is where a person learns
that a coincidence holds only by the numbers typed. A false "structural"
silences it. The same hole keeps the door from offering its one-variable edit
on revolved walls.

**Where to look.**
- `work/coincide/a-revolves-wall-classification-is-no-door-row.md`
- the pin `coincidence_door::a_wall_whose_two_ends_are_two_variables_is_not_one_radius`
  and `corpus::shaft_and_bearing::split_bore`, in `crates/editor-core/tests/`
- `coincide/replay.rs`: `one_cylinder`, `prove_row`
- `[coincidence.door]`. Two of its sentences bear on this and may pull
  apart: every coincidence the kernel infers from values is recorded at the
  door, and a reading that only chooses a cell's form (a lane choice,
  `[verdicts.consumers]`) infers no coincidence and records nothing. Say
  which this is and why, and whether the text should change.
- neighbours, for the class: `work/coincide/a-sweeps-result-cell-row-is-not-named-or-proven-by-the-document.md`,
  `work/coincide/the-coincidence-doors-construction-facts-have-no-one-source.md`.
  Ask where else a carrier's form or data is chosen from values and then
  read at `Sym` as though it were stated.
