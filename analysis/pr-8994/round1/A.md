## Review of PR 8994 at frozen head d9d5a7e59 (band/line-contact-site)

**Verdict: APPROVE-WITH-FIXES.** I found no silent wrong result. Every build I ran matched an independently integrated horn to about 1e-9, and every refusal was typed. Two claims fail as stated, both shown by a running probe: claim 2 (seam on the line and seam off it give the same result) and claim 4 (`ContactCapRing` is levered).

Counterexample branch: `band/line-contact-review-fbd40f` (commit b3671704eb, off the frozen head). It holds `crates/sweep/tests/review_line_contact_probes.rs` plus one `#[path]` line in `tests/all.rs`. The red row is `red_the_face_face_form_refuses_where_the_seam_falls_inside_the_crescent`.

### MAJOR

**M1. The result depends on where the circle's chart is split (claim 2 is false). Sure. DEMONSTRATED.**
- `crates/sweep/src/blend/contact.rs:113-119`: in the face–face form, a side's support is only the one face that holds the touch.
- `open/contact.rs:368-399`: the carve then looks for each foot only on that face's cap rims.
- So when the band's foot lies past that face's smooth seam (the same surface, a different face), the request refuses `UnsupportedGeometry` ("a contact band's foot lands on no rim of its cap: its trimline runs into another face"). The seam-on-line form of the same geometry builds.
- Probe results at r = 0.2:
  - Rod on plate, seam at −π/2 or 0: builds, ΔV correct.
  - Rod on plate, seam at −π/2 + 0.3: refuses.
  - Rod in bore, seams at 0: builds, ΔV 0.173265563 against the integrated 0.173265564.
  - Rod in bore, seams at π/2: refuses.
- The rule calls the seam's position "an accident of where a circle's chart is split".
- The pin `a_rod_on_a_plate_fillets_alike_whatever_its_seam` cannot catch this: its seams (−π/2, 0) never fall inside the crescent. The kissing tubes never do either, since the foot angle atan h stays below 90°.
- It fails loud, so no corrupt body. But the PR body's "the same result in both forms" and the pin's name both overclaim, and the limit is neither filed nor typed as `ContactUnbuilt`.

### MINOR

**m1. `ContactCapRing` passes an area through the length door (claim 4: not levered). Sure. DEMONSTRATED.**
- `open/contact.rs:603-607` calls `Margin::of(loop_turn(..))`, where `loop_turn` is twice a signed area in m². `Margin::of`'s contract (`geom-core/src/predicate.rs:1218-1233`) admits lengths only and says a quantity that needs a lever, root or quotient goes through its own door.
- Probe: the bridged tubes scaled by 1e-4 (tube radius 0.1 mm, r = 5 µm). The plain kiss builds at that scale. The bridged one refuses `BodyNotIntact { breach: Disagrees, "a self-touching cap's two faces turn one each way" }`: the area was decided Zero, and a valid operand is reported as a kernel defect. At scales 1 and 1e-2 the probe builds with ΔV correct (scaled by s³); the row's printed WRONG at scale 0.01 is a bug in the probe, which scaled the expected value by s², not a kernel defect.
- Two smaller points on the same Decide:
  - It reads a vertex-chord polygon, not the face's actual area (`loop_turn`, `open/contact.rs:640-668`).
  - Its recourse is `CONTACT_UNBUILT_RECOURSE` (`mod.rs` recourse table). That advice does not follow for an in-band reading.

**m2. Two contacts in one request refuse with a misleading class. Sure. DEMONSTRATED.**
- Three tubes in a row: each contact alone builds, ΔV correct and 3 → 2 solids. Both together refuse `UnsupportedGeometry` ("foot lands on no rim").
- Cause: every `ContactPlan` is planned off the source (`surgery.rs:586-596`), and the carves then run in sequence on a body the first carve has already changed.
- Not filed, not disclosed, and not typed as `ContactUnbuilt`.

**m3. A rod shorter than its plate, or two tubes of unequal length or offset in z, refuse `ContactUnbuilt::Ends`. Sure. DEMONSTRATED.**
- That is typed, as claimed. But it is the most common rod-on-plate shape, and the filed issue `a-transverse-line-contact-and-an-oblique-contact-cap-refuse.md` describes `Ends` only as "e.g. a closed loop of contact". So the issue records it without scheduling it.

### NOTE

