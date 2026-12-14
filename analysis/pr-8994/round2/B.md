# Re-review of PR 8994 at cc4635bb4c — verdict: NOT-MERGEABLE

Two of the three weighted claims are only partly true. Both are demonstrated by asserting red rows on the probe branch. The round-1 ruling holds.

Item letters follow union.md; the PR body numbers the same items MAJOR 1/2 and MINOR 3–6.

## Per union item

**MAJOR A — PARTLY (sure).**
- **Fixed, DEMONSTRATED:** the shared-plane mechanism. Two rods on one plate keep the other rod's contact in both orders, in FF, EF and mixed seam forms, and the two orders give the same volume, face count and records (`rr04`, `rr05`, round-1 `p07`/`p15`). A touch on a face beyond a seam is carried correctly (`rr11`). The fate code is at `open/contact.rs:930-992`.
- **Not fixed, DEMONSTRATED:** another contact's line record is still consumed when it lies on a seam of a support's surface.
  - Step 6 merges the support's rest across that seam (`open/contact.rs:838-886`) and pushes the seam edge to `rec.dead.edges` (`:878-880`). The record goes with the edge, though the touch is still there.
  - `rr13`, the minimal row: a rod in an L-shaped corner with its seam at the quadrant. Filleting the floor contact takes records 6 → 2 (want 3) and line contacts 2 → 0. The wall's EF record is gone. With the seam at 0.5 it goes 6 → 3 and the wall contact stays.
  - `rr03`/`rr09`: two kissing rods on a plate. With seams at −π/2, one fillet of the rod–rod contact removes all three line contacts (9 → 4). With seams at 0, the rod–rod EE record goes and its two VV end records are left orphaned.
  - This refutes the PR body's "so no other touch is consumed". Step 6 was already in round 1 (`d9d5a7e59f:open/contact.rs:726-785`), so this is the same class by a second mechanism: the fix covered faces and not the merged seam edge.
  - The pin `a_contact_fillet_keeps_the_other_touch_on_its_support` cannot go red on it: its other touch is always in a plane face's interior.

**MAJOR B — PARTLY (sure).**
- **Fixed, DEMONSTRATED:** kissing tubes build to the closed form in 48 seam cells (`rr01a`), rod on plate in 16 (`rr01b`), and round-1 `p11` and the fbd40f red row now pass.
- **Not fixed, DEMONSTRATED:** a rod in a bore still depends on the seam.
  - With the bore's seam at −0.05, −0.1 or −0.3 rad it refuses `BodyNotIntact` "a contact's strips and slivers meet its cap only along its end arcs", for every rod seam and both radii. At +0.05, +0.1, +0.3 and +0.6 it builds exactly (`rr12`, 24 red cells of 56; `rr01c`).
  - At the PR's own pinned geometry (both seams at π/2), r = 0.4 gives the same refusal while seam 0 builds (round-1 `p03`).
  - This refutes "What remains of MAJOR 2 is nothing". The pin only has bore seams at π/2 and r ≤ 0.2.
  - Mechanism (likely, by inspection): `reaches_line` is false for both half-edges at a foot beyond a seam, so the fallback at `open/contact.rs:424-429` and `:478-483` picks the `mef`'s new-face side by accident.
- **Flood-fill probes you asked for:**
  - **Leak past the crescent / non-adjacent faces on one stored surface:** a plate grooved by `subtract` has two top lands on one `SurfaceKey` with the same sense. A groove beyond the foot builds exactly; a groove under the band or at the foot, blind or through, refuses `FaceClearance` (`rr06`). No leak found. The only guard is the reach's box-pad margin of −1.2e-8; the flood's own check is the cap test at `:561-566`.
  - **Opposite-sense faces on one surface:** excluded by the sense compare at `:376-381`. BY-INSPECTION; I could not build such a body.
  - **Seam on the line:** EE and EF forms build (PR pins, `rr04`).
  - **Seam at the foot:** see new MINOR 2.

**MINOR 1 — CONFIRMED-FIXED, DEMONSTRATED.**
- Bridged tubes build to the closed form at scales 10, 1, 1e-2, 3e-4, 1e-4, 1e-5 and 1e-6, at r = 0.05s and 0.3s (`rr07a`). A thin void and a cap pinched twice also build (`rr07b`). Round-1 `p20` passes.
- BY-INSPECTION: `loop_turn` samples each half-edge's curve and returns 2·area/length (`open/contact.rs:665-697`); Zero refuses `UnsupportedGeometry` (`:623-628`); `CONTACT_CAP_RING_RECOURSE` is at `mod.rs:586`, `:1715`, `:2810` and `recourse_roster.rs:229`.

**MINOR 2 — CONFIRMED-FIXED as a typed refusal, DEMONSTRATED.** `ContactUnbuilt::Shared` on round-1 `p06`, `p07`, `p09`, `p13`; `battery.rs:2913-2934`. Residue row is filed.

