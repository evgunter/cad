Review report, PR 10234

**Verdict: APPROVE-WITH-FIXES.** No wrong certificate and no wrong-side tie found at head e9df3ff6ee. The fixes are rows that do not pin what they claim, and docs that still state the one-vertex premise.

## Findings

**MINOR 1. The distance row brackets the counted distance only between 0.5× and 1.5×.** `across_rows.rs:155-172`. Mutants `Some(gap * 0.6)` and `Some(gap * 1.4)` at `tied_vertex.rs:760` both leave all 10 rows green. The lift is also only along the normal (z), which never moves the in-plane parting; no row offsets along the parting or the ray. Sure, demonstrated.

**MINOR 2. The lune's point-key arm is unguarded.** `tied_vertex.rs:737`. Dropping `point(v) == point(w)` from `one_point` leaves all rows green; the lune row's far ends are a recorded pair, never one point key. `is_none_or` → `is_some_and` at `:756` also survives (expected: unreachable on valid input). Sure, demonstrated.

**MINOR 3. Reader docs still state one point.** `injective.rs:3780-3878` (`tied_parted`'s proof: "the two sides meet only at the vertex", each side a graph holding slice 0), `:23037` (`held_to_ties`), `:18937` (`ties_between`). Step 4 and `held_to_ties` decide their own component at the plain band, without the gap. With two vertices the second side can start up to the gap behind the first and cross it at √(2·gap/Δκ). Demonstrated: r = 0.5 inside, second drum moved +0.9 ε along the parting: ties kept, wall–wall and wall–floor EMBEDDED, second rim 0.9 ε outside the unit rim at the vertex, rims truly crossing about 4e-5 m either side. Depth ≤ gap ≤ ε, so I read it as inside DESIGN's "conceded only within ε", but nothing in the docs says so, and it adds to the ε/(4K) already conceded. Sure on the run, unsure whether the sum is acceptable.

**MINOR 4. Design pages not updated.** `crates/topo/README.md:677-682` says the gate keeps beside tier 3's facts "each face's run from a tied vertex", now also the ties across. `census/ties.rs:1-5, 41-50` (module and `self_ties` docs) do not mention reading them. DESIGN [topology.tiers] calls a tie "a fact of the vertex". Whether extending it to a recorded pair needs Ev is the dispatcher's call. Sure, inspection.

**NOTE 5. The rays' difference is not counted** (the brief's question). `tied` (`tied_vertex.rs:123`) admits any sine not decided past the band, and `read_tie_off` subtracts only the gap. Demonstrated: sagitta 1.05 K·ε, second rim tilted 0.9 K·ε/arm about the touch, gap 0: tie kept, second rim 1.67 ε on the wrong side at chord 0.69 (right side at the arm); with a 1 ε offset as well, 1.62 ε at sagitta 3 K·ε. Same code as at one vertex, so not new. `tied_apart` re-checks slopes Zero (`injective.rs:3909`); `held_to_ties` does not. No certificate came of it: every near-equal-radius pair I asked refused on budget.

**NOTE 6. Claim 1 holds at the arm.** 8 partings (0.5 to 100 × K·ε) × offsets 0.3/0.9/1 ε × 9 directions (±parting, ±ray, ±normal, three diagonals): no kept tie on the wrong side at the arm, none within the band there. At 1.05 K·ε a 0.3 ε offset keeps, 0.9 ε does not. Demonstrated.

**NOTE 7. Claim 2 holds.** A pair is read once (records are deduplicated and ordered, one-cell records refused, `boolean/records.rs:277, 438`); reversed pair gives the same count; a self pair and far vertices give none (run). Other solids are filtered at `census/ties.rs:101-104`; point-key-only pairs never enter `pairs`. Three vertices with records u–v, v–w only: u–w unread, refusal only. Inspection except where marked.

**NOTE 8. Claims 3, 5, 6.** Equal circles keep none (row); `ties_across` adds no error and the census reads nothing of `across`. Graft drops `records` and `read_ties` re-reads (`rest_facts.rs:908`, `validate.rs:13031`); held or dropped record gives none (row). `read_tie` passes `None`, which is `decide_at_lever`. 157 topo tests matching record_ties, tied_vertex, self_touch, pinch, rest_facts, carry: all green at head.

**NOTE 9. Must-refuse rows refuse on a cut-short budget.** `across_rows.rs:283, 513`. Inside top–floor refuses `Budget{WitnessCells}` with and without the tie; the no-tie controls refuse `Budget{Pairs: 96}`. The comment says the gate's own budgets refuse alike; not shown. Demonstrated for FEW.

**NOTE 10. A reader missing from the body's table.** `injective.rs:23820-23827` refuses `SecondOrder` where a vertex's tie entry is empty; an across tie whose arm does not cross now creates that entry. Meaning unchanged. Inspection, likely.

## Style

- **(matters) Q6.** "Lens and horn readers: not passed" (`injective.rs:1318-1327`, body table) is a disclosed narrowing with no tracker row; the filed row is about point keys. A face holding both rims (a hole tangent to its outer rim) drops the tie from its own facts while its neighbour keeps it. Likely.
- **(matters) Q1.** `ties_across` is a second gatherer and pairer of sides beside `tied_vertex_errors` (`tied_vertex.rs:604-624` vs `:720-728`), with its own lune rule (`one_point`, far ends) beside `lune()` (same two vertices). `ties` and `across` are parallel maps every reader must chain (`injective.rs:1382, 1387`; `rest_facts.rs:1458`). The next reader of `ties` will miss `across`. Sure.
- **Q3.** `across_rows.rs:198` `assert!(body.vertices.contains_key(v))` is always true. Sure.
- **Q3.** `faces_tangent…` asks the no-tie control of one pair in six (`:499`). Sure.
- **Q2.** `Facts::of`'s comment (`injective.rs:1318-1321`) justifies the filter by what no body shows. Likely.
- **Q5.** The tracker row cites files without lines. Sure.
- **Q7.** `if !kept.contains_key(at) { insert }` then index (`tied_vertex.rs:763-768`); and the tie's `ray` is the first side's under both vertices. Unsure.

## Mutants (mine)
Killed: closed-edge exemption dropped (9 rows), `Facts::of` entry filter forgetting across (2), own-face ties passed (1). Survived: gap × 0.6, gap × 1.4, point-key arm, `is_some_and`.

## Ratings
- Idiom and structure: 3. Small and reuses the gap door, but a parallel gatherer and parallel map.
- Test quality: 3. Lifetime and reader rows go red; the distance and lune rows leave four mutants alive.
- Honesty of docs and comments: 3. Body and new docs are accurate on what I checked; reader proofs, README and census docs lag.

## Style questions exercised
Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly.

## Not checked
The whole fast sets and their red counts; any ε but the default; the slow tests the body names; the body's own mutant list; the tracker row's witness; gate budgets on the must-refuse rows; three-vertex and cross-solid cases by run; whether Ev ratified the tie-of-a-vertex wording. Scratch: `crates/topo/src/tied_vertex/r10234-probe.rs` in my worktree, uncommitted.
