---
id: at-rest-clear-sits-beside-a-contact-finding-of-the-same-census
kind: issue
title: the at-rest badge says 'clear' beside an unproven contact or flush finding of the same census
status: open
opened: 2026-12-03
priority: P3
cost: E
---


Found at review of `badge-every-union` (PR 8171). It predates that PR,
which carries it to documents of their own bodies.

**The finding.** `AtRestBadge::of` (`crates/viewer/src/session.rs`) counts
only `CheckId::AtRest` findings, meaning interference and could-not-look.
The same census's contacts and flush pairs are `CheckId::UnprovenCoincidence`
findings (`[assertions]`: "Contact is an `unproven-coincidence` finding
unless it is structural"; a flush pair is "a finding unless established").
So two blocks touching wall to wall land with a loud unproven-coincidence
finding in `DocSession::checks`, and `frame::at_rest_badge` still draws
"at rest: clear". `frame::at_rest_badge`'s doc says "The badge says 'clear'
only where the census could look at everything"; the census did look, and
what it found is on the checks badge, not this one.

**Owed.** Decide whether "clear" should also mean "no open coincidence
from this census", by counting the census's unquieted coincidence findings
on the badge or by not saying "clear" beside them. Or decide that the two
badges are separate on purpose and say so in `AtRestBadge`'s doc. Either
way, a row pins it.
