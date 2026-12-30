# PR 12330, full review at `60480422944`

**CHANGES REQUESTED**: two red gates (1), and a pen (2), which is Ev's to say. The
gestures themselves hold.

## Findings

1. **MAJOR, hosted (sure). The lint job is red, on two of the repo's own gates**, both on
   lines of this PR: `atan2-sites.sh` (the `atan2` in `input.rs`, `twist_since`, has no
   marker) and `viewer-vocab-declared-once.sh` (`const BACKENDS`, `viewport.rs:5415`, a
   hand-written list of variants). `test (app)`, the slow set and the viewer builds are green.
2. **MAJOR against the bar, by reading the toolkit's source (sure on Windows, likely on
   tablets, not tried on a device). A pen is a finger here.** On Windows `winit` sends a pen
   (`PT_PEN`, `event_loop.rs:2087`) as `WindowEvent::Touch`, and `egui-winit` passes it on as
   `Event::Touch`, with nothing that says "pen". So a pen's drag orbits on main and pans here,
   and one pen can no longer orbit or tilt at all. A tablet's browser gives a stylus as touch
   events too. The PR says only "a mouse does what it did". Either say that a pen is a finger
   (as on a map), or read fingers so on the web build alone, which keeps Windows as it is and
   gives Ev the phone's page. `egui` gives no way to tell the two apart.
3. **MINOR, demonstrated (sure). After a touch that the browser cancels, a tap on another pane
   is a click in the picture.** The web backend tells of the cancel and not of the pointer,
   which `egui` then holds as pressed on the viewport. The next tap, on the tree say, gives
   `Click { pos_px: [600, 300] }` with a viewport 400 wide: it picks outside the picture, so
   the selection can go. On main that tap gives nothing here. A finger *dragged* on the other
   pane pans the picture (on main it orbits it, the same fault). Phones cancel touches often
   (a swipe from the edge, a notification). *Repair:* a finger is ours, and a click a tap, only
   where it came down inside `response.rect`; both faults go.
4. **MINOR, by reading (sure). The zoom is about the middle of the view and not of the
   fingers**, as on main, and two fingers moved sideways do nothing. A map keeps the points
   under both fingers there. The body says "as a map does"; if Ev is to judge the feel, these
   two are what differs.
5. **NOTE, demonstrated.** A mouse's click whose release and whose leaving the window come in
   one frame is now a click; on main it is none (305 of 75,000 random frames, which send
   the leaving far more often than a hand does). It is the tap's cure, seen from the mouse.

## What held

- **The mouse and trackpad:** 3,000 random streams, 75,000 frames, 37,758 events (moves,
  three buttons, wheel, trackpad zoom, the pane's edge), each frame read as here and as on
  main. Alike, but for 5. Modifiers held were not in it.
- **Fingers:** 4,000 random streams of up to four fingers on two panes, in the web's and the
  native backend's way of telling, a fifth of them with several events in a frame. No click
  after a drag or a second finger, none twice, none lost, nothing after the last lift, no
  hover left behind. The point stays under the one finger. What began on the other pane moves
  nothing. The one exception: a finger that comes down and crosses the pane's edge within one
  frame is given to the pane where the frame ends.
- **Which gesture begins:** 21,600 made-up gestures of two unsteady fingers (0.25 to 0.8 s, fingers
  up to 40 ms apart, uneven, drifting, wobbling by about a point), lying beside, aslant and one above
  the other.

  | meant | begins right |
  |---|---|
  | pinch, out or in, or with a still thumb | all |
  | twist, about the middle or a still thumb | all |
  | tilt, fingers beside each other | all, 598 of 600 where one finger is told a frame late |
  | tilt, aslant / one above the other | 593 / 585 of 600; 578 / 556 told late, the rest zoom |

  Nothing else joined any of them.
- **No jumps, by reading:** a two-finger motion begins from the last place and not from the
  start, and a lift or a new finger starts afresh. One finger catches up its 6 points at once,
  as the body says.
- **Signs, by reading and by the author's rows:** a twist follows the fingers from above and
  below, down raises the eye as a drag down does, and the tilt goes through the camera's own
  limits.

## Not run

A browser or a device. A pen. Losing focus mid-gesture (the state is let go of when the
toolkit says that no finger is down). The camera's side, beyond the author's rows.

## Style

- Q3 (likely): the author's `finger` moves the pointer before the web's press, which the web
  does not, and has no cancel, so (3) is out of its sight.
- Q5 (sure): "a mouse does what it did" is right but for (5); pens are not named (2).
- Q7 (unsure): the fold over plain touches, with no toolkit in it, is what I'd have done.
- Q8 (sure): a finger is known by its id without its device, so a pen and a finger at once can
  be taken for one.
- Q1, Q2, Q4, Q6: nothing.

Probe: `probe.patch`, a test module of `viewport.rs` (`review_12330`): `cargo test -p viewer
--features app --lib review_12330 -- --nocapture`.

---

# Second look at `d6f7cd0fe1d`

**APPROVE.**

**Finding 2 above was wrong in one thing.** A pen's plain drag does not orbit on main: a plain
drag of the primary button is bound to nothing (`InputMap::DEFAULT`), and orbit wants Alt or the
middle button. The drag *event* is made, and I took it for an orbit. So the native build lost
only the Alt-drag of a pen or a finger. In finding 3 likewise, a finger dragged on another pane
after a cancel moved nothing on main; the stray click was real.

| asked | result |
|---|---|
| native touches against main | 160,000 random frames, all alike |
| mouse and trackpad against main, half in a page | 150,000 random frames, all alike, finding 5 cured |
| a cancel, then another pane | a tap or a drag there says nothing here |
| the pinch's middle | stays to under 0.001 px: wobbling, moving, to the closest zoom and past it, and out again |
| the same with a twist joined in | drifts: 12 px on average and 103 at worst from the opening view, 24 and 162 looking down (0.8 rad, threefold, pane 400 x 600). **MINOR**: the turn is about the view's middle. Put it between the pinch's two drags, and give a twist alone the same two |

**In Chromium**, on a page built here, with emulated touches (`touch.mjs`, `touch2.mjs`,
`mouse.mjs`): pan, tilt, twist and pinch go the way the fingers do and come back; taps select
and let go; after a cancel the panel and the graph get their own touches; the mouse's middle and right
drags and its wheel move the view. No page error. Not a real phone.

Hosted on this head: all green. Probe of this look: `probe-2.patch`.
