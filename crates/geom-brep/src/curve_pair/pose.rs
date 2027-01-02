//! **The pose of two carrier spans**, decided once: the one
//! classification the meeting outcome takes as input ([`Pose`]). It is
//! read for the pairs the table gives a closed form ([`super::Method`]):
//! lines, circles and ellipses. A pair with a spiric or spline side has
//! no closed pose and refuses typed ([`PoseRefusal::Walked`]); its
//! meetings are the walk's.
//!
//! # The arms
//!
//! Every length below is metres, and every closed form solves in one
//! carrier's own parameter: a line's, or a conic's angle.
//!
//! - **The router** (two lines, and a line against a conic's plane).
//!   Where the pair can meet is the overlap, length `L`, of the spans'
//!   projections on the first line (for a conic, the line's span against
//!   the conic's whole extent along the line, [`ConicPoly::extremes`]). Two
//!   lines' screens read it on the second line too, the same way. The
//!   offset is the second line's distance from the overlap's middle point
//!   on the first, or the line's height above the conic's plane there; it
//!   moves at most `rate` per metre along the first line: `s` for two
//!   lines (the distance to a line is the norm of an affine function of
//!   the parameter whose slope, `û₁` less its part along `û₂`, has norm
//!   `s`), and `|d̂·n̂|` for a line and a plane (the height moves exactly
//!   that, and bounds the distance from the conic, which lies in the
//!   plane, from below).
//!   **The parallel argument runs first, whatever the tilt reads**: where
//!   `offset − rate·(L/2 + ρ + 2e)` decides positive
//!   (`EdgePairPose::Parallel`), the pair is [`Pose::Apart`], `ρ` the
//!   overlap ends' rounding charge (the router's `noise`, the charge this
//!   file keeps for the ends' evaluation and their projections), which
//!   outgrows the pad's spare `rate·(2e − z)` only beyond about
//!   270 m of coordinates at the admission floor, so no row at a fixture's
//!   coordinates can catch its removal. A meeting is two points
//!   within the zero band `z` of each other, so its point on the first
//!   line lies within `z < 2e` of the overlap (of its middle, where the
//!   overlap is empty and the projections part by less than `z`), where
//!   the offset is past `E > z`; the rest of either span is farther than
//!   `2e` by its projection. A pad of `e` would do for that; the second `e`
//!   is room for rounding that `ρ` leaves out, and all it costs is that a
//!   pair apart by less than `rate·e` more is left to the readings after it.
//!   At `f64` the rate's and the offset's own
//!   rounding, a few ulps of the coordinates (about `10⁻¹⁶` per metre),
//!   draw on the spare `E − z`, which holds for coordinates under about
//!   `(E − z)·10¹⁶` metres (`10⁷` at `z = 10⁻⁹`); the box scalars enclose
//!   them. A piece of a span projects inside the whole's projection, so
//!   where both overlaps are non-empty a piece's margin is at least the
//!   whole's; where a piece's overlap is empty its middle lies outside the
//!   whole's overlap by half its gap, and its margin can fall short by up
//!   to `rate` times that, so a pair read apart whole may read its
//!   crossing in a piece ending within the band of the whole's end (the
//!   meet then finds no point on the spans).
//!   **The gap between the projections reads next**
//!   (`EdgePairPose::Gap`): projections apart by a gap that decides
//!   positive hold no meeting, and the pair is [`Pose::Apart`]; a piece's
//!   gap is at least the whole's. A gap read zero or in band says nothing
//!   of a meeting.
//!   Only where neither decides does the tilt route, levered at the
//!   spans' reach from the overlap's middle (`EdgePairPose::Tilt`):
//!   read zero at the nearer span's reach from above, which holds every
//!   point a meeting can use, the pair is level where it can meet;
//!   definite at the farther span's from below is a crossing. Level, the
//!   offset at the overlap's middle (`EdgePairPose::Offset`) decides:
//!   zero is level, definite refuses [`Unsettled::Meter`], the parallel
//!   margin having not decided, and in band what the offset measures
//!   decides (`Offset`): a second line's distance escalates, and a line's
//!   height above a conic's plane, only a lower bound on its distance
//!   from the conic, is level, read by the arm in the plane with its
//!   candidates read on both spans. A tilt in its band over the farther
//!   span escalates.
//!   **What the router records** is the answers to its questions, Positive
//!   yes and Zero no, and none of the readings that gave them (of two lines the
//!   first alone, and then how they lie: "Two lines"):
//!   - `EdgePairPose::StandsApart`, whether the pair stands apart over every
//!     place it can meet: yes by the parallel margin or by the gap, no where
//!     all are short of the band's far edge. Two lines have both twice, once
//!     along each: any two points of the pair are as far apart as their
//!     projections on any unit, and what holds one line off the other holds
//!     the other off it, so each reading holds the pair apart alone and the
//!     order of the two chooses no answer. Beside a no,
//!     `EdgePairPose::EndToEnd`: whether every gap is zero, which "Two
//!     lines" acts on. A line that ends on another's middle has one gap
//!     zero and the other negative, and is not end to end with it.
//!     Each margin is charged for its rounding, and a no needs no charge:
//!     where the charge leaves a reading open, the bare one may answer it
//!     (`past_less`);
//!   - `EdgePairPose::RunsLevel`, whether it is level there: whether the
//!     tilt over the nearer span is zero;
//!   - `EdgePairPose::StandsOff`, whether a level line stands off the conic's
//!     plane: whether its height is past the band's far edge.
//!
//!   Each parts the pairs at one edge of the band, the zero's or the far
//!   one, so a reading in the gap answers it, and an answer over a box is
//!   every member's. Where some member may stand on each side, the
//!   question's escalation is on the log, and the pair is read on as one it
//!   does not answer yes for. What answers past it has to hold at every
//!   member by itself: a reader may drop the log of a pair that decides
//!   (`topo`'s ledger row F54), so an open question there warns nobody.
//!   A pair can stand apart and have a definite tilt too, so the tilt does
//!   not answer for the margins: a box that holds an apart pair and a
//!   crossing one would record a crossing where a member records apart.
//! - **Two lines** are asked, past the screens, one question: how they lie
//!   (`EdgePairPose::LinesLie`, `Laid::lie`). Along each other for a length past
//!   the band, a shared run ([`Pose::Run`]); on one line, with no run shown
//!   ([`Pose::Coincident`]); or neither, a crossing, no point at all or
//!   [`Pose::Apart`]. The record holds that answer, which way the two run beside
//!   the first two, and none of the readings that gave it.
//!   **Each line is asked how the pair stands along it** (`Laid::stand`,
//!   `either`), and which edge comes first chooses nothing.
//!
//!   Along one line the two are read where they lie beside each other. Their
//!   distance is the norm of an affine function of the parameter, so its values
//!   at the two ends of the overlap bound it over the whole of it. Where the
//!   overlap is definitely positive (`EdgePairPose::Overlap`), those two
//!   (`EdgePairPose::Offset`) decide:
//!   - both zero, the lines are within the zero of each other all along
//!     it: a run. The overlap's length was decided
//!     past the band, so the run is one and lies inside both spans, and
//!     its middle, half that length from either end, is not read against
//!     their ends again: it may stand in the band of them. Past the
//!     overlap either may leave the other's line, and nothing is claimed
//!     of it;
//!   - one zero and the other past the band, they part inside the
//!     overlap: a crossing, whatever the tilt reads;
//!   - both past the band, the pair is apart where the
//!     offset's part along the middle one's direction stays past it
//!     (`EdgePairPose::Parallel`), and the tilt's otherwise;
//!   - one in the gap, the tilt's. Where the tilt poses no crossing, two that
//!     are one line over both whole spans are so whatever that offset read, and
//!     any others are left open by it.
//!
//!   Where the projections meet end to end, their gap on each line zero,
//!   two lines that are one over both spans are one line, and
//!   elsewhere the farther span's tilt decides. Definite, the crossing is
//!   offered: a meeting can lie the zero inside an end along its own line
//!   and the zero across from the other's, so that end can stand `√2`
//!   zeros off the other span, where it reads in the band and answers
//!   nothing. Not definite, the crossing's place is `1/s²` of a rounding
//!   off, and none at all for parallel lines, so none is offered: the ends
//!   answer, and one in the band refuses the pair. An overlap neither
//!   end to end nor definitely positive goes to the tilt. Level, the
//!   two are one line where each whole span lies within the
//!   zero of the other's. Else an end of one is past the band of the
//!   other's line, which it is within the zero of at the overlap's middle:
//!   the two part, a crossing, whatever the farther span's tilt reads.
//!
//!   **Two that are one line, whose overlap is past the band, are a run**, as
//!   two that are within the zero at both ends of it are, so a run is one answer
//!   and has one list of meetings by any road. The rest of one line can still
//!   share a run, or only their ends. Where an
//!   end of each has met and they run on from it opposite ways, it is that
//!   end alone; else it is asked of the overlap's length, along both lines
//!   (`super::runs_along`), and one that a box or the rounding leaves on
//!   either side of the escalation refuses.
//!
//!   **That the two cross, or have no point to offer, says that no member of a
//!   box runs**. It is asked by itself (`Laid::run_left_open`), ahead of any
//!   refusal, and the pair is left open where a member may run.
//!
//!   **The crossing is a point of one line and its foot on the other**, the
//!   closest pair of the two, read from either line (`super::Found::read_crossing`).
//! - **A line and a conic.** Crossing, the line crosses the plane once,
//!   and the candidate is the closest pair polished from there (below).
//!   Level, the line lies in the plane where it can meet, and there the
//!   conic's signed distance from the line, `(C(θ) − o)·m̂` with `m̂` the
//!   line's normal in the plane, is a first harmonic in the conic's angle
//!   (below).
//! - **Two conics.** Each conic's height above the other's plane is a
//!   first harmonic `c₀ + A·cos(θ − φ)` in its own angle, `A` its swing,
//!   read through the conic from the point it stores ([`ConicPoly`]; the
//!   other's plane read at a point of the first's span by the other,
//!   `Over`). **The parallel argument runs first, whatever the swing
//!   reads**, as the router's does: where the height's extremes,
//!   `c₀ ∓ A` read with no cancellation, decide one-signed for
//!   either conic (`EdgePairPose::PlaneApart`), that conic
//!   lies wholly on one side of the other's plane, past the band, and the
//!   pair is [`Pose::Apart`]. Only then are the two swings read
//!   (`EdgePairPose::Swing`), both before either is acted on. One
//!   read zero lies in a plane parallel to the other's, its height
//!   constant to within that swing, and the screen has not cleared it:
//!   the conics lie in one plane to within the slant, its height's larger
//!   magnitude over the turn (the larger slant where both read zero), below. A slant in the
//!   gap is no meeting of its own: a height only bounds the distance from
//!   below, so the arms in one plane read the pair and every candidate
//!   they place is read on both spans, the slant included. Only where
//!   neither
//!   swing reads zero does one in the gap escalate. Both definite: the
//!   height of one conic above the other's plane, a first harmonic whose
//!   roots are where it crosses that plane, places the candidates, each
//!   the closest pair polished from one (below). **The conic read is the
//!   one that crosses the other's plane the less obliquely**: the larger
//!   `(A² − c₀²)/r²` (read as `−lo·hi/r²`), `r` its larger semi-axis, which is the squared
//!   sine of its crossing for a circle. Both readings answer with the same
//!   meetings in one order, so which is taken is off the log
//!   (`EdgePairPose::Across`, `k_stats::steer`, ledger row
//!   F33, at [`Band::least`]), and a tie or an undecided difference
//!   reads the first. What the log holds of the
//!   two is `curve_pair::by_either_way`'s to say. **What is order-free**: the route (apart, level,
//!   across, escalation) depends only on the pair, and across planes
//!   the harmonic read is the same in either order wherever the choice
//!   decides. In one plane the arms below parametrize the first conic
//!   of their kinds' order (`closed`), so a coplanar pair of like kinds
//!   is read from the first span. In one plane, **one reading decides
//!   whether two conics are one curve**, whatever their kinds
//!   (`EdgePairPose::OneCurve`, the conic's
//!   [`geom::Conic::pairing_gap`]): each conic is `c + L·x` over the unit
//!   circle, `L = [a·û, b·v̂]`, and the constants' gap plus `‖L₁ − L₂Q‖`
//!   for the best rotation `Q`, its rounding charged, bounds how far a
//!   point of either lies from the other, a tilt out of the plane
//!   included. Read zero is [`Pose::Coincident`], whose run is read by its
//!   length (`super::runs_along`), and so is a gap proven
//!   zero, which no charge is added to (two arcs of one circle over a box
//!   on its radius). Past it:
//!   - **two circles**: their centres' distance `d`
//!     (`EdgePairPose::Centres`). Zero is one centre, and the radii's gap
//!     with `d` and the slant as its spread (`EdgePairPose::Radii`)
//!     decides [`Pose::Apart`], of a pair that the spans' own bounds
//!     ("Two spans apart") fell short on by their rounding charge. Read zero all round, it disagrees with
//!     the one-curve reading, which is at most `d + |Δr|` plus the slant and
//!     its rounding: only that rounding can part the two, under an escalation
//!     hardly past the zero, and it refuses ([`Unsettled::Meter`]). Definite,
//!     the first circle's distance from the second's centre has a square
//!     that is a first harmonic in the first circle's angle: `r₁² + |w|²`
//!     and `2r₁d·cos`, `w` all of the offset between the centres and `d`
//!     the part of it in the first's plane. The offset along the first's
//!     axis stays in the constant: a small first circle within the band of a
//!     large one's plane can lean enough that `|w|` is past `d` by many times
//!     the band. Its extremes less `r₂` are the residual's, and
//!     its roots are read from them (below);
//!   - **two ellipses, or an ellipse and a circle**: the first's level on
//!     the second, of degree two in the first's angle, goes to the
//!     certified subdivision ([`crate::half_angle::certified_subdivision`])
//!     in the metres of the lower bound on a point's distance from an
//!     ellipse ([`geom::ellipse_level_clearance`], [`Curve3::clearance`]'s),
//!     with a ceiling on the level per metre of it (`coplanar_ellipses`).
//!     A circle is the ellipse of its equal semi-axes, its level
//!     `(|q − c|² − r²)/r²`; the ellipse is the one parametrized.
//!
//! # A pair given in one plane
//!
//! What the arms below say of two carriers' planes is for a pair that says
//! nothing of them ([`super::meet`]). A pair whose type holds it in one
//! plane ([`super::plane`]) comes to the same arms as
//! `Coplanarity::Given`, in that plane's own coordinates. No tilt, swing
//! out of a plane, height or offset from one is read for it:
//!
//! - **A line and a conic** skip the router. Their spans' projections on
//!   the line are read apart (`EdgePairPose::Gap`), then the two spans
//!   ("Two spans apart"), and then the arm in the plane runs with no slant.
//! - **Two conics** skip the heights and the swings, and run their arm in
//!   one plane with a slant of zero.
//! - **Two lines** are read as any two are: the tilt there is their angle
//!   in the plane.
//!
//! With no slant there is no stretch to bound, so a root carries no window:
//! it is its two parameters, read as that pair (`Found::read_placed`).
//!
//! # Two spans apart
//!
//! **A pose proves two spans apart from where each can lie, before a
//! reading of their whole carriers escalates**
//! (`EdgePairPose::SpanClear`). The screens and arms above read a conic
//! as its whole carrier, so a near touch of the carriers off both spans is
//! in the band's gap for them and says nothing of the spans. This stage
//! runs where a side is a conic, after the screens that prove a pair apart
//! (the router's, and `EdgePairPose::PlaneApart`) and before every other
//! reading: the tilt, the swings, the one-curve gap and the extremes. Two
//! conics that the one-curve reading decides are one curve are left to it:
//! that is an answer about the pair, spans apart or not, and its readers
//! ask for it. *A limit*: the one-curve gap is charged by its conics'
//! size, so past some radius (`2.7·10⁵` m at a band of `10⁻⁹`) that
//! reading decides nothing even of one stored circle, at an enclosure a
//! little before it does at a point scalar. Two arcs of it that stand
//! apart then have no meeting and name no shared curve, where the pair
//! refused before the stage.
//!
//! **The stage reads a few lower bounds on the distance between the two
//! spans**, each from the spans' covers ([`Curve3::cover_over`]), regions
//! that hold them. Each kind is here for a pose that the others do not
//! part:
//! - **a span's distance from the other's carrier**, whole
//!   ([`geom::cover::Cover::range_about`]), both ways: the other span lies
//!   on that carrier. It serves a span that stops short of a graze, or
//!   that hangs inside the other's hull, where no plane parts the two.
//!   None is read about an ellipse. *Not yet*:
//!   `work/ovoid/a-cover-reads-no-distance-about-an-ellipse.md`;
//! - **the two spans' parting along the normal, in its own plane, of each
//!   span's chord** ([`geom::cover::Cover::range_along`]). It serves two
//!   arcs of nearly one circle, each of which lies along the other's
//!   carrier: two disjoint arcs of one circle are parted by one of theirs;
//! - **their parting along the line from each span's end to its foot on
//!   the other**, held to that span. It serves an ellipse's arc whose end
//!   comes in over the other's bulge. The ends and their feet are the ones
//!   already read for a meeting ([`end_candidates`]).
//!
//! **A direction is a proposal and never a decision**: `|p − q| ≥
//! |(p − q)·d|` for every unit `d`, so a poor one gives a small bound and
//! none gives a false one, and no answer rests on how one was found.
//!
//! **One bound past the escalation is the whole proof**, whatever the
//! others read, so each is read alone until one is. At a point scalar that
//! is the greatest of them read once. At an enclosure it is not: a bound
//! along a direction with no certain length (the chord of a closed span)
//! certifies nothing, and their maximum would certify nothing with it.
//!
//! **It never reads apart for a pair with a meeting, nor for one in the
//! band's gap.** A meeting is two points of the spans within the zero `z`,
//! and spans in the gap have two within the escalation `e`; either way
//! every bound is below `e`, and only a bound at or past `e` answers. The
//! bounds are exact inequalities, and what each loses to rounding is
//! charged against it ([`apart_charge`]): the terms a conic's points are
//! summed from, which are its semi-axis, and a line's the same by its
//! parameters. The coordinates' own rounding is not charged: the run's
//! admission rule holds it far below the band. A bound short of `e` says
//! nothing, and the stage then leaves nothing on the log: the carriers'
//! readings answer, and escalate on their own rows where they did.
//!
//! **Where the pair's ends met already, the stage is not read**, since no
//! bound can reach `e`. So two spans that share an end still escalate on a
//! near touch of their carriers that neither holds. *Not yet*:
//! `work/cpair/two-spans-that-share-an-end-escalate-on-a-near-touch-neither-holds.md`.
//!
//! # A first harmonic's roots, and a double root
//!
//! A residual `R(θ)` whose range is `[lo, hi]` is decided on its extremes
//! (`EdgePairPose::Extreme`): definitely one-signed is
//! [`Pose::Apart`], definitely straddling is two crossings, an end of a
//! distance in the escalation gap escalates (a height's, below), and an
//! extreme in the zero band is a touch there (below). Two definite
//! crossings are read from the extreme nearer zero
//! ([`crate::roots::arc_past`]).
//!
//! **A conic's height above the other's plane is not its distance from
//! the other**, only a lower bound on it, so an extreme of the height in
//! the gap, the other extreme definite past it, says nothing the band
//! answers: it places a touch there, read through its window and
//! polished as any plane root's ("A crossing of the other's plane",
//! below). Where the polish's basin is not proved there, the extreme's
//! escalation is the refusal: what is open is the band's question, which
//! a finer band decides, not the polish's premise.
//!
//! **An extreme in the zero band is a touch at the extreme**, whatever lies
//! between its roots, by C5 (`crates/geom-brep/README.md`: a meeting is a
//! longest interval of one span everywhere definitely on the other):
//!
//! - **a distance** (a conic's signed distance from a line in its plane,
//!   a circle's from a circle in its plane): between the roots the
//!   residual runs from zero to the extreme and back, so the whole arc
//!   between them lies within the zero band of the other carrier. It is
//!   one meeting, however far apart its roots lie, and its touch is the
//!   extreme's point;
//! - **a height**: the touch is a locator, not a meeting. Its window and
//!   the polish read what the arc about it holds ("A crossing of the
//!   other's plane", below), as they do for an extreme in the gap. They
//!   refuse differently: where the polish's basin is not proved, a touch
//!   an extreme in the gap placed escalates on that extreme (the band's
//!   question is open), and one an extreme in the zero band placed
//!   refuses on the basin ([`Unsettled::Meter`]): the height is in the
//!   zero band there, so the band has nothing open and the polish's
//!   premise is what failed.
//!
//! **Two definite crossings are both read, however near their roots**
//! (`EdgePairPose::RootGap`, read for its conditioning: undecided,
//! the roots are placed past what the band reads, and it escalates).
//! Where the band cannot split their points they ring as one meeting,
//! the double root the band cannot split. They are not read as one touch
//! at the extreme between them: both extremes are decided past the band,
//! and where a conic curves sharply enough to leave the band between two
//! roots that close (a thin ellipse's vertex, its radius of curvature
//! `b²/a`), that point lies the extreme's value off the other carrier.
//!
//! **In one plane, a candidate admitted under a `Zero` reading is placed
//! by the exactly degenerate formula**: a touch is the extreme's own
//! point, `C(θ_hi)` or `C(θ_hi + π)`, on the first carrier exactly and
//! within the extreme's value of the second. An extreme read zero whose
//! value has not crossed (no real root) is that touch too. Between two
//! circles in one plane the residual there is the distance to the other
//! carrier itself, so the reading of the candidate decides it. A line the
//! tilt read level lies over the conic's plane by a slant, and is read as
//! below.
//!
//! # A slanted pair in one plane
//!
//! **A line and a conic the router reads level are read with their
//! slant.** With `m` the line's normal in the plane and `v = û × m` its
//! other normal, `{û, m, v}` is orthonormal, so a conic point's distance
//! from the line is `√(R² + H²)`: `R(θ) = (C(θ) − o)·m`, the residual in
//! the plane, and `H(θ) = (C(θ) − o)·v`, both first harmonics in `θ`.
//! In the plane `H` is zero, and a line the tilt read level holds a slant
//! in it.
//!
//! - **The stretch.** A meeting needs `|R| ≤ √(R² + H²) ≤ e`, the band's
//!   escalation: the arcs of `|R| ≤ e`, `φ₁ ≤ |θ − θ_hi| ≤ φ₂` about
//!   `R`'s crest, their ends the roots of `R = ±e` ([`ConicPoly::roots`],
//!   posed per placement). Off them the pair
//!   is past the escalation. Each root, and each touch, lies on one of
//!   them, its stretch, read alone. An arc of half a turn or more is not
//!   read (`EdgePairPose::LevelArc`, a proof's inequality).
//! - **The floor.** On the stretch the distance is at least `|H|`, and
//!   `H` is a first harmonic on an arc short of half a turn: its least
//!   `|H|` there is at an end, or at the one turn of `H` within it (where
//!   `H′` changes sign), or zero where `H` changes sign. That least `|H|`
//!   bounds every pair of the stretch from below, so it is the
//!   candidate's window floor: past the band, the stretch holds no
//!   meeting.
//! - **The candidates.** Each root is read at itself. A touch whose
//!   extreme is proved within the band's zero (`EdgePairPose::TouchZero`)
//!   is read at the extreme: in the plane the residual between the
//!   roots is no larger than at the extreme, so the run is one meeting,
//!   and the touch keeps its angle's enclosure. Otherwise both roots are
//!   read ([`ConicPoly::roots`] at zero): the zero set may part into
//!   two, one about each root, with the extreme between them past the
//!   zero, and a slanted touch's roots are where `R` is zero and the
//!   distance is the slant alone. Two roots read on one stretch are two
//!   candidates, and `stretches` reads the point between them: two
//!   meetings where it is off the band, an escalation where it is in it
//!   (C5). The floor reads every candidate's Off.
//! - **The read.** The candidate is read as the walk's pair is
//!   (`Found::read_pair`, its window not held to the spans,
//!   [`WindowSpans`]): a gap in the zero band is a meeting; an
//!   Off prunes where the floor clears, or where the stretch's reach and
//!   run lie past a span ([`Span::past_by`]), and otherwise escalates. Its
//!   pairs lie on the stretch, within the stretch's run at the conic's
//!   greatest speed of the candidate's point, and within `e` of that on
//!   the line: where the ball of that reach about the candidate is clear
//!   of either span, by the span's walk ([`Span::clear_by`]), the stretch
//!   holds no pair on the spans and no candidate is read.
//!
//! A touch read at its extreme stands for its stretch, so a run within
//! the zero is not two meetings. Two candidates ring as one meeting where
//! the band cannot split them, and otherwise are two meetings, which
//! escalate where the line between them is not decided off the conic
//! (`MeetRead::Stretch`).
//! Where the candidate's gap reads off and the floor does not clear, the
//! least distance lies where neither the candidate nor the floor places
//! it, and the pair refuses: the safe direction.
//!
//! # One meeting to a part
//!
//! **Each part of the zero set must hold a candidate**, or a meeting goes
//! unread. Write `z` and `e` for the band's zero and escalation.
//!
//! - **In one plane**, `H` constant: the zero set on a stretch is
//!   `|R| ≤ √(z² − H²)`, a level set of `|R|`. `R` is a first harmonic on
//!   an arc short of half a turn, monotone between a root and an
//!   extreme, so each part of `|R| ≤ c` holds a root of `R` or its
//!   extreme. Each is a candidate: the roots always, and the extreme
//!   where it is proved within the zero, otherwise the roots on each
//!   side of it (above, "The candidates"). The pose reads a pair as in
//!   the plane where `H`'s lean, its swing `√(h_c² + h_s²)`, is proved below the zero
//!   (`EdgePairPose::LevelFlat`). What a lean below the zero leaves
//!   of `H`'s turn over the arc is not argued
//!   (`work/onehome/a-leaning-pairs-stretch-about-an-extreme-may-hold-a-second-part-no-candidate-reads.md`).
//! - **Slanted, where `e/z` is at least `2.33`**: a stretch to one side
//!   of an extreme holds at most one part (below, "No second part on a
//!   side arc"), and the pair is read. The first tilt branch and the
//!   stretches about an extreme are read without that argument, and
//!   `work/onehome/a-leaning-pairs-stretch-about-an-extreme-may-hold-a-second-part-no-candidate-reads.md`
//!   holds them.
//! - **Slanted, where `e/z` is below `2.33`**: no argument holds, and
//!   the pair is not read (`EdgePairPose::SlantTight`, refusing).
//!
//! ## No second part on a side arc
//!
//! In exact arithmetic, with `z` and `e` the band's zero and escalation
//! and `k = e/z`. The conic is `C(θ) = c + a·cos θ·U + b·sin θ·V`,
//! `a ≥ b > 0`, with `n = U × V`; the line has origin `o` and unit `û`,
//! with `den = û·n`, `m` and `v` as above, and `{û, m, v}` orthonormal.
//!
//! **The projected conic.** `P(θ) = (R, H) = P₀ + M·(cos θ, sin θ)` with
//! `M = [[a U·m, b V·m], [a U·v, b V·v]]`, so
//! `det M = ab·(U × V)·(m × v) = ab·den`, since `m × v = û`. `R`'s swing
//! is `A = √((a U·m)² + (b V·m)²)`; `m` lies in the plane, so
//! `(U·m)² + (V·m)² = 1` and `b ≤ A ≤ a`.
//!
//! **Two premises.**
//! - **(S) definite crossings**: `hi = c₀ + A > e` and `lo = c₀ − A < −e`,
//!   as `harmonic_roots` reads `(lo, hi)` decided past the band. So
//!   `A > e`.
//! - **(T) the tilt's second branch**: the router reads level where
//!   `|den|` levered by `max(reach, speed_hi)` is not definite, which is
//!   `|den|·a ≤ e`, the ellipse's greatest speed being `a`.
//!
//! **The arc is a graph.** On a side arc `R` runs from `e` to `−e`, and
//! `R′ = −A sin(θ − θ_hi) ≠ 0`, so `H = g(R)` over `R ∈ [−e, e]`. Since
//! `P′ = M·(−sin θ, cos θ)` and `P″ = −M·(cos θ, sin θ)`,
//! `R′H″ − H′R″ = det[P′ | P″] = det M`, so
//! `g″ = ab·den / R′³`: one-signed, so `g` is convex or concave
//! throughout. And `R′² = A² − (R − c₀)² = (hi − R)(R − lo)`.
//!
//! **Two parts need a sharp bend.** Let `g` be convex (for concave, take
//! `−H`), `W(R) = √(z² − R²)` and `L = −W`. The zero set over `[−z, z]` is
//! `{g ≤ W} ∩ {g ≥ L}`. `g − W` is convex, so the first is an interval.
//! Two parts then need `R₁ < R_m < R₂` with `g(R_m) < L(R_m)` and
//! `g ≥ L` at both ends, so `g − L` is not concave between them, and
//! `g″(ξ) > L″(ξ) = z²/(z² − ξ²)^{3/2} ≥ 1/z` at some `|ξ| < z`.
//!
//! **`R′` is not small there.** At `ξ`, `R′² = pq` with `p = hi − ξ`,
//! `q = ξ − lo` and `p + q = 2A`. By (S), `p` and `q` are each past
//! `δ = e − z`, so `pq ≥ δ(2A − δ) > δ·A`, as `A > e > δ`.
//!
//! **The chain.** `ab·|den| ≤ b·e ≤ A·e` by (T) and `b ≤ A`. So
//! `(δA)^{3/2} < |R′(ξ)|³ < z·ab·|den| ≤ zeA`, so `A < z²e²/(e − z)³`. With
//! `A > e`, two parts need `(e − z)³ < z²e`, that is `(k − 1)³ < k`. That
//! fails for `k` at or past the real root of `(k − 1)³ = k`, `2.3247…`:
//! there a side arc holds at most one part. A part holding the root is
//! read there; a part not holding it leaves the root's Off unread by the
//! floor, and the pair escalates.
//!
//! The argument reads `d` from the carrier line. Where the segment's end
//! cuts or moves a part, the span ends are read first
//! ([`end_candidates`]). (S) and (T) are their decisions taken exactly,
//! and the rounding a decision carries moves `k` a little, by an amount
//! not measured here.
//!
//! # A touch in the subdivision
//!
//! **The coplanar subdivisions place a touch by its in-band stretch**
//! ([`crate::half_angle::certified_subdivision_touching`]). Two conics
//! that touch stay within the band of each other over an arc much wider
//! than the band, so no cut there reads a definite sign. Before that arc
//! is cut, the piece holding it reads convex toward its ends' common
//! side (`EdgePairPose::CoplanarSubConvex`): `F` has one extremum there
//! and at most two roots, both about it. The extremum is the candidate.
//! Where the carrier there reads in the zero band, the most residual over
//! the arc between the piece's roots is read
//! (`EdgePairPose::CoplanarSubTouch`): the most `|F|` convexity leaves
//! there, over the frame's floor on `|F|` per metre. Neither door charges
//! a jet's rounding: `F` is read locally and exactly ([`Level`]).
//! - **Zero** is one touch. The arc lies everywhere within the zero band
//!   of the other carrier, so by C5 (`crates/geom-brep/README.md`: a
//!   meeting is a longest interval of one span everywhere definitely on
//!   the other) it is one meeting, however far apart its roots lie; a
//!   touch is that meeting's kind, two carriers whose double root the
//!   band cannot split, not a shared run of one curve.
//! - **In the gap** it escalates.
//! - **Definite**, the walk goes on, and roots within one in-band arc
//!   end in its refusal.
//!
//! The touch is the extremum's own point, on the first carrier exactly,
//! and is read on both spans like any candidate.
//!
//! # A touch's spread
//!
//! **A coplanar touch is reported at one point, and that point is held
//! to within the band of every other reading of it**
//! (`EdgePairPose::TouchSpread`; `work/onecopy/touch-point-spread.md`).
//! Its readers match it by distance against the band (census pass 5′'s
//! `Declared::confine`, the boolean's curved pierce `held_on`), so two
//! readings of one touch (two spans, two operand orders, two callers)
//! must place it within the band of each other. Each **coplanar** path
//! bounds how far two readings of its point on one carrier can lie
//! apart, and that is read in the zero band: zero keeps the touch; in the
//! gap it escalates ([`MeetFault::Escalated`]); decided past the band it
//! refuses on that row's meter ([`Unsettled::Meter`]).
//! - **The subdivision**: `θ*` is a bisection midpoint on `F′`, and
//!   `G″ ≥ c` on the piece, read, so it lies within `(|G′(θ*)| + e₁)/c`
//!   of the extremum: its spread ([`crate::half_angle::Touch`]). Two
//!   readings of one `F` lie within twice that, taken to metres at the
//!   carrier's top speed over the stretch they can lie on. A flat
//!   ellipse's tip is slow, and its top speed anywhere would charge the
//!   touch there for the ratio of its semi-axes.
//! - **The closed forms**: the touch is `C(θ_hi)`, `θ_hi` the angle of the
//!   first harmonic's coefficients, a well-conditioned reading of them.
//!   At a point scalar it is exact by `[simple.conditioned]`, so two
//!   readings are one; at `Interval` the angle's own enclosure is the
//!   spread, read as `r·width(θ_hi)` (`angle_spread`).
//!
//! **Two operand orders read two carriers.** Swapped, the touch is
//! placed on the other carrier, whose point lies from the first's by up
//! to twice the spread and the gap between the carriers there (at most
//! the zero band, the touch read in it). The spread held is the
//! reading's own; the gap is the touch's, and C5 admits it.
//!
//! **A meeting read as a pair is held to the closest pair beside it**:
//! the touch of the other's plane ([`transverse`]), and the walk's meetings
//! at no proved angle ([`super::MeetingKind::Undecided`]). Each is a
//! polished pair or a witness, and what holds it is the next section's
//! bound, on the same row; with no bound it refuses on
//! `PolishRead::Placed`. A pair at an end of a span is that end, and is
//! not asked. One not held is a meeting all the same, at no place the
//! refusal gives ([`super::MeetRefusal::unplaced`]). In one plane a
//! meeting at no proved angle is not held: a slanted pair's, and the one
//! that stands for two crossings of a lens
//! (`work/onecopy/a-slanted-pairs-meeting-at-no-proved-angle-is-not-held.md`).
//! A meeting at a proved angle is not held: where the angle is
//! shallow its point can lie past the band from another reading of it
//! (`work/onecopy/a-crossing-read-beside-its-root-lies-past-the-band-from-it.md`).
//!
//! # Where the closest pair is
//!
//! `m₋`, the reach the window is read to ("The gap's lower bound"), is no
//! measure of where a reported pair stands: it bounds where a pair within
//! `e` can lie, so it is past `e` whatever the pair. What a reported pair is
//! read against is the closest pair of the spans beside it.
//!
//! **The claim.** Let `(p, q)` be a pair of points of the two spans, `u` and
//! `v` the unit tangents there, `φ` their angle, `w = q − p`, `G = |w|`, and
//! `σ_w` the length of `w`'s part in the plane of `u` and `v` (the slack).
//! Let `K` bound the two carriers' summed curvature over the arcs within `ρ`
//! of the pair. Write `x = (α, β)` for the pair `α` metres along the first
//! carrier and `β` along the second. Let `x` be the spans' closest pair over
//! the box `|α|, |β| ≤ ρ`. With `μ = sin φ/√2`,
//!
//! > `|x| ≤ σ_w / (μ − K·ρ/√2 − G·K/μ)`, where the divisor is positive.
//!
//! **The proof.** Let `g(x)` be the first point less the second.
//! - `g(x) = −w + J₀x + R` with `J₀ = [u, −v]`, and by Taylor's remainder
//!   `|R| ≤ K·|x|²/2`. Its derivative is `J₀ + E`, where each tangent has
//!   turned by at most its curvature times its arc, so `|E·x| ≤ K·|x|²`.
//! - The box's part on the spans is convex in `(α, β)` and holds `0`, the
//!   pair itself. So `|g|²` does not fall from its least at `x` toward `0`:
//!   `g·(J₀ + E)x ≤ 0`. This holds at an end of a span and at a side of the
//!   box alike.
//! - `|g(x)| ≤ |g(0)| = G`, and `w·J₀x ≤ σ_w·|J₀x|`, since `J₀x` lies in the
//!   plane of `u` and `v`. With `y = |J₀x|`, the last step reads
//!   `y² ≤ y·(σ_w + K·|x|²/2) + G·K·|x|²`.
//! - `y² = α² + β² − 2αβ·cos φ ≥ (1 − |cos φ|)·|x|²`, and
//!   `1 − |cos φ| ≥ sin²φ/2`, so `y ≥ μ·|x|`. Dividing by `y`,
//!   `μ·|x| ≤ σ_w + |x|·(K·|x|/2 + G·K/μ)`, and `|x| ≤ √2·ρ` in the box.
//!
//! Where the bound is under `ρ` the closest pair is off the box's sides, so
//! it is a closest pair of the spans and not the box's.
//!
//! The divisor is decided times `2μ`, as `g² − K·ρ·g − 2·G·K` with `g` the
//! sine between the tangents, which divides by nothing: at an exact touch
//! `g` is zero, and it is decided that there is no bound.
//!
//! **Across a full knot.** Where a spline's knot has full multiplicity its
//! tangent may turn there at once, by a jump `J`, the length of the difference of
//! its two one-sided unit tangents, summed over the two carriers. An arc that
//! passes the knot turns by at most its curvature on each side times its length,
//! and `J`. So `|R| ≤ K·|x|²/2 + J·|x|` and `|E·x| ≤ K·|x|² + J·|x|`, `K` the
//! greater bound of the two sides, and the same steps end at
//!
//! > `|x| ≤ (σ_w + G·J/μ) / (μ − K·ρ/√2 − J − G·K/μ)`.
//!
//! The second step holds from the side that the way to `0` leaves along, where the
//! closest pair is at the knot itself. The seam of an endless clamped spline is
//! such a knot. Its two ends lie `δ` apart, at most the two zeros that an edge's
//! certificate leaves them (each is within the zero of one vertex), and a span whose
//! ends are shown farther apart is refused (`PairWalkRead::SeamGap`): `R` takes `δ`
//! too, so it adds to the slack. **Whether the knot is smooth is not asked**: at a
//! smooth one `J` is rounding, and a corner's jump leaves no divisor where it is not
//! short of the sine (`super::polish::Turns`).
//!
//! *The angle is either side's.* The proof takes `u` for the direction that the
//! first carrier's tangents are read from, and needs only how far they stand from it.
//! Read from one of the knot's own tangents, `c` metres off along the carrier, they
//! stand off by at most `K·c` more. So `φ` may be read from the pair's own tangents
//! or the knot's on either side, with `J + K·c` for `J`, and the one that bears most
//! is taken: which side of the knot a pair stands on is rounding's to say, and a box
//! and its member may stand on two.
//!
//! **Two readings.** Let `P₁` and `P₂` be two readings of one meeting, as
//! pairs on the same two carriers, with bounds `r₁` and `r₂` over boxes of
//! `ρ = 2e`, and within `ρ − r₁` of each other. The closest pair in the box
//! about `P₁` lies within `r₁` of `P₁`, so inside the box about `P₂`. `P₂`
//! lies in the box about `P₁`, so that pair is no further apart than `P₂`'s
//! own gap, and the third step holds from `P₂` as well. With it the bound
//! does: the pair lies within `r₂` of `P₂`. So the readings lie within
//! `r₁ + r₂` of each other. Each is held at `2r` in the zero band, so they
//! lie within the zero band of each other. Two spans of one carrier are two
//! readings so far as the closest pair is on both.
//!
//! **That is two pairs, and a reader compares two points.** Each reading's
//! point is its pair's on its own first carrier. Read in the two operand
//! orders the points are on two carriers, so they lie apart by the gap as
//! well, which is at most the zero band: by up to two zeros and not one, as
//! a coplanar touch's do (above, "Two operand orders read two carriers").
//!
//! **What it does not place.** On a touch's arc `G·K/μ²` is about one: two
//! curves that part as `K·t²/2` stand at `K·t` to each other there. So no
//! divisor is proved and the touch refuses, as it should, for no one point
//! of its arc is nearer than the next. Two crossings of one lens nearer
//! than the box are not told apart by the angle at either, and the term
//! `K·ρ` refuses them. A spline whose tangent jumps in the box by more than the
//! angle bears refuses though it may cross there on both sides; no edge of
//! a finished body holds such a crease
//! (`work/onecopy/a-crossing-at-a-splines-crease-refuses-on-its-spread.md`).
//!
//! **What the touch of a plane is.** It is a double root of the first
//! curve's height over the other's plane, and its basin is proved, so the
//! two curves stand at an angle there: it is a crossing of the curves
//! ([`Root::Crossing`]) at a touch of the plane. That angle can be shallow
//! where the other is a thin conic at its sharp vertex, and then the slack
//! moves the closest pair by its multiple: a circle standing on the plane
//! at `5·10⁻³` to such a vertex is past the zero band at the least ε with
//! inputs widened by `3·10⁻¹⁶` (`placed_rows`). So the arm is held.
//!
//! The point stands for the touch's whole in-band arc only where a reader
//! asks what every point of it answers alike. What the arc could straddle
//! the touch carries ([`Root::Contact`], [`Parting`]): which side of each
//! curve the other runs on, which the residual's extreme says, and where the
//! two have parted. So a point is placed in a touch's arc by those ends and
//! never by its distance from the reported point; the spread is for the
//! readers that match the point itself. A meeting read as a pair carries no
//! such arc. The ends stand twice the escalation off, each solved on its own
//! curve: in closed form for a line, a circle beside a circle and a conic
//! beside a line, and searched for along each of two conics not both circles
//! (`super::parted`).
//!
//! # Across planes: the closest pair
//!
//! **Where a curve crosses the other's plane is not where the two meet**
//! when they pass within the band without touching: the meeting lies
//! `h/σ` along the curve, `h` their distance and `σ` the sine of the
//! curve's angle to the plane. So a crossing (or a touch) of the other's
//! plane only starts the candidate: it is polished by Gauss–Newton
//! ([`super::polish`], an `f64` structure search) toward the two spans'
//! closest pair, and that pair is read with what it states of its window.
//! Every point of the curve within the band's escalation `e` of the other
//! carrier is within `e` of the other's plane, so it lies on the arc
//! about a crossing or a touch where the height is within `e`: `ℓ`, read
//! off the harmonic (or `e/σ` on a line). The *window* is the pairs of
//! the two spans within `e` of each other whose first point lies within
//! `ℓ` of the crossing along the first carrier: so both points lie in the
//! ball of `ℓ + e` about the crossing, in metres. Every pair of the spans
//! within `e` of each other near the crossing is in it, and the gap's
//! lower bound reads it as arcs from the polished pair ((P1) below).
//! Nothing reads whether the polish converged: the pair is a place, and
//! what it says of the window is a bound.
//!
//! **Held to the spans.** The polish is held to the two spans
//! ([`super::polish::pair_held`]; an endless span holds nothing), as the
//! walk's is, from the crossing and its foot each put on the turn about
//! its span's middle ([`Span::turn_about_middle`]), so a hold clamps a parameter
//! into its own span and not a turn away from it. **A whole turn holds
//! nothing either** ([`Span::search_run`]): its seam is where its two ends
//! meet, and the crossing can stand across it from the start. The start is
//! where one conic meets the other's plane, off the crossing by the way the
//! two pass each other over the sine of the planes' angle, so beside the
//! seam it can land on the wrong side, and a polish held there would end at
//! the seam, off the crossing. The pair found is named on each span's own turn
//! ([`Span::found_at`]). The window is the
//! region about the crossing on the spans. A pair of it within the
//! band's escalation `e` has its first point within `ℓ` of the crossing
//! along the first carrier, so within `ℓ` of it in metres, and its second
//! within `e` of the first: both lie in the ball of `ℓ + e` about the
//! crossing. The crossing is the start's point on the first carrier, a
//! seed computed in `f64` (`line_conic`'s `o + d̂·t`, `transverse`'s
//! plane root), and `ℓ` is read from it as it landed: `line_conic`'s is
//! `(e + |h|)/|d̂·n̂|`, `h` the seed's own height above the plane, so the
//! seed's distance from the true crossing is read, not charged. Every
//! point within `ℓ` of the crossing is at least `clear − ℓ` from the
//! second carrier, `clear` a lower bound on the crossing's own distance
//! from it ([`Curve3::clearance`]); that bound is a distance, so read no
//! less than zero, and where it is past the band no pair of the window
//! is within `e` and the pose reads none (`EdgePairPose::Clear`). Where
//! the ball of `ℓ + e` is clear of either span, by the span's own
//! piece walk in metres ([`Span::clear_by`],
//! `geom::CarrierRead::PieceClearBy`), the window holds no such pair and the
//! pose reads none. A parameter's distance along a carrier is no such
//! bound, nor is a ball about the start's foot on the second carrier: the
//! foot need not be the crossing's nearest point, and a conic can come
//! round within the ball from far along its arc.
//! The polish is not read there: held at an end of a span far from the
//! crossing, its travel is no part of the window, and would only weaken
//! the basin. The polished pair names a parameter on each span and is
//! read as that pair
//! (`Found::read_posed`, C5's pair rule): its own gap, and each
//! parameter's place, with no foot. A pair a span stops is held exactly
//! at that span's end, and reads the window there one-sided ("The
//! one-sided window", "A held end's floor"), where the window's arcs on
//! that span all lie on its side of the end: on a conic, where the
//! span's parameter run and the window's at the least speed fall short of
//! a turn together (`EdgePairPose::HeldOnePiece`). A span that comes
//! round to within the window of its other end holds the window in two
//! pieces, one each side of the gap, and reads it two-sided. No pair of
//! the window lies past either span, so an Off at the pair prunes only
//! by the floor, and otherwise escalates. The reach and the run are read
//! past a span for the walk's pair (`walk`'s module docs, "The reach and
//! the run, past a span"), never for the pose's.
//!
//! # The gap's lower bound
//!
//! At the polished pair, `p` on the first carrier and `q` on the second,
//! with unit tangents `u` and `v`, write `w = q − p`, `n̂ = u×v/|u×v|`, and
//! the *slack* `σ_w = |w − n̂(n̂·w)|`, the part of the gap a move along the
//! carriers could still take up. Two premises, stated where they are
//! read:
//!
//! - **(P1) the span.** `span = max(span₁, arc₂)`, an arc bound on each
//!   carrier from the polished pair:
//!   - on the first, `span₁ = region + travel`, `travel` the polish's
//!     parameter run at the carrier's greatest speed: every pair of the
//!     window within `e` has its first point within `ℓ` of the crossing
//!     along the carrier, and `p` is within its travel of the start;
//!   - on the second, the pair's second point lies within `ℓ + e` of the
//!     crossing in metres, a chord, so within `R = ℓ + e + |q − c|` of
//!     `q`, `c` the crossing. On a line that is the arc. On a conic the
//!     arc is read from `q` (`Side::arc_from`): the angles
//!     `J = [t − ρ, t + ρ]` about `q`'s, `ρ = (π/2)·R/|C′(t)|`, hold every
//!     such point where the span's parameters outside `J` and its copies
//!     a turn either side (a span near a turn meets the carrier on both
//!     sides of a gap within the ball) are clear of the ball of `ℓ + e`
//!     about the crossing, by the span's own walk
//!     ([`Span::clear_by`]; each piece's place against `J` proved,
//!     `EdgePairPose::WindowPiece`). The pieces end at `J`'s own
//!     bounds `t ∓ ρ` (and their copies), the same values, so at `f64` they
//!     abut `J` exactly. At an interval scalar each walked piece's ball
//!     reaches its ends' enclosures (its reach is the enclosed width at
//!     the greatest speed), as `J`'s arc does, so no sliver between them
//!     goes unwalked. Then `arc₂ = ρ·max |C′|` over
//!     `J`, the arc from `q` within `J`. Otherwise, or where `ρ` reaches
//!     half a turn (`EdgePairPose::WindowHalf`), `arc₂` is half the turn at the conic's greatest
//!     speed, a point's arc from `q` taken the shorter way round. The
//!     choice of `ρ` is a heuristic; the walk is the proof, so a foot
//!     landed on a thin ellipse's other branch, or a carrier coming round
//!     within the ball from far along it, reads the half turn.
//!
//!   The walk's window is its pieces, a parameter run on each carrier,
//!   and is an arc bound on both.
//! - **(P2) the curvature.** `K = κ₁ + κ₂` bounds the carriers'
//!   curvatures over the arcs (P1) covers: the first's within `span₁` of
//!   the start, the second's over `J`, or the whole carrier where `arc₂`
//!   is its half turn (`Side::curvature_near`).
//!
//! By arc length from the pair, a point of each carrier is `A = p + uα +
//! r_A` and `B = q + vβ + r_B`, with `|r_A| ≤ κ₁α²/2` and `|r_B| ≤ κ₂β²/2`
//! (a curve's departure from its tangent line). With `m = max(|α|, |β|)`,
//! `A − B = −w + uα − vβ + r` and `|r| ≤ K·m²/2`:
//!
//! - **across**, `u` and `v` are square to `n̂`, so
//!   `|A − B| ≥ |(A − B)·n̂| ≥ |w·n̂| − K·m²/2`;
//! - **along**, the least of `|uα − vβ|` over `β` is `|α|·sin φ`, and over
//!   `α` it is `|β|·sin φ`, so `|uα − vβ| ≥ sin φ·m` and
//!   `|A − B| ≥ s·m − σ_w − K·m²/2` for any `s ≤ sin φ`.
//!
//! **The move.** A pair within `e` therefore has `f(m) < 0`, where
//! `f(m) = s·m − K·m²/2 − (σ_w + e)`. Where `D = s² − 2K(σ_w + e)` is
//! positive (`PolishRead::Move`, a proof's inequality), `f` is
//! positive between its roots `m∓ = (s ∓ √D)/K`, so `m < m₋` or
//! `m > m₊`. **The basin** (`EdgePairPose::Basin`) is the premise that
//! puts the window below `m₊`: `s − K·span > 0`, since then
//! `span < s/K ≤ m₊`, and by (P1) `m ≤ span`. Every pair of the window
//! within `e` lies within `m₋ = 2(σ_w + e)/(s + √D)` of `(p, q)` along
//! both carriers (written so a pair of lines, `K = 0`, reads
//! `(σ_w + e)/s`). `s` is the sine's lower bound over the window,
//! `sin φ − K·span`, so the basin reads `sin φ − 2K·span > 0`, the
//! tangents keeping at least half their angle; the travel the polish
//! made is folded into `span` rather than metered on its own.
//!
//! **Across a full knot** (above, "Where the closest pair is") the tangents turn
//! by the jump `J` as well, so `s ≤ sin φ − K·span − J`, and `|r| ≤ K·m²/2 + J·m`
//! and the ends' `δ` at a seam. The term `J·m` goes to the left of `f`, so the move
//! and the basin are read with `s − J` for `s`, the reach with `σ_w + δ` for `σ_w`,
//! and the bend is `K·m₋²/2 + J·m₋ + δ`. A basin so proved keeps the two at an angle
//! on both sides of the knot, so the window holds one stretch and not two.
//!
//! **The floor and the reach.** Such a pair is at least
//! `floor = |w·n̂| − K·m₋²/2` apart, the gap across less the *bend* over
//! the move. So:
//!
//! - **a floor past the band** (`EdgePairPose::Closest`) contradicts any
//!   pair within `e`: the window holds no meeting;
//! - **the reach** `m₋` places every such pair: on the first carrier
//!   within `m₋` of `p`, on the second within `m₋` of `q`. The walk reads
//!   it past a span (`walk`'s module docs, "The reach and the run, past a
//!   span"); the pose's pair is held to the spans, and reads no reach past
//!   one.
//!
//! **The one-sided window.** Where `p` is exactly an end of the first
//! span, `q` exactly an end of the second, and every pair of the window
//! lies on the spans (the walk's pieces do), let `u` and `v` be each
//! span's own half-tangent at its end: the one-sided derivative from
//! inside the span, pointing into it. At a crease (a `C⁰` knot) the two
//! sides' derivatives differ, and the span's own side is the one its
//! arcs leave along; `K` is likewise read over that side of the end
//! alone, the arcs the window holds. Every pair of the window is then
//! at arc `α, β ≥ 0`.
//! With `c = u·v`, `|uα − vβ|² = α² + β² − 2αβc`:
//!
//! - where `c ≤ 0` this is at least `α² + β² ≥ m²`;
//! - where `c > 0`, with the larger of `α, β` at `m`, it is least at the
//!   other `= c·m`, which lies in `[0, m]`, and is `m²(1 − c²)` there.
//!
//! So `|uα − vβ| ≥ g·m` with `g = √(1 − max(c, 0)²)`: `sin φ` while the
//! half-tangents part by less than a right angle, and `1` past it, where
//! the two-sided `sin φ` falls to zero at a joint (`φ = 180°`). The along
//! bound is `|A − B| ≥ s·m − |w| − K·m²/2`, `s ≤ g`, the whole gap `|w|`
//! standing for the slack since no across direction is read. The move,
//! the basin (`PairWalkRead::BasinHeld`) and the reach are the
//! two-sided ones with `g` for `sin φ` and `|w|` for `σ_w`. There is no
//! floor: `|uα − vβ|` is not bounded above by anything the slack
//! outweighs, so the window states its reach and bend and a floor of
//! `−∞`. The walk and the pose read it where the two-sided reading bounds
//! no reach: its basin not proved, or its move. The pose's polish starts
//! where a curve crosses or touches the other's plane, so its window is
//! that crossing's, and its pair is held at both ends only where the
//! crossing is at both: a line leaving an arc's end nearly along its
//! tangent reads its meeting there one-sided, where the two-sided basin
//! fails on the tangents' small angle.
//!
//! **A held end's floor.** Where only `q` is held at an end of its span,
//! with `v` its half-tangent into the span, every pair of the window has
//! `β ≥ 0`, and `α` free. With `P` the projection square to `u`,
//! `|−w + uα − vβ| ≥ |P(w + vβ)|`, and over `β ≥ 0` that is least at
//! `β = 0` where `Pw·Pv ≥ 0` (the arc into the span runs away from the
//! other carrier), at `|Pw|`, and otherwise at the foot of `Pw` on the
//! half-line `−Pv·β`, `√(|Pw|² − (Pw·Pv)²/|Pv|²)`. Either is a height
//! `h` the pair's own across `|w·n̂|` can stand beside, and the two-sided
//! reach and bend hold over the held window, a part of the two-sided one,
//! so the floor is the greater of `|w·n̂|` and `h`, less the bend
//! (`polish::Along::held_across`). `p` held alike, with `u` and `v`
//! exchanged. It is what clears a crossing just past an end, where the
//! gap at the held pair runs along the held span's tangent and `|w·n̂|`
//! reads nothing (the keel's wall past a bore's rim).
//!
//! Where `D` is not proved positive the bound is undecided: no floor, and
//! no reach short of the carriers. **The composition is the reader's**
//! (`Found::read_posed` for the pose's pair, `Found::read_pair` for the
//! walk's), on the candidate's [`WindowBound`]: a floor past the band is
//! no meeting; otherwise the pair is read on both spans, and a gap in the
//! band there is a meeting, with no premise on the polish. The walk's Off
//! prunes where the reach or the run arm clears a span; any other Off is
//! a straddle of
//! the floor against the gap at the pair (`MeetRead::Window`), or
//! the reach's own (`SpanRead::PastReachStraddle`), and
//! escalates. A location along the carriers enters only to prune, and is
//! read in metres against the band; where it is ill-conditioned (a small
//! `s`, a wide enclosure) the reach is long and the Off escalates, which
//! is the safe direction. A candidate whose point speaks for its whole
//! window, an end, a witness or an exact root, states no window, and its
//! read is its point's alone, as before windows were stated.
//!
//! The basin and the move are proofs' inequalities, read exactly
//! ([`geom_core::k_stats::prove`]); a basin not proved refuses
//! [`Unsettled::Meter`] on its row, but at a touch a height's extreme in
//! the gap placed, which escalates ("A first harmonic's roots"). The floor, the reach and the gap are
//! metres of gap, read against the band. All are logged.
//!
//! # The spans' ends, and deflation
//!
//! A touch or a crossing is one point, but two curves near it stay
//! within the band over a stretch about it, long where they cross at a
//! shallow angle or touch with little relative curvature. Where that
//! point lies past a span and the stretch reaches into both, the spans
//! meet in the band at an end of one of them, which no isolated
//! candidate reads. So each span's ends are read against the other
//! first ([`end_candidates`]): a span end within the band of the other
//! span is a meeting, and one in the band's gap escalates. An end is on its
//! own span because it is that span's end, and is not read against it: over a
//! box its point is as far from itself as the box is wide. Which end it is of
//! an arc that all but closes is read ([`Span::own_end`]). An endless
//! span ([`Span::endless`]) has no end: no point lies past it, and its
//! seam is a point of its interior like any other.
//!
//! **A meeting so found is a root the pose already holds where the
//! arm's equation is the meeting's own**, and there the arm divides it
//! out rather than solving for it again: re-derived near a tangent, a
//! root comes from a square root whose rounding is about `√ulp` of the
//! radius, and its gap from its twin escalates where the found meeting
//! decides it exactly. The arms whose equation is the meeting's are the
//! in-plane ones: a circle's or an ellipse's signed distance from a line
//! in its plane, and a circle's distance from a circle in its plane.
//! Their first harmonics, `c₀ + A·cos(θ − θ_hi)`, have their two roots
//! symmetric about `θ_hi`, so the other root is `2θ_hi − θ_J`, linear in
//! the found one's angle `θ_J`: the line's second meeting with a conic in
//! its plane (Vieta), and the reflection of a meeting of two circles in
//! one plane across their line of centres.
//!
//! **A found meeting accounts for one root, and a root is owed unless some
//! meeting accounts for it** ([`owed`]). The roots lie one either side of
//! the two extremes, and a meeting accounts for the one on its side. Where
//! the extreme between the roots is past the band's zero, the meetings on
//! one side are parted by it from every point near the other root, so two on
//! one side leave the other owed: two spans' ends can both meet the other
//! span at one root. Where the extreme is within the zero and the roots are
//! one with it, nothing is owed ("A found meeting that is all of them", below).
//!
//! # A root at a found meeting
//!
//! **A found meeting accounts for the root at it, and for no other**, where the
//! pair is given as in one plane ([`Coplanarity::Given`]). Two circles that
//! nearly share a centre stay within the zero of each other for centimetres, and
//! can cross inside that stretch: with centres 1.7e-8 m apart and radii of a
//! metre, 0.24 m from where they come nearest. So an end can be within the zero
//! of the other span far from every root, and the spans change sides at a root
//! that the end does not stand at.
//!
//! **At it is a distance between two points**, short of the band's escalation. The
//! meeting's own rise off a curve says nothing here: a corner may stand off its arc
//! by up to the zero, and a line through it at an angle `φ` then crosses the arc
//! `ε/φ` away. This arm asks none of it. It offers every root, and the reader that
//! every candidate passes reads the distance (`Ring`): at the meeting the root is
//! dropped, past it the root is read on both spans, and one that is neither is held
//! as undecided.
//!
//! *Not yet*: a corner is stored to the last digit, and that over the angle can
//! put its own root past the band at a fine tolerance. A sound corner is then not
//! its meeting alone
//! (`work/ovoid/a-shallow-corner-is-past-the-band-of-its-own-root-at-a-fine-tolerance.md`).
//!
//! **Where an extreme is within the zero the two roots can be one touch.** They are
//! where they stand within the zero of the flatter conic's tangent at the extreme:
//! a chord too shallow to be told from a touch. A chord `c` of a circle stands
//! `c²/2r` off the tangent at its end, and on the first circle
//! `c² = 2r₁²(1 − cos Δ)`, `Δ` the angle between. (The rounder circle leaves its
//! tangent sooner, and by that alone a sliver within the zero would be two crossings
//! in one order of the pair and a touch in the other.) So a leg along the tangent of
//! a corner that stands inside its arc touches there, though it comes out of the arc
//! farther on.
//!
//! **What is offered beside the found meetings:**
//!
//! - **where the curves have no root but their rounding's**, by how far they pass
//!   each other at the extreme that comes nearest ([`Range::rootless`]):
//!   nothing. A cusp drawn on two circles that touch is this, and its roots can
//!   stand micrometres off, by the last digit of a radius. The residual runs one
//!   way from a found meeting to that extreme, so where the extreme is within the
//!   zero the meeting's stretch takes it in;
//! - **where the roots are at an extreme within the zero**, a touch by the
//!   above: the extreme. A leg folded back over its neighbour is this where the
//!   lens between them is shallow, its far crossing one with the touch, and the
//!   touch then stands away from the joint;
//! - **where a line and a conic have both their roots within the escalation of one
//!   found meeting**, at every member of a box: nothing. A smooth joint is this
//!   ([`roots_at`]). One root past it, and every root is offered;
//! - **else** every root.
//!
//! **Two ellipses, and an ellipse and a circle, divide nothing out**: the
//! subdivision offers every root, whatever the ends found. A touch whose crossings
//! are not at it is offered as those ([`cut_deep`]), in either order of the pair.
//! Which pairs refuse still depends on the order, since the subdivision runs on the
//! first one's angle (`EdgePairPose::CoplanarSubTouch`,
//! `EdgePairPose::CoplanarSubSide`).
//!
//! An offered place on both spans is a meeting beside the found one. Where a run
//! joins it to that, the meeting says that its stretch took the place in
//! (`Meetings::took_in`), and where the two are two meetings of one stretch the
//! pair escalates (`MeetRead::Stretch`, C5). Off a span it is none, so a cusp
//! whose arcs only touch, or whose crossing is behind its joint, is one meeting.
//!
//! **Over a box an answer holds at every member.** A root is the meeting's where it is
//! within the escalation of it at each, and is named where it is past it at each.
//! Between, the pair refuses, unless the root is decided off a span.
//!
//! *Not yet*: over a box a root comes out as wide as the box over the angle that the
//! curves cross at, so a sound corner near a tangent refuses, most of all at a fine
//! tolerance
//! (`work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md`).
//!
//! **All of this is of a pair given in one plane.** One read as in one plane
//! ([`Coplanarity::Read`]) has its roots by the reflection of the found one, and is
//! offered no touch: its readers take a meeting as a point, and excuse none. Two
//! lines are the one arm that the two share. They cross once, so a found end is
//! that crossing, and nothing is offered beside it.
//!
//! # A root past a span's end
//!
//! **A line and a conic's root, or touch, that is decided past an end of either
//! span is no candidate where the spans' ends answer for it**, whether or not
//! any meeting is found, and however far apart the carriers are there. Two
//! circles' candidate carries no window, and one read off a span is no meeting.
//!
//! Write `z` and `e` for the band's zero and escalation, `κ` for the conic's
//! tightest bend and `σ = |d̂·n̂|` for the sine of the line's lean out of its
//! plane. Let `P` be a pair on both spans, `c ≤ e` apart: a meeting, or a near
//! miss in the band's gap. Let `ρ` be the root of `R`, or the touch, on `P`'s
//! side of the extremes, `g` apart and past a span's end. Walk from `P` to `ρ`
//! along the conic, each point with its foot on the line. `P` is on the spans
//! and `ρ` is not, so the walk leaves them, first at an end `E`, whose partner
//! is on the other span. Between `P` and `ρ`, `E` among them:
//!
//! 1. `R` is monotone, so `|R| ≤ max(|R_P|, |R_ρ|)`.
//! 2. `H` runs through twice its swing on the whole conic, `s`. A root, a found
//!    meeting's reflection and a touch have `|R_ρ| ≤ z`. So the two are at most
//!    `√(e² + z²) + s` apart.
//! 3. Where `H` is monotone too, `|H| ≤ max(|H_P|, |H_ρ|)`. It turns at most
//!    once, where the conic runs square to the line's shadow on its plane.
//! 4. From the turn the conic goes at most `|R_P| + |R_ρ| ≤ w = e + g + z` across
//!    the line. Of bend at most `κ`, `κw ≤ 1`, it then goes at most
//!    `(1 − √(1 − κ²w²))/κ ≤ κw²` along, as a circle of that bend does, and `H`
//!    moves by `σ` for each metre along: at most `t = σκw²` past 3.
//! 5. `R_P² + H_P² ≤ e²` and `R_ρ² + H_ρ² = g²`, so with 1, 3 and 4 the two are at
//!    most `√(e² + g²) + t` apart.
//!
//! **The way out is bounded by 2 where `s` is proved within the zero, by 5 where
//! `κw ≤ 1` and `t` within the zero are** (`EdgePairPose::Turn`,
//! `EdgePairPose::Bend`), and by the lesser where both are. The first asks
//! nothing of the bend and holds at any tip, the line in the conic's plane among
//! them. **A root is dropped only where every end of either span is proved**
//! (`EdgePairPose::PastEnd`) **either within `e` of the other curve or farther
//! than that bound from it.** One farther is not `E`. One within `e` does not
//! read clear, so where it is `E` it is on the list or held, and a held end
//! refuses the pair unless a found meeting's ring holds it. Otherwise the root is
//! read through its window, as one on the spans is.
//!
//! **`P` is then on `E`'s stretch,** though a line's end can be within `e` of the
//! conic at another branch than the walk's. Call the conic's point over `E`'s
//! foot, where the walk leaves the spans, `Q`, and its nearest point to `E` `N`.
//!
//! - **By 2** `Q` is no farther from `E` than `√(e² + z²) + s`, wherever `N` is.
//!   So the walk from `P` comes to a pair at `E` itself.
//! - **By 5 `N` is on `Q`'s side of the extremes of `R`.** Say it were across one,
//!   `X`, and the conic's tangent at `N` stood at `φ` to the line's shadow.
//!   - `E` lies on the conic's normal at `N`, at most `e` off. So its foot is at
//!     most `e·sin φ` along the line from `N`.
//!   - From `N` to `X` the conic turns from `φ` to level. Of bend at most `κ`, it
//!     goes at least `sin φ/κ` along the line in doing so, which is more, as
//!     `κe < 1`. So it comes over `E`'s foot before `X`, on `N`'s side.
//!   - It is over that foot once more only on its other side, past where it turns
//!     back. So `Q` is there, `N` and `Q` on either side of the conic.
//!   - The conic is convex and of bend at most `κ`, so it holds the circles of
//!     radius `1/κ` that touch it inside at its two extremes, and all between
//!     them: it is at least `2/κ` thick there.
//!   - But `E` is within `e` of the one side and `√(e² + g²) + t` of the other,
//!     together under `2(e + g + z) ≤ 2/κ`. So `N` is not across.
//!
//!   The walk from `P` then goes on to `N`, by 1 to 5 with it for `ρ`: at most
//!   `√(e² + z²) + t` where `E` is met.
//!
//! **What the walk passes over.** On it the two can pass `e`, by `√(e² + z²) − e`
//! and `s` or `t`, so where `P` is within that of `e` itself. Where `E` is met or
//! held, `P` is read as `E`'s. Where `E` is near the conic's carrier and off its
//! arc, it reads clear, and `P` is passed over. That takes by 2 a `P` from about
//! `e − s` to `e`, and by 5 an arc that stops between `N` and `Q`. (Where `E` is
//! held by the ring of a meeting across the extreme, only `E`'s own gap stands for
//! `z` in the walk to it.)
//!
//! **It never passes over a meeting, where `e ≥ 4z`**, as the kernel's `K` of 10
//! gives. Let `P` be within the zero, so that `|R_P|` and `|H_P|` are at most `z`.
//!
//! - Where `E` is an end of the conic's span, its partner is its foot on the line,
//!   and on the line's span. So it is no farther from the span than from the
//!   carrier: within `e`, it is on the list or held.
//! - Where `E` is an end of the line's, its partner `Q` is on the arc, and `E` is
//!   within `4z` of the arc, on the list or held whatever is nearest it on the
//!   carrier. For by 1 `|R_Q| ≤ z`, and the two are level (the router): `σr ≤ z`,
//!   with `r` the nearer span's reach from the overlap's middle, so any two points
//!   of that span are within `2r`.
//!   - The arc the nearer: `P` and `Q` are within `2r`, and `H` moves by at most
//!     `σ` for each metre between them. So `|H_Q| ≤ 3z`, and `E` is within `√10·z`
//!     of `Q`.
//!   - The line the nearer: the feet of `P` and `Q` are within `2r`, and `H` moves
//!     by `σ/√(1 − σ²)` for each metre between them. Up to `σ² = 1/2` that is
//!     `|H_Q| ≤ (1 + 2√2)z`, and `E` is within `4z` of `Q`. Past it `2r ≤ 2√2·z`,
//!     and `E` is within `4z` of `P` itself.
//!
//! # A found meeting need not be a root
//!
//! **A found meeting need not be a root.** A meeting the ends find is a
//! span's end within the zero band of the other span, which need not lie
//! at a root of the residual. On a thin ellipse near its vertex, an end
//! on one branch is in the zero band; its reflection lands on the other
//! branch beside it, while the second root lies farther along. So a line
//! and a conic in its plane offer the reflection of one found meeting
//! only where it is not shown to be no root ([`reflected`]): where it
//! rings onto the found meeting's point in metres while its angle from
//! `θ_J` is decided past that meeting's ring in angle, the reflection is
//! the other branch's, and the arm reads both roots, `θ_hi ± φ₀`. A root
//! within the band of the found meeting's point then rings onto it
//! (`MeetRead::Same`). Two that land apart, neither ringing, are
//! read as two candidates, and `stretches` reads the point between them.
//!
//! Two lines that are certainly not parallel cross once, and a meeting
//! that the ends found is that crossing: nothing is owed beside it. The
//! found end is within the band's zero of the other line, and a line's
//! distance from another falls all the way to where they cross. So the
//! stretch between the two is within the zero throughout, and the end owns
//! the crossing (the end rule). Solved again over a box, the crossing
//! would be read against the found end, whose own width it carries.
//!
//! **A crossing of the other's plane is not a meeting**, so the arms
//! across a plane divide nothing out. (Where a line's crossing is steep
//! enough to hold one stretch alone, it is not read again: "A found
//! meeting that is all of them", below.) A conic's or a line's root on the
//! other's plane marks a window, about `e/|d̂·n̂|` of arc either side,
//! where it lies within the band's escalation of that plane, and that
//! window can hold more than one meeting, each in a stretch of its own.
//! A conic's plane root is read through its window first (`window`),
//! and where the window certainly holds no meeting but the found ones,
//! none among them included, the root is not polished. What the window
//! certifies is two claims, one per kind of arc:
//!
//! - **beside a found meeting**, an arc past its ring, read outward,
//!   holds no point within the band's zero of the other carrier: every
//!   piece reads off past the zero, or receding, and so no second
//!   meeting adjoins the ring. A point there within the band's gap of the
//!   other carrier is the found meeting's own stretch (C5), which the
//!   found meeting already answers;
//! - **with no ring**, an arc holds no point within the band's
//!   escalation of the other span: every piece reads off past the
//!   escalation, of the other carrier or, where that carrier runs on past
//!   its span beside the arc, of the span itself. Here a near-miss in the
//!   gap answers to nothing found, so reading it off past the zero would
//!   decide a pair the band leaves undecided. Past the escalation, it is
//!   decided apart.
//!
//! Every other plane root is polished and bounded as it would be with no
//! meeting found; a candidate it gives nearer a found meeting than the
//! escalation is that meeting again (C5's ring rule), and a basin that is
//! not proved refuses. The coplanar subdivisions divide nothing out: their roots
//! nearer a found meeting than the escalation are not read again.
//!
//! # A found meeting that is all of them
//!
//! Before a line and a conic are solved for the meetings their ends leave
//! owed, one inequality is asked whether any is; where none is, the pose
//! offers no candidate. Write `z` and `e` for the band's zero and
//! escalation. **The carriers**: each inequality shows that for every `c`
//! from `z` to `e` the points of the two carriers within `c` of each other
//! are one stretch. So a near miss in the band's gap adjoins the found
//! meeting and is its stretch (C5).
//!
//! **On the spans.** Walk the stretch by the conic's angle, each of its
//! points with its foot on the line. A part of it on both spans, parted
//! from the found meeting's by points off one of them, stops where the
//! walk crosses a span's end: the arc's own, or the line's as the foot
//! passes it. That end is on both spans within `c`, so its own reading
//! met it. Read in the zero it is a meeting on the list, and read in the
//! gap (a near miss the end cuts off) it is held, as is an end whose ring
//! is open. A held end refuses the pair whatever the pose offers, unless a
//! found meeting's ring holds it, and it is that meeting then
//! (`Found::finish`). So where the pair is answered at all, the found
//! meetings are all there are.
//!
//! **In one plane** (`EdgePairPose::FoundRun`), the pair read flat
//! (`EdgePairPose::LevelFlat`). `R = c₀ + A·cos(θ − θ_hi)`, and the
//! one root the found meeting `J` leaves owed is its reflection. With `δ ≤
//! π/2` the angle from `θ_J` to `R`'s nearer extreme, `|R′(θ_J)| = A·sin δ`
//! and `δ ≤ (π/2)·sin δ`, so the reflection is an arc of at most
//! `ℓ = π·|C′|max·|R′(θ_J)|/A` off (either extreme reflects `J` to one
//! point). Every point of that arc is within `g + ℓ` of the line, `g`
//! `J`'s own distance. That sum read zero, the reflection is `J` by the
//! ring rule, and the extreme, on that arc, has `|R| ≤ z`. The other is
//! `2A` from it, and `A > e` was read first (`EdgePairPose::Swing`), so
//! `|R| ≤ c` is one arc about the nearer extreme.
//!
//! **At a touch** (`EdgePairPose::TouchZero`), for a line and a conic read level
//! and for two circles in one plane whose roots are at the extreme ("A root at a
//! found meeting", which offers the extreme to a pair given in one plane),
//! whichever and however many meetings are found: the distance at an extreme is proved within the zero, and the other
//! extreme is past it. A pair on the carriers within `e` of each other lies to
//! one side of that extreme, `R` monotone between, so the walk to it is the one
//! of "A root past a span's end" with the extreme for `ρ`, bounded as there: every
//! root, every found meeting and every near miss is on the one stretch. Two circles' `H` is read at the touch,
//! how far a point of the one is over the plane of the other. It turns by no
//! more than the zero, since the arm reads circles of which one's swing over the
//! other's plane is zero.
//!
//! **Across the plane** (`EdgePairPose::FoundOne`). The line's unit
//! direction makes the cosine `ν` with the conic's axis, and `κ` is the
//! conic's tightest bend. Two points of the line within `e` of the conic
//! are within `e` of its plane, so at most `2e/|ν|` apart, and between
//! them the in-plane signed distance `σ` from the conic is within
//! `m = e + 2e/|ν|`. Along the line `σ″ ≥ 0`, the conic being convex, and
//! inside it, where `σ < 0`, `σ″ ≤ 2κ` where `m ≤ 1/(2κ)`. So the squared
//! distance `g² = (νs)² + σ²` has
//! `(g²)″/2 = ν² + σ′² + σσ″ ≥ ν² − 2κm`. Where `ν²/(2κ) > m`,
//! which gives `m ≤ 1/(2κ)`, `g²` is convex, and its points within `c` are
//! one stretch. The conic's side of it is one stretch too. Its points
//! within `c` of the line's at `s` are one arc, since a disc of radius
//! `c < 1/κ` meets a convex curve of bend at most `κ` in one, and that arc
//! holds the conic's nearest point, which moves continuously with `s`; so
//! the arcs join up over the stretch, and every conic point within `c` of
//! the line is in the arc at its foot. Shallower than about `|ν|³ = 4eκ`
//! the inequality is false.
//!
//! A reading that does not answer leaves nothing on the log, and the pose
//! solves for the rest. But for a touch: whether two curves touch stays there
//! where a box leaves it open, since a member shown to touch can list fewer
//! meetings, or fewer places taken in, than the box ([`in_zero`]).
//!
//! # The band
//!
//! A decision the reading rests on escalates in the band's gap
//! ([`MeetFault::Escalated`]). A decision read as a screen, for the one
//! verdict that lets the reading stop or take a shorter road, passes any
//! other reading on, an escalation included, to the readings after it,
//! which decide the pair or escalate on their own: the router's questions
//! ("The router", above), the spans' parting (`EdgePairPose::SpanClear`),
//! the polish's clearance (`EdgePairPose::Clear`), and the like in the
//! window's readings and the branch compares. A basin that is not proved refuses
//! [`Unsettled::Meter`], but at a height's extreme in the gap, which
//! escalates. No escalation prunes a candidate.

