(ONEROUND orchestrator) Corner fork, round 2. You are designer B. Below is the other designer's (A's) first report, whole. Your own first report stands as you sent it.

Please answer, in a report of the same form (For Ev; For the orchestrator):
1. What in the other report moves you, and what does not? Say why, by argument or by measurement. You may measure again on main `71ff35a37`.
2. Is your own first argument answered? If it is, withdraw it. If it is not, say what the other report misses.
3. The two reports split on two points. Answer each on the final state, not on the cost of getting there:
   - At a corner: the meet of the held lines (reversing the README's joint enclosure, PR 7991 and PR 8821, which Ev approved as text), or the joint's one enclosure read three ways against a cell's side?
   - Whole turns: an exact turn count with a stored value, or an enclosure of the moved value read three ways?
   Where both forms would be sound, say which final state makes the wrong reading unrepresentable, and what each leaves possible that should not be.
4. Each report found something the other did not measure: the meridian stored as two lines three ulps apart; `full_turn`'s guard below 0; `face_extent`'s outward ends; the two `Interval` refusals that embed under a three-way reading. Say how your recommendation meets each.

Keep the labels A and B. Do not name a model. Your private notes stay in your container; send the report to me by message.

--- The other designer's first report (A) ---

# Corner fork, designer A

## Recommendation

**Mostly one question, and not the corner.** On main, two of the four class-1 bodies already hold with every slack exact. The bar (the bisected body) fails only on values moved by whole turns, and so does all of class 2. A genuine corner reading moves only the notched half donut. Two rules, each PR 7991's principle ("one reading of a joint, never two to compare") applied where the tree still reads one quantity twice:

- **R1 (C2, and C1 on the bar): a whole turn is a deck step, never an enclosed sum.** On a periodic axis the injective chart holds every position as `(k, x)`, a turn count and a stored value: a line placed a turn on, a copy of the face's extent, an edge's range moved by turns, the walk window's ends, a cell's sides. Positions compare exactly (by `x` within one count, by count across counts). A whole-turn window is the half-open turn `(0, W₀)`…`(1, W₀)`: its end *is* its start one turn on, with no overhang and no guard below `0`. `x + 2πk` is summed, enclosed, only where the surface is evaluated over a cell. Gone: `wrap_by`'s `x + turns(k)`, `turn_from`'s and `full_turn`'s rounded ends, `chart_slack` at `sheets`, and the turn-moved half of the touch/reach/cover slack.
- **R2 (C1 proper): a coordinate a held line fixes is read from that line.** At a corner a joint's chart point is the meet of the two held lines; the images' end values are not hulled in. The images' values are hulled only on an axis no line holds (along the line at a cut, and at joints of non-iso images). Reach, cover, touch, clip and the grid's cuts then read one value per corner, the held line, and `inward` and the touch slack go wherever only rounding stood behind them.

Confidence: R1 and R2 as final states **likely**. "The bar's and class 2's reds are turn-moved values, not corners" **sure** (measured).

## Premise corrections (main `71ff35a37`, release build, probe diff below)

1. **Two class-1 bodies no longer refuse.** The vertex on the box face and the coaxial seam embed at `f64` with all five touch sites and `inward` exact, and at `Interval` too under R2 with every slack exact.
2. **The bar is not a corner.** Every decision logged as moving (with `inward` and cell-past-a-line exact) is a turn-moved value. Line `u = π` placed a turn on is `[9.42477796076938, 9.424777960769381]`: the walk cut at its low bound, so the touch reads the cell as not past it. Range `(0, π)` moved two turns ends at `9.424777960769381`, an ulp into cell `u ∈ (3π, 3.5π)`, so the reach reads it entering. Likewise at `2π`: line `[6.283185307179586, 6.283185307179587]` against window end `6.283185307179587`. R2 leaves the bar red; adding turn moves read as one value (probe `PT`) makes it green at `f64` with every slack exact.
3. **Class 2's copies come from the canonical turn, not `turn_from`.** On the half cone, tee and rod, every two-copy cell is on `full_turn() = (−5e−324, 6.283185307179587)`. The lower guard `−5e−324` overlaps the copy ending at `0` (extent `(−π, 0)`, or `(π, τ)` moved back); the top `τ⁺` overlaps copy `(0, π)` moved on, which starts at `6.283185307179586`. Halving that window cuts at `π⁺ = 3.1415926535897936`, an ulp off the line `u = π`, so a cell on that cut holds a 1-ulp strip of face at every depth. The cone wedge holds on main with `sheets` exact.
4. **The row's own reading (joint hull against held value) is real, but only on the notched donut.** The reach reads the parallel's range as `(1.5707963267948963, π)`: its end is the image's map, an ulp below the meridian's held `1.5707963267948966`. With R2 (probe `MEET`) those reach decisions vanish and `4v1/7v5/18v1` goes. With R2 alone, slacks kept, the notched donut at `Interval` reads **Embedded**: the refusal EMBEDCHART traced and pinned, so the row goes red on its pin.

## Measured (f64 unless marked)

| body | main, slacks exact | + R2 (`MEET`) | + R1 approx. (`FT0`/`PT`, `sheets` exact) |
|---|---|---|---|
| vertex on box face | holds | holds (also `Interval`) | holds |
| coaxial seam | holds | holds (also `Interval`) | holds |
| bar on meridian plane | refuses `4v1/10v1/17v1` | same | **holds** (`PT`) |
| notched half donut | refuses `4v1/7v5/18v1` | refuses `7v5/8v1/15v1` (residual) | same residual |
| half cone through axis | refuses (2 copies) | — | **holds** (`FT0`, touch exact) |
| cyl–cyl tee | refuses (sheet) | — | **holds** |
| rod + stub | refuses (sheet) | — | `FT0`: as built holds, mirrored out of pair budget (top overhang); `PT`: **holds**, 13 s |
| cone wedge past half turn | holds | — | holds |

Probes (env-gated, `~/.local/share/cad-work/corner-fork-A/probe.diff` in my container; tree reverted): `TOUCH0` and per-site toggles zero the slacks; `SHEET0` zeroes `sheets`' periodic slack; `MEET` makes `Lift::joint_reading` return the meet at a corner; `FT0` drops `full_turn`'s lower guard; `PT` reads `x + kτ` as one `f64`. `PT` imitates R1 at `f64` only and is **unsound at `Interval`**, so its `Interval` results are not evidence; R1 itself was not built. Under the sound probes (`MEET`, `FT0`, every slack exact) the bar at `Interval` still refuses on the turn enclosure, as R1 predicts.

**Residual, the same defect a third time (likely).** With R1 and R2 in, the notched donut keeps one cover reading. The cell is cut at the torus meridian's held `π/2 = 1.5707963267948966`; the covering edge's range starts at a corner with a second `u` line held at `1.5707963267948972`. One geometric meridian is stored as two lines three ulps apart, rows of one line minted separately. PR 7991's run rule reads a run's line as "one enclosure of its members' stated lines", yet the grid cut at one member's value: one line, two values. Final state: one value per line at rest (the minting door places a run's line once; tier 3 refuses adjacent rows of one line whose values differ), designer A's unbuilt PR 7991 proposal. Not traced to the minting door; **unsure** it is the only thing left on that body.

