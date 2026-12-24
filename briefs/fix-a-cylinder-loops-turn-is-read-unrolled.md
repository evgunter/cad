# Fix pass: a loop on a cylinder wall, read unrolled (PR 10675)

Two reviews of `24c96acb585`, `p` and `q`. **The bound `c`, the wave's arithmetic, the sense and every body held**: some 5,400 operations beside main, none wrong, 47 newly right. One MAJOR, which both found, each with a red row. Their rows are on `scalar/review-wall-turn-p` @ `8d4b8fd6748` (two; its next commit is a probe, not to be kept) and `scalar/review-wall-turn-q` @ `5e25358c4dc` (one). Take the rows, reworded as you like.

## 1. The closing is laid where the join puts it (MAJOR)

`chart_island_region` drops the plane's point, and `unrolled` starts the closing wave at the run's last vertex. Main placed it by the plane: `k = n·(origin − centre)/n_a`. A vertex may stand up to ε off that plane, and on a flank of slope `S` that moves the whole laid curve by about `ε·S` along the axis. So an island is read the wrong way, `Ok`, and the join then mints the chord from it, where main refused. No body is known that reaches it.

**The principle:** the curve that closes the region is the chord that the join mints, so it is the section of the wall by the plane itself, between the places that the minted chord is trimmed to. Those are where the vertices' feet fall on the section, and not where their azimuths do: on a steep flank the section at a vertex's own azimuth stands `ε·S` off it, and its foot within ε. Laid so, the gap from a vertex to the closing is an edge's gap like any other, and `p`'s second finding goes with it: a strip 1.2ε wide, closed by a steep plane that holds both its corners, is read `Ok`, since the 0.05 of closing between two corners on one ruling is charged no length.

- Carry the plane whole into `WallClosing::Section`, so that nothing is dropped in a pattern.
- `q` started the wave at the plane's height over the vertex's azimuth: its row went green and `p`'s second would not. `p` joined the wave to the vertices by sides of their own: both its rows went green, and three of `wall_rows` red, from sides of no length. Neither is the patch.
- Say in the module docs what the area makes of the gap between a vertex and its curve's end, for the edges as well: what bounds it, and why the sum may leave it out, or put it in.
- Then re-read what rests on the old laying: the comment in `flat_run_turn` and the one on `folds_back`, `chart_island_region`'s "exact closure is load-bearing", `WallClosing::Section`'s formula, `join.rs` at "closes along its section plane on its chart".
- **The class:** a curve that stands within ε of its vertices is taken to stand within ε of them all along, measured in one direction. Look at how the path reader's closing is laid on a sphere, a cone and a torus (`IslandReading::closed_by` and its callers), and say in the body what you found.

## 2. Rows that can fail

- **The promise row** gives the reader an island exactly on the wall, whose closing plane passes exactly through its corners. Give it vertices, and a closing plane, that stand off. Both reviews found this, and it is why the MAJOR was not seen.
- These changes leave every row green. Pin each, or take the code out:
  - the direction of an image's azimuth, `l.x.abs()` for `l.x`: no fixture has a section about the reversed axis;
  - `dropped` passed as 0: the spur row reads `measure()` and never the turn;
  - the sides run between the images' ends and not from vertex to vertex;
  - `l.y` left out of the wave: if no edge can have it, take the coefficient out;
  - the anchor `at`, its azimuth or its height set to 0. The body's table says that this reddens five and more: say which change did, or drop what is claimed for the anchor.
- `a_closing_of_no_length_refuses` also accepts `Ok(Positive)`. Name it for what it says.
- The body's table says that the closing read as a chord reddens the promise. It reddens two others.

## 3. What a body cannot reach

`LoopTurnWhy::Narrow`: a radius is decided positive on the band where it is minted, so past 10ε, and no body has a wall of 2ε. A public variant, a lever, a decision, an ending and a sentence of DESIGN describe a state that only a unit row makes. If every `Radius` comes by that mint at the body's own tolerance, take them out, and let the guard be an `unreachable!` that names the mint. If one does not, keep them and name the door.

## 4. Words, and small things

- `WallRegion::turn`'s doc: the distance is short by `1 − √(1 − 2ε/R)` of itself, not by up to `ε/R`.
- One sentence that says what holds a vertex within ε of its wall. `q` could find ε to its edge's end and ε from there to the wall, which is 2ε and another `c`; `p` read ε. Settle it at the code.
- `LENGTH_PIECES`: why 32. The two timings and the 176 readings: dated. `RingRunTurn`'s doc and DESIGN's paragraph: wrapped. `loop_winding.rs`'s header: "for every site that asks", though a spline chart is not read here.
- `Unrolled::chart` is an inverse chart map. If the kernel has a cylinder's already, use it, or say why not. The same of `WallClosing` beside `RunClosing`.
- `flat_run_turn` argues about walls in a function that planes share, from what another file does. Put the argument where the closing is laid and point at it.
- `scripts/gates/system-libm-scopes.counts`: the line for `wall_rows.rs`.

**Not to do:** `Wave`'s value, length and area stay where they are, though `props` has relatives of them.

## 5. The tracker

- Unit 6's part of the row gets a line: the later refusal ("a solid's volume could not be computed …: a face's contribution is undecided") names no face, place or size, and has no row of its own.
- `p`'s shallow slabs refuse 20 times with `classification invariant violated`, on main as here: 12 "a line whose ends straddle a plane face's plane", 8 "germ record without a clean In/Out transition". Those are defect refusals on ordinary input. Look for a row; if there is none, file one with a fixture (`shallow` in the probe at `aa884555319`).

## 6. Then

Merge main, run what your changes can break and what you had not run (`docs/prompts/ci-and-merging.md`), rewrite the body in place, and report. Say whether the two source-text rows in `live.rs` are red on that main without you. Leave the row's status alone.
