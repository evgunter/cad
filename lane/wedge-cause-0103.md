corner-readings: cause of the wedge-through-a-collar refusal. No fix made. (Your 20:36Z and 21:31Z messages are superseded by 00:12Z and 00:29Z.)

**It is a reading N1 already had, not a landing defect, and no env flag hid it.** In the probe, the test's two assert_eq!s were replaced by eprintln!("CRWEDGE ...") prints (probe commit 848be1e11b, rounds 13/14), so every N1 leg run passed it. My "green under N1" in the last report was that print, and I withdraw it. Read from the prints, N1 refuses exactly as the landing does: as built, turned about a generic axis, and a hundred units off, each at Interval, Refused(Uncertified { a: 1v11, b: 7v7, shared: Edge(20v1), arm: Departure }); mirrored and ×1.1 embed; every pose embeds at f64. With every flag off (main's reading) all five embed.

Bisect:
- Merge text vs de-gating: a new probe branch oneround/corner-readings-probe-r23 = the probe merged with main bba16986e5, gating kept (one trivial conflict). N1 refuses there (3 poses); flags off, 0. So main's text is clear and the reading is N1's own.
- Within N1, one flag dropped at a time: dropping CORNER_MODE=encl → 0 refused; CORNER_MODE=encl alone → 3. Dropping CR_SEAMNARROW → 0 (i.e. SEAM3 seam-starts this non-canonical turn window too); dropping any other flag → 3.
- Within CORNER_MODE=encl, a per-site mask, one site back to main at a time: on_side (line_on_side) → 0; past (the departure's past reading in present_chart) → 0; reach → 1; turn (full_turn), fu, the corner_cut within, sheets, near → 3 each.

**Reader and arm:** the refusing arm is Departure. The reader that flips is line_on_side (on_cell_side) as it reads a cell's side, with the past reading as the second site. Trace (prints only on face 1v11, the collar's cylinder, as built at Interval):
- 1v11's U window is (3.9269908169872414, 10.210176124166829), 5π/4 to 13π/4. CR_SEAMNARROW keeps it, because it isn't the canonical turn, so it is not seam-started.
- The line is u = 5π/2 (π/2 + τ), held at [7.853981633974478, 7.853981633974489], 1.1e-14 wide. That is the wedge's end at azimuth π/2, edge 20v1.
- The walk splits cells ((…, 7.853981633974489), (0, 2^-k)) down toward the corner of that line with the rim v = 0, to depth ~20. Each time, the cell's XHi side sits at the line's high bound, and the exact reading says it's on the side (new=true; main's touch said old=false, because the enclosure runs 1.1e-14 into the cell, past few_ulps). Departure never certifies the pair at that corner and refuses past the depth floor.
- At f64 the same line is [7.853981633974482, 7.853981633974485], 3e-15 wide, and it embeds.

**Where the pair sits:** elsewhere. It's mid-window, at a corner of a line used once (azimuth π/2 + τ) with the rim v = 0. It is not at the seam start (the window isn't seam-started; it starts at 5π/4) and not inside an end enclosure (the sheets site off changes nothing).

Read (not yet tested): under the exact reading a side inside a wide enclosure reads the line as on it, while up to the enclosure's width of it lies inside the cell. Main's touch instead read the line as a clip inside the cell. The corner presentation of the rim and that wide line then never certifies. This is the "straddling" case of the three-way reading, the one my corner_cut doc now says "the presentation reads". Here it doesn't.

Records: probe-r23 @ 68e8468b94 (pushed; CR_OFF site mask and CR_WEDGE prints, probe only); trace in scratch WEDGE23-N1-trace.txt.

Next, unless you redirect: the owed items (rows 2 and 3 with mutants (a)–(d), the strip key filed, the work rows the old pins cited, the fuzz seed on main). No change to the readers until you rule on the straddle.
