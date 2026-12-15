PR 9329: main merged. Frozen head 0ffff9a249. `merge ref` succeeded, and the CI and closure runs have STARTED on it (from the runs list).

THE MERGE: main 6c34ee4217. The only conflict was in `crates/mesh/src/cert.rs`'s test module, where my `binade_is_the_largest_power_of_two_not_above` row and main's new rows were added at the same place. I resolved it by keeping both: mine first, then main's. No conflict markers remain anywhere in the tree.
- `binade`'s body auto-merged as F1 wrote it: `exact::exponent`, then `pow2`, with the least normal at zero and +∞ for non-finite input.
- Main's rewritten file has one caller, `axis_beside`, which rescales an axis by `1/binade(max |component|)`. That is the read F1 means.

RAN ON THE MERGED TREE: fmt; clippy for mesh, geom-core and step-import (all targets, all features); nextest `--profile ci` on mesh, geom-core and step-import, 2,327 of 2,327; scripts/run-gates.sh; work.py lint. All green.

F16 AND F17 went in at 9e11c1bcea; my 11:00Z message, which may have crossed yours, has the detail.
- F16: `line_side`'s doc now says both tiers are trusted only within 2^±300. It says the filter's determinant has no product under 2^-1004. It says the bound is subnormal where the permanent is under 2^-969, rounding down by up to 2^-18 of itself, and why that stays sound: every term of so small a permanent has a factor under 2^-334, which is an exact difference by Sterbenz or a zero partner, so the real error is at most 6u against 7u. I checked the argument myself rather than copying it.
- F17: one step. I found no two-step normal case. By the code, `lower` is the floor of the top 64 bits on the double grid and `upper(t + dropped)` the ceiling of at most t + 1, which is one ulp. The doc and the width row now say one step there. New mutation M11, the upper end loosened by an ulp: red.

COST TABLE: the release table was taken against main 4e892d66f1, before main's cert.rs rewrite. cert.rs is not on `read_bounds`'s path, so I didn't re-take it.

THE `binade` ROW'S ORACLE: I weighed `x.abs().log2().floor()` on normals plus an edge table. I kept the masked form because it is the most direct independent read of "the exponent field". A `log2` oracle rounds near powers of two: `log2` of 2^k·(1 − ε) can round up to k, which would make the row compare against a wrong exponent.
- The repetition is confined to the test. The row checks the new body against the old body's exact meaning, bit for bit, over every class, including non-finite input and the subnormals, where the `log2` form would need its own edge table anyway.