mod window;
pub use window::PairWindowRead;

use geom::{Azimuth, Curve3, CurveKind};
use geom_core::UnitVec3;
use geom_core::k_stats::{
    Answer, Answered, Apart, AttemptEnd, OneSided, Pick, Says, Value, ask, decide, decide_apart,
    one_sided, prove_one_sided, steer, step, straddle,
};
use geom_core::one_line::{OnOneLine, on_one_line};
use geom_core::solved::Reach;
use geom_core::{
    Band, Decide, DistanceFloor, Indeterminate, Lever, Margin, MarginDiag, Point3, Sign, SizedPass,
    Vec3,
};

use super::parted::RunsBeside;
use super::runs_along::Length;
use super::span::{Members, OwnEnd, Span, SpanEnd};
use super::{Arm, BandEdge, Flank, MeetFault, Method, Parting};
use crate::half_angle::{
    Local, SubdivisionFrame, SubdivisionRows, Terms, TouchRows, certified_subdivision_touching,
    clear_of_a_touch,
};
use crate::roots::{Roots, Unsettled};
use geom::cover::{Around, ParamWindow};
use geom::{Conic, ConicPoly};
use geom_core::ladder::{Answering, Rung, climb, read_identity};

geom_core::decisions! {
    /// How two edges' carriers stand to each other: apart, on one curve,
    /// touching or crossing.
    pub enum EdgePairPose {
        /// The two stand apart at their nearest.
        Closest,
        /// The two carriers are parallel.
        Tilt,
        /// Two parallel carriers are one line.
        Offset,
        /// Two parallel lines stand apart.
        Parallel,
        /// The two stand apart over everywhere they can meet.
        StandsApart,
        /// Two that do not stand apart lie end to end.
        EndToEnd,
        /// The two run level over everywhere they can meet.
        RunsLevel,
        /// A level line stands off the conic's plane.
        StandsOff,
        /// One conic stands off the other's plane.
        PlaneApart,
        /// The two stand apart where they pass.
        Gap,
        /// The two spans stand apart, from where each can lie.
        SpanClear,
        /// Two lines, or two arcs of one conic, lie beside each other over
        /// a length.
        Overlap,
        /// Two spans of one curve run along each other for a length.
        RunsAlong,
        /// How two lines lie: along each other for a length, on one line, or
        /// neither.
        LinesLie,
        /// The two run alike or opposite.
        Sense,
        /// A conic swings through the other's plane.
        Swing,
        /// Which side of zero the residual's extremes lie on.
        Extreme,
        /// The two meet at a root.
        RootGap,
        /// A stretch of one stands off the other.
        Clear,
        /// The distance about a meeting has one least point.
        Basin,
        /// The least point stays where the span holds it.
        BasinHeld,
        /// A level crossing's arc is short of a half turn.
        LevelArc,
        /// A touch's gap is within the band's zero.
        TouchZero,
        /// A lean stays within the band's zero.
        LevelFlat,
        /// A slanted touch is placed within the band.
        SlantTight,
        /// A window holds one piece of the span.
        HeldOnePiece,
        /// Two pieces' ends in order.
        WindowPiece,
        /// A window is short of a half turn.
        WindowHalf,
        /// A touch's reflection lies outside its window.
        ReflectionFar,
        /// A found meeting lies at the other of a pair's two crossings.
        RootSide,
        /// An edge's end answers for a crossing just past it.
        PastEnd,
        /// A curve bends too gently to turn back within the band.
        Bend,
        /// A walk's height over a plane turns by no more than the zero.
        Turn,
        /// Two coplanar circles' centres stand apart.
        Centres,
        /// Two concentric circles share a radius.
        Radii,
        /// Two coplanar conics are one curve.
        OneCurve,
        /// Which copy of an azimuth is the principal one.
        Branch,
        /// Which of two conics the other is read across.
        Across,
        /// The points a meeting may be read at are one.
        TouchSpread,
        /// Two touching curves run the same way at the touch.
        TouchAlike,
        /// A curve that touches another stands clear of it where the touch's
        /// arc ends.
        Parted,
        /// A found meeting's arc stays off the band's far edge.
        FoundRun,
        /// A found meeting is the only one on its stretch.
        FoundOne,
        /// A piece holds no root.
        CoplanarSubClear,
        /// A piece is monotone.
        CoplanarSubMonotone,
        /// The residual's side at a piece's end.
        CoplanarSubSide,
        /// A piece is wider than the band.
        CoplanarSubWidth,
        /// A piece bends toward its ends' side.
        CoplanarSubConvex,
        /// A piece's far side of zero is one touch.
        CoplanarSubTouch,
    }
}

