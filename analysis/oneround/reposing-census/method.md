# Method: the instruments, their counts, their blind spots

Read-only pass, 2026-12-11, at `origin/main` as of this branch's base.
Nothing was built or measured. Seven readers each covered one file family
against one brief. Their rows were merged and de-duplicated by file and
function into `sites.tsv`; the cut into units is mine (`units.md`).

**Totals.** `sites.tsv` holds 215 rows, 510 site occurrences, in rows
whose disposition is not `-`. Another 16 rows are `running` doors, whose
callers are the sites.

- **By first disposition letter:** `b` 181, `d` 133, `a` 71, `c` 82,
  `e` 32, `f` 11. 23 rows (82 sites) carry an `f` somewhere; these are the
  questions in `questions.md`.
- **By crate:** geom-brep 330, topo 109, geom-core 27, geom 23,
  profile 12, mesh 5, editor-core 3, viewer 1.
- **Why counts run past the gate's.** A reader counted each `Rounded`
  construction, each field read and each propagation step. The gate
  counts a file's door spellings. So `pair_section/gap.rs` is 24 on the
  gate and more here, and `half_angle.rs` is 1 on the gate and 11 here.

## 1. `scripts/gates/bare-rounding-sites.tsv` and its gate

- **Hit count:** 284 production sites in 46 files; 508 test sites in
  217 rows.
- **Cross-check:** the gate was run, and its `BARE_ROUNDING_LINES`
  listing read for every production file. It passes at 284.
- **Could not match:**
  - geom-core as a whole, by design: `rigid_motion`, `unit_vec`,
    `one_line`, `predicate`'s `Band::rounding`, `tolerance`, `exact`;
  - a method read of a `Rounded` received from elsewhere
    (`.room()`, `.toward_zero()`, `.magnitude()`, `.lower_end()`,
    `.error`). It counts constructions and `with_…` calls only;
  - crate-local ulp constants and helpers, such as `SSI_*_NOISE_ULPS`,
    `LEVER_ULPS`, `CEILING_PAD` and `cert::ROUNDING_ULPS`;
  - a charge made in a listed file and read in an unlisted one:
    `cert::rounding_allowance` in `mesh::{join, validate}`,
    `injective::few_ulps` in `clearance`, `ring_path::resolution` in
    `spline_wall`, `pose::conic_quadric_noise` in `slit`, and
    `RigidMotion::rounding()` read in `implicit` and `pcurve_cache`;
  - an `f64` field named `rounding` that holds an enclosure width
    (`CarrierNet::rounding`, `NetSize.rounding`);
  - bare literals (`1e-12`, `2^-46`).
- **Second pass:** sections 3 to 6 below. Every gap above has rows in
  `sites.tsv`, tagged `GATE MISS` in `notes`.

## 2. `scripts/gates/rounded-bound-reads.{sh,counts}`

- **Hit count:** 30 registered entries. 7 are real exits: `door` ×6 and
  `size` ×1, in `circle_roots`, `pose`, `implicit`, `pcurve_cache`,
  `spline_incidence`, `spline_trim` and `vertex_section`. The rest are
  `other`, fields named `error` on other types, and one `mutant`.
- **Could not match** (its own header says so): a destructured
  `Rounded`; a bound read through a door it does not list and combined
  by hand.
- **Second pass:** every one of its real exits is already a row from
  section 1 or 3. The gate adds no site the census lacks. Its deletion
  is in U0.

## 3. `geom_core::running`'s public items, by name

- **Method:** each `pub` item (`running.rs` lines 35–681) was grepped
  outside geom-core, with comment lines dropped. These are raw counts,
  tests included where a large file's test block was not separated:
  - `rounding_charge` 100, `Rounded::exact` 48, `Rounded {` 37,
    `exact_vec` 34, `Tracked::` 24, `.magnitude()` 21, `.quotient(` 18,
    `UNIT_ROUNDOFF` 15, `.with_charge(` 10;
  - `.upper_end()` 8, `.toward_zero()` 7, `.room()` 6, `.lower_end()` 6,
    `.divisor(` 5, `direction_rounding` 4, `div_exact` 4,
    `dehomogenized` 3, `summed_bound` 3;
  - `net_drift` 2, `box_drift` 2, `outward_ends` 2, `distance_toward_zero` 1,
    `widest_bound` 1, `weighted_bound` 1;
  - `euclidean`, `unit_defect`, `SHORT_CHAIN_ULPS` and `DIRECTION_UNITS`
    0 outside geom-core.
- **Production callers** of each door were then traced by name: the
  `door:` rows of `sites.tsv`, and `units.md`'s section on the doors.
  Which PR added which door was read off each PR's patch to `running.rs`
  (`gh api …/pulls/N/files`):
  - PR 7145 added none;
  - PR 7221: `lower_end`, `upper_end`, `with_charge`;
  - PR 7652: `Rounded::{step, ratio, outward_ends}`, `dehomogenized`,
    `Tracked` and its methods;
  - PR 8247: `abs`, `doubled`, `net_drift`, `summed_bound`,
    `widest_bound`, `weighted_bound`, `box_drift`, `euclidean`.
- **Could not match:** a method whose name is shared with `f64`
  (`abs`, `sqrt`, `square`, `hypot`), whose `Rounded` receivers grep
  cannot tell from plain floats.
- **Second pass:** read at the sites by the readers. `Rounded::abs` has
  no production caller found. `sqrt`, `hypot` and `square` were read
  only inside the families that call them (`implicit`, `conic`), not
  traced tree-wide. That is a remaining gap.

## 4. `Margin`'s and `Band`'s rounding-taking doors

