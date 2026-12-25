# Review: PR 11077, the ruling sweep on the value channel

Common brief: `briefs/reviewer-common.md`. Implementer's brief: `briefs/the-ruling-sweep-runs-on-the-value-channel.md` (this is the second of its two PRs). Row: `work/scalar/the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points.md`. Size M, a single full review.

**Frozen head `ca8adc54f8d`. It is stacked: the base is PR 11072's head, `53fed01e8d7`, and the change is `53fed01e8d7..ca8adc54f8d`**, about 250 lines, most of them in `crates/geom-brep/src/pair_section/{ruling,cones}.rs` and `pair_section.rs`. PR 11072 has a reviewer of its own: a fault that is already in its head is worth a line, and no more. Ratified: DL5.2 and DL5.3 in `crates/geom-core/README.md` (a place is evaluated on the value channel, and what leaves is a selection).

## Claims to falsify

1. **A cell's end is a place, and may read as one number of a box.** `Real::from_place` says: "a value that stands in for a moving quantity entered here would read as a constant of the box". The ends of the first cells are chosen freely. The ends of a cell that was refined onto a **root** (`Sweeper::settle`, `End::Cut`, a crossing's found angle, an apex pass) were found, and the root moves with the parameters. At `Sym` over a box, does a reading now decide something there that it may not? Look for a pose with a box of parameters, where the root leaves the cell inside the box, and compare with the head's base and with `f64` runs at the box's corners.
2. **Nothing else moved.** The body compares 2787 sections at `f64`, 7 at `Interval` and five swept poses at `Sym<Interval>`. Those are few for the last two. Sweep random pairs yourself (cylinder with cylinder, cone, sphere, torus; crossed, tangent, near tangent) at `Interval` and at `Sym<Interval>` on both trees, and compare results, refusals and the decision log.
3. **The projection drops nothing that is read.** `Branches::projected` sets `certificate: None` and says that no match reads one. Follow `ended_by` and what it calls. The same for the pose and the region that `cone_ruled` and the cylinder arm project: is any number read on one channel and compared with one from the other?
4. **The witness is the point that it was**, bit for bit, where the scalar carries no tangent: `Chosen::on` reads it again by `Cell::chosen`. That includes a cone pair's touch, and the divided sweep's sheets (`DividedCone`).
5. **A dual cannot be swept, by type.** Try to reach the sweep with one from every public door of `pair_section`. And does a dual reach `Chosen::on` at all in any row (a Boolean of duals whose guard meets a swept pair)? If one does, name it. If none can, say why.
6. **The new P1 row**, `a-sections-witness-is-placed-on-a-face-at-t-so-it-is-read-again-at-its-angle`: is what it says of `ops::place_witness` and of the operand bodies true? Is there a shorter way than the one that it states? One to weigh: the guard projects the operand's body to `T::Value`, key for key, where it needs one, since every record of a finished body was decided on values. What would that body lack?
7. **The wider bounds** (`T::Value: StoresFoot`; `ScalarLanes` on five functions of `topo`, `section_near` among them) cost no caller anything.
8. **The time** at `f64`: each sweep now copies its pose, and each carry its branches. Measure one section and one carry on both trees.

## Style lane

As the common brief. Look at the docs that said "at the sweep's scalar", "at `T`" or "as if it stood still", and at the two rows whose text the PR changes.

## Running things

`geom-brep`'s rows about sections, the re-valuation rows, `topo`'s `section_cert` rows, and the slow rows with a swept pair (`--ignore-default-filter`) for a few poses. The fast sets run in the lane, so do not repeat them. `CARGO_INCREMENTAL=0`, `CARGO_BUILD_JOBS=1` for `topo`'s and `sweep`'s test builds, a target directory for each worktree. Start long runs in the background and end the turn, so that messages reach you.