/// How two carriers read as one curve run: their parameters increase the
/// same way along it, or opposite ways.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    /// The same way.
    Same,
    /// Opposite ways.
    Opposite,
}

/// A candidate meeting: a point, and a parameter on each carrier for
/// reading it there.
///
/// `bound` is what the generator states of its window (module docs,
/// "The gap's lower bound"). `None` where an Off at the point speaks for
/// the whole window (an end, a witness, an exact root), read as the point
/// alone (`Found::read`, and `Found::read_end` for an end, on the other span
/// alone): on the carrier it was placed on the parameter
/// is the point's own, and on the other it is its foot's
/// [`geom::Foot::seed`], which certifies nothing, so the point is read
/// through each carrier's certificate. Otherwise it is the closest pair,
/// polished held to the spans, its parameters the pair's own on both,
/// read as that pair under its window's floor and reach
/// (`Found::read_posed`).
#[derive(Clone, Copy, Debug)]
pub struct Candidate<T: geom_core::Real> {
    /// The point, on whichever carrier the arm had in hand: a reader of the
    /// pair `(ta, tb)` takes each carrier's own point there
    /// (`super::Pair`).
    pub point: Point3<T>,
    /// Its seed on the first carrier.
    pub ta: T,
    /// Its seed on the second carrier.
    pub tb: T,
    /// The window it stands for, `None` for a point that is its own.
    pub bound: Option<WindowBound<T>>,
    /// What its parameters solve.
    pub root: Root<T>,
    /// Where a member's own `ta` and `tb` lie: a root solved over the box holds
    /// them, a foot's search says its reach, a touch placed at the middle of a
    /// bracket has its spread besides ([`crate::half_angle::Touch`]), and a
    /// polished pair's are its window's ([`WindowBound::members`]).
    pub members: [Members; 2],
}

impl<T: geom_core::Real> Candidate<T> {
    /// How far along a member's own **point** can lie. It is on the carrier that it
    /// was placed on, at the parameter there, and the other's parameter is its
    /// foot's, so the closer of the two says it.
    pub(super) fn spread(&self) -> Members {
        let [on_a, on_b] = self.members;
        on_a.closer(on_b)
    }

    /// The same, a member's own point up to `by` farther along.
    fn spread_by(self, by: Reach) -> Self {
        let members = self.members.map(|own| own.and(Members::Within(by)));
        Self { members, ..self }
    }
}

/// **What a candidate's parameters solve**, said by the reading that found
/// it, and so the equations [`super::meet`] reads the meeting's tangent
/// from (`super::tangent`). It is not the pose's: [`Pose::Tangent`] also
/// names a conic that touches the other's *plane*, where the two curves may
/// cross, and [`Pose::Generic`] holds a touch found beside a crossing.
#[derive(Clone, Copy, Debug)]
pub enum Root<T: geom_core::Real> {
    /// A place that moves as its own parameters say: a span's end with its
    /// foot on the other, or the middle of a shared run.
    Own,
    /// A crossing: the reading decided the two curves at an angle there.
    Crossing,
    /// A double root the band cannot split, of two curves in the plane of
    /// the parting's normal: they touch. Their curvatures there differ,
    /// decided by the reading that found the root (`super::tangent`).
    Contact(Parting<T>),
    /// The reading that found it decided no angle between the curves: a
    /// polished pair, or a walk's witness that polishes to no proved root.
    Unread,
}

/// **What a polished pair states of its window** (module docs, "The
/// gap's lower bound"), for the reader to compose with its point's
/// reading (`Found::read`).
#[derive(Clone, Copy, Debug)]
pub struct WindowBound<T> {
    /// A lower bound in metres on the gap between any two points of the
    /// carriers in the window, `|w·n̂| − bend`; `−∞` where undecided.
    pub floor: T,
    /// The most metres along either carrier, from the candidate's own
    /// parameters, at which two points of the window lie within the
    /// band's escalation of each other, `m₋`; `+∞` where undecided.
    pub reach: T,
    /// The most metres either carrier departs from its tangent line at
    /// the candidate over `reach`, together, `K·m₋²/2`; `+∞` where
    /// undecided.
    pub bend: T,
    /// How far in metres from the candidate the closest pair of a member can
    /// lie ([`super::polish::Along::beside`]): zero of a root, which is its
    /// own point, and `+∞` where nothing bounds it.
    pub members: T,
    /// Where the window's pairs lie against the two spans.
    pub spans: WindowSpans,
}

impl<T: Decide> WindowBound<T> {
    /// [`Self::members`], of a candidate's two places.
    pub(super) fn of_both(&self) -> [Members; 2] {
        [Members::Within(Reach::of(self.members)); 2]
    }
}

impl<T> WindowBound<T> {
    /// The window, with how far from its pair a member's can lie
    /// ([`Self::members`]).
    pub(super) fn with_members(self, members: T) -> Self {
        Self { members, ..self }
    }
}

/// **Where a window's pairs lie against the two spans**
/// ([`WindowBound::spans`]), which says how its pair is read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowSpans {
    /// Every pair lies on the two spans: the pose's closest pair, polished
    /// held to them (module docs, "Held to the spans"), read as that pair
    /// with nothing read past a span (`Found::read_posed`).
    Held,
    /// The window may reach past a span: the walk's, and a slanted pair's
    /// stretch in one plane, read as the walk's pair is, its reach and run
    /// read past each span (`Found::read_pair`).
    MayPass,
}

/// **The one overlap of two lines read as one curve**, as the pose measured
/// it ([`Pose::Coincident`]): whether it is a run is its length's to say
/// ([`super::runs_along`]).
#[derive(Clone, Copy, Debug)]
pub struct Overlap<T: geom_core::Real> {
    /// Its middle.
    pub(super) middle: Candidate<T>,
    /// Its length, from below and from above.
    pub(super) length: Length<T>,
}

/// The pose of two spans' carriers (module docs).
#[derive(Clone, Debug)]
pub enum Pose<T: geom_core::Real> {
    /// Two lines within the zero of each other over the whole of a
    /// definitely positive overlap: a shared run, decided. It claims the
    /// overlap alone: past it either may leave the other's line. `at` is
    /// its middle, inside both spans by that length.
    Run {
        /// How the two parameters run.
        sense: Sense,
        /// The run's middle.
        at: Candidate<T>,
        /// The larger of the readings that put the overlap's two ends on the
        /// other line.
        margin: MarginDiag,
    },
    /// One curve within the band over the spans.
    Coincident {
        /// How the two parameters run.
        sense: Sense,
        /// The overlap, where the pose has measured it: two lines', which
        /// overlap once. Two arcs can overlap on several copies, which
        /// [`super::runs_along`] lays, and have `None`.
        overlap: Option<Overlap<T>>,
    },
    /// Definitely apart, no point meeting: a line from the other over every
    /// place they can meet (the router's), two lines all along their overlap,
    /// a conic wholly to one side of the other's plane, the two spans apart
    /// from where each can lie, two circles in one plane on one centre with
    /// their radii apart, or the residual's extremes one-signed.
    Apart,
    /// One touch: a double root the band cannot split, of the residual in
    /// one plane or of the height above the other's plane.
    Tangent(Candidate<T>),
    /// Isolated meetings, at most four, each a candidate to be read.
    Generic(Vec<Candidate<T>>),
}

/// Why [`pose`] has no pose to give.
#[derive(Clone, Copy, Debug)]
pub enum PoseRefusal {
    /// The pair has a spiric or spline side: its meetings are the walk's.
    Walked {
        /// The first carrier's kind.
        a: CurveKind,
        /// The second carrier's kind.
        b: CurveKind,
    },
    /// A closed-form arm could not read the pose ([`MeetFault`]).
    Closed(MeetFault),
}

/// The predicate rows the pose reads under.
mod row {}

/// The coplanar conic subdivision's rows.
const COPLANAR_ROWS: SubdivisionRows<crate::curve_pair::pose::EdgePairPose> = crate::rows::COPLANAR;

/// The coplanar subdivision's touch rows (module docs, "A touch in the
/// subdivision").
const COPLANAR_TOUCH: TouchRows<crate::curve_pair::pose::EdgePairPose> =
    crate::rows::COPLANAR_TOUCH;

/// **The pose of `a`'s and `b`'s carriers** (module docs), dispatched
/// through the table ([`super::method`]). It reads no end of either span,
/// and [`super::meet`] does: a meeting that two lines' ends alone answer
/// for (module docs, "Two lines") is no candidate here.
///
/// # Errors
///
/// [`PoseRefusal`], as its variants say.
pub fn pose<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Result<Pose<T>, PoseRefusal> {
    let (ka, kb) = (a.carrier().kind(), b.carrier().kind());
    match super::method(ka, kb) {
        Method::Closed(arm) => {
            let ends = feet(&end_candidates(a, b, &[], band));
            closed(
                arm,
                (a, b),
                (Coplanarity::Read, &Way::new(false)),
                (&[], &ends),
                band,
            )
            .map_err(PoseRefusal::Closed)
        }
        Method::Walk => Err(PoseRefusal::Walked { a: ka, b: kb }),
    }
}

/// **What an arm is told of the two carriers' planes.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Coplanarity {
    /// Nothing: the arm reads the heights and the tilt.
    Read,
    /// Both spans lie in one plane by the type that holds the pair
    /// (module docs, "A pair given in one plane").
    Given,
}

/// **One way of reading a pair's pose**: which of two conics is read across
/// the other's plane ([`super::by_either_way`]). A pair that is never read
/// across the other's plane reads alike by both.
#[must_use]
pub(super) struct Way {
    /// Whether it is the conic that the pick passes.
    other: bool,
    /// Whether the reading came to the pick, which says whether the two ways
    /// differ.
    reached: core::cell::Cell<bool>,
}

impl Way {
    /// The pick's way, or the `other`.
    pub(super) fn new(other: bool) -> Self {
        let reached = core::cell::Cell::new(false);
        Self { other, reached }
    }

    /// Whether the reading came to the pick.
    pub(super) fn reached(&self) -> bool {
        self.reached.get()
    }

    /// Whether the second conic is the one read, `second` where the pick
    /// names it.
    fn takes(&self, second: bool) -> bool {
        self.reached.set(true);
        second != self.other
    }
}

/// [`pose`] for a closed-form arm, `known` the meetings the spans' ends
/// found and `ends` those ends as they were read ([`end_candidates`]): the
/// one search for their feet. An end left undecided is not among them, and
/// refuses the pair on its own (module docs, "On the spans").
pub(super) fn closed<T: geom::StoresFoot>(
    arm: Arm,
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (planes, way): (Coplanarity, &Way),
    (known, ends): (&[Candidate<T>], &[Candidate<T>]),
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    // Where one side is a circle and the other an ellipse, the ellipse
    // comes first, so in one plane the reading against the circle is at
    // its exact foot. Across planes the two-conic arm picks the conic it
    // reads by its crossing, whatever the kinds (`conic_conic`).
    let read = (known, ends);
    let flipped = |cs: &[Candidate<T>]| cs.iter().copied().map(flip).collect::<Vec<_>>();
    let back = || (flipped(known), flipped(ends));
    match arm {
        Arm::LineLine => line_line((a, b), known, band),
        Arm::LineConic => line_conic((a, b), planes, read, band),
        Arm::ConicLine => {
            let (known, ends) = back();
            Ok(swapped(line_conic((b, a), planes, (&known, &ends), band)?))
        }
        Arm::CircleCircle => conic_conic((a, b), Coplanar::Circles, (planes, way), read, band),
        Arm::EllipseCircle | Arm::EllipseEllipse => {
            conic_conic((a, b), Coplanar::Ellipses, (planes, way), read, band)
        }
        Arm::CircleEllipse => {
            let (known, ends) = back();
            let read = (&known[..], &ends[..]);
            let pose = conic_conic((b, a), Coplanar::Ellipses, (planes, way), read, band)?;
            Ok(swapped(pose))
        }
    }
}

/// A candidate with its two carriers' roles swapped.
fn flip<T: geom_core::Real>(c: Candidate<T>) -> Candidate<T> {
    Candidate {
        point: c.point,
        ta: c.tb,
        tb: c.ta,
        bound: c.bound,
        root: match c.root {
            Root::Contact(parting) => Root::Contact(parting.swapped()),
            root @ (Root::Own | Root::Crossing | Root::Unread) => root,
        },
        members: [c.members[1], c.members[0]],
    }
}

/// The pose of a pair with a conic, read with the spans' roles swapped, given
/// back in their order.
fn swapped<T: geom_core::Real>(pose: Pose<T>) -> Pose<T> {
    match pose {
        Pose::Run { .. }
        | Pose::Coincident {
            overlap: Some(_), ..
        } => unreachable!("two lines are read in their own order"),
        Pose::Coincident {
            sense,
            overlap: None,
        } => Pose::Coincident {
            sense,
            overlap: None,
        },
        Pose::Tangent(c) => Pose::Tangent(flip(c)),
        Pose::Generic(cs) => Pose::Generic(cs.into_iter().map(flip).collect()),
        Pose::Apart => Pose::Apart,
    }
}

/// A line carrier's line.
pub(super) fn line_of<T: Decide>(c: &Curve3<T>) -> Result<geom::Line<T>, MeetFault> {
    match *c {
        Curve3::Line(line) => Ok(line),
        Curve3::Circle(..)
        | Curve3::Ellipse(..)
        | Curve3::Spiric { .. }
        | Curve3::Nurbs(_)
        | Curve3::Periodic(_) => Err(MeetFault::Desync),
    }
}

/// A line span's two end points, start first.
type Ends<T> = (Point3<T>, Point3<T>);

/// **A line span's two end points**, start first ([`Span::ends`]). A
/// line is open, so a span of one always has ends: an endless one is a
/// span read as the kind it is not, as a carrier of the wrong kind is.
fn line_ends<T: Decide>(s: &Span<'_, T>) -> Result<Ends<T>, MeetFault> {
    let mut ends = s.ends().map(|(_, q)| q);
    match (ends.next(), ends.next()) {
        (Some(p0), Some(p1)) => Ok((p0, p1)),
        _ => Err(MeetFault::Desync),
    }
}

/// A conic carrier's frame.
pub(super) fn conic_of<T: Decide>(c: &Curve3<T>) -> Result<&dyn Conic<T>, MeetFault> {
    c.conic().ok_or(MeetFault::Desync)
}

/// **How far the pair's two spans reach from `at`**, the point the
/// router reads its offset at: the farther span's reach from below
/// ([`crate::edge_reach_bounds`]), the lever of a tilt whose definite
/// sign is a crossing, and the nearer's from above (its cover's far
/// distance), which bounds where the two can meet, since a meeting is a
/// point of both, and levers a tilt whose Zero is level there.
fn span_reaches<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    at: Point3<T>,
) -> (Lever<T>, Lever<T>) {
    // cover-reader: two-sided — each span's reach from the overlap's middle levers the router's tilt: from above (the cover's far distance) where a Zero is level, from below where a definite sign is a crossing; a looser cover lengthens the level read's arm and reads Zero later
    let read = |s: &Span<'_, T>| crate::span_reach_bounds(s.carrier(), s.params(), at);
    let (ra, rb) = (read(a), read(b));
    (ra.below().max(rb.below()), ra.above().min(rb.above()))
}

/// A lower bound on `q`'s distance from the carrier
/// ([`Curve3::clearance`], the one bound), zero where it has none in
/// closed form.
fn clearance<T: Decide>(c: &Curve3<T>, q: Point3<T>) -> T {
    c.clearance(q).unwrap_or_else(T::zero)
}

/// `q`'s foot on `s`'s carrier ([`Curve3::foot`]) seeded at the span's
/// middle, and where a member's lies: a candidate the pose reads on, not a
/// certified parameter.
pub(super) fn foot<T: geom::StoresFoot>(s: &Span<'_, T>, q: Point3<T>, band: Band) -> (T, Members) {
    let (t0, t1) = s.params();
    let foot = s.carrier().foot(q, geom::mid_param(t0, t1), band);
    (foot.sought()).read_by(|t, reach| (t, Members::of_search(reach)))
}

/// **An end of one span, with its foot on the other**, as a candidate that
/// says which end it is ([`super::Found::read_end`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct EndCandidate<T: geom_core::Real> {
    /// Whether it is the second span's end, and not the first's.
    pub(super) of_second: bool,
    /// Which of that span's ends.
    pub(super) end: SpanEnd,
    /// Its point and its parameters.
    pub(super) at: Candidate<T>,
}

/// The points of `ends` and their feet, with no names.
pub(super) fn feet<T: geom_core::Real>(ends: &[EndCandidate<T>]) -> Vec<Candidate<T>> {
    ends.iter().map(|end| end.at).collect()
}

/// **Each span's ends, read against the other** (module docs, "The
/// spans' ends"): each end's point on its own carrier, with its foot on
/// the other's. An end that `vertices` names, one of each span at one
/// vertex, is a meeting already and is not offered.
pub(super) fn end_candidates<T: geom::StoresFoot>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    vertices: &[(SpanEnd, SpanEnd)],
    band: Band,
) -> Vec<EndCandidate<T>> {
    let which = [SpanEnd::Start, SpanEnd::Stop];
    let of = |of_second| {
        let (span, other) = if of_second { (b, a) } else { (a, b) };
        let named = move |end| {
            let mut named = vertices.iter().map(|v| if of_second { v.1 } else { v.0 });
            named.any(|v| v == end)
        };
        let ends = which.into_iter().zip(span.ends());
        ends.filter(move |&(end, _)| !named(end))
            .map(move |(end, (own, point))| {
                let (far, searched) = foot(other, point, band);
                let (ta, tb) = if of_second { (far, own) } else { (own, far) };
                let members = if of_second {
                    [searched, Members::Enclosed]
                } else {
                    [Members::Enclosed, searched]
                };
                EndCandidate {
                    of_second,
                    end,
                    at: Candidate {
                        point,
                        ta,
                        tb,
                        bound: None,
                        root: Root::Own,
                        members,
                    },
                }
            })
    };
    of(false).chain(of(true)).collect()
}

/// How two carriers read as one curve run, from the cosine between
/// their directions or oriented normals levered by `lever`: definitely
/// signed wherever they are one curve.
///
/// # Errors
///
/// The band's escalation, and [`MeetFault::Unsupported`] where the cosine
/// reads zero: carriers the pose read as one curve whose runs read square
/// to each other, which only a degenerate frame gives.
fn sense<T: Decide>(cosine: T, lever: Lever<T>, band: Band) -> Result<Sense, MeetFault> {
    signed(Margin::levered(cosine, lever), band)
}

/// [`sense`] of a cosine levered already.
fn signed<T: Decide>(margin: Margin<T>, band: Band) -> Result<Sense, MeetFault> {
    match decide(EdgePairPose::Sense, margin, band)
        .map_err(geom_core::decision::Escalation::erased)?
    {
        Sign::Positive => Ok(Sense::Same),
        Sign::Negative => Ok(Sense::Opposite),
        Sign::Zero => Err(MeetFault::Unsupported {
            pose: "one curve whose two runs read square to each other",
        }),
    }
}

/// Whether `margin` is definitely nonzero (`row`).
fn definite_as<N: geom_core::decision::Names, T: Decide>(
    row: N,
    margin: Margin<T>,
    band: Band,
) -> Result<bool, MeetFault> {
    Ok(match decide(row, margin, band).map_err(N::erase)? {
        Sign::Zero => false,
        Sign::Positive | Sign::Negative => true,
    })
}

/// A carrier the polish reads: a line, or a conic's frame.
#[derive(Clone, Copy)]
enum Side<'k, T: geom_core::Real> {
    Line(geom::Line<T>),
    Conic(&'k dyn Conic<T>),
}

impl<T: Decide> Side<'_, T> {
    /// The point and tangent at `t`: the carrier's own
    /// [`Curve3::ders1`].
    fn ders(self, t: T) -> (Point3<T>, Vec3<T>) {
        match self {
            Self::Line(line) => Curve3::Line(line).ders1(t),
            Self::Conic(k) => k.jet_at(t),
        }
    }

    /// **Whether `u` is held at an end of `span` with the window on one
    /// side of it** (module docs, "Held to the spans"): held at an end
    /// ([`super::walk::held`]), and, on a conic, the span's parameter run
    /// and the window's, `reach` metres at the least speed, short of a turn
    /// together (`EdgePairPose::HeldOnePiece`), so the window's arcs on
    /// the span all lie on its side of the end and none comes round to the
    /// other. A line never comes round.
    fn held(self, span: &Span<'_, T>, u: T, reach: T) -> Option<geom::ParamSide> {
        let side = super::walk::held(span, u)?;
        let Self::Conic(k) = self else {
            return Some(side);
        };
        let (t0, t1) = span.params();
        let short = T::tau() - (t1 - t0).abs() - reach / k.speed_lo();
        (geom_core::k_stats::prove(EdgePairPose::HeldOnePiece, Margin::of(short))
            == Ok(Sign::Positive))
        .then_some(side)
    }

    /// The most metres the carrier runs between the parameters `t0` and
    /// `t1`: their difference at its greatest speed.
    fn run(self, t0: T, t1: T) -> T {
        let speed = match self {
            Self::Line(line) => line.dir.get().norm(),
            Self::Conic(k) => k.speed_hi(),
        };
        (t1 - t0).abs() * speed
    }

    /// **The second carrier's window, as an arc from `q`** (module docs,
    /// (P1)): every pair of the window within the band's escalation has
    /// its second point within `ball` metres of `crossing`, so within
    /// `radius` of `q = C(t)`. On a line that chord is the arc. On a conic
    /// the parameters `J = [t − ρ, t + ρ]`, `ρ` a quarter turn's worth of
    /// `radius` at the speed at `t`, hold every such point where the span
    /// outside `J` and its copies a turn either side is clear of the ball
    /// by the span's own walk
    /// ([`Span::clear_by`]), each piece's place against `J` proved
    /// (`EdgePairPose::WindowPiece`). The arc from `q` is then at most
    /// `J`'s run at the greatest speed on it. Where that is not read, or
    /// `J` is half a turn or more, the arc is at most half the carrier's
    /// turn at its greatest speed, taken the shorter way round.
    ///
    /// Returns the arc and the angle about `t` it covers, `ρ` or the half
    /// turn, for [`Self::curvature_near`].
    fn arc_from(
        self,
        span: &Span<'_, T>,
        t: T,
        radius: T,
        (crossing, ball): (Point3<T>, T),
        band: Band,
    ) -> (T, T) {
        let Self::Conic(k) = self else {
            return (radius, T::zero());
        };
        let whole = (T::pi() * k.speed_hi(), T::pi());
        let half = T::pi() / T::from_f64(2.0);
        let rho = half * radius / k.jet_at(t).1.norm();
        if geom_core::k_stats::param_order(EdgePairPose::WindowHalf, T::pi(), rho)
            != Ok(Sign::Positive)
        {
            return whole;
        }
        let (from, to) = (t - rho, t + rho);
        // The span's parameters outside `J` and its copies a turn either
        // side: the carrier outside `J` is one turn, `(t + ρ, t − ρ + τ)`,
        // and a span of at most a turn about `t` meets it, and the copy a
        // turn back, in one piece each. A piece is read where its ends'
        // order is proved, and one proved empty is none.
        let tau = T::tau();
        let mut outside = Vec::with_capacity(2);
        if span.ended() {
            let (t0, t1) = span.params();
            let (lo, hi) = (t0.min(t1), t0.max(t1));
            for (x, y) in [
                (lo.max(to - tau), hi.min(from)),
                (lo.max(to), hi.min(from + tau)),
            ] {
                match geom_core::k_stats::param_order(EdgePairPose::WindowPiece, y, x) {
                    Ok(Sign::Positive) => outside.push((x, y)),
                    Ok(Sign::Negative | Sign::Zero) => {}
                    Err(_) => return whole,
                }
            }
        } else {
            outside.push((to, from + tau));
        }
        let clear = outside
            .into_iter()
            .all(|piece| Span::new(span.carrier(), piece).clear_by(crossing, ball, band));
        if !clear {
            return whole;
        }
        (rho * speeds_within(k, t, rho).1, rho)
    }

    /// The angle at the least speed that `reach` metres of the carrier
    /// cover, the most a run of that length turns through: on a line,
    /// none.
    fn angle_of(self, reach: T) -> T {
        match self {
            Self::Line(_) => T::zero(),
            Self::Conic(k) => reach / k.speed_lo(),
        }
    }

    /// A bound on the curvature over the angles within `rho` of `t`: zero
    /// on a line; on a conic `ab/|C′|³` at its least speed there
    /// ([`speeds_within`]).
    fn curvature_near(self, t: T, rho: T) -> T {
        let Self::Conic(k) = self else {
            return T::zero();
        };
        let (a, b) = k.semi_axes();
        a * b / speeds_within(k, t, rho).0.powi(3)
    }
}

