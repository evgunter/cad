PR 9329: G1–G6 are done. Merged head 415258be0f, frozen. The CI, closure and merge-ref runs are registered on it, queued at push+75 s, from the runs list.

THE MERGE: main had moved past 0ffff9a249. The one conflict was in topo `props/quad_lane.rs`, in `a_planar_shells_polygon_enclosure_holds_its_exact_volume`. Main moved the fixture brick from 5 km to 900 m; my side respelled `Dyadic::of(1.0)` as the fixture `d(1.0)`. I took main's fixture with my spelling. No markers remain. The quad_lane rows pass on the merged tree, 27 of 27, that row included.

- G1, done. `stored_belly`'s `dot` and its `cross` closure now read `exact::{dot, cross}`: `cross(&w, &u)` is the same components in the same order. `implicit.rs`'s conic `dot` closure reads `exact::dot`.
- G2, done. `exact::{scale, negv}` sit in ring.rs beside `sub`, `dot` and `cross`, with the bodies unchanged. Mesh's `arith.rs` copies are deleted, and `pred.rs` reads the home; the conic `qscale` reads `scale`. The bodies are identical, so mesh's operand order cannot move, and I didn't re-take the hashes.
- G3, done. `Dyadic::magnitude_above()`: "an f64 at or above |self|: the larger magnitude of `bounds()`' ends, as tight as they are." The conic rows' `mag` is deleted and its calls read the method; `implicit.rs` `gap` is `x.minus(y).magnitude_above()`.
- G4, done. The `binade` row's mask is on `test-only-f64-decodes-read-their-own-bits`, as an independent oracle of the code under test that stays. The title count is now fifteen.
- G5, done: filed `truncating-an-f64-to-k-significant-bits-is-written-twice` (P4, E, tesslane).
  - Territory splits the two sites: run.rs is quad's, and trimmed.rs is double-claimed by tesslie and tesslane.
  - It is the same operation: both mask the fraction's low bits, cutting a normal f64 toward zero to its leading k significant bits. `yield_rank` keeps `YIELD_BITS + 1 = 4`, and `significant` keeps `bits`.
  - Both count from the bit pattern's top on a subnormal; the item says so.
- G6, done. The sentence now reads: "every term of so small a permanent has a difference under 2^−334 as a factor. Its two coordinates are each zero or at least 2^−300, so they are within a factor of two of each other or one is zero, and either way the difference is exact."

RAN, on the G commit (749a8655af) before the merge:
- fmt; workspace clippy `--all-targets --all-features -D warnings`; scripts/run-gates.sh; work.py lint;
- nextest `--profile ci` on geom-core, geom, geom-brep and mesh: 5,699 of 5,699;
- the touched rows at 1e-6 and 1e-12 (exact, belly, implicit, conic, polynomial, bounds and region in those crates): 706 of 706 each.
After the merge: topo clippy (all targets), and the quad_lane rows, 27 of 27.
