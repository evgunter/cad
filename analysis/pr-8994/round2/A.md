## Re-review of PR 8994 at cc4635bb4c (round-1 head d9d5a7e59f)

**Verdict: NOT-MERGEABLE.** One MAJOR. Major B (a seam inside the crescent) is only partly fixed. A rod in a bore with both seams square to the touch still refuses with a defect-class error for valid radii, while the same fixture with its seams on the line builds. Everything else claimed is confirmed or close to it.

### Union items

**MAJOR A (another contact's record consumed): CONFIRMED-FIXED, DEMONSTRATED.**
- Code: `crates/sweep/src/blend/open/contact.rs:936-955`. The support's fate is its own face plus every face minted from it, followed through the step-6 merges, with bands left out. Source faces wholly inside the annulus get `Removed` (`:985-992`).
- Two rods on one plate, both orders (round-1 p07, p15 and the PR pin): exactly 3 records consumed, the other rod's line contact stays, and filleting it next builds.
- My rr08 adds three rods and fillets each, the middle one included: records go 9→6, the two neighbours' contacts stay, ΔV is exact.
- My fate check found no face stated `Removed` that is still alive, and no `Divided` piece that is dead, in any probe that built.

**MAJOR B (seam placement decides the build): PARTLY fixed, DEMONSTRATED.**
- Builds now, all with exact ΔV and exactly 3 records consumed:
  - round-1 p11 (seam at 0.2, 0.35, 1.0) and the seam at 60° under r = 0.3 and 2;
  - my rr01 (a face wholly inside one crescent);
  - rr02 (the face holding the line wholly inside the annulus);
  - rr03 (a seam on the line plus one in the crescent);
  - rr04 (seams in every crescent);
  - rr10 (both sides' line faces wholly inside);
  - rr12 (both feet of one crescent past seams, on the kissing tubes and on the bridged tubes);
  - rr07 at ±1e-6 from the foot.
- **Still refuses:** rr11 and round-1 p03. A rod (r = ½) in a unit bore, both seams at π/2:
  - it builds at r = 0.2 and 0.3;
  - for r > 1/3 (0.35, 0.4, 0.45, all inside the ½ room) it refuses `BodyNotIntact { Disagrees, "a contact's strips and slivers meet its cap only along its end arcs" }`;
  - with seams on the line it builds at every r up to 0.45, exactly.
  - The threshold is where the bore's foot passes the bore's seam.
- Likely cause, by inspection: the end-arc `mef` decides which side is the new face (`open/contact.rs:477-483`) by `reaches_line` on the foot's half-edge.
  - When both feet stand past seams, neither edge reaches the line, so the else-branch makes an arbitrary choice.
  - On the bore's cap (a square face with rings) the face that would become the void can come out as the new face, while the true cap keeps the sliver as a ring.
  - That cap holds the line, so `beside` (`:513-518`) picks the void face as `caps[j]`. The true cap then seeds the flood (`:546`), which leaks out through the square's edges and trips the error at `:561`.
- The PR pin only tries the bore at r = 0.05 and 0.2, so it cannot go red on this. The body's sentence "What remains of MAJOR 2 is nothing" is refuted.
- Flood-leak probes:
  - A notch between the line and a foot (rr05, round-1 p16) refuses `FaceClearance` at the −1.2e-8 pad margin before the carve runs, so no wrong geometry is built today.
  - Opposite-sense faces: the foot search filters on (surface, sense), so they are not candidates (BY-INSPECTION).
  - Non-adjacent faces on the same surface: `foot_on_rim` is a span read, so collinear or co-circular rims on other faces do not catch the foot (BY-INSPECTION).
  - Two plates unioned side by side give a 6-face plate, so the coplanar faces merged and rr06 does not exercise a split top.

**MINOR 1 (cap-ring decision on area, through the metres door): CONFIRMED-FIXED, DEMONSTRATED.**
- `loop_turn` (`open/contact.rs:665-697`) samples 16 places per curve and returns twice the area over the length. `CONTACT_CAP_RING_RECOURSE` is wired (`blend/mod.rs:586`, `:1715`, roster `:2810`).
- Round-1 p20 builds the bridged tubes at scales 1, 1e-2, 1e-3, 3e-4 and 1e-4. The 1e-4 pin passes.
- The fbd40f "bridged at scale" probe reports WRONG, but that is its own oracle: its expected ΔV is off by a factor of s against the 8a7b66 oracle, which matches the built ΔV.

**MINOR 2 (two contacts sharing a piece in one request): CONFIRMED-FIXED as a typed refusal, DEMONSTRATED.**
- `battery.rs:2913` refuses `ContactUnbuilt::Shared` for p06, p09, p13 and p17, including a contact plus a far edge on the same solid. That is a broad narrowing, but it is filed.

**MINOR 3 (honesty of `touch_line`, `end_point` and the defect mappings): CONFIRMED-FIXED, BY-INSPECTION.**
- `contact.rs:153` doc, `contact.rs:269` (no division), `unresolved` in `side` and `facing`, and all four caps checked.

**MINOR 4 (unfiled narrowings): CONFIRMED-FIXED, with a NOTE below.** The rows exist and `work.py lint` passes.

**STYLE: CONFIRMED** for `[ContactLink; 2]`, `Crescent`, the removal of `edge_key`, `take_token`, `arm_link`, `faces_of` / `loop_of`, and `half_edges_of` walking the face's own loops (BY-INSPECTION). One half-fix is noted below.

**Round-1 ruling survives the merge: CONFIRMED, BY-INSPECTION.** There is one `Link` per crescent; the doors take `M: Into<Meet> + Copy` (`build.rs:159`, `:488`); the payload is `Meet::Contact(topo::Contact)` (`chain.rs:29`). `regulated_link` and `NotRegulated { meet }` are generic over the site.

### New findings

- **MAJOR: rod in a bore with seams square to the touch refuses for r > 1/3.** This is the Major B residue above (DEMONSTRATED, rr11 and p03).
- **MINOR: a band face can wear a source cap's key, and the cap gets a fresh one (DEMONSTRATED; rr09 on the PR's own seam-0.2 tubes fixture, and rr01-04, rr07, rr10, rr12).**
  - The band `FaceKey(2v1)` is tube a's z=0 cap plane. Its stated fate is `Divided { pieces: [6v3] }`, so the result has key 2v1 alive as a cylinder band while its lineage points at 6v3.
  - Cause: the same arbitrary orientation, at `:477-483` and at the trimline `:424-429`. The module docs' "the new face is the side toward the line (the STRIP / the SLIVER); the support keeps its key" does not hold when a seam is crossed.
  - The lineage itself is consistent and records are consumed correctly, but key identity is no longer reliable for naming (the DOCTAIL reader).
- **NOTE (likely): the filed row's text is wrong about the notch.** `work/band/a-feature-wholly-inside-a-contacts-band-refuses.md:18` says the refusal is `WhollyInside` and proposes killing the feature's faces with the annulus.
  - The notch actually refuses `FaceClearance` at the −1.2e-8 pad margin.
  - The notch is not in the horn, so absorbing it would be wrong.
  - The flood fill would absorb it if the P3 pad row were fixed and the reach admitted it. The reach is the only guard against that leak.
- **NOTE: a seam within about 1e-9 of a foot refuses as an operator error, not a typed refusal (DEMONSTRATED, rr07 and p11).** It surfaces as `Op { "contact rim split", SplitParamNotInterior / SplitParamEscalated }`. This is fail-loud, but it is an operator error rather than a contact refusal, and it is unfiled.
- **style (sure): the fix brought back a whole-body scan.** The annulus seeds iterate every face of the body through `holds_line` (`open/contact.rs:546`) in the same pass that claims the O(F·H) scans are fixed.
- **style (likely): the orientation rule is held by convention, not structure.** The trimline and arc orientation at `:424-429` and `:477-483` fall back to an arbitrary choice with no comment saying so. The flood fill makes most of the carve indifferent to it, but `beside` and the keys are not.

### Probe branch and what I ran

- Branch `band/line-contact-rereview-135f56`, head `9892c8162869aa1195e4466223cfe0f8bc56ce70`, pushed.
- It holds `crates/sweep/tests/review_lc_rr_probes.rs` (rr01-rr12) and copies of both round-1 probe files (`review_lc_r1_8a_probes.rs`, `review_lc_r1_fb_probes.rs`), all registered in `tests/all.rs`.
- Built under `with-build-slot.sh` with a private target dir under `~/.local/share/cad-work/band-8994-rr-DVuk`.
- PR pins: 8/8 pass.
- Round-1 probes: 29/30 pass. p01 fails only because the mixed-seam kiss records no line contact, which is filed on heldrecords' slate.
- My probes: rr11 is red (the MAJOR); the others pass and print the key finding.
- I did not run the full workspace suite or CI. I did not push to the PR branch, comment on GitHub or merge.