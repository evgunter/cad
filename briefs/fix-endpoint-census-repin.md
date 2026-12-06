# Fix: main-red, the endpoint census in clearance.rs and injective.rs (P1, cost E)

Row: `work/embedchart/main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95.md` (on main).
Discipline: `briefs/trace-then-fix-common.md` on `embedchart/briefs` binds.
Branch: `embedchart/endpoint-census-repin`.

## The failure

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` reads:
- `clearance.rs` (71, 20) against the roster's (65, 20);
- `injective.rs` (294, 95) against the roster's (292, 99).
The roster was last pinned by PR 8309. The suspects are our PRs 8336, 8348 and 8328, possibly also EMBEDCORNER's 8433 and later merges. Re-measure on current main first: the numbers may have moved again.

## Do

1. For each new read, find the PR and site that added it.
   - Disposition it in the roster note by its class, or put it behind an `is_certified()` ask.
2. **The four `injective.rs` reads that stopped asking `is_certified()` (99 → 95) matter most.**
   - For each: was the ask removed (by whom, and why), or was the read moved or merged?
   - If removing an ask lost a soundness check, that is a bug: fix it (restore the ask, or prove the site safe) and say so.
   - Do not just re-pin.
3. Move the two roster lines and their notes to the new counts.
   - Keep the notes accurate: they list the asking sites by name.
4. Close the row in the same PR.
   - Frontmatter: `status: closed`, `closed:`, `pr:`.
   - Body: a "## Closed" section.

`clearance.rs` is EMBEDWALK's: if you change code there (not just the roster), log it in `work/embedwalk/log.md`.

Open a PR. Report via send_message to "@parent", with the per-site table. I will run one Opus reviewer before merging, or merge directly if the change is roster-only.