/// **A conic's least and greatest speed over the parameters within `rho`
/// of `t`**: `|C′|² = b² + (a² − b²)·sin²θ`, `θ` the anomaly from the
/// major vertex, so least where the parameters come nearest that
/// vertex's parameter ([`geom::MajorFrame::phase`]) modulo a half turn
/// and greatest nearest a quarter turn from it, each its extreme overall
/// where the parameters reach it.
pub(super) fn speeds_within<T: Decide>(k: &dyn Conic<T>, t: T, rho: T) -> (T, T) {
    let half = T::pi() / T::from_f64(2.0);
    let major = k.major_frame().phase;
    let minor = (half - major).select_le_zero(major - half, major + half);
    let (slow, fast) = (t - major, t - minor);
    let off = |x: T| {
        (x.reduce_periodic_centred(T::pi()).abs() - rho)
            .max(T::zero())
            .min(half)
    };
    let (long, short) = (k.speed_hi(), k.speed_lo());
    let speed = |s2: T| (short.powi(2) + (long.powi(2) - short.powi(2)) * s2).sqrt();
    (
        speed(off(slow).sin().powi(2)),
        speed(off(fast).cos().powi(2)),
    )
}

/// A crossing or touch of the other's plane, polished to the carriers'
/// closest pair (module docs, "Across planes").
struct Polish<'k, T: geom_core::Real> {
    /// The first span, the polish held to it.
    span_a: &'k Span<'k, T>,
    /// The second.
    span_b: &'k Span<'k, T>,
    /// The first carrier.
    a: Side<'k, T>,
    /// The second.
    b: Side<'k, T>,
    /// Where the polish starts: the crossing on the first, its foot on
    /// the second.
    start: (T, T),
    /// `ℓ`: the metres along the first carrier, from `start`, where it is
    /// within the band's escalation of the second's plane.
    reach: T,
    /// A lower bound on the start point's distance from the second
    /// carrier ([`Curve3::clearance`]).
    clear: T,
    /// What the basin's sine is levered by.
    lever: Lever<T>,
}

impl<T: geom::StoresFoot> Polish<'_, T> {
    /// The closest pair's candidate, or `None` where no point of the
    /// window is within the band of the second carrier (module docs,
    /// "Across planes" and "The gap's lower bound").
    ///
    /// # Errors
    ///
    /// [`Unsettled::Meter`] on `EdgePairPose::Basin` where the basin's
    /// inequality is not proved.
    fn closest(&self, band: Band) -> Result<Option<Candidate<T>>, MeetFault> {
        let (s0, t0) = self.start;
        // Every point within `ℓ` of the start is at least `clear − ℓ`
        // from the second carrier: a lower bound on a distance, so read
        // no less than zero. A clamped zero records Zero though it says
        // only that no floor is known; nothing here reads a Zero, and at
        // `Sym` no proof of it is asked.
        let floor = (self.clear - self.reach).max(T::zero());
        if decide(EdgePairPose::Clear, Margin::of(floor).zero_as_read(), band) == Ok(Sign::Positive)
        {
            return Ok(None);
        }
        let two = T::from_f64(2.0);
        let e = band.escalate_width().at::<T>();
        let region = (self.reach + e) * two;
        // The start on the turn about each span's middle, so a hold
        // clamps a parameter to its own span, not a turn away from it.
        let (s0, t0) = (
            self.span_a.turn_about_middle(s0),
            self.span_b.turn_about_middle(t0),
        );
        // Every pair of the window within the band's escalation has its
        // first point within `ℓ` of the crossing along the first carrier,
        // and its second within the escalation of that: both within
        // `ℓ + e` of the crossing, in metres. Where the ball of that
        // radius about the crossing is clear of either span, by the span's
        // own walk, the window on the spans holds no such pair.
        let crossing = self.a.ders(s0).0;
        let ball = self.reach + e;
        if self.span_a.clear_by(crossing, ball, band) || self.span_b.clear_by(crossing, ball, band)
        {
            return Ok(None);
        }
        let (run_a, run_b) = (self.span_a.search_run(band), self.span_b.search_run(band));
        let [s, t] = super::tangent::placed(super::tangent::closest_pair(
            (self.span_a, self.span_b),
            (s0, t0),
            |_| true,
            (run_a, run_b),
        ));
        let ((p, da), (q, db)) = (self.a.ders(s), self.b.ders(t));
        // Every pair of the window within the escalation has its first
        // point within `region` of the start along the first carrier, and
        // the polished pair is within its travel of it; its second point
        // is within the ball about the crossing, so within the ball and
        // `q`'s own distance from the crossing of `q`, read as an arc
        // from `q` (module docs, (P1)).
        let along_a = region + self.a.run(s0, s);
        let (arc_b, near_b) = self.b.arc_from(
            self.span_b,
            t,
            ball + (q - crossing).norm(),
            (crossing, ball),
            band,
        );
        let span = along_a.max(arc_b);
        let curvature =
            self.a.curvature_near(s0, self.a.angle_of(along_a)) + self.b.curvature_near(t, near_b);
        // A side held at an end of its span reads its window's arcs
        // into the span alone, so the gap is read across the other
        // side's tangent with the held arc a half-line (module docs, "A
        // held end's floor").
        let (held_a, held_b) = (
            self.a.held(self.span_a, s, span),
            self.b.held(self.span_b, t, span),
        );
        let into = super::polish::into_span;
        let mut along = super::polish::Along::two_sided((p, da), (q, db));
        if let Some(side) = held_b {
            along = along.held_across(q - p, da, into(db, side));
        }
        if let Some(side) = held_a {
            along = along.held_across(p - q, db, into(da, side));
        }
        let turns = super::polish::Turns::smooth(curvature);
        let two_sided = super::polish::bound(
            (EdgePairPose::Basin, Some(self.lever)),
            along,
            turns,
            (e, span),
        );
        // The walk's fallback (`polish::two_or_one_sided`), differing from
        // the walk's window in three ways: the carriers' own derivatives,
        // a conic's and a line's, which have no crease, so the
        // half-tangent is the tangent turned into the span; the conic's
        // curvature bound, over both sides of the end; and the two-sided
        // reading carries a held side's floor. Where neither reading
        // bounds a reach, the pose refuses on its basin.
        let one = || {
            let (side_a, side_b) = (held_a?, held_b?);
            super::polish::bound(
                (EdgePairPose::BasinHeld, None),
                super::polish::Along::one_sided((p, into(da, side_a)), (q, into(db, side_b))),
                turns,
                (e, span),
            )
        };
        let Some(bound) = super::polish::two_or_one_sided(two_sided, one) else {
            return Err(MeetFault::Unsettled(Unsettled::Meter {
                row: EdgePairPose::Basin.erased(),
            }));
        };
        let bound = WindowBound {
            spans: WindowSpans::Held,
            ..bound.with_members(along.members((q - p).norm(), turns, span))
        };
        // Named on each span's own turn, which the travel above is not
        // measured on: a pair found past a whole turn's seam is a turn off it.
        Ok(Some(Candidate {
            point: p,
            ta: self.span_a.found_at(s, run_a),
            tb: self.span_b.found_at(t, run_b),
            bound: Some(bound),
            root: Root::Crossing,
            members: bound.of_both(),
        }))
    }
}

/// The metres a line span's two ends ([`line_ends`]) lie from the
/// origin, as evaluated.
fn ends<T: Decide>((p0, p1): Ends<T>) -> T {
    (p0 - Point3::origin()).norm() + (p1 - Point3::origin()).norm()
}

/// The projection of a line span's two ends on `line`: their distances
/// along it from its origin. Its one caller, `line_conic`, hands it the
/// line with its direction already normalised (`unit`), so the dot is
/// the metres and is not divided again as [`geom::Line::height`] would.
fn on_line<T: Decide>(
    geom::Line { origin: o, dir: u }: geom::Line<T>,
    (p0, p1): Ends<T>,
) -> (T, T) {
    ((p0 - o).dot(u.get()), (p1 - o).dot(u.get()))
}

/// Where the router's tilt sends a line's pair (module docs, "The
/// router").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Route {
    /// Crossing: the tilt definite over the farther span's reach.
    Crossing,
    /// Level over where they can meet, the offset there read zero.
    Level,
}

/// What the router's screens read along one line of a pair.
#[derive(Clone, Copy)]
struct LineRead<T> {
    /// The overlap of the two on the line.
    at: OnOneLine<T>,
    /// How far the other stands from the line's point at the overlap's
    /// middle (or that point from a conic's plane).
    offset: T,
    /// The rounding the overlap's ends carry, the carrier origins' metres the
    /// ends were evaluated at.
    noise: T,
}

/// **The router's screens** of two lines, or of a line and a conic's plane
/// (module docs, "The router"): `rate` the sine of the pair's angle, whose
/// magnitude is the most metres the offset moves per metre along a line for
/// every caller, and what reads `along` each line of the pair: two lines',
/// or the one that a conic is read against.
///
/// Its question is `EdgePairPose::StandsApart`, with
/// `EdgePairPose::EndToEnd` beside a no. Not apart, [`route`] answers, or for
/// two lines [`Laid::lie`], which takes whether they lie end to end. The
/// second line is read only where the first's readings hold nothing apart.
fn screened<T: Decide>(rate: T, along: &[&dyn Fn() -> LineRead<T>], band: Band) -> Screen {
    let readings = || {
        let mut read = Ok(false);
        let mut ends = Ok(true);
        for read_line in along {
            let on = read_line();
            let half =
                on.at.extent().max(T::zero()) * T::from_f64(0.5) + screen_pad(on.noise, band);
            let parallel = past_less(EdgePairPose::Parallel, on.offset, rate.abs() * half, band);
            if parallel == Ok(true) {
                return Ok(Screen::Apart);
            }
            let gap = on.at.apart();
            let parted = past_less(EdgePairPose::Gap, gap, on.noise, band);
            if parted == Ok(true) {
                return Ok(Screen::Apart);
            }
            read = read.and(parallel).and(parted);
            let past_zero = stands(EdgePairPose::Gap, Margin::of(gap), BandEdge::Zero, band);
            // One gap that is not zero is a no, whatever the other leaves open.
            ends = match (ends, past_zero) {
                (Ok(false), _) | (_, Ok(true)) => Ok(false),
                (Err(why), _) | (_, Err(why)) => Err(why),
                (Ok(true), Ok(false)) => Ok(true),
            };
        }
        let open = Screen::Open {
            end_to_end: ends == Ok(true),
        };
        let read = read.and(ends);
        read.map_or_else(|why| Err((why, open)), |_| Ok(open))
    };
    put(
        EdgePairPose::StandsApart,
        "a parallel margin or a gap holds the pair apart alone, and none does where all are short of the far edge; one gap off zero is no end to end",
        readings,
        |&(why, _)| why,
    )
    .unwrap_or_else(|(_, open)| open)
}

/// What the router's screens read ([`screened`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Screen {
    /// Definitely apart over every place they can meet.
    Apart,
    /// Not shown apart.
    Open {
        /// The projections meet end to end: every gap read zero.
        end_to_end: bool,
    },
}

impl Answer for Screen {
    fn says(self) -> Says {
        let yes = |yes| if yes { Sign::Positive } else { Sign::Zero };
        let end_to_end = match self {
            Self::Apart => None,
            Self::Open { end_to_end } => Some(end_to_end),
        };
        Says {
            sign: yes(end_to_end.is_none()),
            beside: [
                end_to_end.map(|it| (EdgePairPose::EndToEnd.erased(), yes(it))),
                None,
            ],
        }
    }
}

/// **Whether `reading` less the charge `less` stands past the band's far
/// edge. A no needs no charge**: `less` is never negative, so where the bare
/// reading is short of the edge the charged one is too, at every member. The
/// bare one is asked where the charged one is open.
///
/// An edge that slides along itself reads its touch as wide as it slides,
/// where the touch is zero at every member. Bare, that decides on its
/// expression, and charged on its width.
///
/// Both readings are one question's, whose answer alone the caller records, so
/// a member that needed one and its box that needed both leave one record.
fn past_less<T: Decide>(
    row: EdgePairPose,
    reading: T,
    less: T,
    band: Band,
) -> Result<bool, Indeterminate> {
    let floor = DistanceFloor::of(reading);
    shown_apart(row, floor.less(less), band).or_else(|open| {
        match shown_apart(row, DistanceFloor::of(reading), band) {
            Ok(false) => Ok(false),
            _ => Err(open),
        }
    })
}

/// **Whether `floor` shows two curves apart** ([`decide_apart`]), on `row`.
///
/// # Errors
///
/// The reading, where some member may stand on each side of the band's far
/// edge, a poisoned one among them.
fn shown_apart<T: Decide>(
    row: EdgePairPose,
    floor: DistanceFloor<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    decide_apart(row, floor, band)
        .map(|read| matches!(read, Apart::Shown(_)))
        .map_err(geom_core::Escalation::erased)
}

/// How far past the overlap a parallel argument holds the pair apart: the
/// overlap's rounding `noise` and twice the escalation (module docs, "The
/// router").
fn screen_pad<T: Decide>(noise: T, band: Band) -> T {
    noise + band.escalate_width().at::<T>() * T::from_f64(2.0)
}

/// **The router's tilt**, of a pair its screens ([`screened`]) left:
/// `tilt` and `offset` as they read them, `lever`
/// the farther span's reach from the overlap's middle from below and
/// `over` the nearer's from above ([`span_reaches`]). Its questions are
/// `EdgePairPose::RunsLevel`, a no going to the crossing the farther span's
/// tilt decides, and of a level line over a conic's plane
/// `EdgePairPose::StandsOff`. A level pair whose offset is definite is
/// [`Unsettled::Meter`], the parallel margin having not decided.
///
/// A tilt not Zero over `over` is never Zero over `lever`, for two
/// reasons. The first span is a line for every caller, whose reach is
/// exact, so `lever` is never shorter than `over`:
/// `max(r, b) ≥ r ≥ min(r, a)`. And a conic whose cover cannot be read
/// (non-finite data) makes `over` poison, which reads no Zero; the same
/// data poisons the samples `lever` is read from below by, so the
/// crossing read escalates.
///
/// # Errors
///
/// The band's escalation of the tilt or of the
/// offset, and the Meter refusal above.
fn route<T: Decide>(
    tilt: T,
    (offset, offset_is): (T, Offset),
    (lever, over): (Lever<T>, Lever<T>),
    band: Band,
) -> Result<Route, MeetFault> {
    let level = yes_or_no(
        EdgePairPose::RunsLevel,
        "a tilt off the zero at every member is level at none, however far off it stands",
        || {
            let over = Margin::levered(tilt, over);
            stands(EdgePairPose::Tilt, over, BandEdge::Zero, band).map(|off| !off)
        },
    );
    if level != Reply::Yes {
        return if definite_as(EdgePairPose::Tilt, Margin::levered(tilt, lever), band)? {
            Ok(Route::Crossing)
        } else {
            // Why no input reaches here: the doc's last paragraph.
            unreachable!(
                "a tilt not Zero over the nearer span's reach read Zero over the farther's"
            )
        };
    }
    let off = match offset_is {
        Offset::Distance => definite_as(EdgePairPose::Offset, Margin::of(offset), band)?,
        Offset::Height => {
            let off = yes_or_no(
                EdgePairPose::StandsOff,
                "a height short of the far edge at every member is off the plane at none",
                || {
                    stands(
                        EdgePairPose::Offset,
                        Margin::of(offset),
                        BandEdge::Far,
                        band,
                    )
                },
            );
            off == Reply::Yes
        }
    };
    if off {
        return Err(MeetFault::Unsettled(Unsettled::Meter {
            row: EdgePairPose::Offset.erased(),
        }));
    }
    Ok(Route::Level)
}

/// A yes-or-no question of the router's, put to a pair or to a box of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reply {
    /// Of every member.
    Yes,
    /// Of none.
    No,
    /// Some member may stand on each side: the question's escalation is on
    /// the log, and the pair is read on.
    Open,
}

/// **A question of the router** (module docs, "What the router records")
/// whose `readings` answer yes or no, and `why` they leave no doubt where
/// they do.
fn yes_or_no(
    question: EdgePairPose,
    why: &'static str,
    readings: impl FnOnce() -> Result<bool, Indeterminate>,
) -> Reply {
    let yes = |yes| if yes { Sign::Positive } else { Sign::Zero };
    match put(question, why, || readings().map(yes), |&open| open) {
        Ok(Sign::Positive) => Reply::Yes,
        Ok(Sign::Zero | Sign::Negative) => Reply::No,
        Err(_) => Reply::Open,
    }
}

/// `question` put through the reader door, its record the answer alone, or
/// the one escalation of what its readings left open (`open`).
fn put<A: Answer, E>(
    question: EdgePairPose,
    why: &'static str,
    readings: impl FnOnce() -> Result<A, E>,
    open: impl Fn(&E) -> Indeterminate,
) -> Result<A, E> {
    ask(
        question,
        || step(why, readings, Result::is_ok).map(Answered::<A, ()>::bare),
        |why| AttemptEnd::Undecided(open(why)),
    )
    .map(|read| read.answer)
}

/// **Whether `margin` stands past `edge`** ([`BandEdge::parts`]), on `row`.
///
/// # Errors
///
/// The reading, where a member may stand on each side.
fn stands<T: Decide>(
    row: EdgePairPose,
    margin: Margin<T>,
    edge: BandEdge,
    band: Band,
) -> Result<bool, Indeterminate> {
    edge.parts(decide(row, margin, band).map_err(geom_core::Escalation::erased))
}

/// **The sign that shows a one-sided test** ([`one_sided`]), `None` where it is
/// not shown and the reader takes its other road. A refusal at the end of that
/// road went without the test, so an undecided one is left for it to rest on:
/// a smaller box that settles it may answer. An answer drops it, as it does the
/// rest of its readings ([`step`]).
fn shown_or_wanting<T: Decide>(
    row: EdgePairPose,
    margin: Margin<T>,
    by: SizedPass,
    band: Band,
    why: &'static str,
) -> Option<Sign> {
    let read = one_sided(row, margin, band, why);
    let shown = read.prunes(by);
    if shown.is_none() {
        let _ = read.rests();
    }
    shown
}

/// **What the router's offset measures**, which fixes what a level offset
/// in the band's gap reads (module docs, "The router").
#[derive(Clone, Copy)]
enum Offset {
    /// The second line's distance from the first: in the gap, the band's
    /// escalation.
    Distance,
    /// The line's height above the conic's plane, a lower bound on its
    /// distance from the conic: in the gap the line is level, and the arm
    /// in the plane reads it, its candidates read on both spans.
    Height,
}

/// Whether two lines are one curve within the band over both whole spans
/// (`EdgePairPose::Offset`): each span's ends lie within the zero band
/// of the other's carrier. A line's distance from another bounds its
/// middle by its ends (it is the norm of an affine function), so its ends
/// bound it over the span.
fn one_line<T: Decide>(
    (a, la): (Ends<T>, geom::Line<T>),
    (b, lb): (Ends<T>, geom::Line<T>),
    band: Band,
) -> Result<bool, Indeterminate> {
    // One line is an identity: any end decided off the other's line
    // answers "not one line", whatever an earlier end read
    // ([`read_identity`]).
    let offsets = [(a, lb), (b, la)]
        .into_iter()
        .flat_map(|((p0, p1), other)| {
            [p0, p1].map(|q| (EdgePairPose::Offset, Margin::of(other.distance(q))))
        });
    read_identity(offsets, band)
        .holds()
        .map_err(geom_core::Escalation::erased)
}

/// How two lines stand, as they read along one of them ([`Laid::stand`]).
#[derive(Clone, Copy, Debug)]
enum Stand {
    /// Within the zero of each other over the whole of an overlap that is
    /// definitely past the band, by the worse of the readings at its two ends.
    Run(MarginDiag),
    /// One line over both whole spans.
    One,
    /// Past the band of each other over the whole of the overlap.
    Apart,
    /// Within the zero at one end of the overlap and past the band at the other:
    /// they part inside it.
    Parts,
    /// The tilt crosses them.
    Crosses,
    /// Level where they can meet, and not one line: they part past there.
    Leaves,
    /// End to end, with no crossing of their own to offer.
    Ends,
}

impl Stand {
    /// Which speaks where the two lines say different ones ([`either`]): the
    /// least. A run is ahead of the rest. Of those either answer will do, and
    /// they are ranked only so that the pair's two orders say the same one.
    fn rank(self) -> u8 {
        match self {
            Self::Run(_) => 0,
            Self::One => 1,
            Self::Apart => 2,
            Self::Parts => 3,
            Self::Crosses => 4,
            Self::Leaves => 5,
            Self::Ends => 6,
        }
    }
}

/// **How two lines lie to each other** (`EdgePairPose::LinesLie`), as it is
/// recorded: the one choice that [`line_line`] makes, whichever line's readings
/// made it and by which road.
///
/// `Neither` holds poses that every reader takes for one: apart, a crossing, and
/// ends with no crossing between them. Each says that the two share nothing but
/// where an end of one meets the other or the two lines cross, and a meeting
/// there is read on both spans, under names of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Lies {
    /// Along each other for a length past the band: a run.
    Along(Sense),
    /// One line over both whole spans, and no run shown.
    OneLine(Sense),
    /// Neither.
    Neither,
}

impl Answer for Lies {
    fn says(self) -> Says {
        let (sign, sense) = match self {
            Self::Along(sense) => (Sign::Positive, Some(sense)),
            Self::OneLine(sense) => (Sign::Zero, Some(sense)),
            Self::Neither => (Sign::Negative, None),
        };
        let way = sense.map(|sense| match sense {
            Sense::Same => Sign::Positive,
            Sense::Opposite => Sign::Negative,
        });
        Says {
            sign,
            beside: [way.map(|way| (EdgePairPose::Sense.erased(), way)), None],
        }
    }

    fn carries(self) -> bool {
        true
    }
}

/// How two lines stand, beside how they lie.
struct Standing(Stand);

impl Value for Standing {}

/// **How two lines stand, each of them asked.** `first` and `second` read the
/// pair along the one and along the other. A line that answers speaks for the
/// pair, and the pair is left open only where neither answers. So the order of
/// the two chooses no answer.
///
/// **What the other line left open goes unsaid**, and each answer says why it
/// may. A line that answers over a box answers so at every member. Take a member
/// whose other line says something else:
/// - *a run* is one along either line;
/// - *one line* is of both spans, and is read the same along either;
/// - *apart* is shown of the whole overlap, so any crossing that the other line
///   poses is of no point on both spans;
/// - *a crossing* (`Parts`, `Crosses`, `Leaves`) and `Ends` say two things. That
///   no member runs is asked by itself, along both ([`Laid::run_left_open`]). And
///   that nothing but the ends and the lines' one crossing can be a meeting,
///   which holds of any two that are not one line; `Ends` leaves the crossing
///   out where the tilt does not place it. A member that is one line over both
///   spans is none of these: an end of one stands past the zero of the other's
///   line in each of them.
///
/// Where neither answers, the pair is refused by the first line's reading that a
/// smaller box may answer, and for good only where both lines are.
fn either(
    first: impl FnOnce() -> Result<Stand, MeetFault>,
    second: impl FnOnce() -> Result<Stand, MeetFault>,
) -> Result<Stand, MeetFault> {
    let first = first();
    if matches!(first, Ok(Stand::Run(_))) {
        return first;
    }
    let last = |why: &MeetFault| matches!(why, MeetFault::Escalated(open) if open.terminal_sliver);
    match (first, second()) {
        (Ok(one), Ok(other)) if other.rank() < one.rank() => Ok(other),
        (Ok(stand), _) | (Err(_), Ok(stand)) => Ok(stand),
        (Err(one), Err(other)) if last(&one) && !last(&other) => Err(other),
        (Err(open), Err(_)) => Err(open),
    }
}

/// **Whether two lines stay past the band of each other over their
/// overlap**, from their offsets at its two ends (`EdgePairPose::Parallel`).
/// Its part along any one direction is least at an end, and is no longer than
/// the offset: read
/// along the middle's, it holds apart two lines whose drift is across that
/// direction, where the offset at the middle less the tilt's whole drift
/// does not. It claims nothing else: a yes is two lines apart, and a no is
/// the tilt's to answer, for lines past the band all along it too (one
/// whose drift is along the middle's direction, or so far past the middle's
/// offset that the rounding of its direction is felt). The pad past the
/// overlap is the screen's ([`screen_pad`]).
fn held_off<T: Decide>(rate: T, [lo, hi]: [Vec3<T>; 2], noise: T, band: Band) -> bool {
    let toward = (lo + hi).normalize();
    let least = lo.dot(toward).min(hi.dot(toward));
    let drift = rate.abs() * screen_pad(noise, band);
    let floor = DistanceFloor::of(least).less(drift);
    let why = "a proof: two lines that this holds apart are not one line, and have no crossing on both spans, which is all the tilt offers";
    let row = EdgePairPose::Parallel;
    read_first(why, Ok(true), || shown_apart(row, floor, band))
}