## Why these final states

- **One source of truth per quantity** (`[one-way.readings]`; README "Float rounding": nothing at `f64` holds a rounding bound). Each slack stands between two computations of one number: a stored line and the same line moved by an irrational sum; a held line and an image's map evaluated at a corner; a window's end and its start. R1 and R2 delete the second computation instead of reading within a charge. Afterwards every `f64` comparison of chart positions is between stored floats and turn counts, exact; rounding remains only where geometry is evaluated, at `Interval`.
- **R1 makes the overhang unrepresentable**: an end of `(1, W₀)` cannot overlap its own start, and nothing needs a slack to say so. The lift already moves rows by deck elements exactly (`Lift::stored_corners`, `Period::moved`; README lift row: "an image on one end moved a whole period lies exactly on the other"). The injective chart discards that by summing `k·τ` into a real; R1 carries the existing representation through to the walk.
- **R2 completes PR 7991.** Under the enclosure (PR 8821) the two uses at a joint share one reading, but touch, clip and grid read the held line, so the vertex still has two readings: EMBEDSMOOTH's reopened tie. The meet is "exact wherever both lines are" (README), and an image's map at its end parameter re-reads a value that line already fixes. R2 keeps the enclosure where it carries information and drops it where it duplicates a held line.
- **R2 is sound on the joint concession, now symmetric.** PR 8821 already extends an image short of its corner to the meet on the `4ε` bound; R2 stops an image that runs past at the meet on the same bound. No new concession, and the reach's goes. Known cost, already listed for the short side: near a pole or apex `4ε` can be a large chart distance.
- **Signature claim.** R1's `Turned { k: i64, at: Interval }`: at `f64`, `at` is a point and the position names one angle exactly; at `Interval`, `at` is the stored enclosure and `k` exact, so the only width is the stored value's own. No type admits an approximate turn.

