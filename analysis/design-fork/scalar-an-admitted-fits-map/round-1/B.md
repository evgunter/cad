# Designer B: first report, as delivered (2026-12-14, about 01:13Z)

Harness usage: 222,279 tokens, 51 tool uses, 496 s.

## For Ev

**Recommendation (likely): a fit gets no general map. Four things can happen to a `Fitted` row, and only one of them needs anything new.**

1. **Kept as it is (a clone).** Moving, mirroring, splitting, re-checking or copying a row inside one body or between bodies at one scalar keeps the same admitted fit. `T::Admits` is already `Clone`. Nothing new.
2. **Moved to another sheet of a closed spline wall.** This is the one derivation production code does on a fit. It needs one new door in `geom-core`, and one sentence in DL5.3.
3. **Read.** A reader opens the fit with `Real::admitted` and works on the bare net. It makes no new row.
4. **Fitted again.** At another scalar, or wherever the carrier's parameter changed, the fit-and-admit door there makes its own. A fit never crosses scalars.

Terms: a *row* is the chart image stored on a half-edge. A *wall* is the spline surface a row lies on. A *sheet* is one copy of a closed wall's chart, a whole number of periods along. The *deck element* is that whole number, stored beside the row.

**Premise check.**
- "`Admits` has one maker and no map" is true in prose only. `CertifiedEnclosure::admit` is public and takes no evidence, so any code at a certifying scalar can make one, or map one by re-wrapping. What is missing is narrower: code written for every scalar (`T: Real`) has no way to build a `T::Admits`. (sure)
- The issue is evidence of one type doing two jobs. `Pcurve<T>` is both what a body stores and what readers derive from it (a row on another sheet, a row enclosed at `Interval`). Stated data can be re-derived freely; a proposal cannot. So the generic maps (`map_scalar`, `map_affine`, `translate`) claim more than a fit can honour. (likely)
- `Pcurve::map_scalar<U: Real>` cannot stay total whatever is chosen: from `f64` to a dual there is no `Fitted` value to return. (sure)

**What each operation produces from a `Fitted` row, by its production callers.**

