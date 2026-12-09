# Review: PR 8827 (`embedcorner/census-injective-341`, head `2676caff33`)

Correctness lane (the five claims), then the style lane
(`docs/prompts/reviewer-style-lane.md`). Base checked: main `f8ae30263e`.

## Correctness

**C1. Each span comes from `boundary_of` / `certified_lift`: holds (sure).**
- `Rim::arc` is built in one production place, `crates/topo/src/clearance.rs:4554-4559`.
  It sits inside `boundary_of`'s `certified_lift` closure (`clearance.rs:4417`), with
  `span = (lift.of(t0), lift.of(t1))` (`clearance.rs:4549`). `certified_lift`
  (`clearance.rs:4162-4172`) returns `None` if any crossing refused, so no face whose span ends
  failed to certify gets a `Boundary`.
- The one other production `Rim` constructor, `posed_boundary` (`injective.rs:5055-5057`),
  copies `arc` unchanged. Every other `Rim {` / `Boundary {` literal in `injective.rs` is
  under `#[cfg(test)]` (from 18000 on).
- Caller paths:
  - `lens_leaves`' `o` comes from `b.edges.get(c.other)` in `present_line_corner`
    (`injective.rs:10859`, call at 10991) and `present_plane_corner` (`injective.rs:11065`,
    call at 11129). The plane path passes `h.in_frame(...)` but the same `o`, so the same span.
  - `lens_graph`'s `e` comes from `piece.boundary.edges` (`injective.rs:12637-12640`).
    It reaches `lens_leaves` with that same `e` (`injective.rs:12664`).
  - `far` in `lens_graph` (`injective.rs:12644`) is a `VertexKey` from `far_end`
    (`injective.rs:12232`). It picks an end and makes no value.
- `lens_runs`' `far` is `pieces[*run.last()?]` (`injective.rs:12773`), and `pieces_of`
  (`injective.rs:12960-12974`) cuts the span at f64 points. Adjacent pieces share each
  bound bit for bit, and the last bound is `t1` exactly. These cut points are a chosen
  subdivision, not an estimate of some true value. The returned run
  `[span.0, far.hi()]` / `[far.lo(), span.1]` (`injective.rs:12775-12776`) is exactly
  the union of the run's pieces, and nothing widens, clips or re-derives it on the way.

**C2. No read feeds an uncertified decision: holds for what the census is about (likely).**
I found no read that decides on a bracket that might not have certified.
- `end.pick(span)` does feed decisions:
  - `on_vertex` (`injective.rs:12538-12541`);
  - `leaving` → `lens_bends`' slope `decide` (`injective.rs:12568`, `12742-12749`).
- The `lens_runs` intervals feed `deriv2` → `definite_as` (`injective.rs:12751-12756`).
- Every value they read is a bound of a certified enclosure. The runs are outer hulls, so
  enclosures over them only widen. See **N1** for a separate, pre-existing point-versus-
  enclosure issue that class (2) does not raise and the census does not measure.

**C3. The empty mutant table is honest: holds (likely).** No path reaches these reads on
a span that `boundary_of` has not certified (C1), so an `is_certified()` ask would hold on
every reachable face. A row that reds without the ask cannot be built.

**C4. The count and the prose: holds (sure).**
- I ran the census on the head:
  `cargo nextest run -p geom-core --test all every_production_endpoint_read`. Its
  left-hand side reads `("crates/topo/src/injective.rs", 341, 117)`, which equals the new pin.
- The census file's diff is 8 lines: the pin `335 → 341` and class (2)'s prose
  (`certified_endpoint_census.rs:835`, `866-869`). No other roster row moved, and
  `crates/` has no other change.
- The six reads are named in class (2)'s prose with per-function counts, (2)+(2)+(2).
  That count form is the one the `clearance.rs` row uses (`:813`), but it is new to this
  row; see S3.

**C5. CI: holds (sure).**
- Main `f8ae30263e`: I ran the census in a worktree. It reds on both
  `injective.rs` (341 against 335) and `clearance.rs` (67 against 65).
