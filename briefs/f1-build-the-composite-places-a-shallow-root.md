# F1 build: PR 9147, where a searched root is placed at `f64`

Your current fix pass, `briefs/fix-the-composite-states-its-enclosure.md`, held
F1 out. Three designers have now weighed it and agree. This pass builds what
they agreed. The text questions it raises (two sentences for the "Float
rounding" paragraph and DL5.2, and whether an `f64` run may read `Interval`)
go to Ev on a separate `[ev]` PR that the orchestrator opens. They do **not**
hold 9147: everything below applies ratified text.

`docs/prompts/implementer-discipline.md` binds as before, foreground rule
included: never arm waiters or background chains for your own builds or
tests, and launch anything that outlives a 600 s call `setsid`-detached, then
poll it in the foreground. Build on your fix-pass head, and merge `origin/main`
in first (merge, never rebase).

## The ratified text this applies

- **DL5.2** ([ev] 8145): a stored root lies in "the enclosure of the model's
  root its search proved", and readers decide for every candidate.
- **geom-core README, "Float rounding", the re-posing paragraph** (PR 6964):
  where what is decided is singular at the pose and no re-posing removes it,
  the pose's band also reaches as far as the quotient's lever passes the run's
  rounding reach `R = box·(K−1)·ε/ADMISSION_FLOOR`
  (`geom_core::tolerance::rounding_reach`).
- **`[simple.conditioned]`**: pose it well-conditioned where the result is
  decided, then read `f64` as real numbers. Nothing charges rounding.

A root's place along the curve is such a quotient: its residual over its
crossing's sine. So the walk poses the crossing first, and then brackets it
in one of two ways.

## Build

1. **Pose each crossing before bracketing it.** The lever is `L ÷ s`:
   - `L` is the span's control-hull far distance from the world origin (the
     largest `|P|` over its control points), plus `|surface's stated origin|`,
     plus the surface's radii (`r`; `R + r` for a torus; nothing for a plane).
     It is read from above. A closed form applies the same rule to its
     formula's inputs, with its divisor as the sine.
   - `s` is a lower bound, over the bracket, on the crossing's sine
     `|F′| / |C′|`: the residual's slope over the curve's speed, read from
     below. If `s` is not proved positive, the crossing is shallow.
   - If CONIC's PR 9160 has merged by the time you build, share its `L`
     helper (`span_reach`'s magnitude) rather than writing a second one.
     Share `L` only, never 9160's `R` read off a band. If it has not
     merged, write the helper and say so in the report.
   - Compare `L ÷ s` against **the session box** (`SESSION_BOX_EXTENT`). The
     box stands in for `R`, which is sound because every admitted run has
     `R ≥ box`. Put the comparison in one named place, with a doc line saying
     `R` replaces the box there once a `Tol` reaches the walk.
   - **Do not thread `Tol` or `R` into `cross` or the walk.** ONEROUND owns
     that threading (`oneround/conic-distance-walk-wip`). It turns the box
     into `R` as a gain later, not as a fix.
2. **Steep** (`L ÷ s ≤ box`): the adjacent-float bracket from your fix pass
   (F3), unchanged.
3. **Shallow: place the root, don't refuse it.** The bracket's ends are
   residual signs decided past the band, the ordinary `f64` verdict, on
   opposite sides. Build it from `sign_change`'s straddle path: an end inside
   the band moves outward until its sign is decided. Its length, about
   `2Kε ÷ s`, is the root's reach. The walk closes the bracket on the
   **residual**, never on the torus form.
   - **The residual's slope is decided of one sign across the bracket**
     (the walk's own slope verdict), so the bracket holds one meeting. A
     sign change alone shows an odd count of roots, not one. Where the
     slope is not decided, the walk does not place the root (`Stretch`).
   - **One tier, wherever `L ÷ s` passes the box**, including where `L`
     itself does. There is no separate rule for `L` past the box. The ends
     are signs read on `L`, so they rest on a weaker premise than any read
     of the place, which is read on `L ÷ s`.
4. **`Bracket` records which reading closed it** (adjacent float, or decided
   past the band), so `changes_sign` in `certify.rs` re-reads the ends the
   same way.
5. A shallow bracket makes `decide_each` return `Stretch`, so
   `joined_on_face` refuses there. That is sound; keep it. `decide_every`
   still answers.
6. **Not built:** no chain-count factor on `L`, no third tier (an `L` past
   `R` refusing), and no fallback to main's lever reach (8145 retired it).
7. **Text:**
   - The README sentence "admitted only inside the bracket its search closed
     on" stays true.
   - Do **not** edit DESIGN.md's DL5.2 or geom-core's "Float rounding"
     paragraph; those sentences go to Ev.
   - Doc comments state what the code does and cite the PR 6964 re-posing
     paragraph for the pose.
8. **The P3 row** `work/scalar/dl5-2s-proved-enclosure-at-f64-is-the-real-number-readings.md`
   (filed on this branch in `3fbea31fd9`) is replaced, not ratified. Turn it
   into a row for **the swap of the box for `R`** (P2, blocked on ONEROUND's
   threading being cut from its WIP as its own unit, cited by branch and
   commit `0cb618697`). File one P3 row for the follow-on **re-posing of the
   residual in the surface's chart frame**: `L` loses its two world-origin
   terms, so a part far from the origin stops being shallow, and the door's
   re-read moves with it. `python3 scripts/work.py lint` must pass.

## Measure before landing (numbers in the PR body)

- **(a) The PR 7140 count.** On the suite at ε 1e-6, 1e-9 and 1e-12, and on
  the demo tour, count how many crossings the box interim sends to the
  shallow side, and list what box plus band newly refuses against main.
  Name each new refusal's test. **If an existing test row moves, report it
  to the orchestrator before re-baselining it.** The box is a stand-in for
  `R`, so a refusal there may be one that `R` would not make, and whether
  to re-baseline or hold the shallow side is the orchestrator's call.
- **(b) The band bracket against the exact oracle** on the designer brief's
  six fixtures. The fixtures are in R1's rows
  (`scalar/review-composite-r1`, `crates/geom-brep/src/curve_face/composite/r1_probe_rows.rs`)
  and the oracle is that branch's `review-probes/composite-r1/oracle.py`.
  Show that each fixture's model root lies in the stored bracket.
- **(c) The monotone verdict.** Find out whether `spline_composite_slope`
  (the `f64` monotone verdict) can be misread past `R`. **If it can, stop and
  report before building more**: the slope then owes its own pose.

## Report

Send the orchestrator:
- your head;
- (a)–(c), with numbers;
- what moved;
- every deviation from this brief, with its reason.

Update the PR body so it describes the unit as it then stands.
