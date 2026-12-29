
**Verdict: APPROVE-WITH-FIXES.** I found no family certified with a crossing member, no valid body newly refused, and no change at `f64`. The fixes are one test gap on the production path of the image number, and stale prose.


## Findings

**MINOR 1. Nothing goes red if the production image number is wrong.** `crates/topo/src/injective.rs:1570-1578` (`Facts::of`, `images`), `crates/topo/src/pcurves/tier3.rs:445-451`, `crates/topo/src/validate.rs:10898`. Sure, demonstrated.
- With the envelope forced to 0 in `Facts::of`, all four `held_edge_rows` stay green. They build `Facts.images` by hand, so they never reach this code.
- The sweep pin row cannot see it either: its images are proved zero.
- Through the production door, that mutant turns two pins that the head refuses into `Embedded`: a pin over a boxed height with its cap lifted 0.6 ε and its wall radius off 0.6 ε, and one at 0.95 ε + 0.3 ε.
- Taking the lesser of a slit's two rows (`f64::min` for `f64::max`) is also green everywhere; I had no body with a slit edge on a cap.
- The off-plane number is covered: the fourth row goes through `edge_on_plane` and `Facts::of`.

**MINOR 2. Comments in tier 3 now say less than the code does.** `crates/topo/src/pcurves/tier3.rs:326-329` and `:439-444`. Likely, by inspection. "Its one caller reports the refusal and builds nothing on it" and "A report, and nothing more" stand over a match that now keeps the certificate, which the embedding question certifies with. The refusal half is still only reported. The text went stale; the code is right.

**MINOR 3. The README clause on what is conceded is not updated.** `crates/topo/README.md:1105-1113`. Unsure, by inspection. It says the shared edge's own error "is held within ε separately" from the one conceded distance. Under `Rests` the edge's two errors are the order-zero reading, summed and decided once. That is tighter, but the page does not say a side may be read this way over a family. `sign_on`'s long doc (`injective.rs:26800-26866`, "read over the side (`InjectiveRead::OnShared`)") is also unchanged. The README is a ratified page, so the wording is Ev's call.

**NOTE 4. "Decided off the plane" means past K·ε, not past ε.** `injective.rs:6129-6136`; row at `held_edge_rows.rs:147-163`. Sure, demonstrated in a fixture. A cap enclosed at 1.01 ε to 5 ε from the side at every member is undecided by value, and the held reading then signs it. This is sound if the facts are, since the rectangle's side is not the rim. The row tries only 100 ε, and the PR body's wording reads stronger than this.

**NOTE 5. The conic bound drops the jets' `error`.** `crates/geom-brep/src/pcurve_cache.rs:14270-14273`. Unsure, by inspection. It reads `d.value` only, as `plane_along_envelope` does; `focal_section_envelope` charges it. Over 400 random circles at `Interval` (tilts to 1.2 rad, lifts 0 to 0.5 m, partial and full spans) the bound was never under a 4,000-point sample.

**NOTE 6. `RowCertificate::envelope()` reads the number without its statement.** `pcurve_cache.rs:6946-6950`. Likely harmless, by inspection. The field's doc says to read `statement` first; every statement today bounds `sup |S(P(t)) − C(t)|` in metres.

**NOTE 7. The timing disagrees.** `.config/nextest.toml:3189` says 15.8 s; the PR body says 10 s. Sure.

**What held under attack (demonstrated unless marked):**
- **One sum.** The zero window is inclusive at ε: 0.5 + 0.5 signs, 0.5 + 0.5000001 does not. 0.6 + 0.6, 0.95 + 0.3 and 0.3 + 0.95 refuse; NaN, infinite and negative numbers refuse. Through the production door a pin over a boxed height refuses 0.6 + 0.6, 0.95 + 0.3, 0.3 + 0.95, −0.6 − 0.6 and 0.6 − 0.6, and embeds 0.4 + 0.4, 0.95 + 0 and 0 + 0.6, at ε 1e-9, 1e-6 and 1.37e-12.
- **The numbers are bounds.**
  - At the symbolic scalar the bound is 0 when the cap and rim share one height, also spelled `h·2/2` and `(h+1)−1`.
  - With two separate parameters it is 2,000 ε, and check 5 refuses.
  - A rim off by a second parameter over ±0.6 ε is held at 0.6 ε.
  - A rim off by 2 ε at the box's far end only is refused.
