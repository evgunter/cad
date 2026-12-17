# at-rest-table-reach: fix pass 3 (PR 9314, from 2855f1ca21)

PR 9384 is MERGED (three-arm), so merge origin/main first. Its topo README text must land unchanged.

Delta review 3 (session_01BJC3B2UbioKDFF9dNJKA7P, Opus, because Fable is out until 2026-12-20) found the PR NOT MERGEABLE. Each of its two MAJORs breaks "lo and hi bound the true run".

The probes are on `heldrecords/review-at-rest-shared-run-d3-probes` (cfbd8685e), in crates/geom-brep/src/shared_run.rs tests. Run them with REVIEW_ASSERT=1 and `cargo test -p geom-brep --lib review_d3 -- --nocapture`. Port them as pins.

1. **MAJOR-A: a boundary along PART of the locus zeroes that side over the WHOLE locus** (shared_run.rs:357-361, where `other && !held` gives (0, 0); holds is set by any on-locus step, :300-315).
   - **Ruling:** a side the face does not hold reads 0 only where the on-locus steps cover it.
   - The (0, 0) shortcut stands only when the face's on-locus steps cover the whole of the locus's runs on that side. Read that from the same runs `line_runs_through_both_faces` gives.
   - Otherwise lo is 0 and hi is read from the rest of the face as usual. The two-ended decide then refuses (RunStraddles) where the ends disagree.
   - That refusal is the sound answer for P1's notch and the L-shape.
   - Fix the pin `inside_a_run_a_boundary_along_or_touching_the_locus_reads_zero`: a full wall with a partial along-locus step does not read plus == (0, 0).
   - Fix PR body lines 29 and 35, and the of_chart doc's "a side it does not hold reads Zero" (S-e). Split that doc by rule if it reads better.
2. **MAJOR-B: a winding loop is lifted as one block,** so a boundary just past the seam reads a turn away (shared_run.rs:288-289, 322-329; the nearest_copy tie at :617).
   - **Ruling:** lift each step by its own nearest copy relative to the locus, the one lift `own` and seam_sides already use. There must be one lift for the question (S-c). Do not keep the per-loop lift.
   - Pin P3, P2, and the seam-off-the-ruling case the reviewer gave arithmetically: a wall over (−1, 2π−1) with a boundary 1.1 rad past the seam.
3. **End to end:** build each MAJOR's pose as a boolean, if a fixture can make it, and pin what the boolean does:
   - a notched cylinder face against a half-wall partner;
   - a cylinder with a notched rim and its seam on the ruling, against a bore.
   - If the door now refuses where the head glued, say so. If no fixture can build it, say why.
4. **Style:**
   - S-d: the rods pin at 1e-6 asserts a ClassificationInvariant. Assert a loose "refuses", or carry the row id `a-short-rod-touching-along-a-ruling-refuses-classification-invariant-at-1e-6` in its message.
   - S-f: scope the body's "no refused→built" to the two measured ε, and name the 1e-6 rods case.
   - Item 3's note (the end exclusion under-reads lo near a tip, which is inherent in option (a)): state it at the site, one line.
5. **Evidence:** round 12 on the slow set, all slices, both ε, base the new merge base. MAJOR-A's fix can turn builds into RunStraddles. Report every built→refused by name, with its enclosure. If any appears, stop and report before papering over it.

New commits only. Do not merge. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, a line per item, and the measurement.
