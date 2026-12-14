# PR 8994: second-round adjudicated union (fix pass 3 ran off this)
Previous head cc4635bb4c. Fix-pass-3 head 9bd3450a7d.
Second-round probe branches:
  band/line-contact-rereview-c67544 (rr_probes.rs)
  band/line-contact-rereview-135f56 (review_lc_rr_probes.rs)

MAJOR A residue. Step 6's seam merge (open/contact.rs ~838-886) pushes the merged seam edge to rec.dead.edges, so another contact's line record riding on it dies with it.
  - Rod in an L corner with its seam at the quadrant: records 6→2 (want 3).
  - Kissing rods on a plate: seams at −π/2 give 9→4; seams at 0 orphan VV end records.
MAJOR B residue. When neither foot's half-edge reaches_line, the mef new-face side falls back to an arbitrary choice (~424-429, ~477-483).
  - Rod in bore: a negative bore seam refuses BodyNotIntact "…only along its end arcs" (24 of 56 cells).
  - Both seams at π/2 with r>1/3 refuse.
MINOR 1. A band face wears a source cap's key, by the same fallback.
MINOR 2. A seam at or within ~1e-9 of a foot fails as Op{"contact rim split", SplitParamNotInterior/Escalated} (defect class), and a quadrant seam at r=1 refuses UnsupportedGeometry. Both unfiled.
NOTE a. The feature-inside-band row's text is wrong (the refusal is FaceClearance, not WhollyInside, and absorbing the notch is wrong).
NOTE b. sources.allowing(&annulus) opens the never-kill-a-source-face door to whatever the flood reached.
STYLE. Whole-body seeding scan (~546); stale docs (~14-16, ~40-41, ~322); mid-file use; a third sampling constant; loop_turn divides by an undecided length; the seam pin covers one sign and has no consumed() check.