**MINOR 3 — CONFIRMED-FIXED, BY-INSPECTION.** `contact.rs:148-152` (doc), `:269-283` (no division), `:119-121` and `:329-341` (defect mapping); `battery.rs:2956` (four caps).

**MINOR 4 — CONFIRMED-FIXED (rows exist), BY-INSPECTION.** The five named files are present under `work/band` and `work/heldrecords`. Mixed-seam "0 line contacts" re-observed (`rr01a`, round-1 `p01`), as filed.

**STYLE — CONFIRMED for what I checked, BY-INSPECTION.** `[ContactLink; 2]`, `Crescent`, no `chunks(2)` or `edge_key` left, `faces_of`/`loop_of` shared, `half_edges_of` local. The "Not done" item is disclosed. I did not re-check each stale-doc item.

**Round-1 ruling — HOLDS, DEMONSTRATED (`rr08`).** One link per crescent (two bands, `Vec<[ContactLink; 2]>`), doors are `M: Into<Meet> + Copy` (`build.rs:159`, `:488`), an `EdgeKey` slice and a bare `Contact` slice both go through, payload is `topo::Contact` (`chain.rs:25-42`). The merge of main did not disturb it. The PR's 8 pins pass.

## New findings

- **MINOR 1 (sure, DEMONSTRATED):** a band face wears a source face's key when a seam lies between line and foot on one side. 26 cells in `rr01a`, e.g. tubes with seam 0.2 give band `FaceKey(2v1)`; seam −0.2 does not. The strip keeps the support's key and the rest is minted, against the module doc at `open/contact.rs:14-16`. Records still carry correctly (`rr11`). The result's keys depend on seam placement.
- **MINOR 2 (sure, DEMONSTRATED):** a seam at the foot refuses, and no row is filed.
  - Unit rod on a plate with the quadrant seam and r = 1 (ball as big as the rod): `UnsupportedGeometry` (`rr10`); r = 0.999 and 1.001 build.
  - Tubes with the seam exactly at the foot or 1e-9 off: defect-class `Op { "contact rim split", SplitParamNotInterior / SplitParamEscalated }` (`rr02`, round-1 `p11`).
- **NOTE (likely, BY-INSPECTION):** `sources.allowing(&self.annulus)` (`open/contact.rs:776-778`, `surgery.rs:6309`) opens the never-kill-a-source-face door to whatever the flood reached.
- **NOTE (sure):** the orphaned end records in `rr09` (two VV left after their line record went) are a second symptom of the MAJOR A residue.

## Style lane

Questions exercised: Q1 (prose and constants sweep over both contact files, clean), Q3, Q4, Q5, Q8 (read `open/contact.rs` end to end). Q2, Q6, Q7 only in passing.

- **Q3 (sure):** `a_seam_inside_the_crescent_changes_nothing` samples one seam sign per geometry and calls no `consumed`; it cannot go red on the bore residue.
- **Q4 (likely):** the fix handles fates for merged faces (`open/contact.rs:994-1011`), but the sibling merged edge in the same loop still goes to `dead` (`:878`).
- **Q5 (sure):** the module doc's "the support keeps its key" (`:14-16`) and "The contact's records lie on removed members alone" (`:40-41`) are false in the cases above. `carve_ends`' error doc cites `UnbuiltEnd` (`:322`), which it does not raise.
- **Fix mints a fresh instance (unsure):** `loop_turn` divides by an unclassified length (`:696`), justified by a comment (`:664`), in the pass that removed `end_point`'s division.
- **Taste (likely):** `use crate::blend::trihedron::faces_of;` sits mid-file (`:255`); `LOOP_SAMPLES = 16` is a third sampling constant beside `CHAIN_SAMPLES` and `EDGE_SAMPLES`.

## Probe branch and what ran

- Branch `band/line-contact-rereview-c67544`, head `62e64e5b6f3caa8fbeb55f5ac1542e18d4aa8100`, pushed. Worktree and private target are under `/root/.local/share/cad-work/band-8994-rr-Vc1c/`; logs are in its `logs/` folder.
- Files: `crates/sweep/tests/rr_probes.rs` (`rr01a`–`rr13`), plus both round-1 probe files copied unchanged as `rr_round1_probes_8a7b66.rs` and `rr_round1_probes_fbd40f.rs`. They compile against the new head as they were.
- Executed: `cargo test -p sweep --test all --no-run` (through `with-build-slot.sh`), then the test binary filtered to the PR's contact file (8/8 pass), to `rr_round1_` (all pass except `p01_mixed_seams`, the filed mixed-seam case), and to `rr_probes`.
- Red and asserting on the branch: `rr03`, `rr13` (MAJOR A); `rr01c` (MAJOR B); `rr01a`, `rr04` (band wearing a source key).
- Not run: the workspace suite, clippy, the gates, and the 1e-12 pass.
