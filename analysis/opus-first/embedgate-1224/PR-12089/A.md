

**Verdict: APPROVE-WITH-FIXES.** I could not get a wrong certificate, a valid body newly refused, or a changed `f64` answer. The fixes are one missing row, one gap in the soundness text, and some docs.

"Base" below means this head with `Rests` switched off at run time, not a build of the merge base. All line numbers are at the frozen head.

## Findings

**MINOR 1. No row holds `conic_off_plane` to being a bound** (`crates/geom-brep/src/pcurve_cache.rs:14248`). Sure, demonstrated.
- Reading the height at the span's midpoint alone (`value.abs()` for `first_degree_sup`) leaves all four `held_edge_rows` green, along with 106 `topo` rows picked by name and my pins, including three like the PR's upright and 0.3-turned ones.
- `geom-brep` has no row naming the function. The body says the bound exists because samples bound nothing between them, and that is the property nothing guards.
- The PR's nine mutants do not include this one.
- The bound itself is right. Over 360 circles and ellipses at `Interval` (tilts, lifts, spans to a full turn) it dominated 4,001 samples each, at most 2.5 times loose.

**MINOR 2. `Rests`'s argument does not hold as written for a sphere read in a pose** (`injective.rs:6086-6105`, `:6148`, `:11610`). Sure for the number, demonstrated in a fixture; likely for the reading.
- `posed_boundary` clones the stored chart's facts, and `off` accepts any `Map::Chart`. So the envelope read is the stored row's, while the side is the pose's line.
- I used a sphere pie whose shared circle's plane is 0.9 ε off the centre, with the separator another 0.9 ε away. The pose about the other circle reads the edge as a meridian through the centre.
- The side's value is −1.8 ε. The held sum is 0.9 ε (stored envelope 4e-15), and the side is signed. Base refuses it.
- With the same 1.8 ε carried by `off_plane` alone, it refuses.
- I don't read this as a false certificate. The true rim is 0.9 ε off the plane, which is all that tier 3 conceded.
- But "the rectangle's side is past the image's line" and "meets the image inside the rectangle" are not established there. The rim may lie up to ε outside the pose's rectangle.
- The doc should argue the pose, or `off` should refuse one. No row covers it.

**MINOR 3. The proved-zero step has no row, and its stated reason is wrong on the bodies I tried** (`pcurve_cache.rs:14258-14261`). Sure, demonstrated.
- The body says that for a cap whose height moves, the bound's end "is as wide as the box".
- With `proves_zero` disabled, the held sum on a height-boxed pin (±1e-6) is 4.8e-15. The largest over pins and frustums is 1.2e-10, on the frustum's radius, and it is the same with the step on.
- Every verdict was unchanged. The step may matter for a wide turn, where the sum grows with the box (5e-12 at ±1e-6). Either pin a case that needs it or correct the reason.

**MINOR 4. `rest_facts.rs`'s module header is stale** (`:1-31`). Sure, by inspection.
- It lists every fact kept. The two new ones, conic bounds and image certificates, are missing.
- "The last three keep … the residual the check decided" does not describe them either. `off_plane` is a bound that no check decided.

**NOTE 5. The README is now incomplete** (`crates/topo/README.md`, "The embedding question"). Likely, by inspection. It says the shared edge's own error "is held within ε separately". This PR sums the edge's two errors and decides the sum once, which is stricter, and the README says neither that nor how a family is read. `sign_on`'s own doc ("read over the side (`InjectiveRead::OnShared`)") omits the second reading too.

**NOTE 6. "What it does not reach" is short.**
- *Non-coordinate rims*, such as a tilted elliptical cap: these are `Zero::Curve`, which `off` never reads. Sure, by inspection.
- *A full-round rim tangent to its caps*: with the PR it still spends 2,048 pairs over radius at ±1e-9 and ±1e-6, over turn at both, and over placement at ±1e-6. Demonstrated; base not run on it. The edge is a seam, so the carrier arm is probably barred.

**NOTE 7. The sum is conservative.** Sure, demonstrated. A wall slid along the cap's plane by 0.6 ε does not move `ψ`, yet it counts in full beside a cap 0.6 ε off. Such a family refuses, as at base.

## The claims

1. **Rim and side: holds in the stored chart.**
   - `move_side` puts the rectangle's side at the line's outward bound, even outside the cell, so every member's rim is inside.
   - `ψ` is strictly monotone across it, so a face point off the rim is off the plane, whichever side of the rim it is on.
   - `on_edges` is read with no cut conceded, so the side does not run past the edge.