/// **Whether two lines in the plane of normal `up` part for good, by the side of the one
/// that the other's ends are on** (`EdgePairPose::Parallel`): each of them that is no
/// `shared` end, past the band on one side. The whole of the one is then off the other's
/// line, or has the end they share on it and no other point, as two lines that are not one
/// have. That takes each line to end *at* the end they share, so where either is not said
/// to ([`OwnEnd::Within`] of none), nothing is shown: two that stand a zero off it can
/// cross far down the legs.
///
/// The distance off a line is signed here, read across the line's own chord. Over a box of
/// a turned sketch [`Laid::offset`]'s length is wide, since each of its coordinates holds
/// the sketch's place and every size; what the chord is not turned to cancels in this one.
pub(super) fn parted_by_sides<T: Decide>(
    spans: [&Span<'_, T>; 2],
    shared: &[(SpanEnd, SpanEnd)],
    up: Vec3<T>,
    band: Band,
) -> bool {
    parted_by_sides_k4(spans, shared, up, band)
}

/// Reviewer's mutants, by `K4_MUT`; none is the code as it stands.
pub(super) fn k4_mutant() -> u8 {
    static M: std::sync::OnceLock<u8> = std::sync::OnceLock::new();
    *M.get_or_init(|| std::env::var("K4_MUT").ok().and_then(|m| m.parse().ok()).unwrap_or(0))
}

fn parted_by_sides_k4<T: Decide>(
    spans: [&Span<'_, T>; 2],
    shared: &[(SpanEnd, SpanEnd)],
    up: Vec3<T>,
    band: Band,
) -> bool {
    let (Ok(a), Ok(b)) = (line_ends(spans[0]), line_ends(spans[1])) else {
        return false;
    };
    let m = k4_mutant();
    let at_it = |span: &Span<'_, T>, end| match (m, span.own_within(end)) {
        (1, _) | (_, OwnEnd::Within(0)) => true,
        (2, OwnEnd::Within(_)) => true,
        _ => false,
    };
    if !shared
        .iter()
        .all(|&(x, y)| at_it(spans[0], x) && at_it(spans[1], y))
    {
        return false;
    }
    let why = "a side of either line may show the pair apart, and the carriers are read whole where none does";
    let off = |(p, q): Ends<T>, other: Ends<T>, held: [bool; 2]| {
        let across = up.cross(q - p);
        let length = (q - p).norm();
        let sides: Vec<T> = [other.0, other.1]
            .into_iter()
            .zip(held)
            .filter(|&(_, held)| !held)
            .map(|(r, _)| {
                let side = across.dot(r - p);
                if m == 3 { side } else { side / length }
            })
            .collect();
        let shown = |least: Option<T>| {
            least.is_some_and(|least| {
                let least = if m == 4 {
                    least + band.zero_width().at::<T>() * T::from_f64(9.0)
                } else {
                    least
                };
                let floor = DistanceFloor::of(least);
                let row = EdgePairPose::Parallel;
                read_first(why, Ok(true), || shown_apart(row, floor, band))
            })
        };
        if m == 5 {
            return shown(sides.first().copied());
        }
        shown(sides.iter().copied().reduce(T::min))
            || shown(sides.iter().map(|&s| T::zero() - s).reduce(T::min))
    };
    let ends = [SpanEnd::Start, SpanEnd::Stop];
    let held_a = ends.map(|end| shared.iter().any(|&(x, _)| x == end));
    let held_b = ends.map(|end| shared.iter().any(|&(_, y)| y == end));
    match m {
        // Only the first's line is asked.
        6 => off(a, b, held_b),
        // The shared ends of the wrong line.
        7 => off(a, b, held_a) || off(b, a, held_b),
        // No mutant: two that share an end, by the far ends of both.
        9 if !shared.is_empty() => off(a, b, held_b) && off(b, a, held_a),
        _ => off(a, b, held_b) || off(b, a, held_a),
    }
}

/// Two lines as their arm reads them, and where the second's span lies along
/// the first.
struct Laid<T: geom_core::Real> {
    /// The two lines.
    lines: [geom::Line<T>; 2],
    /// Their unit directions.
    units: [UnitVec3<T>; 2],
    /// Each span's end points, start first.
    ends: [Ends<T>; 2],
    /// Each span's first parameter.
    starts: [T; 2],
    /// The second's ends on the first's line.
    at: OnOneLine<T>,
    /// The metres that the four ends were evaluated at.
    made: T,
    /// The rounding that the overlap's ends carry.
    noise: T,
}

impl<T: Decide> Laid<T> {
    fn of(a: &Span<'_, T>, b: &Span<'_, T>) -> Result<Self, MeetFault> {
        let (la, lb) = (line_of(a.carrier())?, line_of(b.carrier())?);
        let units = [la, lb].map(|l| l.dir);
        let ends = [line_ends(a)?, line_ends(b)?];
        // How each end was evaluated: `origin + dir·t` rounds at
        // `|origin| + |dir|·|t|`, which a far origin makes far larger than the
        // end's own distance.
        let produced = |geom::Line { origin: o, dir: d }: geom::Line<T>, s: &Span<'_, T>| {
            let (t0, t1) = s.params();
            (o - Point3::origin()).norm() * T::from_f64(2.0)
                + d.get().norm() * (t0.abs() + t1.abs())
        };
        let made = produced(la, a) + produced(lb, b);
        let starts = [a.params().0, b.params().0];
        Ok(Self::on_the_first([la, lb], units, (ends, starts), made))
    }

    /// The overlap read on the first line, from its span's start and never from
    /// either carrier's origin, and charged for the ends' evaluation, `made`,
    /// and for the projections, at the ends' distances from that start.
    fn on_the_first(
        lines: [geom::Line<T>; 2],
        units: [UnitVec3<T>; 2],
        (ends, starts): ([Ends<T>; 2], [T; 2]),
        made: T,
    ) -> Self {
        let [(a0, a1), (b0, b1)] = ends;
        let terms = made + (a1 - a0).norm() + (b0 - a0).norm() + (b1 - a0).norm();
        Self {
            lines,
            units,
            ends,
            starts,
            at: on_one_line(units[0].get(), ends[0], ends[1]),
            made,
            // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
            noise: geom_core::rounding_charge(terms),
        }
    }

    /// The same two lines, the second first.
    fn turned(&self) -> Self {
        let ([la, lb], [ua, ub]) = (self.lines, self.units);
        let ([a, b], [ta0, tb0]) = (self.ends, self.starts);
        Self::on_the_first([lb, la], [ub, ua], ([b, a], [tb0, ta0]), self.made)
    }

    /// The two lines, by their unit directions.
    fn unit_lines(&self) -> [geom::Line<T>; 2] {
        [0, 1].map(|k| geom::Line {
            origin: self.lines[k].origin,
            dir: self.units[k],
        })
    }

    /// The first line's point closest to the second, with its foot there.
    ///
    /// It is placed from the first span's start. The offset from the one start
    /// to the other is the two stored origins' difference first, then the two
    /// parameter terms, so its rounding is the carriers' separation and the
    /// spans' own, never the coordinates'.
    ///
    /// **Its place along the lines rounds over the sine of their angle**, which
    /// two shallow lines make far larger than the band. The foot carries that
    /// along, so the two places are one place on two lines. The second line's
    /// own point rounds by itself: the place that the pair's two orders name is
    /// on both lines within the zero, and along shallow lines the two can stand
    /// further apart than that.
    fn crossing(&self) -> Candidate<T> {
        let ([la, lb], [u1, u2]) = (self.lines, self.units);
        let [ta0, tb0] = self.starts;
        let n = u1.get().cross(u2.get());
        let w = (lb.origin - la.origin) + (lb.dir.get() * tb0 - la.dir.get() * ta0);
        let along = w.cross(u2.get()).dot(n) / n.norm().powi(2);
        let point = la.origin + (la.dir.get() * ta0 + u1.get() * along);
        Candidate {
            point,
            ta: la.param(point),
            tb: lb.param(point),
            bound: None,
            root: Root::Crossing,
            members: [Members::Enclosed; 2],
        }
    }

    /// The first line's point at the overlap's middle.
    fn middle(&self) -> Point3<T> {
        self.ends[0].0 + self.units[0].get() * self.at.mid()
    }

    /// How far each span runs along the other's direction, the two together: one
    /// sign, and no shorter than either overlap or either span's part along the
    /// other, so it says whether the two run one way wherever one of those is
    /// past the band. The two orders read one number.
    fn runs(&self) -> Margin<T> {
        let along = |at: &OnOneLine<T>| at.b.1 - at.b.0;
        Margin::of(along(&self.at) + along(&self.turned().at))
    }

    /// The overlap's length from below and from above. It is read along either
    /// line, and both are true of every member: over a box each measures from
    /// its own span's start, and a start that moves widens the one alone.
    ///
    /// **Of two lines that tilt, one length is the longer**, and a member can run
    /// by the longer where the shorter is short of the escalation. No box says
    /// "no run" there: that stands only where no end is left undecided and one
    /// meeting holds the overlap's two ends at every member (`Found::finish`),
    /// and either length, a projection of what lies between those ends, is no
    /// more than their distance.
    fn length(&self) -> Length<T> {
        let turned = self.turned();
        let [(x, m), (y, n)] = [(self.at, self.noise), (turned.at, turned.noise)]
            .map(|(at, noise)| (at.extent(), noise));
        Length {
            below: (x - m).max(y - n),
            above: (x + m).min(y + n),
            reach: None,
        }
    }

    /// **How the two stand, read along the first line** (module docs, "Two
    /// lines"): over their overlap, by the offsets at its two ends, and where
    /// those do not say, by the tilt and the offset at its middle ([`route`]).
    /// `end_to_end` is the screens' reading of the gaps, and `reaches` the two
    /// spans' reach from a point.
    ///
    /// # Errors
    ///
    /// What leaves it open along this line.
    fn stand(
        &self,
        end_to_end: bool,
        reaches: &dyn Fn(Point3<T>) -> (Lever<T>, Lever<T>),
        band: Band,
    ) -> Result<Stand, MeetFault> {
        let [unit1, unit2] = self.unit_lines();
        let whole = || one_line((self.ends[0], unit1), (self.ends[1], unit2), band);
        let rate = self.units[0].get().cross(self.units[1].get()).norm();
        let (lever, over) = reaches(self.middle());
        let held = match self.beside(rate, band) {
            Some(Ok(Some(stand))) => return Ok(stand),
            Some(Err(open)) => Some(open),
            Some(Ok(None)) => None,
            None if end_to_end => {
                let tilt = || decide(EdgePairPose::Tilt, Margin::levered(rate, lever), band);
                return Ok(if whole() == Ok(true) {
                    Stand::One
                } else if tilt() == Ok(Sign::Positive) {
                    Stand::Crosses
                } else {
                    Stand::Ends
                });
            }
            None => None,
        };
        let offset = (self.read().offset, Offset::Distance);
        match (route(rate, offset, (lever, over), band), held) {
            (Ok(Route::Crossing), _) => Ok(Stand::Crosses),
            // One line over both whole spans has no offset past the zero anywhere
            // on the overlap, whatever the reading at an end of it left open: that
            // is measured from the other span's start, and is as wide as that moves.
            (Ok(Route::Level), held) => match (whole(), held) {
                (Ok(true), _) => Ok(Stand::One),
                (_, Some(open)) | (Err(open), None) => Err(MeetFault::Escalated(open)),
                (Ok(false), None) => Ok(Stand::Leaves),
            },
            (Err(_), Some(open)) => Err(MeetFault::Escalated(open)),
            (Err(why), None) => Err(why),
        }
    }

    /// What the overlap and the offsets at its two ends say along the first
    /// line: `None` where the overlap is not past the band, and `Some(Ok(None))`
    /// where they leave it to the tilt. The overlap is claimed on its charged
    /// length.
    fn beside(&self, rate: T, band: Band) -> Option<Result<Option<Stand>, Indeterminate>> {
        let over = Margin::of(self.at.extent() - self.noise);
        let why = "where the overlap is not shown past the band the tilt answers, as it may along either line (`either`)";
        shown_or_wanting(EdgePairPose::Overlap, over, SizedPass::Positive, band, why)?;
        let ends = [self.at.lo(), self.at.hi()].map(|t| self.offset(t));
        let [lo, hi] = ends.map(|w| {
            geom_core::k_stats::decide_reported(EdgePairPose::Offset, Margin::norm3(w), band)
                .map_err(geom_core::decision::Escalation::erased)
        });
        let (lo, hi) = match (lo, hi) {
            (Ok(lo), Ok(hi)) => (lo, hi),
            (Err(open), _) | (_, Err(open)) => return Some(Err(open)),
        };
        Some(Ok(match (lo.sign, hi.sign) {
            (Sign::Zero, Sign::Zero) => Some(Stand::Run(lo.margin.worst(hi.margin))),
            (Sign::Zero, _) | (_, Sign::Zero) => Some(Stand::Parts),
            _ if held_off(rate, ends, self.noise, band) => Some(Stand::Apart),
            _ => None,
        }))
    }

    /// **How the two lie to each other**, and how they stand ([`Lies`]): each
    /// line asked ([`either`]), and two that are one line over both whole spans
    /// for a length past the band a run, as two within the zero of each other at
    /// both ends of their overlap are, so a run is one answer by any road.
    ///
    /// That the two cross, or have no crossing to offer, says that no member
    /// runs, and it is asked ahead of a refusal too. One of those can lie wholly
    /// in the band and be final, where a smaller box holds members that all run.
    ///
    /// # Errors
    ///
    /// What leaves it open: a run that some member may share, or what both lines
    /// leave open.
    fn lie(
        &self,
        end_to_end: bool,
        reaches: &dyn Fn(Point3<T>) -> (Lever<T>, Lever<T>),
        band: Band,
    ) -> Result<Answered<Lies, Standing>, MeetFault> {
        let other = self.turned();
        let mut stand = either(
            || self.stand(end_to_end, reaches, band),
            || other.stand(end_to_end, reaches, band),
        );
        if let Ok(Stand::One) = stand {
            let over = decide(EdgePairPose::Overlap, Margin::of(self.length().below), band);
            let off = self.farthest_end(band);
            if let (Ok(Sign::Positive), Ok(off)) = (over, off) {
                stand = Ok(Stand::Run(off.margin));
            }
        }
        if !matches!(stand, Ok(Stand::Run(_) | Stand::One | Stand::Apart))
            && let Some(run) = self.run_left_open(band)
        {
            return Err(MeetFault::Escalated(run));
        }
        let stand = stand?;
        let lies = match stand {
            Stand::Run(_) => Lies::Along(signed(self.runs(), band)?),
            Stand::One => Lies::OneLine(signed(self.runs(), band)?),
            Stand::Apart | Stand::Parts | Stand::Crosses | Stand::Leaves | Stand::Ends => {
                Lies::Neither
            }
        };
        Ok(Answered::with(lies, Standing(stand)))
    }

    /// How far the end that stands farthest off the other's line does.
    fn farthest_end(&self, band: Band) -> Result<geom_core::Decided, Indeterminate> {
        let [unit1, unit2] = self.unit_lines();
        let [(a0, a1), (b0, b1)] = self.ends;
        let off = [(a0, unit2), (a1, unit2), (b0, unit1), (b1, unit1)];
        let far = off.map(|(q, line)| line.distance(q));
        let far = far[0].max(far[1]).max(far[2]).max(far[3]);
        geom_core::k_stats::decide_reported(EdgePairPose::Offset, Margin::of(far), band)
            .map_err(geom_core::decision::Escalation::erased)
    }

    /// **What leaves open whether two lines share a run** ([`Pose::Run`]): the
    /// reading that some member of a box may stand on each side of, where
    /// neither every member shares one nor none does. No other answer is a box's
    /// there.
    ///
    /// Two lines run where three things hold along one of the two: their
    /// overlap is past the band (`EdgePairPose::Overlap`), and they lie within
    /// the zero of each other at both its ends (`EdgePairPose::Offset`), each
    /// read at the one edge of the band that parts the pairs. So nothing is
    /// open where along each line one of the three holds of no member, whatever
    /// the others read, and nothing is open at a point scalar.
    ///
    /// **It reads the three that [`Self::beside`] reads, and for another answer.**
    /// That one says a run where every member has all three, along the line it
    /// asks; this one says none where no member has one of them. Over a box
    /// neither is the other's no, and the pairs that neither speaks of are the
    /// ones left open. A box whose every member runs along one line is no longer
    /// open here, and has been answered so there, by the same margins at the same
    /// edges.
    ///
    /// Nor is it where the tilt keeps every member from a run: the offset is
    /// affine along the overlap, so the farther of its two ends stands off by at
    /// least half of what the lines part over it, and a run's overlap is longer
    /// than the escalation's width. That reads the directions alone, and a box
    /// that moves the ends of a corner leaves them still.
    fn run_left_open(&self, band: Band) -> Option<Indeterminate> {
        let along = || match (self.none_runs(band), self.turned().none_runs(band)) {
            (Ok(false), _) | (_, Ok(false)) => Ok(false),
            (Err(open), _) | (_, Err(open)) => Err(open),
            (Ok(true), Ok(true)) => Ok(true),
        };
        let tilted = || {
            let parts = self.units[0].get().cross(self.units[1].get()).norm();
            let least = parts * band.escalate_width().at::<T>() * T::from_f64(0.5);
            stands(
                EdgePairPose::Offset,
                Margin::of(least),
                BandEdge::Zero,
                band,
            )
        };
        let asked: [&dyn Fn() -> Result<bool, Indeterminate>; 2] = [&along, &tilted];
        // any-climb: pin — an_offset_no_member_meets_leaves_no_run_open
        climb(Answering::Any, asked, |none| {
            Rung::of_reading(none().map(|none| none.then_some(())))
        })
        .into_reading()
        .err()
    }

    /// **Leaves open whether two lines end to end are one**, where some member
    /// may read them so: they have no meeting but at an end either way, and
    /// whether they are said to be of one curve still turns on it
    /// ([`super::Meetings::shared`]). Two that the tilt crosses are one line at
    /// no member, and so are two that either line's reading says are none.
    fn one_line_left_open(&self, band: Band) {
        let may_be_one = |of: &Self| {
            let [unit1, unit2] = of.unit_lines();
            let one = one_line((of.ends[0], unit1), (of.ends[1], unit2), band);
            one.unwrap_or_else(|open| open.may_be_zero())
        };
        let why = "read along one of the two, no member is one line";
        let _may = step(
            why,
            || may_be_one(self) && may_be_one(&self.turned()),
            |may| !may,
        );
    }

    /// Whether no member runs along the first line, by one reading that holds of
    /// none.
    ///
    /// # Errors
    ///
    /// The reading that a member may stand on each side of.
    fn none_runs(&self, band: Band) -> Result<bool, Indeterminate> {
        let off = |t: T| {
            let offset = Margin::norm3(self.offset(t));
            stands(EdgePairPose::Offset, offset, BandEdge::Zero, band)
        };
        let short = self.short(band);
        if short == Ok(true) {
            return short;
        }
        match (short, off(self.at.lo()), off(self.at.hi())) {
            (_, Ok(true), _) | (_, _, Ok(true)) => Ok(true),
            (Err(open), ..) | (_, Err(open), _) | (.., Err(open)) => Err(open),
            _ => Ok(false),
        }
    }

    /// Whether no member's overlap is past the band along the first line.
    ///
    /// It is read with its rounding, and over a box one measured from a start
    /// that moves is as wide as the box. But the overlap ends at an end of each
    /// span or of one, whichever they are at a member, and its length is a
    /// projection of what lies between two of them: so it is no more than the
    /// distance between any end that is an upper one along the line and any that
    /// is a lower one, and one such distance short of the edge at every member
    /// settles it.
    ///
    /// # Errors
    ///
    /// The reading, where some member's may be past the band.
    fn short(&self, band: Band) -> Result<bool, Indeterminate> {
        let row = EdgePairPose::Overlap;
        let past = past_less(row, self.at.extent(), self.noise, band);
        if past == Ok(false) {
            return Ok(true);
        }
        let [(a0, a1), (b0, b1)] = self.ends;
        let why = "a distance across only settles sooner that the overlap is short: with no way shown the overlap itself is read";
        let way = shown_or_wanting(
            EdgePairPose::Sense,
            self.runs(),
            SizedPass::NonZero,
            band,
            why,
        );
        let across = match way {
            Some(Sign::Positive) => vec![(b0, a1), (a0, b1)],
            Some(Sign::Negative) => vec![(b1, a1), (a0, b0)],
            Some(Sign::Zero) | None => vec![],
        };
        let near = |(p, q): (Point3<T>, Point3<T>)| {
            stands(row, Margin::norm3(q - p), BandEdge::Far, band) == Ok(false)
        };
        if [(a0, a1), (b0, b1)].into_iter().chain(across).any(near) {
            return Ok(true);
        }
        past.map(|past| !past)
    }

    /// The router's screens, along each of the two ([`screened`]).
    fn screened(&self, band: Band) -> Screen {
        let other = self.turned();
        let [u1, u2] = self.units.map(UnitVec3::get);
        let rate = u1.cross(u2).norm();
        screened(rate, &[&|| self.read(), &|| other.read()], band)
    }

    /// What the router's screens read along the first line.
    fn read(&self) -> LineRead<T> {
        let [_, second] = self.unit_lines();
        LineRead {
            at: self.at,
            offset: second.distance(self.middle()),
            noise: self.noise,
        }
    }

    /// The second line's offset from the first's point at `t` metres from
    /// its span's start.
    fn offset(&self, t: T) -> Vec3<T> {
        let [u1, u2] = self.units.map(UnitVec3::get);
        let w = (self.ends[0].0 - self.ends[1].0) + u1 * t;
        w - u2 * w.dot(u2)
    }
}

/// The crossing of two lines as a point of the first ([`Laid::crossing`]).
///
/// # Errors
///
/// A span of no line, or an end that its carrier does not evaluate.
pub(super) fn crossing_on_the_first<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
) -> Result<Candidate<T>, MeetFault> {
    Laid::of(a, b).map(|laid| laid.crossing())
}

/// [`Laid::run_left_open`] of two spans.
///
/// # Panics
///
/// Where a span is of no line.
#[cfg(test)]
pub(super) fn run_left_open<T: Decide>(
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> Option<Indeterminate> {
    let laid = Laid::of(a, b).unwrap_or_else(|why| unreachable!("two lines, got {why:?}"));
    laid.run_left_open(band)
}

/// Two lines (module docs). Two that cross are owed no crossing beside a
/// meeting that the ends found ("The spans' ends, and deflation").
fn line_line<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    known: &[Candidate<T>],
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let laid = Laid::of(a, b)?;
    let [la, lb] = laid.lines;
    let mid = laid.middle();
    let crossing = || {
        let owed = known.is_empty();
        Pose::Generic(owed.then(|| laid.crossing()).into_iter().collect())
    };
    let middle = || Candidate {
        point: mid,
        ta: la.param(mid),
        tb: lb.param(mid),
        bound: None,
        root: Root::Own,
        members: [Members::Enclosed; 2],
    };
    let end_to_end = match laid.screened(band) {
        Screen::Apart => return Ok(Pose::Apart),
        Screen::Open { end_to_end } => end_to_end,
    };
    let reaches = |at: Point3<T>| span_reaches(a, b, at);
    // The screens' question may stay open beside an answer, which holds for both
    // sides of it: a run or one line is no pair apart, and of the others a
    // crossing is a candidate, a meeting only where it is read on both spans.
    let why = "what one line left open holds of no answer that the other gives (`either`)";
    let answered = ask(
        EdgePairPose::LinesLie,
        || {
            let lies = step(why, || laid.lie(end_to_end, &reaches, band), Result::is_ok)?;
            if matches!(lies.value, Some(Standing(Stand::Ends))) {
                laid.one_line_left_open(band);
            }
            Ok(lies)
        },
        |why| match *why {
            MeetFault::Escalated(open) => AttemptEnd::Undecided(open),
            _ => AttemptEnd::Unsettled,
        },
    )?;
    let Some(Standing(stand)) = answered.value else {
        unreachable!("every answer carries how the two stand");
    };
    Ok(match (answered.answer, stand) {
        (Lies::Along(sense), Stand::Run(margin)) => Pose::Run {
            sense,
            at: middle(),
            margin,
        },
        (Lies::OneLine(sense), _) => Pose::Coincident {
            sense,
            overlap: Some(Overlap {
                middle: middle(),
                length: laid.length(),
            }),
        },
        (_, Stand::Apart) => Pose::Apart,
        (_, Stand::Parts | Stand::Crosses | Stand::Leaves) => crossing(),
        (_, Stand::Ends) => Pose::Generic(Vec::new()),
        (_, Stand::Run(_) | Stand::One) => unreachable!("a run and one line say so"),
    })
}

/// **Where a line that touches a conic stands `clear` of it at least**: how
/// far along the unit direction `u` from `at`, a point of the line, before
/// the touch and after it.
///
/// They are where the line leaves the conic scaled about its centre by
/// `1 + clear/b`, `b` the smaller semi-axis. That holds every point within
/// `clear` of the conic: the scaling moves its tangent in each direction out
/// by `clear/b` of that tangent's distance from the centre, which is `b` at
/// least. On a circle, and about the side of an ellipse, the line stands
/// `clear` away there to first order, and about a tip further. The conic
/// bounds a convex region, so the line is within `clear` of it over one
/// stretch, which these two hold.
fn line_clear_of<T: Decide>(k: &dyn Conic<T>, (at, u): (Point3<T>, Vec3<T>), clear: T) -> [T; 2] {
    let (a, b) = k.semi_axes();
    let grown = clear / a.abs().min(b.abs());
    let past = grown * (T::from_f64(2.0) + grown);
    let (level, half, bend) = along_line(k, (at, u));
    let reach = (half.powi(2) + bend * (past - level)).sqrt();
    [(-half - reach) / bend, (reach - half) / bend]
}

/// **A conic's level along a line in its plane**, `level + 2·half·x + bend·x²` at `x`
/// metres from the line's point `at` along the unit `u`: the three.
fn along_line<T: Decide>(k: &dyn Conic<T>, (at, u): (Point3<T>, Vec3<T>)) -> (T, T, T) {
    let (level, (gx, gy)) = k.level_at(at);
    let ((wx, wy), (a, b)) = (k.unit_of(u), k.semi_axes());
    let half = (gx * wx * a + gy * wy * b) / T::from_f64(2.0);
    (level, half, wx.powi(2) + wy.powi(2))
}

/// A line `a` and a conic `b` (module docs). Where one plane is `Given`
/// the router's question is only whether they come near along the line:
/// the spans' projections, then the two spans apart, then the arm in the
/// plane.
fn line_conic<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    planes: Coplanarity,
    (known, feet): (&[Candidate<T>], &[Candidate<T>]),
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let line = line_of(a.carrier())?;
    let k = conic_of(b.carrier())?;
    let geom::Line { origin: o, dir: u } = line;
    let unit = line;
    let e = band.escalate_width().at::<T>();
    let n = k.axis();
    // Where they can meet (module docs): the line's span and the conic's
    // extent, both projected on the line.
    let extent = k.height_along(o, u.get()).extremes();
    let ends_a = line_ends(a)?;
    // A conic's extent is no second span: its projection is read from the
    // line's origin, charged as the router's screens are. That anchor
    // charges the carrier origin's metres once, where a read from the
    // span's start would charge both ends' evaluation, twice as many
    // (`work/cpair/the-line-conic-router-reads-its-projections-from-the-lines-carrier-origin`).
    let at = OnOneLine::of(on_line(unit, ends_a), extent);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let noise = geom_core::rounding_charge(ends(ends_a));
    let mid = o + u.get() * at.mid();
    // In one plane the line has no rate and no offset off the conic's, so
    // the screen holds them apart by the gap alone.
    let (den, height) = match planes {
        Coplanarity::Read => (u.get().dot(n), k.height_of(mid)),
        Coplanarity::Given => (T::zero(), T::zero()),
    };
    let on = LineRead {
        at,
        offset: height.abs(),
        noise,
    };
    match screened(den, &[&|| on], band) {
        Screen::Apart => return Ok(Pose::Apart),
        Screen::Open { .. } => {}
    }
    if known.is_empty() && spans_apart((a, n), (b, n), feet, band) {
        return Ok(Pose::Apart);
    }
    if planes == Coplanarity::Given {
        return line_beside_conic((a, b), (line, &k), planes, known, band);
    }
    let (arm, over) = span_reaches(a, b, mid);
    match route(den, (height.abs(), Offset::Height), (arm, over), band)? {
        Route::Crossing => {
            if !known.is_empty() && one_stretch(k, den, band) {
                return Ok(Pose::Generic(Vec::new()));
            }
            // The line's height above the plane runs `|d̂·n̂|` per metre,
            // so a point of it within the band's escalation `e` of the
            // plane is within `(e + |h|)/|d̂·n̂|` of the crossing's seed,
            // `h` the seed's own height above the plane: the seed, `o +
            // d̂·t` with `t = (c − o)·n̂ / d̂·n̂` in `f64`, is read where it
            // landed, a distance, rather than charged for its rounding.
            let point = o + u.get() * ((T::zero() - k.height_of(o)) / den);
            let height = k.height_of(point).abs();
            let polish = Polish {
                span_a: a,
                span_b: b,
                a: Side::Line(line),
                b: Side::Conic(&k),
                start: (line.param(point), foot(b, point, band).0),
                reach: (e + height) / den.abs(),
                clear: clearance(b.carrier(), point),
                lever: arm,
            };
            Ok(Pose::Generic(polish.closest(band)?.into_iter().collect()))
        }
        Route::Level => line_beside_conic((a, b), (line, &k), planes, known, band),
    }
}

/// **A line and a conic in one plane** (module docs): read level by the
/// router, a slant holding what it left, or in one plane as `Given`, where
/// the slant has no height and a root no window (module docs, "A pair given
/// in one plane").
///
/// The conic's signed distance from the line, along the line's normal in
/// the plane, is a first harmonic in the conic's angle.
fn line_beside_conic<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (line, k): (geom::Line<T>, &dyn Conic<T>),
    planes: Coplanarity,
    known: &[Candidate<T>],
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let o = line.origin;
    let u = line.dir;
    let unit = geom::Line { origin: o, dir: u };
    let conic = b.carrier().kind();
    let n = k.axis();
    // The line's cosine with the conic's axis: none in one plane.
    let den = match planes {
        Coplanarity::Read => u.get().dot(n),
        Coplanarity::Given => T::zero(),
    };
    let e = band.escalate_width().at::<T>();
    let m = n.cross(u.get()).normalize();
    let big_r = k.height_along(o, m);
    let swing = big_r.swing();
    if !definite_as(EdgePairPose::Swing, Margin::of(swing), band)? {
        return Err(MeetFault::Unsupported {
            pose: "a conic the band reads as thin as the line it lies beside",
        });
    }
    let range = Range::along(big_r, T::zero(), k.belly_along(o, m));
    // The pair's distance is `√(R² + H²)`, `R` the residual above and `H`
    // the conic's offset along `v = û × m`, the line's other normal: a
    // line the tilt read level lies over the plane by a slant, which `H`
    // holds (module docs, "A slanted pair in one plane").
    let level = Slant {
        r: big_r,
        h: (planes == Coplanarity::Read).then(|| k.height_along(o, u.get().cross(m))),
        at: range.at_hi,
        e,
        zero: band.zero_width().at::<T>(),
    };
    // A slanted pair at a band too tight for the slant argument is not
    // read (module docs, "One meeting to a part"): flat where `H`'s
    // swing is proved below the zero.
    let flat = level.flat();
    if !flat && band.escalate() < SLANT_RATIO * band.zero() {
        return Err(MeetFault::Unsettled(Unsettled::Meter {
            row: EdgePairPose::SlantTight.erased(),
        }));
    }
    // What a root past a span's end leaves on the spans, that end answers for
    // (module docs, "A root past a span's end").
    let past = |s: &Span<'_, T>, t: T| {
        let why = "a proof: a root past an end is not on both spans, so offered it is no meeting and no place taken in";
        read_first(why, Ok(super::Place::Past), || s.place_param(t, band))
    };
    let place = |theta: T, root: Root<T>| -> Result<Option<Candidate<T>>, MeetFault> {
        let point = k.point_at(theta);
        let at = |bound| Candidate {
            point,
            ta: line.param(point),
            tb: theta,
            bound,
            root,
            // Of a window's too: its pair is a root's own point.
            members: [Members::Enclosed; 2],
        };
        let Some(h) = &level.h else {
            return Ok(Some(at(None)));
        };
        if past(a, line.param(point)) || past(b, theta) {
            let farthest = level.way_out(k, den, level.gap(theta));
            if farthest.is_some_and(|farthest| an_end_answers((a, b), farthest, band)) {
                return Ok(None);
            }
        }
        // A window pair's conic point lies on the stretch, within its run at
        // the greatest speed of the candidate's, and its line point within
        // `e` of that: where the ball of that reach about the candidate's
        // point is clear of either span, by the span's own walk, the stretch
        // holds no pair on the spans.
        let (floor, run) = level.read(h, theta)?;
        let reach = k.speed_hi() * run + level.e;
        if a.clear_by(point, reach, band) || b.clear_by(point, reach, band) {
            return Ok(None);
        }
        Ok(Some(at(Some(WindowBound {
            floor,
            reach,
            bend: T::zero(),
            members: T::zero(),
            spans: WindowSpans::MayPass,
        }))))
    };
    let alone = |j| level.found_run(j, (k.speed_hi(), swing), band);
    let touches = |extreme: T, at: T| {
        in_zero((extreme.powi(2) + level.big_h(at).powi(2)).sqrt(), band)
            && level.way_out(&k, den, level.zero).is_some()
    };
    if flat && known.iter().any(alone) {
        return Ok(Pose::Generic(Vec::new()));
    }
    let (harmonic, crossed) = match owed(&range, known, |c| c.tb, touches) {
        Owed::Across if planes == Coplanarity::Read => return Ok(Pose::Generic(Vec::new())),
        Owed::Touch(at) => (range.touch_offered(at, k.speed_hi(), planes), Root::Unread),
        Owed::Both => (all_roots(k, &range, band)?, Root::Crossing),
        Owed::Other(j) if planes == Coplanarity::Read && reflected(k, &range, j, e, band) => {
            (Harmonic::Cross(vec![range.mirror(j.tb)]), Root::Unread)
        }
        // Ringing drops the one within the band of the found meeting's point.
        Owed::Other(_) if planes == Coplanarity::Read => {
            (Harmonic::Cross(range.roots().to_vec()), Root::Unread)
        }
        Owed::Other(_) | Owed::Across
            if known
                .iter()
                .any(|c| roots_at((k, conic), &unit, c.point, band)) =>
        {
            return Ok(Pose::Generic(Vec::new()));
        }
        Owed::Other(_) | Owed::Across => {
            let mut roots = Vec::with_capacity(2);
            for theta in range.roots() {
                roots.extend(place(theta, Root::Unread)?);
            }
            return Ok(Pose::Generic(roots));
        }
    };
    Ok(match harmonic {
        Harmonic::Apart => Pose::Apart,
        // A touch whose extreme is within the zero is one run, read at the
        // extreme; otherwise the zero set may part about the two roots,
        // and both are read (module docs, "A slanted pair in one plane").
        Harmonic::Touch(theta, extreme)
            if zero_proof(level.gap(theta), band) == Ok(Sign::Positive) =>
        {
            // The residual is along the line's own left, and the conic turns
            // left about its axis with the line outside it.
            let (of_first, of_second) = match extreme {
                Extreme::Trough => (Flank::Left, Flank::Right),
                Extreme::Crest => (Flank::Right, Flank::Right),
            };
            // The conic swings past the escalation (`EdgePairPose::Swing`) and
            // the line runs on for ever, so each gets clear.
            let [before, after] = extreme.about(big_r.roots(extreme.clear_level(band)));
            let foot = o + u.get() * unit.param(k.point_at(theta));
            let [enters, leaves] = line_clear_of(k, (foot, u.get()), clear_of_a_touch(band))
                .map(|x| line.param(foot + u.get() * x));
            let parting = Root::Contact(Parting::of_sides(
                n,
                (of_first, of_second),
                ([enters, leaves], [before, after]),
            ));
            match place(theta, parting)? {
                Some(c) => {
                    spread_held(angle_spread(k.speed_hi(), c.tb), band)?;
                    Pose::Tangent(c)
                }
                None => Pose::Apart,
            }
        }
        Harmonic::Touch(..) => {
            let (lo, hi) = level.roots();
            let mut out = Vec::with_capacity(2);
            for theta in [lo, hi] {
                out.extend(place(theta, Root::Unread)?);
            }
            Pose::Generic(out)
        }
        Harmonic::Cross(thetas) => {
            let mut out = Vec::with_capacity(2);
            for theta in thetas {
                out.extend(place(theta, crossed)?);
            }
            Pose::Generic(out)
        }
    })
}

/// **Whether `read` shows a sign that `by` admits, on the record where it does**:
/// a test asked before a longer reading that finds the same without it
/// ([`geom_core::k_stats::OneSided::prunes`]). One that shows nothing leaves
/// nothing beside the longer reading's record, an undecided one too.
///
/// Which test answered is the route, and no part of the answer: a pair's record
/// holds neither (`super::said`).
pub(super) fn shown_first(read: OneSided, by: SizedPass) -> bool {
    let shown = read.prunes(by).is_some();
    if shown {
        let _ = read.rests();
    }
    shown
}

/// Whether `read` gives `answer`, as [`shown_first`] asks a test of one margin:
/// for a reading of more than one, whose record stays where it does.
pub(super) fn read_first<R: PartialEq>(
    why: &'static str,
    answer: R,
    read: impl FnOnce() -> R,
) -> bool {
    step(why, read, |got| *got != answer) == answer
}

/// **Whether a root past an end of either span leaves what the spans hold of
/// its stretch to that end** (`EdgePairPose::PastEnd`, a proof's inequalities;
/// module docs, "A root past a span's end"): every end of either is proved
/// within the escalation of the other curve, or past `farthest`, the most that
/// the way out to the root parts the two ([`Slant::way_out`]).
fn an_end_answers<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    farthest: T,
    band: Band,
) -> bool {
    let e = band.escalate_width().at::<T>();
    let why = "a proof: the root is past an end, so offered it is no meeting and no place taken in";
    let settled = |s: &Span<'_, T>, other: &Span<'_, T>| {
        s.ends().all(|(_, end)| {
            let near = other.carrier().eval(foot(other, end, band).0);
            proved(
                EdgePairPose::PastEnd,
                clearance(other.carrier(), end) - farthest,
                why,
            ) || proved(EdgePairPose::PastEnd, e - (near - end).norm(), why)
        })
    };
    settled(a, b) && settled(b, a)
}

/// Whether `room` is proved positive, as [`shown_first`] asks it: `why` is
/// [`one_sided`]'s.
fn proved<T: Decide>(name: EdgePairPose, room: T, why: &'static str) -> bool {
    let read = prove_one_sided(name, Margin::of(room), why);
    shown_first(read, SizedPass::Positive)
}

/// The reading of a distance `gap` as within the band's zero
/// (`EdgePairPose::TouchZero`, a proof's inequality). Asked by itself it
/// leaves its verdict either way, for a touch that is read one way or the
/// other on it; [`in_zero`] asks it for a touch that a longer reading may miss.
fn zero_proof<T: Decide>(gap: T, band: Band) -> Result<Sign, geom_core::Indeterminate> {
    geom_core::k_stats::prove(
        EdgePairPose::TouchZero,
        Margin::of(band.zero_width().at::<T>() - gap),
    )
    .map_err(geom_core::Escalation::erased)
}

/// Whether a distance `gap` is proved within the band's zero, which says that two
/// curves touch there and nothing is owed beside it. A member proved so offers
/// fewer places than a box that is not, and may list fewer meetings than it
/// (`roots_owed_rows`), so a reading that parts the members stays on the record.
fn in_zero<T: Decide>(gap: T, band: Band) -> bool {
    let room = Margin::of(band.zero_width().at::<T>() - gap);
    let why = "a member that touches may list fewer meetings than its box";
    proved_or_parted(EdgePairPose::TouchZero, room, why)
}

/// [`proved`] of a test whose yes has an answer of its own
/// ([`OneSided::answers`]): one that some members of a box show and others do not
/// stands beside whatever is read after it. `why` says what the two answer.
fn proved_or_parted<T: Decide>(name: EdgePairPose, room: Margin<T>, why: &'static str) -> bool {
    let read = prove_one_sided(name, room, why);
    let shown = read.prunes(SizedPass::Positive).is_some();
    if shown {
        let _ = read.rests();
    } else {
        let _ = read.answers(SizedPass::Positive);
    }
    shown
}

/// **Whether a line whose direction's cosine with `k`'s axis is `den`
/// comes within the band of `k` in one stretch alone**, which every end
/// that meets lies on (`EdgePairPose::FoundOne`, a proof's inequality;
/// module docs, "A found meeting that is all of them"):
/// `den²/(2κ) > e + 2e/|den|`, `κ` the conic's tightest bend.
///
/// It reads the carriers alone. That the ends found list every meeting of
/// the spans rests on [`super::Found::finish`], which refuses the pair on an
/// end left undecided (`one_curve_rows`'
/// `an_end_in_the_gap_is_not_passed_over_for_another` goes red without it).
///
/// It says that there is no second meeting, and not where the crossing stands,
/// which can be past the found one's ring. Offered, the crossing is a place that
/// the meeting's stretch takes in ([`super::Meetings::took_in`]), and here none
/// is. So a box whose members part on this leaves it open.
fn one_stretch<T: Decide>(k: &dyn Conic<T>, den: T, band: Band) -> bool {
    let two = T::from_f64(2.0);
    let e = band.escalate_width().at::<T>();
    let room = den.powi(2) / (two * k.curvature_hi()) - (e + two * e / den.abs());
    let why = "a member shown this takes no place into the found meeting's stretch, where its box can take in the crossing";
    proved_or_parted(EdgePairPose::FoundOne, Margin::of(room), why)
}

