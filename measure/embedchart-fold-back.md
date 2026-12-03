# embedchart/fold-back: the witnesses through the census door

MEASUREMENT ONLY, never merged. This branch: `embedchart/fold-back` + the census door
(`TMP_GATE`, from `embedchart/design-rpe-B`) + switches: `TMP_PR8050` restores PR 8050's
refusal of a run past a row's end (the "before"), `TMP_RPE` prints each corner of a row
with no form past its vertex, `TMP_SEP` the separator each piece pair is parted by,
`TMP_RELAX` drops a closed form's ask past the vertex (one run only).
Dev profile, `CARGO_PROFILE_DEV_OPT_LEVEL=1`, f64, each test alone, binary run directly.

- `merged/`: on the PR's head after 8050's fix pass (`eea8d9b6`). The witness set,
  before and after (`merged/witnesses/`), the cavities with both traces, the body rows
  before and after, the tour walk before and after.
- the top level: the same on 8050 `6186177a` (superseded; kept for the relax sample,
  `relax/`, which was not rerun).

No verdict moved anywhere but the two cavities' cap × cone pairs (to Embedded); no
`Crosses` or pinned refusal moved to Embedded. The tour: 82 of 85 hold, identical
verdicts. The spline section row: 4 asks Embedded, then the next ask is still walking
at the 1200 s timeout, before and after alike.
