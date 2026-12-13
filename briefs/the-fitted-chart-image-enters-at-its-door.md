# Unit brief: a fitted chart image is a proposal until its door

**Branch** `scalar/the-fitted-chart-image-enters-at-its-door`, from
`origin/main` (fetch first; take the sha you branch from and name it in
the PR body).

**Row** `work/scalar/the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t.md`,
whole, above all "Ruled, 2026-11-25 (`[ev]` PR 7641, merged)". The
ruling is the spec. This brief adds what moved since it was written.

**Ratified text** `crates/geom-core/README.md` DL5.2 (with its added
paragraph on what a door returns, and the "Float rounding" paragraph),
`crates/geom-brep/README.md` C6 and `[scalars]` as PR 7641 re-worded
them, and `docs/DUAL-DESIGN.md` DL3.

## What must be true (from the ruling)

1. A fit stays `NurbsCurve2<f64>` until the door of the check that
   admits it. `edge_nurbs::on_carrier_domain` stops lifting: its
   `from_computed` marker (`owed(the-fitted-chart-image-…)`) and its
   rows in `from-computed-sites.tsv` go.
2. The door that admits a fitted image takes the `f64` net, lifts it
   inside, runs its checks, and returns the certificate's envelope as
   what the check bounded.
3. `geom_core::solved` gains the net entry beside `decide_admit`: the
   one place a fitted net enters the scalar.

## What moved since the ruling (re-measure these first)

- **BOXFINISH's PR 9108 (landed 2026-12-13)** turned the six row doors
  into halves through `PcurveCache::through_the_door`. On main today,
  `certify_fitted` is declared over `Certifies` (a compile-fail pin at
  `Dual64`), while `certify_general` is generic and serves stated
  images as well as fitted ones (`RowDoor::Stated`; callers in
  `rest_rows.rs`, `general_climb_rows.rs`, `spline_door_rows.rs`,
  `tests/pcurve_general.rs`). At a dual, a row door runs its checks on
  the value channel and drops the record (DL3, as ruled in 9108's
  review). Measure:
  - which callers hand `certify_general` a **fit** and which a
    **stated** image (a stated image is the user's or a construction's
    net, already at `T`, and is not a proposal);
  - whether any dual reaches a door with a fit. On main, the fitted
    lanes are bounded `CertifiedEnclosure`, so none should.

  The ruling's answer is that the door for a fit takes `f64`, and a
  stated image keeps a door at `T`. If separating the two would change
  what a dual runs at a stated-image door, **STOP and report**. That
  question belongs to BOXFINISH's design row
  `work/boxfinish/a-dual-edge-door-builds-an-edge-its-base-refuses-at-checks-three-to-six.md`
  and the finish it names, not to this unit.
- **PR 9200** (`scalar/the-door-takes-the-enclosure`, in its fix pass,
  stacked on 9147) changes `decide_admit` to take an `Encloses` value
  that only a proving search mints, and derives the reach from it.
  - Your entry sits beside it in `solved.rs`. A net is admitted by its
    check (the certificate's limbs), not inside a bracket a search
    proved, so it should not take an `Encloses`.
  - Read 9200's version of `solved.rs` so the two entries read as one
    module, then write yours against main's. A textual conflict at
    merge is routine.
  - 9200 also moves `topo::pcurves::mint::computed_foot`'s marker onto
    your row. A computed foot builds a fitted proposal under PR 7641's
    door, so treat it as one of your sites if it lands first. If it has
    not, say where it stands.
- **PR 9203** (`scalar/one-foot-on-a-carrier`) writes the feet on a
  carrier. Do not edit `replace_face::carrier_foot`, `pair_section`'s
  `polished`, `Curve3::polish` or `Foot::on_carrier`.

## Rows and measures

- **The proposal has no other entry.** Grep for every
  `from_computed` / `from_f64` that lifts a fit's knots, poles or
  weights. After this unit the net entry is the only one; the hit list
  and its disposition go in the PR body (discipline §5).
- **A mutant that perturbs the lifted net by one band** (or lifts
  without the inside-the-door check) must turn a row red. Name the row.
- **Stated images unchanged.** A row through `certify_general` with a
  stated image gives the same answer before and after, at `f64` and
  `Interval`, plus a dual row if one exists today.
- **The envelope comes back.** A row in which the door's returned bound
  is the certificate's envelope, and is what a reader then reads.
- Run the fast sets of `geom-brep`, `topo`, `sweep` and `editor-core`,
  and the slow sets of every file you touch.

## Coupled lanes running now

PR 9200 (the door), PR 9203 (the feet), PR 9147 (the composite;
`certify.rs` `admit_stored`), and PR 9142 (the edge door through the
bridge; `minting_attach` / `certifying_attach`). Say in the PR body
where your change meets each.

Review tier, logged at dispatch: SINGLE FULL, on Fable 5.2.
