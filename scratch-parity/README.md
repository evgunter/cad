# Census ↔ embedding-question parity, in one solid (measurement, scratch)

Branch `embed/census-question-parity` off `origin/main` @ 79b9c1051. Never for main.

Probe: `crates/topo/src/census/parity_probe.rs`, reached through a scratch
`AtRestPolicy::parity_probe` hook (f64 and Interval arms) at the end of
`census_with`, so every census run in the suite is measured. With
`CAD_PARITY_FINISH` also set, `AtRestBody::validate` (a) probes tier 3's
handed coincidences the gate refuses unbacked and (b) runs
`census_and_certify` after its confirm and discards it: HELDRECORDS'
variant (ii) reach. Each finding placed in ONE solid (`census_finding_solids`,
plus face-pair kinds it leaves unplaced, plus escalations on a body of one
solid, tagged ONE-SOLID-BODY) has `clearance::embedded` asked of that solid's
faces (whole) and of the faces at the finding's cells (local), at the
census's own tol (all rows: default ε = 1e-9), budgets depth 40 / 65 536 pairs.

Runs (all local, debug):
- D: topo, `ci` profile (5415 rows), probe + finish hook: all pass.
- E: topo slow set, 154 rows matching census/keel/slit/pinch/touch/…: 3 fail
  (GREEN's filed main reds, the keel/slit rows' own question asks hitting the
  pair budget), 2 cut at 600 s (probe lines kept).
- C: sweep + editor-core, the 100 rows HELDRECORDS (ii) names; the lune-within-band
  and rim-star rows stopped at 50/40 min (probe lines kept).
- A, B: earlier topo passes (subsumed by D).

`table.md` is the classified table (`table.py` over run-{c,d,e}.tsv). A row is
one test × scalar × reader (census door, or the finish hook).
