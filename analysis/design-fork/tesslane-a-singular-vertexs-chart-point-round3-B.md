## For the orchestrator

**1. `Singular::Collapsed` is ordinary for the element as well as the azimuth rule. No third label case is needed: its label is none.**
- **What I checked** (by reading `decision.rs` on `9cc85e7b822`; nothing run):
  - `AzimuthRule::of` maps `(true, Singular::Collapsed)` to `Aperiodic`.
  - In `decide_joint_by`, `Aperiodic` falls to the `_ => 0` arm. The `u` integer is 0, with no marks and no `singular_turn`; only `OnSingularSet` calls `singular_turn`.
  - Then, since the chart is a spline, `spline_gap_closes` runs with `free = [false; 2]`. That is the `_` arm of the `match rule`; only `OnCollapsedSides` frees a channel.
- **What that means:** the joint's two images must meet in both channels, at the band. That is an ordinary joint: no side and no line.
- **Why it is not a side:** `Collapsed` is a property of the net (its whole `u` domain moves under the band), not of the vertex. A side along `u` at that joint would contradict the gap check that decides its element.
- **Consequence:** the branch's mapping of `Collapsed` to `Singular` is a defect, beside its mapping of `Sides(_)` to `Singular` where no side is walked. Under the recommendation both go away, because the kind is read from the label.
- **Unsure:** whether any reader meshes a whole-`u`-collapsed net through this path. I found no mesh-side handling of `Collapsed`.

**2. The clause sentence I would sign** (the other designer's sentence, plus my clause):
> A joint on the chart's singular set holds the singular line it walks there (two, round a net's corner), recorded with its element, and is a side of the loop along it: each image ends on that line, at its own coordinate along it, and the image's own value there stays readable beside that end.

**3. Showing "stored, or decided again at read" to Ev as a choice: fine.** Please add one sentence beside it, because it is the evidence on that choice:
> EMBED's read-time `Lift::joints` already disagrees with the decision it repeats, at the same band: it reads a joint at a collapsed side's point that walks no side, and a whole-`u`-collapsed net's joint, as singular, where `decide_joint` decided both as ordinary joints. Read from what was stored, the two cannot drift apart.

I still lean to stored (likely).

For Ev unchanged except the clause sentence in 2 and the sentence in 3.
