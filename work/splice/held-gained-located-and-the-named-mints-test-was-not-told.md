---
id: held-gained-located-and-the-named-mints-test-was-not-told
kind: issue
title: Held gained a Located variant (PR 9508) and enclosure_mints' every_variant_of_held_is_a_named_mint was not told: main's fast set is red
status: closed
opened: 2026-12-17
priority: P1
closed: 2026-12-19
---


Filed by the EMBED orchestrator, who found it on PR 8408's hosted run and reproduced it on main.

**Main is red.** `crates/geom-brep/src/curve_face/cross.rs:171` adds `Held::Located(crate::half_angle::Located<T>)`, in `ed0165e705` ("curve_face: a held end drops a located refusal…", merged with PR 9508 at 2026-12-17T12:22Z). `crates/geom-core/tests/enclosure_mints.rs:58`, `HELD_MINTS`, still names three variants: `Composite`, `Bisected` and `Advance`. So `every_variant_of_held_is_a_named_mint` (`:76`) fails on main:

```
assertion `left == right` failed: a new variant of `Held` is a new mint: name it with its search
  left: ["Advance", "Bisected", "Composite", "Located"]
 right: ["Advance", "Bisected", "Composite"]
```

- **Reproduced** on main `9a922dee1e`: `cargo nextest run -p geom-core --test all -E 'test(every_variant_of_held_is_a_named_mint)'` fails, 1 of 1.
- **Seen on hosted CI** for PR 8408 (the merge ref onto main's tip), job `test (kernel)`, 13,736 of 13,737 passing. Every PR's kernel job reads red on this row until it is fixed.

**Owed.** Name `Located` in `HELD_MINTS`, with the search that mints its bracket, as the test's message asks. Or, if `Located` holds no bracket of its own, say so at the variant and in the test.

**Closed 2026-12-19 by GREEN (PR 9609):** `Located` is named in `HELD_MINTS` with the walk that mints its slack; the test passes locally.
