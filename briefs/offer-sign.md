# Lane `heldrecords/offer-sign` — main red: offer_rows quotes a positive margin on neighbours_lifted_in_band

Row: `work/green/main-red-offer-rows-neighbours-lifted-in-band-quotes-a-positive-margin.md` on main (GREEN's, P2, E; no orchestrator on GREEN). It holds `gate ok` red on every PR whose diff touches `crates/topo/src/boolean/mod.rs` or `offer_rows.rs` (two of HELDRECORDS' PRs today). Claim it by `git mv` into `work/heldrecords/` in your PR (id unchanged; `work/README.md` "Claiming moves the file"), and read the closed sibling `main-red-two-offer-rows-quote-a-positive-margin-against-a-negative-case` (`git log --all --oneline -- '*main-red-two-offer-rows*'`) for how those two were settled.

Branch `heldrecords/offer-sign` off `origin/main`; PR base `main`.

Owed: find which end has the wrong sign — the case's declared `-D`, or the gate's quoted margin for coplanar neighbours lifted in band — by reading what the margin means at the site (`CoplanarNeighbours`, GATE_SITE) and what its twin `neighbours_lowered_in_band` does. Fix it at that end: change no tolerance and no geometry to make the row pass. Then run `every_offered_tolerance_passes_just_below_it` (and its siblings in `offer_rows`) at the three ε rows. If the gate's sign is right and the case is wrong, re-declare it with the reason in the PR body. Bisect only if the cause is not readable.

Review tier: orchestrator's read (an E row whose fix is a sign at one site), unless the cause turns out to be more than that; then say so and stop.

Standing rules: `briefs/common.md` on this branch.
