## Re-review 3 of PR 8994 (frozen head 9bd3450a7d)

**Verdict: MERGEABLE-WITH-NITS.** I found no silent wrong result. Every claim in fix pass 3 holds on the layouts it names. One layout the PR does not name gets the typed `Held` refusal in every order, and the refusal's advice is wrong there (MINOR α below).

### Per union item
- **MAJOR A residue: CONFIRMED-FIXED, DEMONSTRATED** (`open/contact.rs:898-911` builds `held`; `:1055-1056` re-homes; `:1247` `substitutions`; `naming.rs:455-459`; `surgery.rs:1108-1135`). The carried record is a meeting the result really has: a later fillet built on it every time.
  - **L corner** (`rr3_p3`): seams 0, 0.5, π/4 and π/2. Floor then wall, and wall then floor.
  - **U channel** (`rr3_p4`): seam 0 puts a seam edge on both walls, and the floor fillet merges across both. Seams 0, π/2 and 0.5, three orders each.
  - **Kissing rods on a plate** (`rr3_p5`): seams 0, −π/2, π/4 and 1.0, all 6 orders.
  - Every step that built matched the closed-form dV, consumed exactly 3 records and 1 line contact, left no orphaned vertex–vertex end record, and broke no lineage check.
  - The only refusals were `Held`, and only where the PR predicts them: seam 0, a rod–plate contact before the kiss. Kiss first, then both rod–plate contacts, builds.
  - **Does `Held` hide a buildable case? Yes, see MINOR α.** By inspection (likely): the carry treats an edge carried onto a face as moved, because their shapes never compare equal (`topo/src/lineage.rs:464-473`, `boolean/records.rs:983-997`). So every carried record goes to the census, and `Held` is a real census gap, not mis-typing.
- **MAJOR B residue: CONFIRMED-FIXED, DEMONSTRATED** (`toward_touch` at `:277`, `run_holds` at `:310`, touch split at `:410-450`, annulus seeded at `:681`). I found no new failure mode.
  - **Rod in a bore** (`rr3_p6`): the edge–edge form (0,0), (π/2,π/2), (π/2,−0.3), (0.3,0.3) and (−1,0.6), at r up to 0.499. All build to the closed form; the old r>1/3 refusal is gone.
  - **Two touches on one cap** (`rr3_p7`): three tubes in a row, the middle cap holding both touches. Both orders build with seams at π/2, at (π/2, 0.3, π/2) and at (0.2, −0.2, 0.2).
  - **Touch on or near a seam** (`rr3_p2`): a seam within 1e-10 of the touch snaps onto it and builds. From 1e-9 to 1e-4 off, the union itself refuses (see NOTE c). So a touch split near a seam vertex cannot be reached through a union.
  - **Feet on the same support face** (bore, r up to 0.499): builds.
  - The 28 lifted rows and the PR's other 8 contact rows all pass.
- **MINOR 1 (band wears a source key): CONFIRMED-FIXED, DEMONSTRATED.** The band-key and lineage check found nothing across 523 builds.
- **MINOR 2 (seam at a foot): CONFIRMED-FIXED, DEMONSTRATED** (`:506`, `:510`). `rr3_p1` checked |d| from 0 to 1e-7 on tubes (r = 0.05 and 0.3, both feet) and on a rod (r = 0.05 and 0.2): 75 refusals, all typed `Foot`, and 27 builds, all at the closed form, none defect-class.
  - 1e-9 refuses and 1e-7 builds, as claimed. The actual edge is about 1e-8, the width of the tolerance's escalation band. 1e-8 refuses in most cells, 3e-8 always builds, and nothing in between is wrong.
  - The PR text and the issue's "within 1e-9" understate how far the refusal reaches; that is wording only.
- **NOTE a / NOTE b: CONFIRMED, BY-INSPECTION.** The sheets check is at `:908-925`. The groove rows refuse `FaceClearance` before step 2.
- **STYLE items: mostly CONFIRMED** (seeded from the touch vertices, `CHAIN_SAMPLES` reused, the length decided before dividing, the import moved). Two leftovers are listed under Style.
- **Round-1 ruling holds** (BY-INSPECTION): `Meet = Edge | Contact(topo::Contact)` (`chain.rs:25`), both doors take `M: Into<Meet> + Copy` (`build.rs:159`, `:488`), one `ContactLink` per crescent. Fix pass 3 only adds `ContactEnd::cells`.