/// **A line and a conic in one plane, the line over it by a slant**
/// (module docs, "A slanted pair in one plane"): the residual
/// `R(θ) = (C(θ) − o)·m̂` in the plane, `H(θ) = (C(θ) − o)·v̂` along the
/// line's other normal, so the distance is `√(R² + H²)`; each is read
/// through the conic from the point it stores ([`Conic::height_along`],
/// its extremes and its roots likewise); `e` is the band's escalation.
/// `H` is `None` where the two are given in one plane: zero, and not read.
/// Past the arm's entry that is the one statement that they are.
struct Slant<T: geom_core::Real> {
    r: ConicPoly<T>,
    h: Option<ConicPoly<T>>,
    /// `R`'s greatest's angle, `θ_hi`.
    at: T,
    e: T,
    zero: T,
}

/// The least ratio `k = e/z` of the band's escalation to its zero at
/// which a slanted pair's side arc holds at most one part of its zero set:
/// past the real root of `(k − 1)³ = k`, `2.3247…` (one plus the plastic
/// number), with a margin for the rounding its premises' decisions carry
/// (module docs, "No second part on a side arc").
const SLANT_RATIO: f64 = 2.33;

impl<T: Decide> Slant<T> {
    /// Whether `H`'s lean is proved below the band's zero
    /// (`EdgePairPose::LevelFlat`): `H` within the zero of a constant,
    /// the pair read as in one plane.
    fn flat(&self) -> bool {
        self.h.is_none()
            || geom_core::k_stats::prove(
                EdgePairPose::LevelFlat,
                Margin::of(self.zero - self.lean()),
            ) == Ok(Sign::Positive)
    }

    /// `H`'s lean, its swing.
    fn lean(&self) -> T {
        self.h.as_ref().map_or_else(T::zero, ConicPoly::swing)
    }

    /// The distance at `theta` from the line, `√(R² + H²)`.
    fn gap(&self, theta: T) -> T {
        (self.big_r(theta).powi(2) + self.big_h(theta).powi(2)).sqrt()
    }

    /// **Whether the one meeting `j` the ends found is the whole of what a
    /// flat pair meets in** (`EdgePairPose::FoundRun`; module docs, "A
    /// found meeting that is all of them"): its reflection, the one root it
    /// leaves owed, runs no distance from it. `speed` is the conic's
    /// greatest and `swing` `R`'s. Read in the zero band.
    fn found_run(&self, j: &Candidate<T>, (speed, swing): (T, T), band: Band) -> bool {
        let run = T::pi() * speed * self.r.slope(j.tb).abs() / swing;
        let reach = Margin::of(self.gap(j.tb) + run);
        let why = "a proof: where a member's reflection is the found meeting, the one that its box offers is ringed by that meeting, and so no place taken in, or open";
        let read = one_sided(EdgePairPose::FoundRun, reach, band, why);
        shown_first(read, SizedPass::Zero)
    }

    /// **The most that the two are apart on the way out** from a pair within the
    /// escalation, along the conic `k` to a root `gap` off, the lesser of the two
    /// bounds where both are proved (`EdgePairPose::Bend` and
    /// `EdgePairPose::Turn`, proofs' inequalities; module docs, "A root past a
    /// span's end"): `None` where neither is, the line leaning over a tip tighter
    /// than the band. `den` is the line's cosine with the conic's axis.
    fn way_out(&self, k: &dyn Conic<T>, den: T, gap: T) -> Option<T> {
        let why = "a proof: with no bound a root past an end is offered, where it is no meeting and no place taken in. Of a touch that is no proof: a few drawn boxes, and none that differs";
        let held = |turn: T| proved(EdgePairPose::Turn, self.zero - turn, why);
        let apart = |off: T| (self.e.powi(2) + off.powi(2)).sqrt();
        let (bend, across) = (k.curvature_hi(), self.e + gap + self.zero);
        let turn = den.abs() * bend * across.powi(2);
        let by_bend = (proved(EdgePairPose::Bend, T::one() / bend - across, why) && held(turn))
            .then(|| apart(gap) + turn);
        let whole = self.lean() + self.lean();
        let by_swing = held(whole).then(|| apart(self.zero) + whole);
        match (by_bend, by_swing) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        }
    }

    /// The residual's two roots, rising then falling: where `R` does not
    /// reach zero, the extreme nearer it.
    fn roots(&self) -> (T, T) {
        let [falling, rising] = self.r.roots(T::zero());
        (rising, falling)
    }

    fn big_r(&self, theta: T) -> T {
        self.r.at(theta)
    }

    fn big_h(&self, theta: T) -> T {
        self.h.as_ref().map_or_else(T::zero, |h| h.at(theta))
    }

    /// **A candidate's stretch, its floor and its run**: the arc of
    /// `|R| ≤ e` holding `theta`, the stretch outside which the pair is
    /// past the band's escalation; on it the least `|H|`, a lower bound
    /// on the distance (`|H| ≤ √(R² + H²)`); and the most angle from
    /// `theta` to the arc's ends. An arc of half a turn or more is not
    /// read (`EdgePairPose::LevelArc`). `h` is [`Self::h`]: a pair with none
    /// has no stretch to bound.
    fn read(&self, h: &ConicPoly<T>, theta: T) -> Result<(T, T), MeetFault> {
        let (lo, hi) = self.r.extremes();
        let at = self.at;
        let tau = T::tau();
        // `R = e` falls past the crest at `at + φ₁` and rises to it at
        // `at − φ₁`; `R = −e` at `at ± φ₂`. Each root is read about the
        // point the conic stores, so beside its anchor the arc's ends
        // hold to their own relative precision.
        let [near_f, near_r] = self.r.roots(self.e);
        let [far_f, far_r] = self.r.roots(T::zero() - self.e);
        let phi = (theta - at).reduce_periodic_centred(tau);
        // The arc holding `θ`: one about `at` where `R ≤ e` all round it
        // (`hi ≤ e`), one about `at + π` where `R ≥ −e` all round that
        // (`lo ≥ −e`), and otherwise the one on `θ`'s side of `at`; each
        // from its first end, its width read up `θ` within a turn.
        let pick =
            |x: T, (a, b): (T, T), (c, d): (T, T)| (x.select_le_zero(a, c), x.select_le_zero(b, d));
        let side = pick(phi, (far_r, near_r), (near_f, far_f));
        let below = pick(T::zero() - (lo + self.e), (near_f, near_r), side);
        let (from, end) = pick(hi - self.e, (far_r, far_f), below);
        // Read up `θ` within a turn. The residual is never within `e` all
        // round: its swing was read definite past the escalation.
        let up = end - from;
        let width = up - tau * (up / tau).floor();
        let to = from + width;
        let half = T::pi();
        if geom_core::k_stats::prove(EdgePairPose::LevelArc, Margin::of(half - width))
            != Ok(Sign::Positive)
        {
            return Err(MeetFault::Unsettled(Unsettled::Meter {
                row: EdgePairPose::LevelArc.erased(),
            }));
        }
        // The least `|H|` over the arc: at an end, at the one turn of `H`
        // within it (the arc is short of half a turn), or zero where `H`
        // changes sign.
        let (h_lo, h_hi) = h.extremes();
        let (h_from, h_to) = (h.at(from), h.at(to));
        let (d_from, d_to) = (h.slope(from), h.slope(to));
        let turn = d_from.select_le_zero(h_lo, h_hi);
        let pair = |x: T, y: T| (x * y).select_le_zero(T::zero(), x.abs().min(y.abs()));
        let floor = (d_from * d_to)
            .select_le_zero(pair(h_from, turn).min(pair(turn, h_to)), pair(h_from, h_to));
        // The run read on the arc's own branch; the candidate keeps its
        // angle as found.
        let mid = (from + to) / T::from_f64(2.0);
        let on_arc = mid + (theta - mid).reduce_periodic_centred(tau);
        let run = (on_arc - from).abs().max((to - on_arc).abs());
        Ok((floor, run))
    }
}

/// What two conics in one plane are, `a` the one parametrized: the arm's
/// kinds, fixed by the table.
#[derive(Clone, Copy)]
enum Coplanar {
    /// Two circles.
    Circles,
    /// Two conics, not both circles: an ellipse and a circle are read as
    /// two ellipses, the circle's level that of its equal semi-axes.
    Ellipses,
}

/// **A conic's height over another's plane**, read through both: from
/// `o`, a point of the conic's own span, its height along the other's
/// normal is [`Conic::height_along`], about its own stored point and small
/// beside `o`; the other conic reads `o`'s height over its plane from the
/// point it stores ([`Conic::height_of`]), and the two sum. Its `lo` and
/// `hi` are over the plane.
///
/// **One model per decision**: both extremes are the height's own
/// ([`own_extremes`]), never the belly's nearer one beside the height's
/// far one. At a point scalar the belly reads the stored seam as it lies
/// and the height the stated plane, parting by about `u·a`
/// ([`nearer_by_belly`]'s docs); on a near-coplanar pair, whose swing is
/// about that parting, a pair of extremes from the two models is off by
/// as much as the swing, and its roots with it
/// (`work/curve/a-conics-belly-and-height-read-two-models-at-f64.md`).
struct Over<T: geom_core::Real> {
    h: ConicPoly<T>,
    level: T,
    lo: T,
    hi: T,
}

impl<T: Decide> Over<T> {
    fn of(k: &dyn Conic<T>, plane: &dyn Conic<T>, o: Point3<T>) -> Self {
        let n = plane.axis();
        let h = k.height_along(o, n);
        let level = T::zero() - plane.height_of(o);
        let (lo, hi) = own_extremes(&h, level);
        Self { h, level, lo, hi }
    }

    fn swing(&self) -> T {
        self.h.swing()
    }
}

/// **A carrier as a cover is measured about it**: a line or a circle
/// itself, `None` for an ellipse, which no cover reads a distance about
/// (`work/ovoid/a-cover-reads-no-distance-about-an-ellipse.md`).
fn about<T: Decide>(c: &Curve3<T>) -> Option<Around<T>> {
    c.as_line()
        .map(Around::Line)
        .or_else(|| crate::extent::circle_core(c).map(Around::Circle))
}

/// The metres a span's points are summed from, which the run's admission
/// does not hold: a conic's semi-axis, and a line's by its parameters.
fn summed_from<T: Decide>(s: &Span<'_, T>) -> T {
    let (t0, t1) = s.params();
    let conic = s.carrier().conic().map(|k| k.speed_hi());
    conic.unwrap_or_else(|| t0.abs() + t1.abs())
}

/// **What the bounds of a pair are charged for rounding**: the terms of
/// both spans ([`summed_from`]).
pub(super) fn apart_charge<T: Decide>(a: &Span<'_, T>, b: &Span<'_, T>) -> T {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    geom_core::rounding_charge(summed_from(a) + summed_from(b))
}

/// **Lower bounds on the distance between two spans, read from where each
/// can lie** (module docs, "Two spans apart"), each true alone. Each span
/// comes with the normal of its own plane, a line with the other's; `ends`
/// are the spans' ends with their feet ([`end_candidates`]). None where a
/// span has no cover. It decides nothing.
pub(super) fn apart_bounds<T: geom::StoresFoot>(
    (a, na): (&Span<'_, T>, Vec3<T>),
    (b, nb): (&Span<'_, T>, Vec3<T>),
    ends: &[Candidate<T>],
) -> Vec<T> {
    let cover = |s: &Span<'_, T>| {
        let (t0, t1) = s.params();
        s.carrier().cover_over(ParamWindow::new(t0, t1)).ok()
    };
    let Some((ca, cb)) = cover(a).zip(cover(b)) else {
        return Vec::new();
    };
    let charge = apart_charge(a, b);
    let ranged = [(&ca, b), (&cb, a)]
        .into_iter()
        .filter_map(|(cover, other)| Some(cover.range_about(&about(other.carrier())?).0));
    let across = [(a, na), (b, nb)].into_iter().filter_map(|(s, n)| {
        let mut ends = s.ends().map(|(_, q)| q);
        Some(n.cross(ends.next()? - ends.next()?))
    });
    // A parameter's point, held to the span.
    let held = |s: &Span<'_, T>, t: T| {
        let (t0, t1) = s.params();
        let t = s.turn_about_middle(t);
        s.carrier().eval(t.max(t0.min(t1)).min(t0.max(t1)))
    };
    let beside = ends.iter().map(|c| held(b, c.tb) - held(a, c.ta));
    // Both spans are read from one point beside them.
    let from = a.carrier().eval(a.params().0);
    let parted = across.chain(beside).map(|dir| {
        let dir = dir.normalize();
        let ((a0, a1), (b0, b1)) = (ca.range_along(from, dir), cb.range_along(from, dir));
        (b0 - a1).max(a0 - b1)
    });
    ranged.chain(parted).map(|gap| gap - charge).collect()
}

/// **Whether two spans are proved apart from where each can lie**
/// (`EdgePairPose::SpanClear`; module docs, "Two spans apart"): some
/// [`apart_bounds`] decided past the band, the one `SpanClear` reading on
/// the log. Any other reading says nothing and leaves nothing there, and
/// the carriers' readings answer. So at `Sym` no proof of a zero gap is asked
/// ([`Margin::zero_as_read`]), which would expand both covers to show that
/// the stage has nothing to say.
///
/// It says that two spans have no meeting, and not whether they are of one curve
/// ([`super::Meetings::shared`]), which [`one_curve_left_open`] is asked for.
pub(super) fn spans_apart<T: geom::StoresFoot>(
    a: (&Span<'_, T>, Vec3<T>),
    b: (&Span<'_, T>, Vec3<T>),
    ends: &[Candidate<T>],
    band: Band,
) -> bool {
    apart_bounds(a, b, ends).into_iter().any(|gap| {
        let gap = Margin::of(gap).zero_as_read();
        let why = "a proof that there is no meeting, whatever the carriers read. Whether the two are said to be one curve is asked by itself";
        let read = one_sided(EdgePairPose::SpanClear, gap, band, why);
        shown_first(read, SizedPass::Positive)
    })
}

/// Two conics, `a` the one parametrized in one plane (module docs). Where
/// one plane is `Given`, neither's height over the other's is read.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the one-curve reading of a pair that is parted, or not in one plane, is not what answers (ledger row F84); where it does, it is spliced whole"
)]
fn conic_conic<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    coplanar: Coplanar,
    (planes, way): (Coplanarity, &Way),
    (known, feet): (&[Candidate<T>], &[Candidate<T>]),
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let (ka, kb) = (conic_of(a.carrier())?, conic_of(b.carrier())?);
    let ball = |c: &Curve3<T>| crate::ExtentBall::of_covered(c.cover().as_ref().ok());
    let arm = ball(a.carrier()).lever().max(ball(b.carrier()).lever());
    // The one-curve reading, taken before the stage and held off the log:
    // the stage leaves a pair it decides, and it is the answer of the arms
    // in one plane alone, which put its record back.
    let one_look = || geom_core::k_stats::sealed(|| one_curve(&ka, &kb, band));
    let cleared = |one: &OneLook| {
        known.is_empty()
            && !matches!(one.look(), Ok(true))
            && spans_apart((a, ka.axis()), (b, kb.axis()), feet, band)
    };
    if planes == Coplanarity::Given {
        let one = one_look();
        if cleared(&one) {
            one_curve_left_open(one, || true);
            return Ok(Pose::Apart);
        }
        let flat = (coplanar, planes, T::zero(), arm);
        return conics_in_one_plane((a, b), (&ka, &kb), flat, one, known, band);
    }
    let at_mid = |s: &Span<'_, T>, k: &dyn Conic<T>| {
        let (t0, t1) = s.params();
        k.point_at(geom::mid_param(t0, t1))
    };
    let ha = Over::of(&ka, &kb, at_mid(a, &ka));
    let hb = Over::of(&kb, &ka, at_mid(b, &kb));
    let sides = [&ha, &hb];
    // The one reading of a conic's height against the other's plane:
    // clear of it all round is apart, whatever the swing reads.
    for h in sides {
        if all_on_one_side(EdgePairPose::PlaneApart, (h.lo, h.hi), band) == Ok(true) {
            return Ok(Pose::Apart);
        }
    }
    let one = one_look();
    if cleared(&one) {
        // Two that no member holds in one plane are no one curve, as below.
        let level = || {
            let why = "it says only whether an undecided reading of one curve stands";
            sides.iter().any(|h| {
                let swing = Margin::of(h.swing());
                let read = geom_core::k_stats::one_sided(EdgePairPose::Swing, swing, band, why);
                read.prunes(SizedPass::NonZero).is_none()
            })
        };
        one_curve_left_open(one, level);
        return Ok(Pose::Apart);
    }
    // Both swings are read before either is acted on, so the route does
    // not depend on which conic comes first. A conic whose swing reads
    // zero lies in a plane parallel to the other's, in it to within the
    // slant, its height's larger magnitude (the larger of the two where
    // both are level). A height the screen did not clear is a slant, not
    // a meeting: the arms in one plane read the pair, and each candidate
    // they place is read on both spans, the slant included. Only where
    // neither reads zero does a swing in the gap escalate.
    let swings = sides.map(|h| decide(EdgePairPose::Swing, Margin::of(h.swing()), band));
    let mut slant: Option<T> = None;
    for (read, h) in swings.iter().zip(sides) {
        if *read != Ok(Sign::Zero) {
            continue;
        }
        let level = h.lo.abs().max(h.hi.abs());
        slant = Some(slant.map_or(level, |other| other.max(level)));
    }
    let Some(slant) = slant else {
        // Not in one plane, so not one curve.
        let _not_asked = one.dropped_under("F84");
        for read in swings {
            read.map_err(geom_core::decision::Escalation::erased)?;
        }
        // `A² − c₀²`, the swing's square less the constant's, is
        // `−lo·hi`, read with no cancellation.
        let steep = |h: &Over<T>, k: &dyn Conic<T>| {
            let (p, q) = k.semi_axes();
            (T::zero() - h.lo * h.hi) / p.abs().max(q.abs()).powi(2)
        };
        let by_b = steep(&hb, &kb) - steep(&ha, &ka);
        // Which conic to read across the other's plane steers the search
        // (ledger row F33): each reading decides or escalates on its own
        // rows, the window certifies a tangent pair's touch either way, and
        // both list the meetings in one order ([`across_other`]), being one
        // question ([`super::by_either_way`]). **At a tie
        // the first is read**: the difference is antisymmetric bit for bit,
        // so at `f64` only an exact zero reads by argument order.
        let across_b = match steer(EdgePairPose::Across, Margin::of(by_b), "F33") {
            Pick::Positive => true,
            Pick::Negative | Pick::Tie => false,
        };
        if way.takes(across_b) {
            let flipped: Vec<_> = known.iter().copied().map(flip).collect();
            let read = transverse((b, &kb, &ka, a), &hb, arm, &flipped, band);
            return Ok(across_other(read?));
        }
        return transverse((a, &ka, &kb, b), &ha, arm, known, band);
    };
    conics_in_one_plane(
        (a, b),
        (&ka, &kb),
        (coplanar, planes, slant, arm),
        one,
        known,
        band,
    )
}

/// **[`transverse`]'s reading of the pair the other way round, as this way
/// round states it**: the roles swapped, and the two crossings in the
/// opposite order.
///
/// [`transverse`] lists the crossing where its first conic falls through
/// the other's plane, and then the one where it rises. Of the two ends of
/// the chord that the conic cuts from the planes' common line, one running
/// counterclockwise about its normal `n` falls through the plane of normal
/// `m` at the end toward `n × m`: its tangent there is along
/// `n × (n × m) = (n·m)n − m`, whose rate over that plane is `(n·m)² − 1`.
/// With the roles changed the end is the one toward `m × n`, the other.
fn across_other<T: Decide>(pose: Pose<T>) -> Pose<T> {
    match swapped(pose) {
        Pose::Generic(mut crossings) => {
            crossings.reverse();
            Pose::Generic(crossings)
        }
        other => other,
    }
}

/// **The one-curve reading of two spans read apart**: they have no meeting
/// either way, and whether they are said to be of one curve still turns on it
/// ([`super::Meetings::shared`]). So where some member may read them one, its
/// record stands, and else it is dropped. None may where no member holds the two
/// in one plane, which `level` says: of two in planes square to each other the
/// reading is no number, since neither way up is the nearer.
fn one_curve_left_open(one: OneLook, level: impl FnOnce() -> bool) {
    let may = matches!(one.look(), Err(MeetFault::Escalated(open)) if open.may_be_zero());
    let _read = if may && level() {
        one.splice()
    } else {
        one.dropped_under("F84")
    };
}

/// **Leaves open whether two spans that answer as apart are said to be of one
/// curve**, `said_one` of them where the carriers refused: for an answer that is
/// not the pose's ([`super::InOnePlane::meet`]'s, of two spans in one plane read
/// apart by themselves). A line and a conic are never one.
///
/// - **Not said so**, a member may read them one ([`one_curve_left_open`],
///   [`Laid::one_line_left_open`]).
/// - **Said so**, two conics are at every member. Of two lines a member's gap may
///   be past the escalation where the box's is not, and the screens then say
///   that they stand apart and ask no more ([`screened`]).
///
/// # Errors
///
/// A span of no closed form.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: as `one_curve_left_open`, which takes it (ledger row F84)"
)]
pub(super) fn whether_one_left_open<T: Decide>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    said_one: bool,
    band: Band,
) -> Result<(), MeetFault> {
    match (a.carrier().as_line(), b.carrier().as_line()) {
        (Some(_), Some(_)) if said_one => {
            let _open = Laid::of(a, b)?.screened(band);
        }
        (Some(_), Some(_)) => Laid::of(a, b)?.one_line_left_open(band),
        (None, None) if !said_one => {
            let (ka, kb) = (conic_of(a.carrier())?, conic_of(b.carrier())?);
            let one = geom_core::k_stats::sealed(|| one_curve(&ka, &kb, band));
            one_curve_left_open(one, || true);
        }
        _ => {}
    }
    Ok(())
}

/// The one-curve reading ([`one_curve`]), sealed with its record.
type OneLook = geom_core::k_stats::Sealed<Result<bool, MeetFault>>;

/// **Two conics in one plane** (module docs), to within `slant`: one
/// curve, or their roots by the arm of their kinds. `arm` levers the
/// normals' cosine where they are one curve, which `one` says: its record
/// goes on the log here.
fn conics_in_one_plane<T: geom::StoresFoot>(
    (a, b): (&Span<'_, T>, &Span<'_, T>),
    (ka, kb): (&dyn Conic<T>, &dyn Conic<T>),
    (coplanar, planes, slant, arm): (Coplanar, Coplanarity, T, Lever<T>),
    one: OneLook,
    known: &[Candidate<T>],
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    if one.splice()? {
        return Ok(Pose::Coincident {
            // Which way each runs is its axis alone: a semi-axis is a `Size`,
            // positive at every member, so it turns nothing.
            sense: sense(ka.axis_unit().get().dot(kb.axis_unit().get()), arm, band)?,
            overlap: None,
        });
    }
    // Two circles' or ellipses' roots, crossings or touches in one plane.
    let place = |theta: T, root: Root<T>| {
        let point = ka.point_at(theta);
        let (tb, searched) = foot(b, point, band);
        Candidate {
            point,
            ta: theta,
            tb,
            bound: None,
            root,
            members: [Members::Enclosed, searched],
        }
    };
    match coplanar {
        Coplanar::Circles => coplanar_circles(ka, kb, (planes, slant), &place, known, band),
        Coplanar::Ellipses => coplanar_ellipses(a, (ka, kb), planes, &place, band),
    }
}

/// **Whether two conics read in one plane are one curve** (module docs):
/// a gap proven zero ([`geom_core::k_stats::ProofSought`]) is one curve, and
/// any other is read with its rounding charged ([`one_curve_gap`]).
///
/// The proof is sound whatever the semi-axes are: it says that the gap the
/// stored numbers state is zero at every member, and the charge is for
/// computing that gap, which the proof does not. It is asked of the bare
/// gap, since a charge added to a form that is zero leaves a form that is
/// not: two arcs of one circle over a box on its radius would then stand
/// apart by the box's width.
///
/// # Errors
///
/// The band's escalation.
pub(super) fn one_curve<T: Decide>(
    e: &dyn Conic<T>,
    f: &dyn Conic<T>,
    band: Band,
) -> Result<bool, MeetFault> {
    let why = "a gap that is zero by its proof is no more than its charged reading";
    let proven = || {
        let gap = Margin::of(e.pairing_gap(f));
        geom_core::k_stats::decide_keeping_proof(EdgePairPose::OneCurve, gap, band)
            .is_ok_and(one_by_identity)
    };
    // The proof is the answer where there is one, and on the record.
    if read_first(why, true, proven) {
        return Ok(true);
    }
    let gap = Margin::of(one_curve_gap(e, f));
    Ok(!definite_as(EdgePairPose::OneCurve, gap, band)?)
}

/// Whether the bare `gap` of two conics is proved zero, by a decision that
/// sought the proof: one that did not may leave a narrow box's unsaid.
fn one_by_identity(gap: geom_core::k_stats::ProofSought) -> bool {
    gap.proven()
}

/// **The one-curve reading's margin** (module docs): the conics' bound
/// on how far a point of either lies from the other, a tilt out of the
/// plane included ([`Conic::pairing_gap`]), its rounding charged.
///
/// **The gap carries the rounding its conics' stored semi-axes
/// amplify**, so no computed reading of it is bare: carrier terms, which the run's
/// admission rule (`geom_core::tolerance::admissible`) does not cover,
/// read here on the chain's own derived count. With `m` a conic's larger
/// semi-axis magnitude and `g` the gap, the computed semi-axis vectors
/// are off by `√17·u·m` (`v̂ = n̂ × û` by `4u`), the computed `Q`'s
/// columns are unit to within about `4.5u`, its products and the norms
/// round by `4u·m` and `5u·g`, and an anchor's offset to its constant
/// (`−û·(a·cos θ₀) − v̂·(b·sin θ₀)`) by `1.5u·m` past its coordinates'
/// own rounding, which the admission rule covers: within
/// `15.1u·(m_e + m_f) + 5u·g` of a gap the bound holds for, inside
/// [`geom_core::rounding_charge`]`(m_e + m_f + g)`.
pub(super) fn one_curve_gap<T: Decide>(e: &dyn Conic<T>, f: &dyn Conic<T>) -> T {
    let gap = e.pairing_gap(f);
    // bare-rounding: far-centre — a conic read from its far centre, owed its vertex form.
    gap + geom_core::rounding_charge(e.speed_hi() + f.speed_hi() + gap)
}

/// `ka`'s height above `kb`'s plane, `(c0, cp, sp)` with the swing read
/// definite (module docs): its crossings and touch, each polished to the
/// closest pair. `ka` is the conic the caller's across choice reads: the
/// one that crosses the other's plane the less obliquely where that
/// choice decides, and the first of the pair at a tie.
///
/// Its [`Pose::Tangent`] is a touch of the plane, and a crossing of the
/// curves (module docs, "Where the closest pair is").
fn transverse<T: geom::StoresFoot>(
    (a, ka, kb, b): (&Span<'_, T>, &dyn Conic<T>, &dyn Conic<T>, &Span<'_, T>),
    h: &Over<T>,
    lever: Lever<T>,
    known: &[Candidate<T>],
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let range = Range::over(h);
    let window = window::Window {
        a: ka,
        span_a: a.params(),
        b: kb,
        span_b: b,
        height: h.h,
    };
    let joints: Vec<_> = known
        .iter()
        .map(|c| window::Joint {
            point: c.point,
            ta: c.ta,
        })
        .collect();
    let near = |theta: T| {
        let arc = band_arc(&h.h, h.level, theta, band);
        if window.answers((theta - arc, theta + arc), &joints, band) {
            return Ok(None);
        }
        let q = ka.point_at(theta);
        Polish {
            span_a: a,
            span_b: b,
            a: Side::Conic(ka),
            b: Side::Conic(kb),
            start: (theta, foot(b, q, band).0),
            reach: ka.speed_hi() * arc,
            clear: clearance(b.carrier(), q),
            lever,
        }
        .closest(band)
    };
    let extremes = match height_extremes(&range, band)? {
        Extremes::Read(signs) => signs,
        Extremes::Gap(theta, gap) => {
            return match near(theta) {
                Ok(Some(c)) => Ok(Pose::Tangent(c)),
                Ok(None) => Ok(Pose::Apart),
                // Where the window and the polish leave the touch
                // unsettled, the band's own question is what is open: the
                // height's extreme in the gap, which a finer band decides.
                // The basin is only the polish's premise for reading it.
                Err(MeetFault::Unsettled(Unsettled::Meter { row }))
                    if row == EdgePairPose::Basin.erased() =>
                {
                    Err(MeetFault::Escalated(gap))
                }
                Err(other) => Err(other),
            };
        }
    };
    Ok(match harmonic_roots(ka, &range, extremes, band)? {
        Harmonic::Apart => Pose::Apart,
        Harmonic::Touch(theta, _) => match near(theta)? {
            Some(c) => Pose::Tangent(c),
            None => Pose::Apart,
        },
        Harmonic::Cross(thetas) => {
            let mut out = Vec::with_capacity(2);
            for theta in thetas {
                out.extend(near(theta)?);
            }
            Pose::Generic(out)
        }
    })
}

/// Whether a quantity known to within `spread` about `value` is
/// definitely clear of zero (`true`) or in the zero band all round
/// (`false`), read under `row`.
///
/// # Errors
///
/// An end in the band's gap, or ends that straddle the band.
fn constant_as<N: geom_core::decision::Names, T: Decide>(
    row: N,
    value: T,
    spread: T,
    band: Band,
) -> Result<bool, MeetFault> {
    extremes_as(row, (value - spread, value + spread), band)
}

/// [`constant_as`] for a quantity whose least and greatest are read
/// apart, `(lo, hi)`: [`ends_as`], a straddle escalating.
///
/// # Errors
///
/// An end in the band's gap, or ends that straddle the band.
fn extremes_as<N: geom_core::decision::Names, T: Decide>(
    row: N,
    ends: (T, T),
    band: Band,
) -> Result<bool, MeetFault> {
    match ends_as(row, ends, band).map_err(N::erase)? {
        TwoEnds::Apart => Ok(true),
        TwoEnds::Lies(_) => Ok(false),
        TwoEnds::Straddle(diag) => Err(MeetFault::Escalated(diag)),
    }
}

/// **Whether a quantity whose least and greatest are `(lo, hi)` is all on one
/// side of zero**, under `row`: two decided ends answer it either way, ends on
/// both sides with a definite no.
///
/// # Errors
///
/// An end in the band's gap.
fn all_on_one_side<N: geom_core::decision::Names, T: Decide>(
    row: N,
    (lo, hi): (T, T),
    band: Band,
) -> Result<bool, N::Escalation> {
    let (below, above) = (
        decide(row, Margin::of(lo), band)?,
        decide(row, Margin::of(hi), band)?,
    );
    Ok(below == Sign::Positive || above == Sign::Negative)
}

/// **Two extremes `(lo, hi)` of one quantity, read together**: each
/// decided under `row`; both past zero on one side is apart, both in the
/// zero band lies, and any other pair a straddle with its diagnostics.
/// The one home of that reading for `curve_pair`'s screens and the face
/// door's constant residuals.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TwoEnds {
    /// Definitely one-signed.
    Apart,
    /// In the zero band at both ends, the worse of the two margins.
    Lies(geom_core::MarginDiag),
    /// Any other reading, with its diagnostics.
    Straddle(geom_core::Indeterminate),
}

/// [`TwoEnds`] read off `(lo, hi)` under `row`.
///
/// # Errors
///
/// Either end in the band's gap.
pub(crate) fn ends_as<N: geom_core::decision::Names, T: Decide>(
    row: N,
    (lo, hi): (T, T),
    band: Band,
) -> Result<TwoEnds, N::Escalation> {
    let read = |x: T| geom_core::k_stats::decide_reported(row, Margin::of(x), band);
    let (below, above) = (read(lo)?, read(hi)?);
    Ok(match (below.sign, above.sign) {
        (Sign::Positive, _) | (_, Sign::Negative) => TwoEnds::Apart,
        (Sign::Zero, Sign::Zero) => TwoEnds::Lies(below.margin.worst(above.margin)),
        _ => TwoEnds::Straddle(N::erase(straddle(row, below, above, band))),
    })
}

/// **Whether a conic has no crossing of a line in its plane but at the meeting `found`
/// on both** (module docs, "A root at a found meeting"): every one stands within the
/// escalation of it, at every member of a box. A smooth joint is this. Its two roots
/// are read by an angle whose cosine is one there, which over a box says little of
/// where either stands.
///
/// From the line's point nearest the meeting the crossings are the roots of
/// `level + 2·half·x + bend·x²` ([`along_line`]), and none is farther along it
/// than `(|half| + √(half² + bend·|level|))/bend`. That far either way is as far from the
/// meeting as the other way, and where it is short of the escalation from it, so is all
/// between. One past it is read as it is.
///
/// A circle's level is stated in metres, `|w|² − r²` at the offset `w` from its centre: no
/// term of it is over the radius, so over a box of radii a tangent's is zero as a form.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre, which the circle stores: a circle's datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn roots_at<T: Decide>(
    (k, kind): (&dyn Conic<T>, CurveKind),
    line: &geom::Line<T>,
    found: Point3<T>,
    band: Band,
) -> bool {
    let u = line.dir.get();
    let at = line.origin + u * line.param(found);
    let (level, half, bend) = if kind == CurveKind::Circle {
        let w = at - k.frame().origin();
        (w.dot(w) - k.speed_hi().powi(2), w.dot(u), T::one())
    } else {
        along_line(k, (at, u))
    };
    let reach = (half.abs() + (half.powi(2) + bend * level.abs()).sqrt()) / bend;
    match super::ring([found], at + u * reach, band) {
        super::Ring::In(_) => true,
        super::Ring::Out => false,
        super::Ring::Open(open) => {
            open.passed("the roots as the carriers place them are read");
            false
        }
    }
}

