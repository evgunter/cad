MOVING-CORNER-2 DELTA CLOSED — on 3c27c4b997

No MAJOR and no MINOR left in the tree. Every item I checked landed as asked, the six chain mutants are red on committed rows, and nothing regressed in what I ran. Probes: `embed/moving-corner-2-review-b246e5-delta` (`f640222938`), not for merge.

**A correction to my first report.** My round-one timings were taken at opt-level 0, not at the gate profile: the gate is opt 1 through CI's `CARGO_PROFILE_*` environment, which I had not set. So "`a_straight_corner…` 0.20–0.22 s, near the bar" was wrong; at the gate profile it is 0.055 s. All timings below are at the gate's settings.

## MAJOR / MINOR left

None in the code, rows, docs or filings.

One thing outside the diff: the PR body is stale, as the lane says. It still states `AnchorRefused`, "two residuals", "no f64 verdict can move", `charge`, 14 rows and the old mutant table. It needs rewriting before merge.

## Item by item

**Item 1 (my M1): closed.** Mutants on the unit set (20 rows), red rows by name:
| mutant | red |
|---|---|
| `R6` tier 3 keeps no end pins | cube-pin row, slot pose 0, slot pose 1 |
| `R7` the other end's pin | cube-pin row |
| `R8` `Facts::of` drops pins | cube-pin row, slot 0, slot 1 |
| `R9` `Certificate.ends` swapped | cube-pin row |
| `R10` vertex anchor ignores check 3 | check-3 row |
| `R11` vertex arm → `Psi::Linear` | check-3 row, slot 0, slot 1 |

- **The slot rows reach the composed read with real records.** With my trace on: each pose takes 12 composed `At`/`Through` reads, each with `pin = Identity` and `held = Identity`, plus 29 one-fact reads (12 at the stored vertex, 17 off a shared edge). In all 41 the value read had failed. With the composed arm off (`A3`) both slot rows go red.
- **The check-3 row is the must-refuse guard.** It lifts the stored vertex 10ε, takes `on_plane` from the real `validate::vertex_on_plane`, and asserts not read in parts and not signed. `R10` turns exactly that row red.
- **`Windows::boundaries` is a sound test-only door.** It is `#[cfg(test)]`, read-only, and hands back the windows `Side::windows_of` built, which is how `embedded` builds its own. One caller, the cube-pin row.

**Item 2: landed.** One full statement in the module doc, counted by spelling: three residuals from an edge's end, two at the stored vertex, unbounded by tier 3 on the `e1` fallback. `two_edges`, the three hold claims and the work row point to it and agree.

**Item 5: landed.**
- `crossed<U: Certifies>`.
- `Recorded::of` panics by name on a non-Zero decision.
- `Origin.pin` is `(VertexKey, Recorded)`, and the composed arm reads only where `w == v`.

**Item 9: no new sign.** The removed guard was a constant, so `Err` was never taken; `sign_on` now ORs a `bool` where it ORed `.ok()?` of an always-`Ok`. Whole lib set unchanged.

**Item 10: verdicts unchanged, by reading.**
- `incident_read` returns `None` on `shown`, `skip_incidence`, a spline chart, the cone arm and `chart_incidence`, and `Some` only on the line arm. `incident_as` maps any `Ok` to `Incident(())`, as before.
- `point_read` keeps the spline switch and the same schedule and decider.
- `end_residual` shares `residual_verdict`.
- A dual holds no record: the read is generic, and the record is minted only inside `Mint`'s certify half, which `T::certified` does not run at a dual.

**Docs: they say what the code does.** `DecidedBy::Band` names check 5's discount and that an end pin has none. `Recorded::count` says the same. "The certificate's endpoint pinning" is used in `certify.rs`, `Origin`, `rest_facts` and `corner_on_its_anchor`. DESIGN's "the first edge read's where both are shared" matches `near_edges.contains(&e1)` being tested first.

**Filings: as broad as the evidence.** The round-hole row gives 11 and 17 as measured, names 13, 19 and six others as not measured, says the harness is uncommitted and where the nearest one lives, and says nothing in the suite re-takes the numbers. The f64 claim is stated as held over named rows, not by construction. The box row and the shown-to-cross row are current. `work.py lint` is clean.

**Times** (gate settings, each row serial, three runs; my inert switches are compiled in):
- slot pose 0: 0.163–0.170 s; slot pose 1: 0.153–0.173 s. Under the 0.25 s bar by about 0.08 s.
- `a_straight_corner_sharing_one_edge_is_parted_in_every_pose`: 0.054–0.056 s.
- cube-pin row: 0.014–0.016 s. Every other row is lower.

## NOTE

- **n1. Two guards have no row, both unreachable today.** `S6` (the `w == v` match dropped) and `D1` (`Recorded::of`'s panic removed) leave all 4400 lib rows green. The vertex plane lists only its own vertex, and a non-Zero decision cannot reach `Mint` or `end_residual`, so both are equivalent mutants.
- **n2. The measured distance now leaves `mod incidence` at every scalar.** `incident_read` and `edge_incidence` return `(T, Decided)` generically, so at a dual the distance exists transiently before `Mint` drops it. No certificate or record holds it, so DL5.3 stands; it is a looser shape than the old `Incident(())`, which held nothing by design.
- **n3. `Recorded::stated` is still `T: Real` behind `test-support`.** That is the second half of my m4; the brief did not take it.
- **n4. The other mutants, re-run:**
  - `A1`, `R1`, `R2` → kinds row.
  - `A2` → kinds row and both slot rows (the lane listed the kinds row only).
  - `A3` → composed row, kinds row, both slot rows.
  - `A5` → naming, reached, cube-pin and check-3 rows.
  - `R3` → `check_five…` and cube-pin rows.
  - `R4` → thin-face and straight-corner rows.
  - `OFF` → 12 rows, both slot rows among them (the lane counted 10).
- **n5. The rows file is still named `corner_on_its_edge_rows`.** Not asked for.

## Executed, against read

Executed, on a build with CI's `CARGO_PROFILE_*` settings (opt 1, LTO off), `CARGO_BUILD_JOBS=3`, ε 1e-9:
- the 20 unit rows, three serial timing runs;
- the slot rows with the trace on;
- 17 mutants over the unit set (`NONE`, `A1`, `A2`, `A3`, `A5`, `R1`–`R4`, `R6`–`R11`, `S6`, `D1`, `OFF`);
- the whole `topo` lib fast set unmutated (4400/4400) and under `S6` and `D1`;
- `work.py lint`.

Read only: the fix brief, the lane's report, the whole fix diff (`617ef61e1e..3c27c4b997`), and item 10's verdict paths.

Not run: `A4` (I did not port it), `R5`, the `geom-brep` fast set, the five `sweep` body rows, fmt, clippy, rustdoc, the gates, the ε 1e-6 and 1e-12 rows. I resolved no hosted run.

Wall clock: about 22 minutes.
