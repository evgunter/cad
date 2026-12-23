# PR 9896's fix pass (a set about a piece placed on a sphere, a ring torus and a cone)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/near-region-singular-charts`, PR 9896, head `f31b5c223c`. Merge `origin/main` first: `.config/nextest.toml` conflicts in the list and its comments; keep both sides. PR 9857 may land while you work: merge once more at the end if it has.

**The review**, approve-with-fixes with no MAJOR: `git show origin/analysis/reviewer-compare/embed-1222:analysis/reviewer-compare/embed/PR-9896-R1.md`. Read it in full; read no other file there. Its probes (`surface_stratum_rows::review_probes`) and its mutant switches (`PROBE_MUTANT`, `PROBE_OLD_BAND`) are on `embed/near-region-singular-charts-review-d7af7e` (f8a5bfd8f7). Take what you need, adapted; the branch does not merge.

No placement was found wrong. What is missing: two conditions that keep the cone sound are held by no committed row, and one sentence that argues for shipped behaviour is false.

## Rows

Each goes red with its condition dropped. Name the mutant and the row in the tracker's row.

1. **The cone's height is held to the WIDENED reach** (MINOR 1): `max(near.within, off)`, not `near.within`. The review's body: `cone_cap(0.5, 1.0)`, a 1e-4 piece at slant 2e-3, reach 1e-3, the station at slants 0.01, 0.05 and 0.3. With the mutant a set that holds the apex and the other nappe reads Inside: this is the one thing that keeps the station on the piece's nappe.
2. **`piece_off_plane` is from below** (MINOR 2). A piece whose height varies along it, so that the high end and the middle alone each differ from the low end.
   - The review could not kill the middle-alone mutant, since `piece_farthest_from_carrier` stands down first on a piece that crosses the apex plane. A direct row on `piece_off_plane` can: its value against the piece's sampled heights, on a line, a circle, and a spline.
   - Read whether `span_deriv` encloses over a crease; the review did not. Say which.
3. **The sampled row asserts a floor on what it placed**, inside and outside each, so a kernel that decides nothing fails it. Add what it draws nothing of: a cone's belt (the review built three), and a set that holds a sphere's pole. Keep it inside its present time.
4. At sine 0.85 any head that ends past the band passes, however short. Pin what it reaches, or say why nothing more can be asked.
5. The row that pins the reach check's refusal on a torus holds a cost in place: by the review's proof every ball cuts a sphere and a ring torus in one piece, so the check guards nothing there. Drop that pin. Leave the check, which the cylinder needs, and let the doc say which carriers need it, in a line.

## Sentences

6. **`placement_band`'s argument for the cone is false of one caller** (MINOR 3). `cell_region_lifted` clears the apex, not the apex's plane, so on a flat cone the door's nappe decision reads a height between ε and K·ε and does move with the band. The answers that moved are right. Write the argument that is true: my reading is that the nappe is the sign of the height of a point that lies ON the carrier, so a sign decided past any band that covers the reading's rounding is the true one, and the trim's error does not enter it. Check that against what the door is handed (`at_apex`, `nappe`), the narrowest band `placement_band` can hand it, and a face whose trim error is far under ε. If it does not hold at some width, that is code, not a sentence: tell me at once.
   - Pin it: the review's flat cones (`cone_cap(1.5, 0.01)` at slants 1.5e-8 and 1e-7; `cone_cap(1.5707, ·)` at 1e-4), each side against the closed form.
7. The same paragraph is the longest on the function. Cut it as you correct it. `foot_station`'s comment is longer than its code: cut it to what a reader needs.
8. `CELL_REGION_SINGULAR` now counts two readings on one row, against the file's own rule of one row a reading. Give the plane's its own.
9. The new docs that name the README's old text: nothing to do. I say in the PR body where its history was looked for.

## Code, small

10. `head_on` (`clearance.rs`) copies `on_body` and `head_of` (`part_distance.rs`), and the region door's closure now stands at five sites. Give the closure one home if that is a small move that leaves the shipped sites reading better; else file it, C or E. Do not grow this PR for it.
11. **The debug assertion the review reached** (`crates/topo/.../on_surface.rs`, "a curve's seam or direction lies in its own plane"; seed `CAD_FUZZ_SEED=0x99d330eab6071733` on its probe: cone 0.5, slants 1e-6 to 1e-3, turned). Reproduce it, and see whether main reaches it through `cell_region` on the same face. File it with the face written out as a fixture, P2 unless a release build answers wrongly there; then say so to me at once.

I do the PR body. Do not edit it.

## Checks

On your final head, once: the `ci` profile of topo, sweep and geom-core; the slow rows of the files you edit; the unit's rows with `cell_region`'s, `part_distance`'s and `rest_rows`' at ε 1e-6, 1e-9 and 1e-12; clippy with all features, fmt, `scripts/gates/`, `work.py lint`; the endpoint census by name (`cargo nextest run -p geom-core -E 'test(certified_endpoint_census::)'`).

**Marker:** `SURFACE STRATUM FIXED <head>`, then the common report, each item above answered by number. Then hold the head still.
