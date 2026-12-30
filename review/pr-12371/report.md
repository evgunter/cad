# PR 12371, short look at `89aca67370898`

**APPROVE**, nothing owed.

| asked | result |
|---|---|
| drift of the point under the fingers' middle | under 0.001 px in 300 gestures each: twist alone (steady, wobbling, looking down), twist with a threefold pinch from the opening view and looking down, twist while pinching in; half with the middle moving. Before: 12 to 24 px on average, up to 162, for the twist with a pinch |
| the pinch and the tilt | as at `d6f7cd0fe1d` |
| native touches; mouse, wheel, trackpad | 160,000 and 150,000 random frames, all as on main before PR 12330 |
| does its row go red on the old code | yes, with the old order of events put back: "1 wider and 0.8 rad" |
| in Chromium, emulated touches (`touch3.mjs`) | a twist off the middle, a twist with a pinch, a tilt, each and back, and a tap after: right |

**NOTE.** The point that stays is in the plane through the view's target. A surface before or
behind it slides under twisting fingers, by some 30 px at 0.9 rad on the gallery ring.

Hosted when this was written: lint and the closure job green, `test (app)`, the viewer build and the slow set running.
Not tried on a phone. Probe: `probe.patch`.