/// Two circles in one plane (module docs): `slant` how far they lie from
/// one plane.
#[expect(
    clippy::disallowed_methods,
    reason = "two circles' centres, which circles store: a circle's datum (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn coplanar_circles<T: Decide>(
    ka: &dyn Conic<T>,
    kb: &dyn Conic<T>,
    (planes, slant): (Coplanarity, T),
    place: &impl Fn(T, Root<T>) -> Candidate<T>,
    known: &[Candidate<T>],
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let (ra, rb) = (ka.speed_hi(), kb.speed_hi());
    // The centres' offset, its part along the first's axis, and the rest of
    // it, in the first's plane.
    let w = ka.frame().origin() - kb.frame().origin();
    let along = w.dot(ka.axis());
    let across = w - ka.axis() * along;
    let d = across.norm();
    if !definite_as(EdgePairPose::Centres, Margin::norm3(across), band)? {
        // `along` is not asked here. With `d` in the zero and `along` past the
        // escalation the first circle stands near square to the second's plane,
        // so one read in that plane is no wider than the band: its points are
        // one point to a reader, and an end that meets is found or left open.
        // The one-curve gap is at most `d + |r₁ − r₂|` plus the slant, so
        // radii whose gap reads zero all round with the centres' are one
        // curve but for the one-curve reading's own rounding charge.
        return if constant_as(EdgePairPose::Radii, ra - rb, d + slant, band)? {
            Ok(Pose::Apart)
        } else {
            Err(MeetFault::Unsettled(Unsettled::Meter {
                row: EdgePairPose::Radii.erased(),
            }))
        };
    }
    // `|C₁(θ) − c₂|² = r₁² + |w|² + 2r₁d·cos(θ − θ_hi)`, `θ_hi` the angle of
    // `across`: a first harmonic of swing `4r₁d`. It is read against the
    // circle `level` outside the second, of radius `rim` (inside it where
    // `level` is negative), and against the second itself at level zero.
    // `excess` is how far it stands past `rim²` at an extreme, with no root
    // taken, and `metres` is that over a divisor which makes it the distance
    // past `rim`; only its scale away from zero is the divisor's.
    let past = |(r, other): (T, T), level: T, at_hi: T| {
        let (near, far) = ((r - d).abs(), r + d);
        let swing = T::from_f64(4.0) * r * d;
        // Within a circle smaller than the level, no place is so far inside: a
        // negative radius would be squared into a circle that is not there. The
        // centres stand more than the escalation apart, which keeps an exact
        // touch off that one, and not a touch that crosses within the zero.
        let rim = (other + level).max(T::zero());
        let excess = |x: T| (x - rim) * (x + rim) + along.powi(2);
        let metres = |x: T| excess(x) / ((x.powi(2) + along.powi(2)).sqrt() + rim);
        Range {
            lo: metres(near),
            hi: metres(far),
            at_hi,
            roots: RootsFrom::Crossings {
                cross_lo: (T::zero() - excess(near)) / swing,
                cross_hi: excess(far) / swing,
            },
        }
    };
    let toward = |k: &dyn Conic<T>, w: Vec3<T>| {
        let (u, v) = k.plane_basis();
        Azimuth::of(w.dot(v), w.dot(u)).principal_as(EdgePairPose::Branch, Band::least())
    };
    let at_hi = toward(ka, across);
    let range = past((ra, rb), T::zero(), at_hi);
    // How far a root stands from the flatter circle's tangent at an extreme, from
    // the chord between them on the first (module docs, "A root at a found
    // meeting").
    let flatter = ra.max(rb);
    // No row was found that goes red where this drops what it leaves open.
    let one_with = |at: T, root: T| {
        let rise = ra.powi(2) * (T::one() - (root - at).cos()) / flatter;
        in_zero(rise, band)
    };
    let [ahead, behind] = range.roots();
    let touches = |extreme: T, at: T| {
        let height = kb.height_of(ka.point_at(at));
        in_zero((extreme.powi(2) + height.powi(2)).sqrt(), band)
            && (planes == Coplanarity::Read || range.rootless(ra + rb) || one_with(at, ahead))
    };
    let (harmonic, crossed) = match owed(&range, known, |c| c.ta, touches) {
        Owed::Touch(at) => (range.touch_offered(at, ra + rb, planes), Root::Unread),
        Owed::Both => (all_roots(ka, &range, band)?, Root::Crossing),
        Owed::Across if planes == Coplanarity::Read => return Ok(Pose::Generic(Vec::new())),
        Owed::Other(j) if planes == Coplanarity::Read => {
            (Harmonic::Cross(vec![range.mirror(j.ta)]), Root::Unread)
        }
        Owed::Other(_) | Owed::Across => {
            let roots = [ahead, behind].map(|root| place(root, Root::Unread));
            return Ok(Pose::Generic(roots.into()));
        }
    };
    Ok(match harmonic {
        Harmonic::Apart => Pose::Apart,
        Harmonic::Touch(theta, extreme) => {
            spread_held(angle_spread(ra, theta), band)?;
            let clear = |rims, at_hi, extreme: Extreme| {
                extreme.about(past(rims, extreme.clear_level(band), at_hi).roots())
            };
            let c = place(theta, Root::Unread);
            let touch = Touching::read((ka, kb), &c, matches!(extreme, Extreme::Trough));
            let parting = touch.and_then(|touch| {
                // Each leaves the band on its side of the other, or lies in it.
                let far = |(r, other): (T, T), outside: bool| {
                    let off = if outside {
                        r + d - other
                    } else {
                        other - (r - d).abs()
                    };
                    geom_core::k_stats::proved(
                        EdgePairPose::Parted,
                        Margin::of(off - band.escalate_width().at::<T>()),
                        "the touch is undecided",
                    )
                };
                let second = Extreme::of_a_conic(touch.second_outside);
                (far((ra, rb), touch.first_outside) && far((rb, ra), touch.second_outside)).then(
                    || {
                        let ends = (
                            clear((ra, rb), at_hi, extreme),
                            clear((rb, ra), toward(kb, -across), second),
                        );
                        touch.parted(kb.axis(), ends)
                    },
                )
            });
            Pose::Tangent(contact(c, parting))
        }
        Harmonic::Cross(thetas) => {
            Pose::Generic(thetas.into_iter().map(|t| place(t, crossed)).collect())
        }
    })
}

/// How two conics stand to each other at a touch.
#[derive(Clone, Copy)]
struct Touching {
    /// Whether the first runs outside the second.
    first_outside: bool,
    /// Whether the second runs outside the first.
    second_outside: bool,
    /// Whether the two turn the same way there.
    alike: bool,
}

impl Touching {
    /// At the candidate `c`, the first outside the second or inside it as
    /// `first_outside` says. `None` where the two's ways round do not read,
    /// over a box.
    fn read<T: Decide>(
        (ka, kb): (&dyn Conic<T>, &dyn Conic<T>),
        c: &Candidate<T>,
        first_outside: bool,
    ) -> Option<Self> {
        let (da, db) = (ka.derivative_at(c.ta), kb.derivative_at(c.tb));
        // A conic turns left about its axis, so its outside is on its right.
        // Two that touch face each other or one way: each outside the other,
        // or one inside.
        let one_way = same_way(da.cross(ka.axis()), db.cross(kb.axis()))?;
        Some(Self {
            first_outside,
            second_outside: !(one_way && first_outside),
            alike: same_way(da, db)?,
        })
    }

    /// The touch's parting in the plane of `normal`, the second's axis, each
    /// conic clear at its own `ends`.
    fn parted<T: Decide>(self, normal: Vec3<T>, ends: ([T; 2], [T; 2])) -> Parting<T> {
        let of_second = if self.first_outside {
            Flank::Right
        } else {
            Flank::Left
        };
        let of_first = if self.alike {
            of_second.other()
        } else {
            of_second
        };
        Parting::of_sides(normal, (of_first, of_second), ends)
    }
}

/// **`c` as a touch that parts as `parting` says**, and where nothing says how,
/// as a candidate that nothing was decided of ([`Root::Unread`]).
fn contact<T: Decide>(c: Candidate<T>, parting: Option<Parting<T>>) -> Candidate<T> {
    Candidate {
        root: parting.map_or(Root::Unread, Root::Contact),
        ..c
    }
}

/// Whether two directions on one line run the same way
/// (`EdgePairPose::TouchAlike`): `None` where a box is too wide to say, which
/// then stands on the record: the kind is left undecided, and each member reads
/// one way or the other.
pub(super) fn same_way<T: Decide>(da: Vec3<T>, db: Vec3<T>) -> Option<bool> {
    // `±1` at a touch, so the sign is a proof's and claims no length.
    let cosine = Margin::sign_of(da.normalize().dot(db.normalize()));
    let why = "the touch's kind is left undecided, and this stands beside it";
    let way = geom_core::k_stats::prove_one_sided(EdgePairPose::TouchAlike, cosine, why);
    way.answers(SizedPass::NonZero)
        .map(|sign| sign == Sign::Positive)
}

/// A coplanar pair's roots and touches from the certified subdivision
/// (module docs, "A touch in the subdivision"), each placed as a
/// candidate: none is [`Pose::Apart`], one touch alone is
/// [`Pose::Tangent`], and a refusal is typed. Where they are the arc's alone
/// ([`Touching::whole`](crate::half_angle::Touching::whole)) the pose says
/// neither of the first two, which are of the whole curves.
fn subdivided<T: Decide>(
    conics: (&dyn Conic<T>, &dyn Conic<T>),
    terms: Terms<'_, T>,
    (residual, planes): (&impl Fn(T) -> T, Coplanarity),
    frame: &SubdivisionFrame<T>,
    place: &impl Fn(T, Root<T>) -> Candidate<T>,
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let found = certified_subdivision_touching(
        terms,
        residual,
        frame,
        &COPLANAR_ROWS,
        &COPLANAR_TOUCH,
        band,
    )?;
    let roots: &[T] = match &found.roots {
        Roots::Miss => &[],
        Roots::Certified(r) => r.roots(),
        Roots::On(never) => match *never {},
    };
    let (ka, kb) = conics;
    let touch = |(i, t): (usize, &crate::half_angle::Touch<T>)| {
        let c = place(t.at, Root::Unread);
        // The residual is positive outside the second.
        let parting = Touching::read(conics, &c, t.above).and_then(|touch| {
            let touches = found.touches.iter().enumerate();
            let touches = touches.filter(|&(j, _)| j != i).map(|(_, t)| t.at);
            let candidates = roots.iter().copied().chain(touches);
            let (on_a, on_b): (Vec<T>, Vec<T>) = candidates
                .map(|theta| place(theta, Root::Unread))
                .map(|c| (c.ta, c.tb))
                .unzip();
            let beside = |along, other, outside| RunsBeside {
                along,
                other,
                outside,
            };
            let first = beside(ka, kb, touch.first_outside);
            let second = beside(kb, ka, touch.second_outside);
            let ends = (
                first.clear_about(c.ta, &on_a, band)?,
                second.clear_about(c.tb, &on_b, band)?,
            );
            Some(touch.parted(kb.axis(), ends))
        });
        contact(c, parting)
    };
    // How far apart two readings of a touch lie, in metres along the first, and
    // so a box's from a member's.
    let two_readings = |touch: &crate::half_angle::Touch<T>| {
        let apart = touch.spread + touch.spread;
        let stretch = (touch.at - apart, touch.at + apart);
        conics.0.speed_over(stretch) * apart
    };
    for touch in &found.touches {
        spread_held(two_readings(touch), band)?;
    }
    let cut = |t: &crate::half_angle::Touch<T>| match planes {
        Coplanarity::Read => None,
        Coplanarity::Given => cut_deep(conics, t, residual, place, band),
    };
    let mut touches: Vec<_> = found
        .touches
        .iter()
        .enumerate()
        .flat_map(|(i, t)| {
            let spread = Reach::of(two_readings(t));
            let placed = cut(t).map_or_else(|| vec![touch((i, t))], |two| two.into());
            placed.into_iter().map(move |c| c.spread_by(spread))
        })
        .collect();
    // Of one stretch of the band the first offered stands for the rest
    // (`Found::offer`). The far flank of an ellipse thinner than the band is
    // read as facing the other way and proves no arc, so what does comes first.
    touches.sort_by_key(|c| !matches!(c.root, Root::Contact(_)));
    Ok(match (roots, &touches[..]) {
        ([], []) if found.whole => Pose::Apart,
        ([], &[one]) if found.whole => Pose::Tangent(one),
        _ => {
            let crossings = roots.iter().map(|&t| place(t, Root::Crossing));
            Pose::Generic(crossings.chain(touches).collect())
        }
    })
}

/// **How far the flatter of the two conics runs off its tangent from `from` to
/// `to`**, for two conics given in one plane (module docs, "A root at a found
/// meeting").
fn rise<T: Decide>(
    (ka, kb): (&dyn Conic<T>, &dyn Conic<T>),
    from: &Candidate<T>,
    to: &Candidate<T>,
) -> T {
    // Along the tangent's normal in the plane that holds both. Each by its own two
    // points: the first's alone are off both tangents by the first's own bend.
    let off = |k: &dyn Conic<T>, at: T, to: T| {
        let up = ka.axis().cross(k.derivative_at(at)).normalize();
        (k.point_at(to) - k.point_at(at)).dot(up).abs()
    };
    off(ka, from.ta, to.ta).min(off(kb, from.tb, to.tb))
}

/// **The two crossings of a touch that is none**: where the first conic passes
/// the second at `t` by `δ`, within the zero, and the crossings either side of
/// it are not at `t` (module docs, "A root at a found meeting"). About its least
/// the residual is `κs²/2 − δ`, so a crossing's square is the share `δ/(l + δ)`
/// of that of the place where the residual reads `l`, `t`'s clear ends. The
/// two stay within the zero of each other between the crossings, so a place
/// that is off by the next order is one of the stretch, as they are. A member's
/// is charged the touch's reach, and that order by nothing.
fn cut_deep<T: Decide>(
    conics: (&dyn Conic<T>, &dyn Conic<T>),
    t: &crate::half_angle::Touch<T>,
    residual: &impl Fn(T) -> T,
    place: &impl Fn(T, Root<T>) -> Candidate<T>,
    band: Band,
) -> Option<[Candidate<T>; 2]> {
    let passed = residual(t.at);
    let deep = if t.above { T::zero() - passed } else { passed }.max(T::zero());
    let nearest = place(t.at, Root::Unread);
    let cut = [t.clear.0, t.clear.1].map(|clear| {
        let share = deep / (residual(clear).abs() + deep);
        let apart = rise(conics, &nearest, &place(clear, Root::Unread)) * share;
        // No row was found that goes red where this drops what it leaves open.
        let at = t.at + (clear - t.at) * share.sqrt();
        (in_zero(apart, band), at)
    });
    (!cut.iter().all(|&(at_the_touch, _)| at_the_touch))
        .then(|| cut.map(|(_, at)| place(at, Root::Unread)))
}

/// **Two ellipses in one plane** (module docs): the first's level on
/// the second, `F(θ) = X²/A² + Y²/B² − 1` at the first's point `(X, Y)`
/// in the second's frame, is of degree two in the first's angle, and goes
/// to the certified subdivision, read locally ([`Level`]), in the metres of
/// [`geom::ellipse_level_clearance`], the lower bound on a point's
/// distance from the second that [`Curve3::clearance`] reads, signed as
/// `F`.
///
/// **The ceiling on `|F|` per metre of that bound.** `X²/A⁴ + Y²/B⁴` is
/// at most `(F + 1)/s²`, `s` the second's smaller semi-axis, so `g = |∇F|`
/// is at most `2√(1 + |F|)/s`, and the bound
/// `2|F|/(g + √(g² + 4|F|/s²))` is at least
/// `|F|·s/(√(1 + |F|) + √(1 + 2|F|))`. Where `|F| ≤ 1` that is at least
/// `|F|·s/(√2 + √3) > |F|·s/4`; past it, increasing in `|F|`, at least
/// `s/(√2 + √3) > s/4`. So the bound is at least `min(s/4, |F|/(4/s))`
/// everywhere: the ceiling `4/s`, reaching to `s/4`.
fn coplanar_ellipses<T: Decide>(
    e: &Span<'_, T>,
    (ka, kb): (&dyn Conic<T>, &dyn Conic<T>),
    planes: Coplanarity,
    place: &impl Fn(T, Root<T>) -> Candidate<T>,
    band: Band,
) -> Result<Pose<T>, MeetFault> {
    let (big_a, big_b) = kb.semi_axes();
    let level = level_on(ka, kb);
    let small = big_a.abs().min(big_b.abs());
    let large = big_a.abs().max(big_b.abs());
    let (t0, t1) = e.params();
    let (ceiling, reach) = level_ceiling(small);
    let frame = SubdivisionFrame {
        t0,
        t1,
        speed_hi: ka.speed_hi(),
        // A point's distance from the second is at most `L·|F|`,
        // `L` its larger semi-axis (`pose::window`'s module docs, (ii)),
        // and the bound below it reads no more: the floor `1/L`.
        f_per_metre: T::one() / large,
        f_per_metre_hi: ceiling,
        residual_reach: Some(reach),
    };
    // Read exact, as the window reads it: its rounding read as a length
    // fits the headroom within the rounding reach ([`Level`]).
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let jet = |theta: T| level.jet_at(theta).map(geom_core::Rounded::exact);
    let local = Local {
        at: crate::half_angle::LocalJet::Charged(&jet),
        fourth: crate::half_angle::Fourth::Everywhere {
            bound: level.fourth(),
            per_metre: None,
        },
        degree: 2,
    };
    let residual = |theta: T| geom::level_clearance(kb.level_at(ka.point_at(theta)), small);
    subdivided(
        (ka, kb),
        Terms::Local(local),
        (&residual, planes),
        &frame,
        place,
        band,
    )
}

/// **`b`'s level along `a`**: `F(θ) = X²/A² + Y²/B² − 1` at the image of
/// `a(θ)` in `b`'s plane, `(X, Y)` in `b`'s frame and `(A, B)` its
/// semi-axes. The height of `a(θ)` above `b`'s plane plays no part.
///
/// **It is read locally**: at `θ`, from `a`'s point and derivatives there
/// in `b`'s frame ([`Level::jet_at`]), never from its global harmonics.
/// Posed about `b`'s centre those carry rounding of order `((|w| + R)/s)²`,
/// `w` the centres' offset, `R` `a`'s size and `s` `b`'s smaller
/// semi-axis, which at a far or thin pair reaches the band's zero.
///
/// **Its rounding read as a length fits the headroom**, so the jet is
/// read exact (DESIGN `[simple.conditioned]`). Measured against the stored
/// numbers (`level_rows`), `|F̂ − F|/|∇F|` is at most `3.2u·L`, `L` `b`'s
/// larger semi-axis, held at its centre (the `−1` of its centre form);
/// held on its arc, `5.8u·L` read away from its anchor and `0.2u·L` beside
/// it. For `L` within the run's rounding reach `R`
/// ([`geom_core::tolerance::Tolerance::rounding_reach`]) that is at most
/// `0.36(K − 1)ε`, at any K. A reader turns `F` into a length through its
/// gradient or through `D ≤ L·|F|`, which is loose by the factor that
/// scales its rounding
/// (`work/curve/the-windows-level-jet-is-read-exact-where-its-rounding-grows-with-the-aspect.md`).
/// A reading over a piece takes the jet at its middle and
/// [`Level::fourth`] for Taylor's remainder, a bound that needs no
/// precision.
pub(super) struct Level<'k, T: geom_core::Real> {
    a: &'k dyn Conic<T>,
    b: &'k dyn Conic<T>,
    axes: (Vec3<T>, Vec3<T>),
    squares: (T, T),
    fourth: T,
}

impl<T: Decide> Level<'_, T> {
    /// `F` and its first three derivatives at `θ`: `F` and its gradient
    /// at `a(θ)` read by `b` from the point it stores ([`Conic::level_at`]),
    /// and `F` quadratic, so along `a` `F′ = ∇F·P′`,
    /// `F″ = ∇F·P″ + 2·P′ᵀMP′` and `F‴ = ∇F·P‴ + 6·P′ᵀMP″`,
    /// `M = diag(1/A², 1/B²)`; on a conic `P‴ = −P′`.
    pub(super) fn jet_at(&self, theta: T) -> [T; 4] {
        let (p, dp) = self.a.jet_at(theta);
        let ddp = self.a.second_derivative_at(theta);
        let (f, (gx, gy)) = self.b.level_at(p);
        let (ub, vb) = self.axes;
        let (x1, x2) = (dp.dot(ub), ddp.dot(ub));
        let (y1, y2) = (dp.dot(vb), ddp.dot(vb));
        let (sx, sy) = self.squares;
        let (two, six) = (T::from_f64(2.0), T::from_f64(6.0));
        [
            f,
            gx * x1 + gy * y1,
            gx * x2 + gy * y2 + two * (x1.powi(2) / sx + y1.powi(2) / sy),
            T::zero() - (gx * x1 + gy * y1) + six * (x1 * x2 / sx + y1 * y2 / sy),
        ]
    }

    /// `|∇F|` at the image of `a(θ)`: `2·√(X²/A⁴ + Y²/B⁴)`.
    pub(super) fn gradient_at(&self, theta: T) -> T {
        let (_, (gx, gy)) = self.b.level_at(self.a.point_at(theta));
        (gx.powi(2) + gy.powi(2)).sqrt()
    }

    /// A bound on `|F⁗|` over every angle. Each of `X` and `Y` is
    /// `x₀ + ρ·cos(θ − φ)`, so `X²`'s first and second harmonics have
    /// amplitudes `2|x₀|ρ` and `ρ²/2`, and `|(X²)⁗| ≤ 2|x₀|ρ + 8ρ²`.
    /// `x₀` lies between `X` at any two antipodal points of `a`, so `|x₀|`
    /// is at most the larger `|X|` of a pair, and at most the lesser of
    /// that over two pairs: parameters `0` and `π`, and `π/2` and `3π/2`,
    /// each rounded, which leaves a pair antipodal to within a few units
    /// of `θ`'s rounding and moves `X` by `ρ`, at most `a`'s greatest
    /// speed, times that. Each `X` is
    /// read by `b` from the point it stores ([`Conic::level_at`]'s
    /// gradient, `2X/A²`) at `a`'s point, and raised past that point's
    /// running bound ([`Conic::running_point`]) and the reading's own
    /// rounding, a short chain on the point's offset from `b`'s stored
    /// point, at most `|X| + |Y| + A + B + |H|`: one charge
    /// ([`geom_core::rounding_charge`]) of twice that offset and the
    /// speed. No centre is read.
    /// A sum of non-negative terms, raised past its roundings ([`up`]):
    /// `|x₀|`'s twelve (the product by `A²`, the charge's nine, its sum
    /// with `|X|`, and `A²` again),
    /// `ρ`'s fifteen (two dot products, two squares, a sum, a root, the sum
    /// with its charge: the dot products cancel where `a`'s axis lies along
    /// one of `b`'s, so their rounding is charged absolutely, at `a`'s
    /// semi-axes' scale, [`geom_core::rounding_charge`]), each
    /// side's seven (the square `A²` one, the two products by `|x₀|` and
    /// `ρ`, `ρ²`, its factor eight, the sum and the quotient) and the
    /// sides' sum one: 35.
    pub(super) fn fourth(&self) -> T {
        self.fourth
    }
}

/// `x`, non-negative and computed in `N` roundings to nearest, raised to
/// an upper bound on the real value it stands for. Each rounding is
/// within `u = ε/2` relative, so `x̂ ≥ x·(1 − u)ᴺ`, and the factor
/// `c = 1 + (N + 1)·2u`, a constant exact in `f64` for any `N` short of
/// `2⁵¹`, lifts it past `x` in one more rounding:
/// `x̂·c·(1 − u) ≥ x·(1 − (N + 1)·u)·(1 + 2(N + 1)·u) ≥ x` while
/// `(N + 1)·u ≤ ½`. At an enclosure `c` is a point and the product is
/// outward already, so this only widens it.
pub(super) fn up<const N: u32, T: Decide>(x: T) -> T {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    x * T::from_f64(1.0 + f64::EPSILON * (N + 1) as f64)
}

/// [`Level`] of `kb` along `ka`: two conics' readings from the points
/// they store, no centre among them.
pub(super) fn level_on<'k, T: Decide>(ka: &'k dyn Conic<T>, kb: &'k dyn Conic<T>) -> Level<'k, T> {
    let (big_a, big_b) = kb.semi_axes();
    let (ub, vb) = kb.plane_basis();
    // `ρ` below is a whole turn's swing, the same along any conjugate pair.
    let (ua, va) = ka.semi_diameters();
    let squares = (big_a.powi(2), big_b.powi(2));
    let (two, eight) = (T::from_f64(2.0), T::from_f64(8.0));
    // `|X|` and `|Y|` at `a`'s point at `θ`, and the charge on both
    // (`Level::fourth`).
    let read = |theta: T| {
        let [px, py, pz] = ka.running_point(theta);
        let p = Point3::new(px.value, py.value, pz.value);
        let (_, (gx, gy)) = kb.level_at(p);
        let (x, y) = (gx.abs() * squares.0 / two, gy.abs() * squares.1 / two);
        // The offset from `b`'s stored point, twice, and `a`'s greatest
        // speed for the rounded quarter turns (`Level::fourth`).
        let offset = x + y + big_a + big_b + kb.height_of(p).abs();
        let terms = two * offset + ka.speed_hi();
        // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
        let charge = px.error + py.error + pz.error + geom_core::rounding_charge(terms);
        (x, y, charge)
    };
    let (half, quarter) = (T::pi(), T::pi() / two);
    let [r0, r1, r2, r3] = [T::zero(), quarter, half, half + quarter].map(read);
    let charge = r0.2.max(r1.2).max(r2.2).max(r3.2);
    let x0 = (
        r0.0.max(r2.0).min(r1.0.max(r3.0)) + charge,
        r0.1.max(r2.1).min(r1.1.max(r3.1)) + charge,
    );
    // `ρ`'s dot products cancel where `a`'s axis lies along `b`'s: their
    // rounding is absolute, at `a`'s semi-axes' scale.
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let rho_charge = geom_core::rounding_charge(ka.speed_hi());
    let side = |axis: Vec3<T>, x0: T, square: T| {
        let rho = (ua.dot(axis).powi(2) + va.dot(axis).powi(2)).sqrt() + rho_charge;
        (two * x0 * rho + eight * rho.powi(2)) / square
    };
    Level {
        a: ka,
        b: kb,
        axes: (ub, vb),
        squares,
        fourth: up::<35, _>(side(ub, x0.0, squares.0) + side(vb, x0.1, squares.1)),
    }
}

/// **The ceiling on an ellipse's level per metre of
/// [`geom::ellipse_level_clearance`], and how far it reaches**
/// (`coplanar_ellipses`'s docs): `(4/s, s/4)`, `s` the smaller semi-axis.
pub(super) fn level_ceiling<T: Decide>(small: T) -> (T, T) {
    let four = T::from_f64(4.0);
    (four / small, small / four)
}

/// **A height's extremes `(lo, hi)` with the one nearer zero read
/// through `belly`** ([`Conic::belly_along`]: its reach past the plane,
/// `A − |D|`, read from the stored placement with no cancellation):
/// `hi = belly` where the crest is the nearer (the conic below the plane),
/// `lo = −belly` where the trough is. The farther extreme is the sum,
/// which cancels nothing, and the selection chooses only which reading of
/// it stands: both ends are one real whichever extreme is chosen nearer.
///
/// **At an enclosure the belly is one real read two ways**, and the
/// result is their meet ([`geom_core::Real::meet_readings`], which says
/// for what values), kept for a conic held by a point of its arc, whose
/// belly alone there is orders wider. A frame at
/// an enclosure scalar holds a rotation: one lifted from `f64`
/// (`RigidMotion`'s walk) encloses the polar factor of
/// its stored axes, and so does `RigidMotion::squared` (through
/// `squared_as_stated`); `squared_about` squares at the scalar; the exact
/// axis mints state orthonormal points. Both `belly_along` and the
/// height's own reach `min(hi, −lo)` ([`ConicPoly::extremes`]) are evaluated
/// over that one box of frames, where they are one formula in ℝ, `A − |D|`
/// of the conic the rotation states, so the two ranges share that value
/// whatever their widths, and the meet holds it. That rests on every mint
/// handing an enclosure scalar a box that holds a rotation, which no type
/// states (`work/onehome/an-enclosure-frame-holds-a-rotation-by-its-mints-and-no-type-states-it.md`).
/// The plane the belly reads is the one the height is measured from: the
/// same real only for a unit normal, which every caller passes (a conic's
/// stored axis; `Over::of` stands the plane at `o + n·level`).
///
/// **At a point scalar the meet is the belly alone**, and there the two
/// readings are two models: the height crosses the normal into the stated
/// plane ([`Conic::along`]) and the belly reads the stored seam as it lies,
/// whose departure from square puts the stored conic's far side about
/// `u·a` off its stated plane. So this pair is read only where the swing
/// stands far past that parting (`line_conic`'s range, the plane door's
/// crossing), and a gate that compares the two extremes, or a conic
/// against another's plane in `conic_conic`, reads the height's own
/// ([`own_extremes`]).
pub(crate) fn nearer_by_belly<T: Decide>((lo, hi): (T, T), belly: T) -> (T, T) {
    let crest_nearer = hi.abs() - lo.abs();
    let reach = T::meet_readings(belly, || hi.min(T::zero() - lo));
    (
        crest_nearer.select_le_zero(lo, T::zero() - reach),
        crest_nearer.select_le_zero(reach, hi),
    )
}

/// **A height's own extremes less `level`**, one model for both: the
/// plane door's parallel gate (`R` in the zero band, where both are `D` to
/// within the band and nothing cancels, so the belly buys no digits) and
/// every reading of [`Over`] in `conic_conic`. At a point scalar the belly
/// reads another model ([`nearer_by_belly`]'s docs): a plane `30ε` off a
/// section's own reads missed through the height and crossed far round
/// through the belly.
pub(crate) fn own_extremes<T: Decide>(h: &ConicPoly<T>, level: T) -> (T, T) {
    let (lo, hi) = h.extremes();
    (lo - level, hi - level)
}

/// A first harmonic's range along a conic, in metres, and where its roots
/// are read from (module docs): `lo` and `hi` are its extremes, `at_hi`
/// the angle of `hi` (`lo` is half a turn on).
struct Range<T: geom_core::Real> {
    lo: T,
    hi: T,
    at_hi: T,
    roots: RootsFrom<T>,
}

/// Where a [`Range`]'s roots are read.
enum RootsFrom<T: geom_core::Real> {
    /// A conic's height ([`ConicPoly::roots`]), its zero at `level`.
    Along { h: ConicPoly<T>, level: T },
    /// A harmonic solved in itself: how far each extreme has crossed
    /// zero over the swing, in the units the roots solve in (positive
    /// where it has crossed).
    Crossings { cross_lo: T, cross_hi: T },
}

impl<T: Decide> Range<T> {
    /// **A conic's height, less `level`** ([`ConicPoly::extremes`]), its
    /// extreme nearer zero read as `belly` ([`Conic::belly_along`] across
    /// the plane at `level`), its crest at [`ConicPoly::crest`].
    fn along(h: ConicPoly<T>, level: T, belly: T) -> Self {
        let (lo, hi) = nearer_by_belly(own_extremes(&h, level), belly);
        Self {
            lo,
            hi,
            at_hi: h.crest(),
            roots: RootsFrom::Along { h, level },
        }
    }

    /// **A conic's height over the other's plane** ([`Over`]), its
    /// extremes as `Over` read them, the height's own.
    fn over(h: &Over<T>) -> Self {
        Self {
            lo: h.lo,
            hi: h.hi,
            at_hi: h.h.crest(),
            roots: RootsFrom::Along {
                h: h.h,
                level: h.level,
            },
        }
    }

    /// **Its extremes `lo` and `hi`, each read** (`EdgePairPose::Extreme`). What an extreme in the band's gap
    /// decides is the caller's: a distance's escalates ([`all_roots`]), a
    /// height's places a touch ([`height_extremes`]).
    fn extremes(
        &self,
        band: Band,
    ) -> (
        Result<Sign, geom_core::Indeterminate>,
        Result<Sign, geom_core::Indeterminate>,
    ) {
        let read = |x: T| decide(EdgePairPose::Extreme, Margin::of(x), band);
        (
            read(self.lo).map_err(geom_core::decision::Escalation::erased),
            read(self.hi).map_err(geom_core::decision::Escalation::erased),
        )
    }

    /// **Whether it has no root that its rounding does not make**, by how far
    /// the extreme that comes nearest passes zero, against the charge for terms
    /// of `size` ([`geom_core::rounding_charge`]). Two curves drawn to touch are
    /// stored passing each other by their rounding, or stopping short by it, and
    /// where the relative bend is small their roots are then far from the touch.
    /// Over a box the roots of a pair that stops short are as wide as the square
    /// root of its rounding, and say nothing. An extreme that is not told from
    /// the charge is past it.
    fn rootless(&self, size: T) -> bool {
        // bare-rounding: pose — whether two curves touch is read at rounding's zero, owed a decision at the band.
        let charge = geom_core::rounding_charge(size);
        let below = |x: T| {
            let past = Margin::of(x - charge);
            let why = "drawn in `roots_owed_rows`: the touch that is offered then says what it is by readings of its own, open where the members part";
            let read = prove_one_sided(EdgePairPose::RootSide, past, why);
            shown_first(read, SizedPass::Negative)
        };
        below(self.hi) || below(T::zero() - self.lo)
    }

    /// **The touch at `at` as it is offered beside a found meeting** (module docs,
    /// "A root at a found meeting"): the extreme, and nothing in space or where the
    /// two have no root but their rounding's.
    fn touch_offered(&self, at: T, size: T, planes: Coplanarity) -> Harmonic<T> {
        let none = planes == Coplanarity::Read || self.rootless(size);
        Harmonic::Cross(if none { Vec::new() } else { vec![at] })
    }

    /// The reflection of `theta` across the extremes: the one root where
    /// `theta` is the other.
    fn mirror(&self, theta: T) -> T {
        self.at_hi + self.at_hi - theta
    }

    /// **Its two roots**, `[θ_hi + ψ, θ_hi − ψ]` about its crest: the
    /// conic's own posing for a height along it, from the extremes as read
    /// here, the nearer through the belly ([`ConicPoly::roots_from`]), and
    /// for a harmonic solved in itself read from the extreme that has crossed the less, to its
    /// own relative precision. Where it does not cross, the extreme
    /// nearer zero, twice.
    fn roots(&self) -> [T; 2] {
        match self.roots {
            RootsFrom::Along { h, level } => h.roots_from(level, (self.lo, self.hi)),
            RootsFrom::Crossings { cross_lo, cross_hi } => {
                geom::crest_roots(self.at_hi, (cross_lo, cross_hi))
            }
        }
    }
}

