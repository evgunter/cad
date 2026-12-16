# at-rest-table-reach: fix pass 1 on the shared run (PR 9314, from f8d70f1a41)

The delta review (session_01BJC3B4nN7on1YgHtTWiAjJ) found the PR NOT MERGEABLE. Its probe branch is `heldrecords/review-at-rest-shared-run-b7e41c` (c21fe7338). It holds probes P1 to P4; port them as pins.

Rulings. None of these is a design question: each makes the build read the run that 9384's text describes. 9384's text: "the lesser of the two faces' runs across it in the plane they share there… no wider extent stands in for it". 9384's PR body has been corrected to match.

1. **MAJOR-1.** `shared_run.rs:139-141` reads a face's run as its cover's support along ±t. For a wall that wraps past half a turn (P1: walls (-4.0, 1e-3) and (-5.0, 1e-3) against the bore over (-1e-3, 0.3)), that support is the cylinder's far side, and the door glues a tangency whose sheets part under a band.
   - A face's run is how far its own sheet runs from the locus before it turns back.
   - Line locus: a plane reads its support along ±t. A cylinder or cone whose ruling is the locus reads its chart's angular window measured from the ruling: arc = r·Δu on each side, padded by its own chord slack, like the meridian window.
   - Anything else is `RunUnread`, never its support.
   - P1 must refuse, or read the 1e-3 arm, at every wall in the probe.
2. **MINOR-3.** A torus face with no window must not fall to its row, which is the whole tube. Read it as `RunUnread`. An in-band whole-turn decision (mod.rs:9297) refuses typed; it does not return None into the row. The same goes for any curved face on either arm: rows only for faces whose row is monotone from the locus, i.e. a plane's radial row and a cylinder's axial row on a coaxial circle.
3. **MINOR-2.** Read a sphere's meridian window only when its frame's axis is the circle's axis, to the band. Otherwise re-express the window in the circle's frame, or refuse `RunUnread`. Pin it with P3's turned sphere, reaching the reading.
4. **MINOR-1.** The debug_assert at contact_verify.rs:485-487 fires on legal input (P4). Remove it. A Contact whose faces meet only on the locus is `LocusOnly`, and per 9384 it holds its tangency on the first-order readings alone. Make that an explicit arm with a pin (P4). If you find a reason that a contact claim must not read LocusOnly, stop and tell me rather than choosing.
5. **MINOR-5.** Keep the in-band meridian direction (`contact_tangent_meridian`) out of `SecondArm::Sliver`. Sliver carries only an in-band run, so a two-arm answer from Ev changes exactly one arm.
6. **MINOR-6.** Pad each face's run by its own allowance: π·band.zero for a windowed face, none extra for a row or support-read face. Not pair-wide. Read the pad from the window's own widening (one source, not three hand-kept copies at mod.rs:9230, shared_run.rs:309 and cover.rs:1747).
7. **MINOR-4, pins:**
   - a topo-level pin where a window on an axial or radial meridian decides the verdict (red with the window not read);
   - a pin for the whole-turn branch (red with half-a-turn-either-way disabled);
   - a topo pin for the pad.
   - NOTE-3: pin the rods at h = 3e-5 with their lump-row refusal, if it is cheap.
8. **Notes:**
   - NOTE-1: the PR body's gate line names both reds.
   - NOTE-2: add a dated note to `work/honeone/contact-verify-levers-a-tangency-at-the-locus-not-the-faces.md`: it takes faces, and this PR levers it at the shared run.
   - NOTE-4: re-measure at the final head.
9. **Style:**
   - shared_run.rs:116-126 and contact.rs:390-394 docs describe what the code reads.
   - shared_run.rs:282-287's last assertion must be able to fail on a wrong arm.
   - Rename one of the two `shared_run`s (census.rs:12944 is two boundaries sharing an edge run).
   - mod.rs:9186's Errors doc names First, and `tangent_pair_relation`'s MEET_UNREAD text fits a meet whose ball does not read.
   - `shared_run`'s pad is not caller-chosen from outside the engine: make RunLocus and MeridianWindow fields non-public, or make the door crate-private with a typed public wrapper.
   - mod.rs:9199: write down the assumption that nothing varies along the locus, or check it.
   - mod.rs:9556-9567: the "overlaps that are no length" arm levers at line.span. Either read the shared run there too, or file a row and say so in the body.
10. **Evidence:** MINOR-2 and MINOR-3 refuse where rows used to read, so re-probe the slow set against 609bb72ba9 (or the current merge base) at default and 1e-12, all four slices as before. Report every built→refused by name with its new stop. If any appears, stop and report before going further.

Do not merge; PR 9314 still waits on Ev's 9384. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, a line per item, the measurement and the rows.

## Ruling, 2026-12-16 (02:17Z, re-sent 03:05Z and 04:56Z): faces whose window did not read

The fix pass found built→refused on cut cylinder pieces, elliptical rims, sense-less sheets and seamless walls. The cause was that `bounded_chart_window` reads only a loop of iso-lines. The ruling is (c): a face's chart window is the parameter hull of its own boundary loops in the reading's chart, unwrapped across the seam, plus any held pole or apex, read on the face itself. A hull of a whole turn or more counts as a whole turn: half a turn either way. Pad it by chord_slack, plus the hull's own enclosure. A face is RunUnread only where the hull cannot be read. No clamped support. A fixture missing its sense gets one.
