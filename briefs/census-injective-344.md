# EMBEDCORNER: the endpoint census reads injective.rs at 344 against its pin of 341 (P1, main red)

This is the same work as `briefs/census-injective-341.md` (PR 8827), one merge later. Read that brief and PR 8827's body first: they hold the method, the classes and the checks.

**Row:** `work/embedsmooth/main-red-endpoint-census-reads-clearance-at-67-and-injective-at-344.md`, filed by TESSLIE.
- Take only its `injective.rs` half. The `clearance.rs` half (67 against 65) is EMBEDWALK's: `work/embedwalk/main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus.md`.
- Do not close the row. Add a dated section saying that the `injective.rs` half is fixed by your PR, and what was found.

**Branch:** `embedcorner/census-injective-344`, from `origin/main`. Open the PR against main, with a title starting `embedcorner/census-injective-344:`.

## The work

1. **Attribute the three reads.** PR 8827 (`02a71cadfb`) pinned 341. Since then, `injective.rs` has changed on first-parent main in at least:
   - EMBEDSMOOTH's PR 8822 (`3bc4780c96`);
   - EMBEDCORNER's PR 8191 (`43746c1491`).

   Run the census binary against each first-parent merge's `injective.rs`, with the rest of the tree held fixed, as EMBEDSMOOTH did for 8188. Name the merge that adds each read.
2. **Disposition each read at its site,** exactly as in the 341 brief:
   - ask `is_certified()` and refuse where it does not certify; or
   - argue the read safe by one of the roster prose's classes.

   Lean towards asking wherever a read feeds a decision. If an ask would move a verdict, stop and report before going on. A read that is not 8191's is still yours to disposition here: the row is one count.
3. **Re-pin** the `injective.rs` row at what you reach, and add the reads to its prose in their classes.
4. **Mutant table** for each ask you add, as before. Note PR 8827's review finding S2 (`work/embedcorner/lens-runs-takes-a-raw-span-whose-cover-is-argued-only-in-the-census.md`): an argument that lives only in the census prose is weaker than one at the site. Where a read is argued safe, say so in a comment at the site too.

## Checks and operations

As in the 341 brief: the census itself; topo `injective::`, `tied_vertex` and `tier3`; the gates; fmt; clippy; `work.py lint`.
- **CI:** the census will stay red on the `clearance.rs` half, which is not yours. Say so in the CI section.
- **Builds:** foreground only; launch any job longer than 600 s `setsid`-detached and poll it in the foreground.
- **Commits:** under the default identity, with plain messages and no trailers.
- **Report** to the orchestrator: the PR number, the head, each read with its source merge and disposition, and the mutant table.

**Review tier:** single, on Opus. Reason: three reads, each argued at its site; the same shape as 8827.