- PR head:
  - Locally, the census reds only on `clearance.rs` (67, 20) against (65, 20); the
    `injective.rs` row matches.
  - Hosted job `test (kernel)`: one FAIL, the census, on the clearance pair. The other
    1416 tests pass; `gate ok` fails only because of it.
- The clearance red is EMBEDWALK's
  `work/embedwalk/main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus.md`.
  Its 2026-12-09 section re-states the pair as 67 against 65 after PR 8821. The red is
  not this PR's: this PR leaves `clearance.rs` and its row untouched.

**N1 (NOTE, pre-existing, unsure).** `End::pick` on the lifted span's outer ends treats the
end of an enclosure as the vertex's parameter.
- The reads are `lens_leaves` `injective.rs:12528`, `12538`, `12568` and `lens_graph`
  `injective.rs:12645`.
- On an `f64` body the lift is a point, so this is exact.
- On a body held as enclosures, `lift.of(t0)` can be wide. `h.at(at(lo))` and
  `carrier.deriv(at(lo))` are then values at a point beside `t0`, not enclosures of the
  value at `t0`, and both feed a decision (`on_vertex`, the slope `decide`).
- The band most likely covers the difference, but no argument says so. The same
  convention is already accepted for `graph_pieces` and `present_curved_as` ("an arc's
  outer ends"), so this is a class, not this PR's instance.
- I did not establish whether a lens reading is reachable on an `Interval`-witness body.

## Style

Questions exercised: Q1 (`lens_runs` against `walk_from_vertex`), Q2, Q3, Q4 (grep for
the old 335 pin), Q5 and Q6. Q8 was partial: `injective.rs` is about 52k lines, so I read
the whole lens section (`injective.rs:12475-12790`) and the `boundary_of` path, not the
whole file.

- **S1 (likely, pre-existing from 8188).** `lens_graph`'s far-vertex `on_vertex` check is vacuous.
  - The far vertex's `point` is made from the same curve evaluation that `lens_leaves`
    then compares it against. `lens_graph` builds it as
    `shifted(h.at(at(End::of(e, far).pick(span))), k)` (`injective.rs:12645-12647`).
  - `lens_leaves` recomputes `start = h.at(at(end.pick(span)))` for that vertex and checks
    `on_vertex(shifted(start, k'), point)` (`injective.rs:12538-12541`). That compares the
    value with itself.
  - The far vertex's stored position (`b.vertices`) is never consulted on this path. The
    line-corner and plane paths pass an independent point (`point(vm_far)`, `[at(vx), …]`).
  - So on the graph path the check can't fail. Whether something else covers it, I could not tell.
- **S2 (likely).** Class (2)'s safety lives only in the roster prose, not at the sites.
  - `lens_runs` takes a raw `span: (f64, f64)` (`injective.rs:12695`), and its unit rows
    already pass a hand-made `(0.0, TURN)` (`injective.rs:51877`, `52179`).
  - A future production caller handing it a span not from `boundary_of` would get the
    class's cover silently. The census would not move, because the read count is unchanged.
  - The closed issue's own Fix said "argue each safe at its site", but this PR argues them
    only in the census file. Class (2)'s other members (`graph_pieces`,
    `present_curved_as`) have no site comment either, so this is the row's convention:
    a class finding, not this PR's.
- **S3 (sure, trivial).** One sentence of the row's prose now mixes counted and
  uncounted names: `graph_pieces`, `present_curved_as`, `lens_leaves` (2),
  `lens_graph` (2) (`certified_endpoint_census.rs:867`). Every other entry in the
  `injective.rs` row is uncounted.
- **S4 (sure, not this PR's).** EMBEDWALK's row id and title still say "73 against 71",
  while its body and the tree say 67 against 65. Anyone matching the red to its row by
  numbers will miss it.
- **S5 (unsure).** Q1: `lens_runs` and `walk_from_vertex` (`injective.rs:12693`, `12846`)
  are a near-parallel pair, and the doc at `injective.rs:12687-12691` discloses it. This
  is pre-existing and not touched here; I record it only because the census row now names
  both families.

## Verdict

**MERGEABLE.** No blockers. C1–C5 hold. N1 and S1 are pre-existing (PR 8188) and do not gate this re-pin.