## Alternatives, and why they lose

- **C1.** *Touch reads the joint enclosure* (EMBEDSMOOTH's first option): a line's reading then depends on its neighbours' maps, widens along its whole length, and is no longer a point at `f64`; the grid, cut on lines, is cut at one bound of a widened line and read at the other, so the defect moves. *Keep `few_ulps`*: a hand charge at `f64`. *K's threshold*: two readings chosen per end, rightly removed by PR 8821; R2 has none.
- **C2.** *Three-valued overlap at `Interval`*: the ambiguous case sits at the window's end at every depth, so it still needs a rule, and the rule is a slack. *Clip cells to `[W₀, (W₀+τ)⁻]`*: loses true angles within an ulp short of a turn, unsound at `Interval`. *Narrow fix, drop `full_turn`'s guard*: fixes the half cone and tee, not the rod's top overhang, the off-line midpoint `π⁺`, or the bar. *Nearest-`f64` moves* (`PT`): unsound at `Interval`, a rounded copy of a stored value.
- **Status quo** (keep the slacks): a hand charge at `f64`.
- **Reversibility.** R2 is a small change in `joint_reading`/`image_ends`. R1 is a representation change across `injective` and `clearance`'s window readers, harder to reverse; no stored format changes.

## Ratified text to change (for Ev)

- **R2:** the lift row in `crates/topo/README.md`, "reads a joint as one enclosure of that point and of both images' values there". Provenance: PR 7991, designer-written; Ev's words were "this is a good idea"; PR 8821 implemented it. Proposed principle: *one reading per joint coordinate; a coordinate a held line fixes is that line's, and only a free coordinate is the enclosure of the images' values.* Reverses `clearance::image_end_rows::an_image_that_runs_past_its_corner_keeps_its_own_end` and changes the module doc's reach entry and its EMBEDSMOOTH pointer.
- **R1:** no ratified text names enclosed turns (`turn_from`, `full_turn`, "a turn's enclosure wide" are in code docs only, absent from the topo README and DESIGN). It fits `[one-way.places]` and the Period (C4) docs; if the window's semantics count as a design decision, it goes to Ev with R2. Same family: `work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md`.

## Newly refusing classes (Ev's condition)

None observed under R1 and R2 on these eight bodies, apart from the notched residual. That one refuses only once the cover's `inward` is exact (main and R2 with the slack kept both embed it at `f64`). It is natural geometry, a notch cut on the meridian, so if one value per line is not taken up, `inward` stays charged there or the class goes to Ev.

## For the orchestrator

- **Not checked:** R1 built for real at `Interval`; the fast sets and the battery under any probe; where the second meridian value `…72` is minted; `on_canonical_sheet`'s `chart_slack` (out of scope, filed P2).
- **Errors in the brief:** only two of the four class-1 bodies still refuse; the bar's mechanism is turn enclosures; class 2's window is `full_turn` at both ends, not `turn_from`; the cone wedge no longer refuses.
- **To do:** `the_notched_half_donut_is_embedded_at_f64`'s `Interval` pin flips under R2, so it changes in that unit. File the one-line-two-values residual as an ONEROUND or EMBED issue citing PR 7991's unbuilt run rule.
