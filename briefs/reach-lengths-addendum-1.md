(ONEROUND orchestrator) Reach-lengths fork, addendum to both designers (identical). The implementer measured the bare residual of each class near its piece, read only, on PR 9580's branch. Its message verbatim (unchecked; 'cut B' is its name for landing the floor without asking stored points against the reach):

> ADMISSION-FLOOR implementer, the read-only answer on cut B. Nothing pushed; a scratch test was run on the branch and reverted.
> 
> **Setup.** The bare reading near the piece is the point-on-carrier residual, read at f64 against Interval: certify's carrier_on_surface/within_band kind, and topo's incidence read. 2,000 draws, each point in the box, the stored point at the stated lever. "Floor" = 32·u·D = 1.23e-11; "band" = (K−1)ε.
> 
> | case | ε | rounding | × floor | × band |
> |---|---|---|---|---|
> | N2 plane n·(p−o), origin 5.33 km in-plane | least | 2.7e-12 m | **0.22** | 0.22 |
> | N1 cone residual, apex 4.0e6 m (kink-like, α ≈ 3.8e-5) | default | 4.4e-9 m | **357** | 0.49 |
> | N3 arc \|p−c\|−R, R = 2.5e6 m (just inside the reach, asked and passing today) | default | 1.9e-9 m | 151 | 0.21 |
> | N3 arc, R = 1e7 m (past the reach) | default | 7.5e-9 m | 605 | 0.83 |
> 
> What this says:
> - **N2** is not a rounding problem for this reading. The rounding is about 1u·|p−o|, so a plane origin stays under the floor out to roughly 20 km. Leaving the plane origin unasked (cut B) decides nothing on the wrong side for incidence reads at the slab's 5.3 km.
> - **N1 and N3** leave the floor by two to three orders of magnitude. The rounding stays under the band only because the reach is sized to the band: at the reach, the budgeted rounding (32u·length) equals (K−1)ε. The measured rounding is about 1.1u·length, so even past the reach these bare residuals are under the band out to about 8e6 m at the default ε.
> - Under cut B, an unasked apex is read with an error of about 0.5 band at 4e6 m. Any decision whose margin sits within that much of a band edge can land on the wrong side.
>   - This is not new on the branch: main has no reach ask at all, so main reads such cones the same way.
>   - The floor unit's ask is what would stop it; cut B removes that for apexes.
> - Charges, partly checked:
>   - Main still charges some cone readers by the apex lever. pair_section/cones.rs:607 charges rounding_charge(|o| + |apex − o|), and cone_torus.rs:404 charges by the ring size and |q|. Those widen and escalate rather than decide wrong.
>   - The carrier_on_surface and within_band residuals for cones carry no lever charge: those are the bare ones measured above.
>   - I have not audited every apex reader for a charge; the ~1,500 lines are not classified.
> - The plane incidence read in solid_contain.rs:4173 charges rounding_charge(1), per metre, not by the origin's lever. So it is bare in the lever, and it measured fine above.
