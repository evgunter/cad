# Brief: main red, the endpoint census pin on injective.rs (P0, cost E)

Row: work/embedchart/main-red-the-endpoint-census-reads-421-in-injective-against-a-pin-of-417-after-pr-9422.md
Branch: embedchart/census-pin-injective (from current origin/main).

## The red
`geom-core` `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` (slow=true) reads `crates/topo/src/injective.rs` above its roster pin (417, 176) in `crates/geom-core/tests/certified_endpoint_census.rs`.
- PR 9422 (spiric exit) added four endpoint reads in the spiric cap's closed form: `(radii[0] - radii[1]).lo()`, `radii[1].lo()`, `ha.lo()`, `ha.hi()`.
- PR 9443 (fat bar, merged 2026-12-16 at e905b93a7a) may have added more: `next_image` reads `(span.0.lo(), span.1.hi())`, `Form::psi` now takes an Interval with `iv` at one caller, and `run_zero` uses `pieces_of`.
- Measure the count on current main first; do not assume 421.

## Do
1. Run the census on current main and record the injective.rs count.
2. For each read added since the pin was last right (PRs 9422 and 9443; `git log -p` on injective.rs from the pin's commit), say at its site either:
   - that it asks `is_certified()` by name, or
   - why the endpoint is safe there, argued in one sentence at the site (the census's roster-note convention; read the file's header and a few neighbouring rows' notes first).
   - If one is NOT safe (a decision taken on an uncertified endpoint), stop and report it to @parent before fixing; that is a soundness finding, not a pin move.
3. Update injective.rs's roster note and re-pin the row at the new count.
4. Close the row (status closed, closed: date, pr:, and a "## Closed" section) and add a log line to work/embedchart/log.md.
5. Run the census green, plus topo lib under the ci profile; clippy and fmt clean; `python3 scripts/work.py lint` ok.

## Scope
Only the injective.rs row and the reads' site comments. Other files' rows belong to their owners. Do not touch work/ outside work/embedchart/.

Open the PR, wait for gate ok, and report to @parent: the counts before and after, each read and its disposition, and the head sha. Do not merge.