- **Method:** grepped `predicate.rs` for `pub fn` with `charg`, `floor`,
  `slack`, `round`, `less`, `toward`, `noise` and `pad`.
  - Found: `Margin::less`, `Margin::less_floored`, `Band::padded`,
    `Band::rounding()`.
  - `with_charge`, `charged` and `Reading::charged` are not on `Margin`:
    `with_charge` is on `Rounded`, and `charged` is a local function
    name in `line_quadric`, `solid_contain` and `census`.
- **Hit count:**
  - `Band::rounding()`: 4 production callers, all rows in U11.
  - `less` and `less_floored`: 6 hits. The one rounding caller,
    `spline_trim`'s `less_floored(cut)`, is a row in U2; the rest take a
    band or a geometric reach (`e`).
  - `padded`: 9 production hits. All are boxes padded by a geometric pad
    or the band, except `topo::boxes`' `padded(rounding(…))`, which is in
    a `#[cfg(test)]` block.
- **Could not match:** a margin built by hand as `Margin::of(x − charge)`.
  These were found by the readers at their sites
  (`gap − read − cut`, `residual.abs() − noise`).

## 5. The conic readers of PR 7523's third decision

- **Method:** grepped `crates/geom/src` for functions returning a
  `Rounded`, a `(value, error)` pair, or a struct with an
  `error`/`rounding`/`noise` field. Every production caller was traced.
- **Hit count:**
  - `Conic::running_point`: production callers only through
    `implicit::running_offset`, which has three.
  - `Height::running_at`: tests only.
  - `geom::plane_offset_rounded`: callers `splitting::classify` and
    `vertex_section::Offset::of`.
  - `Frame::rounding`: callers `implicit::circle_sphere_harmonic` and
    `pcurve_cache::frame_defect`.
- **Could not match:** a second spelling of the same evaluation outside
  `geom`. Found one by reading: `implicit::conic_torus_jet` re-implements
  `transcendental` and a centre-form chain (U8 and U3b).

## 6. The shape sweep

- **Scope:** the gate's own production view (`gate_rust_code
  --skip-cfg-test` and `gate_test_only_mounts` from `lib.sh`, 554
  test-only mounts). Excluded: the 46 listed files, `running.rs`, `*_rows`,
  fuzz, test support, and modules gated on `test` or `test-support`.
- **Patterns and production hits after exclusions:**

| Pattern | Hits | Real rows |
|---|---|---|
| `\d(\.\d)?e-1[2-7]` | 22 | `pair_section::farthest`, `patch::over`, `projected_edge::turns_name`, `rotational`, `march` dedupe, `projection_policy`, `min_norm`, `clearance::coincidence`, `pickindex`, `lift`; the rest are fixtures |
| `ulp\|ULPS` | 50 | `SSI_*_NOISE_ULPS` (`march`, `ssi`, `pair`, `residual`), `lift`, `exact`; the rest are `Culprit` |
| `\bEPSILON\b` | 2 | `geom-core/exact.rs` (Shewchuk and double-double filters, `e`) |
| `UNIT_ROUNDOFF\|SHORT_CHAIN_ULPS\|DIRECTION_UNITS` | 5 | `tolerance`, `rigid_motion`, `lib.rs` re-export |
| `(1 ± k·EPS)` factors | 4 | `pair_section`, `patch`, `rotational`, `cells::near` |
| `Rounded`/`Tracked` method and field reads | 69 | `piece::Taylor::over`, `roots::rounded_readings`, `validate::lines_meet`, `one_line`, `rigid_motion`; the rest are `error` fields of error types |
| `powi(-NN)`, `1<<4x`, `from_bits` | 3 | `carrier_speed::DEFECT_ROUNDING`, `square_to_rounding`, `four::ROW_SLIVER` (geometric) |
| `next_up`/`next_down` | ~50 | outward rounding by hand: `Interval` arithmetic, not charges; no rows |
| names `rounding\|noise\|slack\|slop\|pad` | 770 | the rounding pads are rows; tube radii, sheet slack, Taylor and lever bounds are geometric |

- **Hits named in the brief that are test-only:**
  - `topo::boxes`: 2645 and 2668; production ends at 385.
  - `splitting::section_loops`: 755 and 758.
  - `mesh::nurbs_cert`: `SAMPLER_ULPS`.
  - `mesh::validate`: 484.
  - `profile::path`: 7938 and 8296.
  - `ssi::enclose`, `sweep::blend::reach` and `geom::pole_form` hold no
    rounding sites.
- **Gate defect:** none. No production `f64::EPSILON` outside geom-core
  sits in a file missing from the list.

## 7. Other slates' open rows naming a charge

- **Method:** grepped every `work/*/` directory but `oneround` for open
  rows mentioning `rounding_charge`, `Rounded`, `running::`,
  `UNIT_ROUNDOFF`, `f64::EPSILON` or "rounding charge".
- **Hit count:** 31 rows.
  - The ones a unit settles are named in `units.md` under each unit.
  - The ones that ask for a charge are listed there separately.
- **Ownership:** read with `python3 scripts/work.py territory --files -`
  on the 46 listed files. 31 are in another program's territory, and
  each unit names its owners. Open rows in those programs were matched
  by module name; most are not about rounding.

## What no instrument here could see

- A computation that is ill conditioned and charges nothing. The
  principle's other half is that such a formula is re-posed too, but a
  site that never names rounding is invisible to every pattern above.
  The window's level jet is one known case, and it has its own probe
  row. A sweep for such sites would look for a squared form or a
  difference of large terms decided against the band; this pass did not
  run one.
- `Rounded::{sqrt, hypot, square}` callers tree-wide (section 3).
- Whether each `d` row's verdict moves only within rounding of the band's
  edge. That is read, not measured. Each unit owes the differential.
- Sites that entered `main` after this branch's base.