2. **Bounds: hold for coordinate-line rows.** The envelope is a certified upper end, capped by its verdict. `proves_zero` reads no registry, bracket or value. A slit takes the greater of its two rows.
3. **One ε: holds through production `topo::geometric` and `embedded`** on a pin with its cap or wall restated.
   - With the height boxed: 0.6 + 0.6 (either sign), 0.95 + 0.3, 0.3 + 0.95 and a cap over [0, 0.6 ε] with the wall at 0.6 ε all refuse. 0.6 alone on either, and a cap over [0, 0.95 ε], embed.
   - With no box they all embed by value, as at base.
4. **Where asked: holds.** Caps over [0, 1.1 ε], [0, 1.5 ε], [0, 3 ε] and [−1.1 ε, 0], and walls 1.1 ε and 1.5 ε off, are refused by tier 3, so no facts exist to misuse. `moved` and the graft carry both new maps.
5. **Nothing else changes: holds.**
   - No image is kept at `f64`.
   - A plate of 900 bores (2,712 edges) validates in 4.5 to 5.3 s at `f64` and 19 to 20.5 s at `Interval`, kept or not, with no measurable memory difference.
   - That is the image certificates alone. The conic bound ran in both.
6. **Bodies**, boxed over radius, height, placement and turn, at ±ε and ±1000 ε:

| | base, ε 1e-9 | PR, ε 1e-9 |
|---|---|---|
| pin, bore through a block, frustum | 23 of 24 boxed cases that split or refuse at some width are read worse than the PR or alike | all embed, 0 splits |
| stepped shaft | refuses radius, height and placement at 1e-6, and height at 1e-9 | the same cases embed, 0 splits |
| hemisphere, radius ±1e-6 | budget | embeds, 7 splits |

   In plain terms for the first row: base spends its budget on most boxed cases at ±1e-6 and on several at ±1e-9, and no case embeds at base and refuses with the PR.
   - At ε 1e-6 and 1.37e-12 I ran the PR side only, on pin, bore, frustum and shaft. Every body that built embedded with no split. Five ±1e-3 cases at ε 1e-6 do not build.
7. **Mutants.** Red as they should be: `on_edges` ignored, each number held to its own ε, the held reading asked before the value. Surviving: the bound read at a sample (MINOR 1) and no proved zero (MINOR 3). Switching `Rests` off leaves the `topo` rows green, since they pass it in directly, so only the `sweep` pins hold the wiring.
8. **Tracker.** The two filed rows state measurement and conjecture apart, and the notes on EMBED's rows are accurate about which facts exist. I did not reproduce their numbers.

## Ratings

- **Idiom and structure: 4.** It reuses `read_in_turn`, `Carries` and the kept-facts pattern, and changes one arm.
- **Test quality: 3.** The `held_edge_rows` are sharp and state what turns them red, but the new bound and the proved-zero step have none.
- **Honesty of docs and comments: 4.** The limits and the unrun suites are disclosed. The "wide as the box" reason and the stale header count against it.

## Style

- **`off_plane` names two things** (`rest_facts.rs:295`, `injective.rs:1444`). In `Tier3Facts` it holds conics only, beside `on_plane` for lines. In `Facts` it holds both. *Matters most.* Likely.
- **More is kept than is read** (`rest_facts.rs:299`). The whole `RowCertificate`, with its support `Arc`, is kept in a `Vec` per edge. The one reader takes the greatest `envelope()`, an `f64`. Sure.
- **`conic_off_plane` returns `Result<_, Infallible>`** with an "Errors: None" section, so its caller writes `let Ok(off) =`. Likely.
- **The justification outweighs the code.** `Rests`'s doc is about as long as its two methods, and it is where MINOR 2 hides. Likely.
- **Small mismatches.** The body says the pins' row takes 10 s and `nextest.toml` says 15.8 s. `held_edge_rows.rs:4` is badly wrapped. Sure.

Questions exercised: Q1 to Q8. For Q1 I read the touched area and did not run the brief's two searches.

## Not checked

- A real merge-base build.
- A body with a tilted elliptical cap (inspection only).
- MINOR 2 on a whole body.
- The hemisphere over placement ±1e-6 and over turn: my run timed out.
- `Interval` without the symbolic scalar on whole bodies.
- Memory at `Sym<Interval>`.
- The PR's own `sweep` row, its bend and fillet measurements, and any whole suite.