| Operation | Reaches a fit in production? | Result |
|---|---|---|
| Rigid motion, reflection (`topo::transform`) | yes | The same row, cloned. The wall's net moves; a net-chart image is unmoved under both hands. |
| Face reversal (`revert`, `mirrored_v`) | no: it mirrors plane rows only | Nothing. Typed refusal arm. |
| Reflection of the chart (`map_affine`), sphere twin | no: analytic charts and spheres only | Nothing. Typed refusal arm. |
| Whole-period sheet move (`shift_branch`, `Deck::apply`: the loop lift, the joint read) | **yes**, on a wall closed in `u` or `v` | The same admitted fit on the other sheet, still `Fitted`. |
| Arbitrary chart offset (`translate`; the cone offset in `replace_face`) | no: refused before it gets there | Not offered for a fit. |
| Line parameter stretch (`stretched`) | by type yes; today it answers "corrupt" | Fitted again on the moved carrier. |
| Edge split (`split_cache`), `restated`, `recertify`, tier 3 | yes | The same fit cloned, and its check run over the new span. No new admission. |
| Read at `Interval` (`clearance`'s `row_of`, the one caller) | yes | No row. The reader opens the fit and encloses the net. |
| Copy to another scalar (`copy_out`, `RowImage::earned`) | no caller outside its own rows yet | The target fits its own. |
| Entering a description (`EdgeDescriptionSpec::chart_image`, shared rows) | no | Refused: a description states data. |

There is no scaling operation: `transform` takes isometries only. No production code embeds an `f64` row at another scalar. (sure for both, by search)

**Why a sheet move may carry the admission.** The check that admitted the fit bounds how far the wall composed with the fit lies from the edge's curve. On a wall closed in `u`, moving the net by whole periods of `u` gives the same curve on the wall. So what the check bounded is unchanged, and the result is the same proposal presented on another sheet. That is not true of an arbitrary chart map. (likely)

**Worked example.** A diagonal edge on a closed lofted tube crosses the tube's seam.
- The body stores the fit on the principal sheet, and a deck element of one period.
- The trim reader asks for the loop's lifted rows. It gets the same fit moved one period, still `Fitted`, so it knows it reads a proposal and carries its envelope.
- Rotate the body: the row is cloned, and the wall's control net moves.
- Copy the body to another scalar: that scalar's door fits and admits its own row. At a dual there is none.

**The final state.**
- `Real` gains one method, the *carry*: from `&T::Admits<C>` and a closure, a `T::Admits<D>`. It is written for every scalar and has no values at a dual. Like `admit`, it takes no evidence. Its callers are listed in a gate file, as `from_computed`'s are. There is one caller: the whole-period move.
- `CertifiedEnclosure::admit` becomes private to `geom-core`. `solved::admit_net` hands back the held form (`T::Admits<N>` and what the check bounded), so no bare admitted net exists between the check and the row. "One maker" then holds by type.
- `Pcurve::map_scalar` returns no image for a `Fitted` row. `map_affine` refuses one, typed. `translate` is not offered for one.
- A row's record for crossing scalars (`RowImage`) says "a fit: derive it here" instead of holding a net.

**Ratified text I would change: DL5.3, one sentence** (`crates/geom-core/README.md`). Today: "Only the door that admits a proposal makes one." Proposed sense: only that door makes one; an admitted proposal is presented again only by a listed map under which what its check bounded is unchanged (today, a whole-period move on a closed chart); it is never mapped to other geometry and never crosses scalars, where the door there admits its own. I could not check that sentence's provenance on its PR (see below).

**Alternatives.**
- **A general map on `Admits`**: any closure, and every `Pcurve` map keeps a `Fitted` arm.
  - For: the least change; `Pcurve`'s API stays uniform.
  - Against: any `map_points` yields a curve called admitted that no check bounded. `map_scalar` still has no answer at a dual. DL5.3's point rests on review again.
  - Reversible.
- **No carry at all**: a fit that needs another sheet refuses as its lane's frontier.
  - For: DL5.3 stands as written.
  - Against: a fit that crosses a closed wall's seam cannot be trimmed, meshed or integrated. A `General` row can be today. I found no corpus body that needs it. (unsure)
  - Reversible; the nearest alternative to mine.
- **Re-admit each derived net by running the check again at `T`.** Against: this brings back the at-`T` door your ruling removes, costs a hull check per read, and lets a reader make a finding.

I lean to the recommendation over "no carry" because the lift is how every reader sees a loop on a closed wall. If you would rather keep DL5.3 untouched, "no carry" is coherent and loses only seam-crossing fits.

**Confidence.**
- Clone suffices for motion, split and re-check: sure.
- The sheet move is the only value-changing operation production runs on a fit: likely. Searched by caller; not run.
- The target fits its own at another scalar: likely. A dual body has no fit to hand over, so its base must fit in any case, and one rule for every scalar follows.

## For the orchestrator

**Brief vs tree.**
- `Pcurve::Fitted` already exists at this head as an at-`T` arm (`Fitted(Arc<NurbsCurve2<T>>)`). Its docs say no mint site derives one. The unit redefines it rather than adding it. About fifty match sites name it.
- The log entry "2026-12-13 22:05Z" is in neither `origin/main`'s `work/scalar/log.md` nor the worktree's. I worked from the unit file and the PR 9208 body in `~/.local/share/cad-work/`.
- `topo::copy_out::copied_out` has no production caller. Its only callers are its own rows; `validate.rs` uses `stored_differences` only.
- Not checked: the PR that wrote DL5.3's "Only the door…" sentence. The GitHub server did not connect, and `git log --all -S` on the phrase returned nothing in this checkout. Your log (2026-12-04, PR 8168) records the private-field wrapper as a call made without Ev.
- Not run: nothing was built or executed. All reachability claims are by reading callers.

**Production callers I found (tests excluded).**
- Makers: `Pcurve::General(` is built in production only at `certify_general`'s `enter`. `Pcurve::Fitted(` only inside `certify_fitted` and `fitted_defects`.
- `map_affine`: `transform.rs` `reflected_image` (analytic class only; plane and net classes clone), `pcurves/mint.rs` `sphere_twin`, `mirror_v`.
- `mirror_v` / `mirrored_v`: `revert.rs`, through `EdgeCurve::with_chart_v_mirrored`, plane charts only.
- `shift_branch(_v)`: `joint.rs` `Deck::apply` (called from `pcurves/lift.rs`, two sites), and `pcurves/decision.rs` on the spline branch, which lifts and then calls `eval`.
- `translate` with a free offset: `replace_face.rs` `shift_chart_v`, which answers `None` for `Fitted` and `General` first.
- `stretched`: `transform.rs` `map_isometry`, two sites.
- `Pcurve::map_scalar`: `clearance.rs` `row_of` (to `Interval`), `copy_out`, `PcurveCache`'s `MapScalar` impl, `EdgeCurve`'s, `SharedRow`'s.
- Clones of a row's image: `split_cache` and the neighbour read in `pcurves/site.rs`, `derived_pcurve_of` in `mint.rs`, `Body::stated_pair_image`, `boolean/combine.rs`, `boolean/spline_known.rs`.

**Implementation points the unit should carry.**
- The door's check must read the net, not a `&Pcurve`. Today `certify_general` builds the `Pcurve` inside `enter`, before the check. With `Fitted` holding `Admits`, that would wrap before the check has run. `fitted_record` already splits a row into `(image, FittedOnly)`, so the checks can take the net from either a bare candidate or an admitted row.
- `admit_net` returning `(T::Admits<N>, B)` makes `solved::Admitted<N, B>` unnecessary for nets. `Admitted<T, Reach>` for numbers stays.
- `Body::stated_pair_image` clones a spline-wall row into a `StatedImage` for the edge door, and `copy_out::edge_earned` crosses it by `ValueChannel`. With "the target fits its own", the base's edge door needs the base's row before the edge is attached. Rows are earned after edges in `copied_out` today.
- `derived_pcurve_of` wraps a stored row as `ChartImage::Stated`. For a `Fitted` row that name is wrong, though it is only a clone.
- `EdgeDescriptionSpec::chart_image` accepts any `Pcurve`. It should refuse a `Fitted` typed, or take a type that has no such arm.
- Add to the unit's reader list: `Deck::apply` / `shift_along`, `map_chart`, `split_cache`, `clearance::row_of`, `RowImage::earned`, `stated_pair_image`.
- A cheaper crossing exists where a scalar's values are points: hand the `f64` candidate to the target's `certify_general`, as an approximating surface crosses as its spec. It cannot serve a dual or a wide `Interval`, so I did not make it the rule.

**Defects off the question (none filed; this lane is read-only).**
- `transform.rs` `map_isometry`: a line carrier whose direction the isometry squares has its rows passed to `stretched`, which answers `None` for a 2-D net. The body then refuses as `TransformError::Corrupt` with "a line's chart image is not affine in its parameter". The comment there says no door builds such an image. The mint's general lane does, for an off-iso straight edge on a spline wall (`pcurves/mint.rs`, the general lane's comment). Whether a rotation at `f64` ever squares (`UnitVec3::kept_or_squared`) I did not establish. Belongs in `work/scalar` or `work/pcert`.
- Two unrelated things are both named `Unadmitted`: `geom_core::real::Unadmitted` (the type with no values) and `geom_core::solved::Unadmitted` (a refusal enum). `Admission` and `Admitted` likewise sit side by side.

**Housekeeping.** One of my commands wrote a file list to `~/.local/share/cad-work/scalar-fork-map-designer-b.files`, beside my directory instead of in it. I moved it to `scalar-fork-map-designer-b/files` straight away. Scratch is now only that directory (`files`, `log.md`). The worktree is clean.
