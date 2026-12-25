# The torus is claimed once: the ruling on the second survey

Answers the report of 2026-12-25 09:46Z. It replaces what `briefs/check-6-ruling-on-the-survey.md` says of the torus; the rest of that brief holds.

## The two answers

1. **Yes, the census, as its own PR and first.** It is the check that the sphere has, asked of the other surface with the same property.
2. **Yes: a torus face that encodes no side is not a thing to refuse.** The match names it by its cause: a loop that winds neither channel bounds two regions of a surface that is closed both ways, one under either bit, and each is a valid face. That a body takes the wrong one is an overlap, and the census says so.

## What the census has to settle before it is built

- **The second face has loops that wind.** A donut's own two circles stay, so the region in most of your bodies has a face whose loops wind a channel. Its claim is the area between them, and that is known up to whole tori whatever turn its images are stored on, so "bring it to more than nothing and at most one torus" is one rule for both kinds of face. Check that on paper and in a row. A loop that winds **both** channels (the circles that a plane tangent at two places cuts) has no such area by itself: see whether a Boolean builds one today, name it, and say what the census answers.
- **The one real decision is the sign of a face's area.** The number of tori over the region's own claim is whole, so its threshold is never near; but a face whose area is too thin to have a sign claims next to nothing or all but the whole torus. In band it is `Unresolved`, and that is a refusal of a sound body with a sliver. Say how the area becomes a length, count the unresolved over your survey's states, and try first whether the other faces settle it: under agreeing bits the excess is none, or it is one less than the number of faces (two less where nothing bounds the region).
- **Read `sphere_region_cover`'s proof again with the torus in it**, count and all, and write the torus's own beside it. The whole torus has no Euler characteristic to lend. One census with two answers for "what does a face claim" is better than two censuses; if they do not share, say why.
- `SeamRegionOvercovered`, `SeamRegionCoverUnresolved` and `PropsError`'s two say "sphere" in their docs and words. Widen them. No new variant.
- **The measurement door asks the same question** (`props.rs`, `read_seam_regions`). It answers a turned pair with 2T − P today. It takes the census too, in this PR.

## The design page

`crates/geom-brep/README.md`, C12 item 7, "Which side of its loop a sphere's face lies on", is ratified, and its rule holds as it is: "A region has to be claimed exactly once." Do not change what it says of the sphere. The torus gets its own two or three sentences beside it, which describe what this PR does and why (closed both ways, no singular point, so no loop says a side). Say in the PR body that nothing decided there moves. `props.rs` and `validate.rs` are MEASUREDOOR's files, a program that is not running: name the seam in the body.

## What it does not read

Two regions of one torus that share no edge, each turned. The sphere has the same gap. File it, one row for both surfaces, with a body that passes (two small caps of one donut on one bar, both turned). An idea for the row, not for this PR: the faces of one solid on one surface cannot claim more than the whole of it between them.

## Rows

The round rod's body with both faces turned (red on main), the square rods', the donut in two pieces closed by nothing, a body of one torus face under both bits (passes; the small piece's own finding is `NegativeVolume`), the thin face, and each at the three tolerances.

## Then the second PR

The point reader for the cylinder and the cone, with the refusal, as ruled. Two things go with it:

- A row over a **spline** chart that is closed both ways, a face that is all of it but a disc. If `chart_side` refuses it, file it as a P1 of ours; if the mend is the same line of the match (it encodes no side), take it in that PR and close the row there.
- One look at a torus face whose loops wind, and which the closed form reads: is a band over the seam of the tube, stored with both its images on one turn, called inside-out? If a sound body can store it so, that is a finding.

Single full review for each.

## Added 2026-12-25 10:20Z: a loop of arcs is read today, and wrongly; and what goes first

Check 6 refuses a **sound** torus face that is the rest round a loop of arcs (a donut with a notch): `CurvedSenseInverted`, in 120 of 120 random four-sided holes and 60 of 60 L-shaped ones. The closed form reads the loop as the side of its disc. So the census's PR also takes the torus's non-winding loops off that reading, with the notched donut as its row (`c2_`, `c4_`, `c5_` on `scalar/review-loop-that-winds` @ `ac8d07bb286` build it). Look at who else asks that closed form for a torus face's side.

Once check 6 lets such a face through, the chart-region door reads it as its hole (`work/scalar/the-region-door-reads-the-rest-of-a-torus-as-its-hole.md`, on `scalar/orchestrator`). That mend is unit 5's, on another lane, and **the census merges after it**. Build and send your PR as you would; only the merge waits.
