# at-rest-table-reach: build the shared-run arm (PR 9314)

The fork has been weighed. Read `[ev]` PR 9384's body and diff (`crates/topo/README.md`, the tier 3′ census paragraph) in full. The design to build is the part both designers agreed on, plus the three-arm form that the diff states. Ev may choose the two-arm form instead; if so, only the sliver-band arm changes, so keep that arm in one place.

Build on `heldrecords/at-rest-table-reach` from b99e2b6130:
1. **The reading, in geom-brep.** Give it one name, for "how far two faces both run off a shared locus".
   - Read it on each side of the locus: the lesser of the two faces' runs across the locus, in the common tangent plane. The arm is the greater of the two sides.
   - Line locus: each face's cover support along ±t, with t = dir × n and n the table's decided common normal. The n row never enters.
   - Coaxial circle: the axial row where the meridian tangent is axial, and the radial row where it is radial. Where it is oblique, read each face's meridian window when the face is a band trimmed by latitude circles. That is radius × the chart's v span, widened by the cover's stated allowance.
   - Otherwise refuse `NotCertifiable`, with no stand-in.
   - Delete `box_reach_about` and the box arm of `cover_reach_about`, wherever only the table reads them.
2. **The verdict on the run.** Decide the run as any margin is decided.
   - Zero, from above, and absorbing the cover's stated allowance (use `Band`'s read-about-a-pad door): the pair is `LocusOnly`. No `so`, no deferred reading and no crescent; parallelism takes `folded_parallelism`. Make a zero-length sagitta arm unrepresentable, for example as `Beside(Lever) | LocusOnly`, minted only by the reading.
   - In the sliver band: refuse, typed.
   - Definite: the sagitta at the run, as today.
   - Add a debug assertion that a `Claim::Contact` record never reads `LocusOnly`.
3. **Callers.** The door, the at-rest table and `tangent_pair_relation`. Move `sectors::tangent_lump` and injective's arm only by a NOTE on the lump row, naming the new reading as their fix.
4. **Pins.**
   - Kissing rods at seam phases (0,0), (0,π/2) and (π/2,π/2), at h = 1, at the default ε and at 1e-12. They build. (0,π/2) at h = 3e-5 may stay with the lump row; say which.
   - The bore witness: δ = 1e4 bands, the sheets sharing ±1e-3 rad. It escalates.
   - The same bore rotated 45° about z reads the same arm.
   - Two faces each ending 0.6·Kε past the line on opposite sides: they refuse in the sliver band. This is the pose Ev's answer decides; give the pin a name that says so.
   - An exact torus kiss that reads Zero, not refusing on padding.
   - Invert `two_rods_whose_seams_lie_on_the_ruling_refuse_at_the_door` to build, and take out the row text "That is what the faces' meet holds".
5. **Filing.** File heldrecords rows for what designer A found outside this PR: `table_extent` with no reach still levers the sagitta at the locus's length along the line, in the surface-level `tangent_locus_relation` and in the rim arm's `bend_changes_sign`. Skip any row that already exists.
6. **Evidence.** Probe the slow set against b99e2b6130's merge base, as before. The 16 `a_*` reds and the 11 at 1e-12 should return to built; no built→refused. Then merge main, and put the measurement in the PR body.

Do not merge. PR 9314 lands after Ev answers PR 9384. Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message: the head, what moved, the measurement, and the rows filed.
