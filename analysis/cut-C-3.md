Designer C: the recommendation is unchanged, but **I withdraw the fix I proposed for this stop in favour of a simpler one.** From reading only; nothing run.

**The simpler fix: `side_read` should accept a departure's `On`.** Today it discards that answer and asks a weaker question. The `On` is already a certificate: `departure` (in `geom-brep`) returns it only where the pose reads the whole span lying on the surface, or where the run reading certifies the whole stretch on it. So nothing past it needs a bend. The first-order tie should still be kept beside it, as `side_read` already does for `In` and `Out`, for the readers that key on the tie.

**Why this over my "`On` by the record" rule:** it is one rule for glued and unglued planes alike, and it leaves nothing to decide. My last message was also wrong that the departure appears to read nothing for a spline in a plane.

**What it means for the fork:** this stop is a local defect, independent of how spline walls are decided to be one, so I would leave it out of the question to Ev. It does not weaken the case for the wall verdict: the glued pair itself is read by its record, as my report said.

**Where the record rule may still be wanted:** a bound read against a *spline* face. There `departure` refuses `Unread`, and the fallback reaches `On` through `Unresolved::Uncertified`, meaning "not shown", not "lies on it". Where the bound's own face is glued to that face, the record is the sound source for the `On`. Your ten poses do not stop there, so I would file it, not block on it.

**To check with the fix:** a spline cut edge whose first order reads definitely off the plane while the departure says `On` should not occur past rounding. A row on that would guard it.
