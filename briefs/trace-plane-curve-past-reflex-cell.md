# Trace: a torus cell a rounding off its reflex corner's line is unpresented, and the plane's past or run-on curve is read by no separator (P2, cost M)

Row: `work/embedchart/a-plane-curve-read-past-its-shared-edge-beside-an-unpresented-reflex-corner-cell-is-read-by-no-separator.md`. Read it whole, including the ruling on the closed row it cites (`a-chart-line-enclosed-wider-than-the-touch-at-interval-cuts-the-cell-at-a-reflex-corner`, 2026-12-06). Discipline: `briefs/trace-then-fix-common.md`.

The row names two stacked readings; either alone would part the pair:
1. **Ours:** a torus cell a rounding off its reflex corner's line has no presentation (`Local(None)` at `sides_are_the_faces`).
2. **EMBED's:** the carrier arm in `sign_on`'s `Zero::Curve` reads no past curve without a partner presentation, and no run-on curve.

## Step 1: trace, report, wait for a go
1. **Reproduce** the row's witnesses (the bar at Interval in five poses; the notched T−P) on current main. Per floor cell, say which reading each pose needs.
2. **Reading 1:** what would presenting a cell whose side lies a rounding past the corner's line take? This is the corner_cut ruling's territory (38502a0886: cut at a reflex corner only where the cut line is enclosed within the touch, else halve). Is the cell's side inside the touch? Why is the halving not reaching a presentable cell before the depth floor? Is a fix inside the ruling as ratified, or would it change it? If it would change it, stop: that is Ev's.
3. **Reading 2:** state, in one paragraph, what a carrier reading a past or run-on curve would have to prove. Do not change EMBED's arm; this is input for a possible design fork.
4. **Recommend** one of:
   - (a) a local fix to reading 1;
   - (b) a design fork for reading 2, to be weighed by designers;
   - (c) leave the row P2, with the trace recorded.

Branch `embedchart/plane-curve-past-reflex`. Report Step 1 via send_message to "@parent" and wait. Do not merge.