### New findings
- **MINOR α: `Held` traps three tubes in a row whose seams lie on both touch lines (DEMONSTRATED, `rr3_p7` and `rr3_p10`).** With every circle drawn at seam 0, the middle tube's two seam edges lie on both touch lines.
  - Fillet a–b first and it refuses `Held` because of b–c's record; fillet b–c first and it refuses `Held` because of a–b's. Both in one request refuses `Shared`.
  - So neither contact can ever be built, at r = 0.05 or 0.3, though the geometry is fine.
  - The recourse text "blend that contact first" (`mod.rs:1052-1054`) is false here. The P1 issue (`work/band/a-contact-fillet-merging-across-another-contacts-cylinder-edge-refuses.md`) says "The kiss itself builds, and after it each rod–plate contact builds", which understates the reach.
  - Not merge-blocking: the refusal is typed and loud, and before this PR no contact fillet existed. But the issue's scope and the recourse wording should cover this layout.
- **NOTE c (union, not this PR): DEMONSTRATED.** `topo::union` refuses a tube or rod whose seam is 1e-9 to 1e-4 off a tangent touch line. At 1e-9 the refusal is an `Escalated` result from `bool_faces_parallel`. The PR does not touch topo.
- **NOTE d: likely.** `ContactUnbuilt::Foot` also covers "the foot is off the support", but its recourse says "move the seam or change the size". The reach and `FaceClearance` seem to catch that case first: the groove rows show `FaceClearance`.
- **Withdrawn: `rr3_p8`.** I first read builds at r = 0.175 and 0.2 in the L corner as the ball entering the wall. The fillet only fills between the touch and the feet (floor foot at 2√r < 1), the dV matched, and r ≥ 0.3 refuses `FaceClearance`. That is correct behaviour.

### Style (I worked Q2, Q4, Q6, Q8 and read most of `open/contact.rs`)
- `crates/sweep/README.md:611` still says "What reaches the line is read off the carve's own record". `reaches_line` is gone (Q4: the doc went stale, the code is right). sure.
- The doc on `a_rod_in_a_corner_keeps_its_wall_contact` (`a_line_contact_carves_alike_whatever_its_seams.rs:1170-1176`) still says the wall's record "goes with the seam edge", which describes the old defect. sure.
- `body.faces_of_vertex(v).unwrap_or_default()` (`:681`) quietly swallows a failed lookup in a fail-loud carve. A later "one annulus" check would catch it as `BodyNotIntact`, but on the wrong evidence. likely.
- The doc on `own` (`:218-220`) says these are "the only records a cell the carve kills may hold". Only step 6 enforces that (`:1055`). Step 5's kills (`:933-935`) never check `held`, so it rests on the reach alone. Probe `rr3_p9` (a third tube touching inside the crescent) refused `FaceClearance` or built cleanly, so nothing is broken. unsure.
- `naming.rs:458` uses `unreachable!` for "a merged edge is stated once". It holds only because `Shared` keeps two carves off one piece; nothing local enforces it. unsure.
- Q6: the PR schedules its deviations as filed issues (P1 `Held`, P3 `Foot`). The P1's scope is short (MINOR α).

### What I ran
- **Probe branch:** `band/line-contact-rereview3-4463ec`, head `aeaa137cd1b320c51b0c0148500d661e99321d42`, pushed. It adds `crates/sweep/tests/rr3_probes.rs` (10 probes, `rr3_p1` to `rr3_p10`) and registers it in `crates/sweep/tests/all.rs`.
- **Worktree and scratch:** `/root/.local/share/cad-work/band-8994-rr3-McIl/wt`, off 9bd3450a7d, with a private `CARGO_TARGET_DIR`. Every cargo call went through `with-build-slot.sh`.
- **Run 1:** all 36 contact rows (the 28 lifted from both earlier probe branches plus 8 others) and my probes: the 36 rows pass. Five probes fail as written, all explained above: p7 and p10 are MINOR α, p5 carries the predicted `Held` refusals and a solid-count false alarm, p8 is withdrawn, and p9's red is the same solid-count false alarm. p2 first panicked on the union refusal (NOTE c).
- **Run 2:** p2 with a fallible union, and p10. Both pass (they only print).
- I did not run the full workspace suite.