- **Families off in some members.** A cap lifted 0 at the low end and 1.1, 1.5 or 3 ε at the high end, or by a separate parameter over ±1.1 ε or more, does not finish (tier 3). At 0.95 ε it embeds, and every member is within ε.
- **Where it is asked.** `Past`, the wrong side and a side with zero rate answer nothing. The facts are `sep`'s and `of`'s own, and the pieces signed are `of`'s (inspection).
- **`f64`.** A line's record at `f64` is `Band`, so `Facts::off_plane` is empty there (run); images are kept only at `Witness::Exact` (inspection).
- **The log.** Readings run inside `unlogged("F41")` (inspection).

**Bodies, ε 1e-9, 2,048 pairs, half widths 0, 1e-6 and 1e-4.** Every half-width-0 body is embedded either way.

| body | boxed over | before | with this |
|---|---|---|---|
| pin, upright | radius, placement | embedded | embedded |
| pin, upright | height, all three | budget | embedded, no split |
| pin, turned 0.3 | placement | embedded | embedded |
| pin, turned 0.3 | radius, height, all three | budget | embedded, no split |
| bore through a block | radius | embedded | embedded |
| bore through a block | height | budget | embedded, no split |
| cone frustum (1e-6 only) | radius | embedded, 174 splits | embedded, no split |
| cone frustum (1e-6 only) | height | budget | embedded, no split |
| stepped shaft | radius | embedded | embedded |
| stepped shaft | height | budget | embedded, no split |

- The frustum does not build at 1e-4, on either side.
- A subset at ε 1e-6 and 1.37e-12 was embedded with no split, apart from frustum builds that refuse.
- A leaning pin is refused `Unsupported` (elliptic cylinder) before and after.

**Mutants against the four rows:**

| mutant | result |
|---|---|
| held reading asked before the value | red (`a_side_decided_off_the_plane…`) |
| each number held to its own ε | red (`…concedes_the_two_numbers_together`) |
| `on_edges` ignored | red (`a_side_not_held_on_all_its_edges…`) |
| envelope read as 0 | green (finding 1) |
| a slit's lesser row | green (finding 1) |

I did not re-run the PR's own nine.

## Ratings

- **Idiom and structure: 4.** A small reader through the existing `read_in_turn` door, gated by type on the witness. `conic_off_plane` returns `Result<_, Infallible>` with an "Errors: None" section.
- **Test quality: 3.** The four rows each go red for what they name, but none touches the production path of one of the two numbers.
- **Honesty of docs and comments: 4.** `Rests`'s argument matches the code and the filed rows; two comments in `tier3.rs` and the README clause lag.

## Style

- **Three spellings of "what a number decided zero counts for"** (most worth attention). `crates/geom-brep/src/recorded.rs:107` (`count`: band for a pass), `:119` (`read`, new: `None` for a pass), `pcurve_cache.rs:4268` (`upper_end`: capped at `band.zero`). `read` differs from `count` in one arm and has a vague name. Likely. Class: look at any next reader of a `Recorded`.
- **Two lines of doc over the changed door.** `sign_on_or_held` (`injective.rs:26906-26907`) carries two lines; the eighty-line contract stays on `sign_on`, now a wrapper, and does not mention the held reading. Likely.
- **Soundness argument longer than the code.** `Rests`'s "the image is not the side" paragraph (`injective.rs:6102-6109`) rests on "the rectangle's side is a number past the image's line at every member". That is `move_side`'s outward bound for a clipped rectangle; nothing in `Rests::off` checks it, and a whole patch keeps its cell. Unsure.
- **A whole certificate kept to read one `f64`.** `rest_facts.rs:299` keeps each `RowCertificate`, support `Arc` included, per half-edge. Likely.
- **`keep_image` appends where its siblings keep the first.** `rest_facts.rs:423-433`. A second pass over one `Tier3Facts` would double the list; harmless under `max`. Unsure.
- **`conic_off_plane` sits in `pcurve_cache.rs`** though it is check 5's, not a row's. Taste; sure.
- **Disclosed gaps are scheduled.** Both "What it does not reach" items have tracker files, and `work.py lint` passes.

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

## Not checked

- A true merge-base build.
- Time and memory on a body of thousands of edges.
- A tilted elliptical cap, a sphere or a torus wall: the leaning pin is unsupported and I built no cut body.
- A slit edge or a two-edge side through the production door.
- `geom-brep`, `sweep::all` and `editor-core` suites, clippy, docs and gates.
- Whether `proves_zero` can hold across a build decision that differs between members.
- Whether `on_edges` holds at every member where a vertex moves.

Tracked files are restored and `target` is deleted.
