# PCERT — the plan

Pcurve certification: what a stored chart image is held to, how the
certifier refuses, and the guards and coverage claims around it. The
design is clause C4 of `crates/geom-brep/README.md`; what was done is in
`log.md`.

## Where it stands

**No P0 or P1 row is open.** The questions that the track was opened on are
closed: what a face with missing rows means at rest, the lane choices of
D3's `[verdicts.consumers]` (units E1 to E5), and the images across a closed
chart's seam and of a mirrored body. What is left is P2 and below, so the
track is worth a sitting only for one of the groups here.

## The P2 rows, by what they share

**Width at `Interval` at ε 1e-12.** An envelope whose enclosure starts at 0
and ends just past the band: it is width, and no miss. The fix has been the
same each time: trace the width to the datum that it starts from, and read
that datum once.

- `a-chart-images-radial-parts-and-limb-2s-twin-read-an-enclosure-frame-twice`
  first. It is easy, and may move the next two.
- `the-mirror-of-a-filleted-pocket-off-the-grid-escalates-its-rows-envelopes-at-1e-12`
  and `an-interval-base-cut-of-a-cone-does-not-build-at-1e-12`.
- `pcurve-envelope-escalates-at-interval-on-a-wide-arc`,
  `main-red-a-fan-mev-plane-x-nurbs-row-escalates-its-general-lane-at-1e-12`,
  `a-general-pcurve-evaluated-over-a-wide-parameter-widens-thousands-fold`.
- Behind them at P3:
  `a-ring-on-a-cone-builds-at-interval-with-two-thousandths-of-the-1e-12-band-to-spare`.
  A change that adds a rounding to a cone section's image can red its row.

**Incidence that is sampled, or read over the wrong span.**
`a-closed-conics-and-a-spline-nets-incidence-on-an-analytic-chart-is-sampled`,
`a-conics-incidence-is-read-over-its-full-turn-not-the-edges-span`,
`a-face-limb-two-reading-clears-a-carrier-on-the-other-nappe`,
`the-spline-incidence-read-dives-where-its-floors-already-decide`.

**How a refusal ends.** `an-undecided-reading-at-rest-ends-as-a-defect` has an
open design question and is weighed first, since the others read its answer:
`a-certify-errors-no-decision-arms-end-apart-from-the-one-table`,
`the-pcurve-mint-error-keeps-a-third-ending-table`,
`stored-contradiction-at-a-build-still-tells-the-lever-story`,
`a-stored-foreign-rows-at-rest-ending-depends-on-the-scalar`,
`a-minted-refusals-provenance-is-guarded-only-by-its-doc`,
`a-non-ruling-class-reading-in-band-at-the-join-ends-not-yet`,
`the-pose-gap-cannot-tell-through-the-singular-set-from-beside-it`. At P3,
`recourse-chain-stops-at-pcurve-certify-error` and
`pcurve-certify-escalation-renders-the-coincidence-menu-unlabelled` belong to
the same lane.

**The projected lane's readers and its second spellings.**
`a-ruling-read-in-band-meets-consumers-that-read-no-projected-image`,
`the-projected-box-forms-spell-the-point-reading-apart`,
`the-projected-frame-box-reads-an-uncharged-f64-restriction`,
`harmonic-range-and-harmonic-span-box-are-two-ranges-of-one-harmonic`.

The other P2 rows stand alone.

## Shared ground

`crates/geom-brep/src/pcurve_cache.rs` and its modules are edited by SECT,
SCALAR and EMBED as well. Run `python3 scripts/work.py territory --base
origin/main` on a branch, and read the last entries of `log.md`.

## Review

By the tiers of `memories/orchestration-model.md`. A unit that widens what a
certificate accepts gets a dual review: on PR 10026 it found a false accept
that the lane's own rows, all on a domain of exact length, could not show.