/// `ℓ` in radians (module docs, "Across planes"): how far from `theta`
/// the arc about it runs on which `h` less `level`, a metre residual,
/// stays within the band's escalation: the larger of `theta`'s angles to
/// the nearer root of each of `level ± e` ([`ConicPoly::roots`]).
fn band_arc<T: Decide>(h: &ConicPoly<T>, level: T, theta: T, band: Band) -> T {
    let e = band.escalate_width().at::<T>();
    let nearest = |at: T| {
        let [falling, rising] = h.roots(at);
        let apart = |r: T| (theta - r).reduce_periodic_centred(T::tau()).abs();
        apart(falling).min(apart(rising))
    };
    nearest(level + e).max(nearest(level - e))
}

/// **Whether a meeting's reported point is one point to its readers**
/// (module docs, "A touch's spread"): `apart`, the most two readings of it
/// can lie apart, read in the zero band (`EdgePairPose::TouchSpread`). In
/// the band's gap it escalates, since a narrower enclosure shrinks the
/// spread; decided past the band it refuses on the meter, as a root's slack
/// past the band does ([`Unsettled::Meter`]).
///
/// # Errors
///
/// [`MeetFault::Escalated`] in the gap, [`Unsettled::Meter`] past it.
pub(super) fn spread_held<T: Decide>(apart: T, band: Band) -> Result<(), MeetFault> {
    match decide(EdgePairPose::TouchSpread, Margin::of(apart), band) {
        Ok(Sign::Zero) => Ok(()),
        Err(gap) => Err(MeetFault::Escalated(gap.erased())),
        Ok(Sign::Positive | Sign::Negative) => Err(MeetFault::Unsettled(Unsettled::Meter {
            row: EdgePairPose::TouchSpread.erased(),
        })),
    }
}

/// **A closed-form touch's spread** (module docs, "A touch's spread"):
/// `radius·width(θ)` ([`geom_core::width`]), how far in metres along the
/// carrier the touch at `θ` can lie from another reading of it on the
/// same carrier, `radius` the carrier's top speed.
///
/// **Why `θ` is well conditioned** (the premise the zero spread at a
/// point scalar rests on). `θ` is the angle of the first harmonic's
/// coefficients, and an angle moves by at most its components' error
/// over their length. The coefficients' error is relative to that length:
/// - two circles' coefficients are `w`'s components in the first frame,
///   `w` the centres' difference. Where the centres are near, each
///   component of `w` subtracts exactly (Sterbenz: `a − b` is exact for
///   `b/2 ≤ a ≤ 2b`); otherwise it rounds at `u` of its own size. The
///   projection square to the axis and the frame's dots then round at
///   `u` of `|w|`. So `w`'s error is a few `u` of `|w|`, however near the
///   centres;
/// - a conic beside a line reads `(a·(u_ref·m), b·(v_ref·m))`, `m` a
///   computed unit direction, each a product and a short dot, at a few
///   `u` of the semi-axes.
///
/// A refactor that computes `w` another way (from points far from it,
/// say, not from the two centres) breaks this premise.
///
/// So at a point scalar `θ` is treated as exact and the spread is zero
/// (`[simple.conditioned]`: no site charges rounding). At `Interval` it
/// is the angle's own enclosure, its width either side of zero, so the
/// spread is certified there and charges nothing.
fn angle_spread<T: Decide>(radius: T, theta: T) -> T {
    radius * geom_core::width(theta)
}

/// Which extreme of a first harmonic a touch is at.
#[derive(Clone, Copy, Debug)]
enum Extreme {
    /// The greatest: the residual is negative off the touch.
    Crest,
    /// The least: it is positive off the touch.
    Trough,
}

impl Extreme {
    /// The residual where the two are clear of the touch
    /// ([`clear_of_a_touch`]), on the side it lies.
    fn clear_level<T: Decide>(self, band: Band) -> T {
        let level = clear_of_a_touch::<T>(band);
        match self {
            Self::Crest => T::zero() - level,
            Self::Trough => level,
        }
    }

    /// A harmonic's two `roots`, `[θ_hi + ψ, θ_hi − ψ]` ([`Range::roots`]),
    /// as the one before this extreme and the one after.
    fn about<T>(self, [ahead, behind]: [T; 2]) -> [T; 2] {
        match self {
            Self::Crest => [behind, ahead],
            Self::Trough => [ahead, behind],
        }
    }

    /// The extreme at which a conic touches another that it runs outside of,
    /// or inside, the residual its distance from the other's outline.
    fn of_a_conic(outside: bool) -> Self {
        if outside { Self::Trough } else { Self::Crest }
    }
}

/// What a first harmonic's extremes and root gap decide.
enum Harmonic<T> {
    /// No root: the extremes definitely one-signed.
    Apart,
    /// A touch at this angle: a double root, or an extreme in the zero
    /// band that has not crossed.
    Touch(T, Extreme),
    /// Crossings: two, or those left once the found meetings' roots are
    /// divided out (module docs, "deflation").
    Cross(Vec<T>),
}

/// **Whether a found meeting's reflection is its harmonic's other root**
/// (module docs, "A found meeting need not be a root"). The reflection
/// `2θ_hi − θ_J` is that root where `θ_J` is one. It is not where it
/// rings onto the found meeting's point in metres
/// (`MeetRead::Same`) while its angle from `θ_J`, the least way
/// round, is past the found meeting's ring in angle
/// (`EdgePairPose::ReflectionFar`): the point lies within the zero of
/// the found one, but on the conic's other branch. An angle not decided
/// within the ring is read past it, so both roots are read.
///
/// The ring in angle is `e/|C′|max`, `e` the band's escalation: an
/// angle within it of `θ_J` runs at most `e` of arc, so its point is
/// within `e` of the found one, a chord no longer than that arc.
fn reflected<T: Decide>(
    k: &dyn Conic<T>,
    r: &Range<T>,
    j: &Candidate<T>,
    e: T,
    band: Band,
) -> bool {
    let mirror = r.mirror(j.tb);
    // Which branch a ring that may hold the reflection is on, the angle below
    // reads. Decided, it answers past an open ring; undecided, both stand and
    // both roots are read.
    let open = match super::ring([j.point], k.point_at(mirror), band) {
        super::Ring::Out => return true,
        super::Ring::In(_) => None,
        super::Ring::Open(open) => Some(open),
    };
    let tau = T::pi() + T::pi();
    let turn = mirror - j.tb;
    let least = (turn - tau * (turn / tau + T::from_f64(0.5)).floor()).abs();
    let ring = e / k.speed_hi();
    let angle = geom_core::k_stats::param_order(EdgePairPose::ReflectionFar, least, ring);
    match (open, angle.is_ok()) {
        (Some(open), true) => open.passed("the angle says which branch the ring is on"),
        (Some(open), false) => {
            open.stands();
        }
        (None, _) => {}
    }
    matches!(angle, Ok(Sign::Negative | Sign::Zero))
}

/// What the found meetings leave owed of a first harmonic's two roots.
enum Owed<'c, T: geom_core::Real> {
    /// Both, none being found. Each is read off extremes either side of zero, so
    /// it is simple ([`Root::Crossing`]); no reading puts another at an angle.
    Both,
    /// The other root than the one that this meeting accounts for.
    Other(&'c Candidate<T>),
    /// The pair's touch, at this angle: it is within the zero at the extreme there.
    Touch(T),
    /// None by their sides: a meeting is found on each side of the extremes.
    Across,
}

/// **The roots still owed** (module docs, "The spans' ends, and deflation"),
/// `known` the meetings already found, each at `angle` on the conic, and
/// `touches` whether the pair is within the zero at an extreme that reads so far
/// off in the plane, at an angle, and its roots are one with that extreme. None
/// is owed at a touch, nor by their sides where a meeting is found on each side
/// of the extremes. A side that is left open
/// (`EdgePairPose::RootSide`) parts nothing, and the root is offered.
fn owed<'c, T: Decide>(
    r: &Range<T>,
    known: &'c [Candidate<T>],
    angle: impl Fn(&Candidate<T>) -> T,
    touches: impl Fn(T, T) -> bool,
) -> Owed<'c, T> {
    let Some((first, rest)) = known.split_first() else {
        return Owed::Both;
    };
    let side = |c: &Candidate<T>| (angle(c) - r.at_hi).sin();
    let across = |c: &Candidate<T>| {
        let sides = Margin::of(side(first) * side(c));
        let why = "a meeting whose side a box leaves open is at the extreme at some member, which is then within the zero, and `touches` keeps that. An argument: no row draws it";
        let read = prove_one_sided(EdgePairPose::RootSide, sides, why);
        shown_first(read, SizedPass::Negative)
    };
    if touches(r.hi, r.at_hi) {
        Owed::Touch(r.at_hi)
    } else if touches(r.lo, r.at_hi + T::pi()) {
        Owed::Touch(r.at_hi + T::pi())
    } else if rest.iter().any(across) {
        Owed::Across
    } else {
        Owed::Other(first)
    }
}

/// Every root of a first harmonic along `k`, its extremes read here.
fn all_roots<T: Decide>(
    k: &dyn Conic<T>,
    r: &Range<T>,
    band: Band,
) -> Result<Harmonic<T>, MeetFault> {
    let (lo, hi) = r.extremes(band);
    harmonic_roots(k, r, (lo?, hi?), band)
}

/// How a height's extremes read (module docs, "A first harmonic's
/// roots").
enum Extremes<T> {
    /// Each extreme's sign.
    Read((Sign, Sign)),
    /// One extreme in the band's gap, the other past it on its far side:
    /// the angle of the one in the gap, a touch for its window, and its
    /// escalation.
    Gap(T, geom_core::Indeterminate),
}

/// **A conic's height above the other's plane, its extremes read**
/// (module docs, "A first harmonic's roots"): as a distance's are, but
/// for an extreme in the band's gap with the other definite past it,
/// which places a touch for its window ([`Extremes::Gap`]).
fn height_extremes<T: Decide>(r: &Range<T>, band: Band) -> Result<Extremes<T>, MeetFault> {
    Ok(match r.extremes(band) {
        (Err(gap), Ok(Sign::Positive)) => Extremes::Gap(r.at_hi + T::pi(), gap),
        (Ok(Sign::Negative), Err(gap)) => Extremes::Gap(r.at_hi, gap),
        (lo, hi) => Extremes::Read((lo?, hi?)),
    })
}

/// A first harmonic's roots along `k`, its extremes `lo` and `hi` read
/// (module docs).
fn harmonic_roots<T: Decide>(
    k: &dyn Conic<T>,
    r: &Range<T>,
    (lo, hi): (Sign, Sign),
    band: Band,
) -> Result<Harmonic<T>, MeetFault> {
    let at_lo = r.at_hi + T::pi();
    match (lo, hi) {
        (Sign::Positive, _) | (_, Sign::Negative) => return Ok(Harmonic::Apart),
        (Sign::Zero, Sign::Zero) => return Err(MeetFault::Unsettled(Unsettled::Tangency)),
        // An extreme in the zero band is a touch at the extreme (module
        // docs, "A first harmonic's roots").
        (Sign::Zero, Sign::Positive) => return Ok(Harmonic::Touch(at_lo, Extreme::Trough)),
        (Sign::Negative, Sign::Zero) => return Ok(Harmonic::Touch(r.at_hi, Extreme::Crest)),
        // Two definite crossings ([`Range::roots`]).
        (Sign::Negative, Sign::Positive) => {}
    }
    let roots = r.roots();
    let gap = Margin::norm3(k.point_at(roots[0]) - k.point_at(roots[1]));
    // Two roots are read as two candidates, whatever their gap: where the
    // band cannot split their points they ring as one meeting. Placed at
    // the extreme between them, a touch's point would lie off the other
    // carrier where a conic curves sharply enough to leave the band
    // between two roots that close (a thin ellipse's vertex). An
    // undecided gap is roots placed past what the band reads, and
    // escalates.
    decide(EdgePairPose::RootGap, gap, band).map_err(geom_core::decision::Escalation::erased)?;
    Ok(Harmonic::Cross(roots.to_vec()))
}

#[cfg(test)]
mod far_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod held_bound_rows {
    use super::*;

    /// **A slanted pair's floor holds the least `|H|` where `H` turns
    /// inside the arc**: a unit circle whose residual `R` against the line
    /// is `−sin θ` and whose height `H` over it is `3 + cos θ`, read at
    /// `θ = π` with `e = 0.5`, so the arc `|R| ≤ e` is `θ ∈ [5π/6, 7π/6]`
    /// and `H`'s trough, 2, lies inside it. The floor is the least `|H|`
    /// on the arc, 2, not the ends' `3 − cos(π/6)`: red where the turn is
    /// read at `H`'s crest (the review's N8), which certifies a pair
    /// farther apart than it is.
    #[test]
    fn a_slants_floor_is_the_least_height_where_it_turns_inside_the_arc() {
        let circle = geom::Circle::new(
            geom::Frame::new(Point3::new(0.0, 0.0, 3.0), Vec3::unit_x(), Vec3::unit_z()),
            geom_core::Size::fixture(1.0),
        );
        let k: &dyn Conic<f64> = &circle;
        let (o, m, v) = (Point3::origin(), Vec3::unit_y(), Vec3::unit_z());
        let r = k.height_along(o, m);
        let slant = Slant {
            at: r.crest(),
            r,
            h: Some(k.height_along(o, v)),
            e: 0.5,
            zero: 1e-9,
        };
        let pi = core::f64::consts::PI;
        let (floor, _) = slant.read(&k.height_along(o, v), pi).unwrap();
        let truth = (0..=2000)
            .map(|i| {
                let t = 5.0 * pi / 6.0 + (pi / 3.0) * f64::from(i) / 2000.0;
                (3.0 + t.cos()).abs()
            })
            .fold(f64::INFINITY, f64::min);
        assert!(
            floor <= truth + 1e-12,
            "the floor {floor} past the least |H| {truth}"
        );
        assert!(
            floor >= truth - 1e-9,
            "the floor {floor} far under the least |H| {truth}"
        );
    }

    /// **A reflection's angle answers past an open ring, and leaves it on the
    /// log where it does not.** On an ellipse boxed from a sliver to a
    /// millimetre across, the reflection of a point near its vertex is on the
    /// other branch, at a distance the box leaves open and an angle it does
    /// not. On a circle, a point boxed from the vertex on leaves both open.
    /// Red where the open distance stands though the angle decides, and where
    /// it is on no log though the angle is open too.
    #[test]
    fn a_reflections_angle_answers_past_an_open_ring() {
        use geom_core::{Interval, Real, Size, k_stats::Bracket};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let k = Interval::from_f64;
        let left = |across: Interval, theta: Interval| {
            let frame = geom::Frame::new(
                Point3::new(k(0.0), k(0.0), k(0.0)),
                Vec3::new(k(0.0), k(0.0), k(1.0)),
                Vec3::new(k(1.0), k(0.0), k(0.0)),
            );
            let c = geom::Ellipse::new(frame, Size::fixture(k(1.0)), Size::fixture(across));
            let r = Range {
                lo: k(-1.0),
                hi: k(1.0),
                at_hi: k(0.0),
                roots: RootsFrom::Crossings {
                    cross_lo: k(0.0),
                    cross_hi: k(0.0),
                },
            };
            let j = Candidate {
                point: c.point_at(theta),
                ta: k(0.0),
                tb: theta,
                bound: None,
                root: Root::Own,
                members: [Members::Enclosed; 2],
            };
            let bracket = Bracket::open();
            let offered = reflected(&c, &r, &j, k(1e-8), band);
            let log = bracket.finish().escalations;
            let same = |p: geom_core::Predicate| p == crate::curve_pair::MeetRead::Same.erased();
            let open = log.iter().filter(|e| same(e.source.predicate)).count();
            (offered, open)
        };
        let boxed = Interval::from_bounds;
        assert_eq!(left(boxed(1e-10, 1e-3), k(0.1)), (false, 0), "decided");
        assert_eq!(left(k(1.0), boxed(0.0, 1e-3)), (false, 1), "open too");
    }

    /// **A found meeting's run counts the slant**: a line beside a unit
    /// circle, tangent to it at `θ = π/2` and `up` over its plane, the
    /// meeting there. In the plane it is all of them; half the band's gap
    /// over it, no point of the run is within the zero. Red where the run
    /// is read by the residual in the plane alone.
    #[test]
    fn a_found_run_counts_the_height_over_the_plane() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let k = geom::Circle::new(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom_core::Size::fixture(1.0),
        );
        let run = |up: f64| {
            let o = Point3::new(0.0, 1.0, up);
            let r = k.height_along(o, Vec3::new(0.0, 1.0, 0.0));
            let slant = Slant {
                r,
                h: Some(k.height_along(o, Vec3::new(0.0, 0.0, 1.0))),
                at: r.crest(),
                e: 1e-8,
                zero: 1e-9,
            };
            let j = Candidate {
                point: k.point_at(core::f64::consts::FRAC_PI_2),
                ta: 0.0,
                tb: core::f64::consts::FRAC_PI_2,
                bound: None,
                root: Root::Own,
                members: [Members::Enclosed; 2],
            };
            slant.found_run(&j, (1.0, r.swing()), band)
        };
        assert!(run(0.0), "in the plane");
        assert!(!run(5e-9), "over it by half the gap");
    }

    /// **The one-curve gap holds two conics' true gap, and no more than
    /// its rounding budget past it**: an ellipse held on its arc at
    /// `a = 1e9` and the same numbers held at its derived centre `c′`.
    /// They are two loci, apart by that centre's rounding. The gap forms
    /// the constants' difference from the stored anchor `S`, the twin's
    /// stored `c′` and the anchor's offset `a·û` to its constant
    /// ([`Conic::pairing_gap`]), and the truth, `|S − a·û − c′|`, is
    /// formed exactly ([`geom_core::exact::Expansion`]). The reading lies
    /// within `[truth, truth + 2·rounding_charge(2a + truth)]`: the
    /// uncharged chain is within one charge of the bound and the charge
    /// is the other. Red where the charge is dropped (the review's N7,
    /// which calls the two one curve on less than it can see), and where
    /// the anchor's offset is dropped (the gap then reads `a` too far).
    #[test]
    fn the_one_curve_gap_holds_a_derived_centres_rounding() {
        use geom_core::exact::Expansion;
        let anchor = Point3::new(1.3, -0.7, 0.4);
        let axis = Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528);
        let toward = Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582);
        let mut worst = 0.0_f64;
        for (a, b) in [(1e9, 3e8), (3.7e8, 2.9e8), (1e7, 4e6)] {
            let arc = geom::Ellipse::anchored(
                anchor,
                axis,
                toward,
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            );
            let held = geom::Ellipse::new(
                Conic::frame(&arc),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            );
            let (ka, kb): (&dyn Conic<f64>, &dyn Conic<f64>) = (&arc, &held);
            let (s, u) = ([anchor.x, anchor.y, anchor.z], ka.plane_basis().0);
            let c = kb.center();
            let gap = [(s[0], u.x, c.x), (s[1], u.y, c.y), (s[2], u.z, c.z)]
                .iter()
                .map(|&(s, u, c)| {
                    let mut d = Expansion::product(a, u).negated();
                    d.add(s);
                    d.add(-c);
                    d.components().iter().sum::<f64>().powi(2)
                })
                .sum::<f64>()
                .sqrt();
            worst = worst.max(gap);
            let read = one_curve_gap(ka, kb).max(one_curve_gap(kb, ka));
            let budget = 2.0 * geom_core::rounding_charge(2.0 * a + gap);
            assert!(
                read >= gap && read <= gap + budget,
                "a = {a:e}: the one-curve gap {read:e} outside [{gap:e}, + {budget:e}]"
            );
        }
        assert!(
            worst > 1e-9,
            "no pose here tells the derived centre from the true one ({worst:e})"
        );
    }

    /// **A shallow crossing of a far-centred conic reads its roots to the
    /// belly's digits**, on both doors that pose them: `Range::along`
    /// (`curve_pair`) and the plane door. A centre-held ellipse with its
    /// centre `a` metres off, crossed `1e-9` and `1e-8` m deep at its seam
    /// vertex by a plane tilted `0.3` and `1.2` rad, `a` from 1e3 to 1e6:
    /// the half-chord must be `2·asin √(belly/2A)`, the belly read exactly
    /// ([`Conic::belly_along`]), to `1e-14` of itself (the plane door's
    /// depths stand 2 and 20 escalations deep, which it decides). Read by
    /// [`ConicPoly::roots`] from `c₀ ∓ A` it stood off by 3.8e-9 m at 1e3 and
    /// 5.4e-4 m at 1e6 (the review's `probe_far_roots`, m2), red here.
    #[test]
    fn a_shallow_crossing_of_a_far_centred_conic_reads_its_roots_from_the_belly() {
        use crate::curve_face::plane_crossing::tests::{Meet, on_plane};
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        for far in [1e3_f64, 1e4, 1e5, 1e6] {
            let e = geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(-far, 0.3, 0.2),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                geom_core::Size::fixture(far),
                geom_core::Size::fixture(0.5 * far),
            );
            let speed = 0.5 * far;
            let vertex = e.point_at(0.0);
            for tilt in [0.3_f64, 1.2] {
                let n = Vec3::new(tilt.cos(), 0.0, tilt.sin());
                let truth = |o: Point3<f64>| {
                    let h = e.height_along(o, n);
                    let belly = e.belly_along(o, n);
                    (h, belly, 2.0 * (belly / (2.0 * h.swing())).sqrt().asin())
                };
                for depth in [1e-9, 1e-8] {
                    let (h, belly, want) = truth(vertex - n * depth);
                    let [f, g] = Range::along(h, 0.0, belly).roots();
                    let along = 0.5 * geom::separation(f, g);
                    assert!(
                        (along - want).abs() <= 1e-14 * want,
                        "a = {far:e}, tilt {tilt}, depth {depth:e}: Range::along's half-chord \
                         stands {:.3e} m off the belly's",
                        (along - want).abs() * speed
                    );
                }
                for depth in [2.0 * band.escalate(), 20.0 * band.escalate()] {
                    let o = vertex - n * depth;
                    let (_, _, want) = truth(o);
                    let door = match on_plane(&Curve3::Ellipse(e), -0.1, 0.1, &(o, n), band) {
                        Meet::Roots(Ok(r)) if r.len() == 2 => 0.5 * (r[1] - r[0]),
                        other => panic!("a = {far:e}, depth {depth:e}: {other:?}"),
                    };
                    assert!(
                        (door - want).abs() <= 1e-14 * want,
                        "a = {far:e}, tilt {tilt}, depth {depth:e}: the plane door's half-chord \
                         stands {:.3e} m off the belly's",
                        (door - want).abs() * speed
                    );
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod polish_rows {
    use super::*;

    /// **A conic's speeds near a parameter are read at its anomaly**: on
    /// ellipses held on their arc at phases off every vertex, a vertex
    /// and its mirror, with either semi-axis the larger, the least and
    /// greatest speed `speeds_within` reads over `ρ` about `t` bracket
    /// the speed at each parameter of that run, `|C′|` at the anomaly
    /// `θ₀ + s`, and at the major vertex's parameter (`−θ₀`, a quarter
    /// turn on where the second semi-axis is the larger) with `ρ = 0`
    /// the least is the minor semi-axis, so the basin's curvature bound
    /// there is the tip's `a/b²`. A reading of the parameter as the
    /// anomaly breaks both at every phase but zero.
    #[test]
    fn a_held_ellipses_speeds_are_read_at_its_anomaly() {
        let z = Vec3::new(0.0, 0.0, 1.0);
        for (su, sv) in [(1.0, 0.01), (0.01, 1.0), (3.0, 1.1)] {
            for theta0 in [0.0, 0.45, -1.2, core::f64::consts::FRAC_PI_2, 2.5, 3.0] {
                let phase = (f64::cos(theta0), f64::sin(theta0));
                let e = geom::Ellipse::anchored_at(
                    geom::Frame::new(Point3::new(0.3, -2.0, 0.7), z, Vec3::new(1.0, 0.0, 0.0)),
                    (geom_core::Size::fixture(su), geom_core::Size::fixture(sv)),
                    phase,
                );
                let speed = |s: f64| {
                    let th = theta0 + s;
                    ((su * th.sin()).powi(2) + (sv * th.cos()).powi(2)).sqrt()
                };
                let pose = format!("({su}, {sv}) at θ₀ {theta0}");
                for i in 0..48 {
                    let t = -3.2 + 6.4 * f64::from(i) / 47.0;
                    for rho in [0.0, 1e-3, 0.2] {
                        let (lo, hi) = speeds_within(&e, t, rho);
                        for j in 0..=16 {
                            let s = t - rho + 2.0 * rho * f64::from(j) / 16.0;
                            let v = speed(s);
                            assert!(
                                lo <= v * (1.0 + 1e-12) && v <= hi * (1.0 + 1e-12),
                                "{pose}, t {t}, ρ {rho}: the speed {v} at {s} within [{lo}, {hi}]"
                            );
                        }
                    }
                }
                let quarter = if sv > su {
                    core::f64::consts::FRAC_PI_2
                } else {
                    0.0
                };
                let (lo, _) = speeds_within(&e, quarter - theta0, 0.0);
                let minor = su.min(sv);
                assert!(
                    (lo - minor).abs() <= 1e-12 * minor,
                    "{pose}: the least speed at the major vertex is the minor semi-axis, got {lo}"
                );
            }
        }
    }

    /// **A polish its basin does not hold refuses, and one it holds
    /// states its window.** Two unit circles crossing square at the
    /// origin, the polish started there and with the first `0.3` rad
    /// round. Started at the crossing, the candidate is the crossing,
    /// with a window whose floor is the gap less its bend. Started `0.3`
    /// rad off, the window's span (its region and the polish's travel)
    /// turns the tangents past the basin's premise, and it refuses on the
    /// basin (`Unsettled::Meter`): under the premise Gauss–Newton
    /// contracts to rounding within its steps, so no premise-holding pose
    /// is left unconverged; the window's escalation is pinned by
    /// `curve_pair::meet_rows::a_window_read_off_short_of_its_reach_escalates`.
    #[test]
    fn an_unconverged_polish_refuses() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let a = geom::Circle::new(
            geom::Frame::new(Point3::new(0.0, -1.0, 0.0), z, x),
            geom_core::Size::fixture(1.0),
        );
        let b = geom::Circle::new(
            geom::Frame::new(Point3::new(-1.0, 0.0, 0.0), z, x),
            geom_core::Size::fixture(1.0),
        );
        let (ca, cb) = (Curve3::Circle(a), Curve3::Circle(b));
        let tau = core::f64::consts::TAU;
        let (sa, sb) = (
            Span::new(&ca, (0.0, tau)).endless(),
            Span::new(&cb, (0.0, tau)).endless(),
        );
        let polish = |off: f64| Polish {
            span_a: &sa,
            span_b: &sb,
            a: Side::Conic(&a),
            b: Side::Conic(&b),
            start: (core::f64::consts::FRAC_PI_2 + off, 0.0),
            reach: 0.11,
            clear: 0.0,
            lever: geom_core::test_support::fixture_lever(1.0),
        };
        let got = polish(0.0).closest(band).unwrap().unwrap();
        assert!(
            got.point.to_array().iter().all(|c| c.abs() < 1e-15),
            "{got:?}"
        );
        let Some(window) = got.bound else {
            panic!("a polished candidate states its window: {got:?}")
        };
        assert!(
            window.floor.abs() < 1e-15 && window.reach > 0.0 && window.reach < 2e-8,
            "{window:?}"
        );
        let got = polish(0.3).closest(band);
        assert!(
            matches!(
                got,
                Err(MeetFault::Unsettled(Unsettled::Meter { row })) if row == EdgePairPose::Basin.erased()),
            "{got:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod one_line_rows {
    use super::*;

    /// **An end in band does not hide a later end decided off the line**
    /// ([`one_line`]'s [`read_identity`], `Any`). Line `a` runs from the
    /// origin along `x`; line `b` starts `3e-9` above the origin and
    /// rises at 45°. `a`'s first end is read first, a mid-band distance
    /// from `b`; its second end is about `0.7` off `b`, decided apart,
    /// so the lines are not one. A first-refusal loop escalated at the
    /// first end.
    #[test]
    fn an_end_decided_off_answers_past_an_end_in_band() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let a = (p(0.0, 0.0), p(1.0, 0.0));
        let la = geom::Line {
            origin: a.0,
            dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        };
        let b = (p(0.0, 3e-9), p(1.0, 1.0 + 3e-9));
        let lb = geom::Line {
            origin: b.0,
            dir: geom_core::UnitVec3::along(b.1 - b.0),
        };
        let first = lb.distance(a.0);
        assert!(
            first > 1e-9 && first < 1e-8,
            "the first end is in band: {first}"
        );
        assert_eq!(one_line((a, la), (b, lb), band), Ok(false));
    }
}

#[cfg(test)]
mod level_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod root_rows {
    use super::super::Arm;
    use super::super::span::Members;
    use super::{
        Candidate, Coplanarity, Curve3, Over, Pose, Root, Span, Way, closed, conic_of,
        end_candidates, feet, transverse,
    };
    use geom_core::{Band, Point3, Size, Tol, Vec3};

    /// **A double root of a height over the other's plane is offered as a
    /// crossing**: a circle standing on the unit circle's plane at
    /// `(1, 0, 0)`, read by its own height, touches the *plane* there, so
    /// the pose is [`Pose::Tangent`], and crosses the unit circle square
    /// on. Red where the candidate is offered as a contact.
    #[test]
    fn a_touch_of_the_plane_is_offered_as_a_crossing() {
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let one = Size::fixture(1.0);
        let upright = Curve3::circle(Point3::new(1.0, 0.0, 1.0), y, one, -z);
        let flat = Curve3::circle(Point3::origin(), z, one, x);
        let (a, b) = (
            Span::new(&upright, (-0.7, 1.0)),
            Span::new(&flat, (-1.0, 1.5)),
        );
        let (ka, kb) = (conic_of(&upright).unwrap(), conic_of(&flat).unwrap());
        let height = Over::of(&ka, &kb, upright.eval(0.15));
        let ball = |c: &Curve3<f64>| crate::ExtentBall::of_covered(c.cover().as_ref().ok());
        let arm = ball(&upright).lever().max(ball(&flat).lever());
        let band = Band::linear(Tol::witness()).unwrap();
        let read = transverse((&a, &ka, &kb, &b), &height, arm, &[], band).unwrap();
        let Pose::Tangent(c) = read else {
            panic!("a double root of the height: {read:?}")
        };
        assert!(c.ta.abs() < 1e-7 && c.tb.abs() < 1e-7, "{c:?}");
        assert!(matches!(c.root, Root::Crossing), "{c:?}");
    }

    /// The roots `closed` offers for the line through `at` along `along`,
    /// `half` either way, and a conic about the origin in `z = 0`, its
    /// half-axis along `x` first and its span `middle ± 1.5`, `found` the
    /// conic's angles known.
    fn offered(
        (at, along, half): (Point3<f64>, Vec3<f64>, f64),
        ((a, b), middle): ((f64, f64), f64),
        found: &[f64],
        band: Band,
    ) -> Pose<f64> {
        let (x, up) = (Vec3::unit_x(), Vec3::unit_z());
        let frame = geom::Frame::new(Point3::origin(), up, x);
        let conic = Curve3::Ellipse(geom::Ellipse::new(
            frame,
            Size::fixture(a),
            Size::fixture(b),
        ));
        let line = Curve3::Line(geom::Line {
            origin: at,
            dir: geom_core::UnitVec3::along(along),
        });
        let (l, k) = (
            Span::new(&line, (-half, half)),
            Span::new(&conic, (middle - 1.5, middle + 1.5)),
        );
        let known = found.iter().map(|&tb| Candidate {
            point: conic.eval(tb),
            ta: (conic.eval(tb) - at).dot(along),
            tb,
            bound: None,
            root: Root::Own,
            members: [Members::Enclosed; 2],
        });
        let known: Vec<_> = known.collect();
        closed(
            Arm::LineConic,
            (&l, &k),
            (Coplanarity::Read, &Way::new(false)),
            (&known, &feet(&end_candidates(&l, &k, &[], band))),
            band,
        )
        .unwrap()
    }

    /// **A root is a crossing only where a reading put the curves at an
    /// angle there** ([`Root::Unread`]). Both roots of a chord are read
    /// either side of the residual's zero. With one end's meeting known the
    /// other root is its reflection, read against nothing; where the
    /// reflection is within the band of the known one on the conic's other
    /// branch, both roots are read, against nothing too. A touch parted
    /// about its two roots by a slant
    /// (`meet_rows::a_touch_parted_about_its_roots_meets_at_both`, where
    /// `meet` hands both out) decided them no angle either. Red where any
    /// of the three is offered as a crossing.
    #[test]
    fn a_root_no_reading_decided_at_an_angle_says_so() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let tight = Band::new(1e-9, 1.05e-9).unwrap();
        let (x, y) = (Vec3::unit_x(), Vec3::unit_y());
        let (half, pi) = (core::f64::consts::FRAC_PI_2, core::f64::consts::PI);
        let chord = (Point3::new(0.0, 0.5, 0.0), x, 2.0);
        let unit = ((1.0, 1.0), half);
        // The thin ellipse's branches `9.6·10⁻⁹` m apart at the line, and its
        // vertex `1.15·10⁻⁹` past it, so no touch.
        let (thin, turn) = (((1e-4, 1e-6), 0.0), 4.8e-3_f64);
        let across = (Point3::new(1e-4 * turn.cos(), 0.0, 0.0), y, 1e-5);
        let (r, off) = (1e-3, 0.9e-9);
        let slanted = (Point3::new(0.0, r - off, off), x, 2.0 * r);
        for (what, pose, roots, unread) in [
            ("a chord", offered(chord, unit, &[], band), 2, false),
            (
                "a reflection",
                offered(chord, unit, &[5.0 * pi / 6.0], band),
                1,
                true,
            ),
            (
                "the other branch",
                offered(across, thin, &[turn], band),
                2,
                true,
            ),
            (
                "a parted touch",
                offered(slanted, ((r, r), half), &[], tight),
                2,
                true,
            ),
        ] {
            let Pose::Generic(offered) = pose else {
                panic!("{what}: {pose:?}")
            };
            assert_eq!(offered.len(), roots, "{what}: {offered:?}");
            for c in &offered {
                let as_read = match c.root {
                    Root::Unread => unread,
                    Root::Crossing => !unread,
                    _ => false,
                };
                assert!(as_read, "{what}: {c:?}");
            }
        }
    }
}
