DRAFT (written 2026-12-15 ~09:55Z, before the fix pass reported). Fill FIX_HEAD, the fix-pass facts,
the delta read, costs (get_session on both lanes), CI. Check every figure against the lane's final
report before committing; figures marked (lane) or (reviewer) are theirs.

- 2026-12-15 — **One exact dyadic: the unit lands (PR 9329).** (TESSLANE orchestrator) Closes
  `the-exact-arithmetic-has-two-homes-in-five-copies`. Tier: single FULL review on Fable 5.2 (the
  change replaces exact arithmetic that several crates decide signs with; believing it takes more
  than reading it). What I ruled while it was built, each with the alternative it beat:
  - **A. Both shapes live in one geom-core module.** One generic determinant body over a ring trait
    (`ExactRing`), with interval and dyadic instances; the f64 door is that body with the expansion
    tier in the middle. Alternative: keep mesh's interval determinant and geom-core's expansion one
    as two bodies that agree by test. Rejected: that is the duplication the item names.
  - **B. The sweep's scope.** The item's sites, every shipped f64 decode (`Rat::of_f64`, the low-bit
    read, the exponent reads, the power-of-two helpers) and any dyadic type of a crate's own
    (geom-brep `implicit.rs` tests). `quantity` keeps its decode, with the reason on a filed item.
    Test-only decode helpers are one filed item, not this unit.
  - **C. A non-finite input refuses loudly.** `Dyadic::of` returns nothing for it; `-0.0` has one
    representation. geom-brep's `gap` said "rounded up" and truncated; it now reads the upper bound.
  - **The bounds row.** A local red row was the test's own tightness claim, not the enclosure. The
    bounds were kept and the claim corrected per range; tighter rounding below the normal range is
    filed, not built.
  - **D, then E, on the determinant's form.** Keeping `line_side`'s old "undecided" answer bit for
    bit needed a six-term body that cost mesh's bounds read 20–40% (lane). E: `det3` is the
    dot-of-cross body (mesh at main's form and cost); `line_side` now decides past f64's range
    through the dyadic instance and answers nothing only for a non-finite coordinate;
    `triple_product` keeps its six-term body, since readers of its components exist
    (`harmonic_belly`, topo's `exact_polygon_volume`). One body everywhere, with the enclosures
    re-baselined, is the right final state and is filed as its own item
    (`triple-product-keeps-a-second-form-of-det3`): its reach was unmeasured, so it is a unit, not
    a rider.
  **What changed in behaviour** (also in the PR body): `line_side` (1) decides where the expansion
  overflowed, (2) is exact where products fell below about 2^-300 and the old sign could be wrong,
  (3) answers nothing on some non-finite inputs that used to answer "equal"; `gap` is smaller by
  about 1e-12 relative. **Review:** APPROVE-WITH-FIXES, no MAJOR, 3 MINOR, 5 NOTE, 16 style;
  rubric 4 / 4 / 3. Taken: F1–F17 (FILL: which were done). Not taken: S9 (the item is not an
  output-stability argument), S14 and S15 (taste; the body says `Iv` is an alias). **Three class
  findings, for the next unit that unifies duplicates:** (a) the fix minted small copies of what it
  closed, all in test code (a verbatim `old_line_side`, a vector layer in five places, a helper
  written eight times); (b) a sweep keyed on one spelling of a decode (`>> 52` with `0x7ff`) missed
  the same read spelled with `leading_zeros` (step-import `in_range`); sweep by what the code
  reads, then by a second spelling; (c) fresh-seed fuzz rows were green locally and red on hosted
  twice: run a new fuzz row at high effort on several seeds before freezing. FILL: delta read,
  hosted run, costs, time dispatch→merge.
