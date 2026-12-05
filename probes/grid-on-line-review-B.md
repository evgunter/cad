# grid-on-line review B — probes at 168f23db944

Dev profile, opt-level 1, `cargo nextest run -p sweep --test all --run-ignored all`.

1. Head as frozen: `self_intersection_proves_injectivity::a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`
   FAILS at `assert_refuses_at_the_wall_beside_the_seam` (l. 8374): turned pose at Interval is `Embedded`.
   The other 158 tests of `self_intersection_proves_injectivity::` and `shell_cavity_embedded::`, and the 7
   `a_reflex_corner_on_a_cells_side::` rows, pass.
2. Mutant M1 — `clearance::within_turn` reverted to main's (`full_turn()` past a turn):
   red on bar f64, bar Interval, vertex-on-face Interval; the wedge-through-collar test turns GREEN.
   So W (the whole-turn window on the collar's cylinder), not K, moves the collar pin.
3. Mutant M2 — `corner_cut`'s `min_by` (nearest the cell's middle) -> `max_by` (farthest):
   survives: every `a_reflex_corner_on_a_cells_side::` row and every `self_intersection_proves_injectivity::`
   row unchanged (only the pre-existing collar failure).

```diff
diff --git a/crates/topo/src/injective.rs b/crates/topo/src/injective.rs
index 52c4ae0e1..edc3bea55 100644
--- a/crates/topo/src/injective.rs
+++ b/crates/topo/src/injective.rs
@@ -2916,7 +2916,7 @@ pub(crate) fn corner_cut(
             let at = inside(held, at)?;
             Some(if side? > 0.0 { at.hi() } else { at.lo() })
         })
-        .min_by(|x, y| (x - middle).abs().total_cmp(&(y - middle).abs()))
+        .max_by(|x, y| (x - middle).abs().total_cmp(&(y - middle).abs()))
 }
 
 /// The moving coordinate's range along a use, outer hull of its ends;
```