- **n1. A gap upstream of this PR (likely, DEMONSTRATED).** Two cylinders kissing with the seam on the line on one side only (rod in bore with the rod's seam at π/2, or tubes of radius 1 and ½ with mixed seams) get no line record from `topo::union`. Only the two `VertexEdge` end records exist, so there is nothing to request. Rod-on-plate does get its `EdgeFace` record. Worth an issue in HELDRECORDS or topo.
- **n2. Every `FaceClearance` refusal on the narrow-plate probe reports a margin of about −1.2e-8 (≈ −1.2 × escalate), not a geometric gap. Unsure; BY-INSPECTION of the output.** It looks like a fixed value rather than a measurement.
- **n3. `unreachable!` (sure, BY-INSPECTION).** Four remain in new code: `contact.rs:106,325` and `open/contact.rs:149,154`. All are local array conversions or structurally impossible branches; I found none that input can reach.

### Claims I could not falsify
- **Lowering (claim 1):** both crescents fill. `ContactLink` count is 2, and ΔV is correct for unequal tubes in both seam forms, the rod in bore (EE form), the rod on plate, and large balls (r = 1 and 3). The crescent index is not public, and one contact gives exactly one carve.
- **Topology (claim 2):** counts from the finish (3 → 2 with the block apart; bridged 1 → 1); records consumed; the `finished()` gates pass.
- **Types (claim 5):** `edge()`, `start()` and friends exist only on `EdgeSite`.
- **Edges (claim 6):** the edge path in `straight_reach` and `station` is a mechanical re-spelling. The `idx` versus `v == link.start` change could only differ for a straight link whose two ends are one vertex, which cannot occur. The test diff outside the new suite is renames plus the two disclosed guard moves (normals 3 → 4, `kef` census 12 → 14).
- **Brackets (claim 4):** the two new files contain no `Bounds`, `.lo()` or `.hi()` (grep).
- **Refusals (claim 3):** contact plus an edge in one request refuses `FaceClearance`. Contact plus the tube's rim alone also refuses `FaceClearance`, which is correct.

## Style
Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7, Q8.
- **Q1 (sure):** the contact arm in `run_battery_for` (`battery.rs:2112-2180`) restates `resolve_link`'s assembly of supports, normals and convexity. The contact mint's token lookup (`battery.rs:2314-2323`) is a copy of `Chain::minted`'s `position`/`swap_remove`. The contact `radius_headroom` loop copies the chain loop. That is three copies in one function. Look for more around `contact_caps_square` versus `corner_at`'s `CapTransverse`.
- **Q7 (sure):** contacts are paired by the `chunks(2)` convention in three places (`surgery.rs:588`, `reach.rs:3137,3171,3180`), and `ContactPlan::plan` re-checks the pairing at runtime. A `[ContactLink; 2]` per contact in `BatteryVerdict` would make that invariant a type. `crescent: u8` takes only the values 0 and 1.
- **Q3 (sure):** the rod-on-plate pin's premise excludes the failing seam (M1). `a_block_in_a_crescent_refuses_at_the_reach` accepts either `WhollyInside` or `FaceClearance`, which is loose.
- **Q5 (likely):** `open/contact.rs`'s module doc says step 6 merges "a support … across its own seam". The code (around line 740) merges any rest face with any neighbour on the same surface with the same sense, transitively.
- **Q2 (likely):** `ContactPlan::plan`'s orientation derivation is longer than the code it defends. It held in my probes, rod in bore included.
- **Q6 (sure):** the deviations not scheduled anywhere are m2, m3 and M1.
- **Q4/Q5 (likely):** pncad-py maps `Repeated` to the tag `repeated_edge` even when the repeated meet is a contact.
- **Q8 (likely):** I read `open/contact.rs` end to end. `half_edges_of` scans every half-edge of the body on each call, the annulus scans every face, and step 5 rescans all edges on each kill. That is O(F·H) or worse on large operands.
- **On the ruling itself:** one `Link` per crescent looks sound to me. Its costs are the pairing convention above and m2.

## Probes and tests run
- The PR's suite `a_blend_names_a_line_contact_as_its_site`: all 5 rows green.
- My probes, compared against a shoelace integral over the horn's three arcs: rod in bore (2 seam forms × 2 radii), unequal tubes (2 forms × 2 radii, plus mixed seams), unequal-length and z-offset tubes, contact plus rim edge, three tubes with two contacts, narrow and wide plates, large ball, bridged tubes at scales 1 to 1e-4, and the red seam row.

## Could not check
- The full workspace suite, `bounds-allowlist.sh`, clippy, and the CI gates; I relied on the PR's report that the `gate ok` check is green.
- The pncad-py Python census tests and the editor-core rows.
- Mutation testing of the `facing` and arc-orientation signs: the probes confirm them only on the configurations above.

## Isolation
While checking which build-slot processes were running, I saw another lane's cargo command line, which names a test `review_line_contact_probes::p19…`. I read nothing else of theirs.