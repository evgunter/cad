---
id: a-joined-ends-run-is-certified-from-the-proposed-root-on-a-torus
kind: issue
title: A joined end's run is certified from the proposed root, and its far candidates are joined by an argument a torus's form does not carry
status: open
opened: 2026-12-03
priority: P2
cost: M
---


Found by the first review of PR 7746 (SCALAR's crossing-parameter unit), its n2; filed by that PR's fix pass, 2026-12-03. BY-INSPECTION; no fixture.

The end rule joins a root to a span end by a run of the carrier everywhere decided on the surface (`curve_pair::Span::place_root`, `RootPlace::Joined`), and `curve_face::cross::every_candidates` falls back on the same run where a searched root's chord to the end is not within the zero at every candidate. In both the run is certified from the PROPOSED parameter to the end (`carrier_distance::run_on`). A candidate on the root's far side of the end is on the run only if the stretch between it and the root reads ON too.

For a plane, a cylinder and a sphere it does: the root stands on a piece the composite's form is monotone on, and the point's distance from the surface is a monotone function of that form (the height; `ρ − R`; `|p| − R`), so from the form's zero out to a candidate that reads ON every point reads ON. `every_candidates` says so at the site.

For a torus the form is `(d₁² − r²)(d₂² − r²)`, `d₁` and `d₂` the distances to the near and far points of the major circle: the distance is `|d₁ − r|`, and the second factor is not constant along the carrier, so monotone form does not give monotone distance. The second factor moves over lengths of the major radius and the stretch is of the band's size, so a bulge past the zero between two ON points is not expected, and it is not shown absent. A cone has no run certificate (`run_on` reads none), so it is never joined.

Asking the certificate over the walk's whole stretch (`Along::over`) is not the fix: that stretch ends where the form reads PAST the band, so no run over it certifies, and the fallback would never answer. What would close it: the certificate asked from the farthest parameter that reads ON (the walk has the piece to find it on), or the torus's own argument written down.

## 2026-12-13: the fallback is deleted (SCALAR, PR 9147)

PR 9147 deletes `every_candidates`' run fallback (its arm that joined a root to the end where the chord was not within the zero at every candidate): a ring composite's crossing is now admitted only inside the bracket its walk closed on about the residual's sign change, and an end reading that is not `Within` for every candidate refuses `Reach`. That half of this row has no subject.

What remains: `every_candidates` still takes the end rule's own `RootPlace::Joined` (from `Span::place_root`, certified from the proposed parameter) as every candidate's. The candidates now lie inside the bracket: a float step at `f64`, so the far-side argument is moot there, and the members' spread at `Interval` (up to about a zero band on the fixtures measured), where the torus argument above is still owed over that stretch. Left open for that.

## 2026-12-14: at `f64` the candidates are a band bracket long again (SCALAR, PR 9147's F1)

The section above says the candidates are "a float step at `f64`, so the far-side argument is moot there". That holds only for a crossing the composite poses steep. PR 9147's F1 poses each crossing first: where `L ÷ s` passes the session box (`L` the size of the numbers the residual is formed from, `s` a lower bound on the sine), it is shallow. Its bracket's ends are then the residual's signs decided past the band, about `2Kε ÷ s` long. Examples:
- on the ring of 100 m by 0.1 m at a sine of `10⁻³`, ε `10⁻⁹`, about `2·10⁻⁵` m;
- on a 1 km cylinder at a sine of `10⁻⁴`, about `2·10⁻⁴` m.

A shallow crossing whose span end reads within the band is joined to it with a bracket that keeps the end (`composite::Closing::Joined`). So at `f64` the end rule's `RootPlace::Joined` again stands for candidates spread over a stretch of the band's size over the sine. The torus argument this row asks for is owed over that stretch at `f64` too, not only at `Interval`.

Evidence for this, not a change of this row's band or status.
