Notes, in progress.
- MAJOR: topo::shell panics (cuts.rs `extent`, dead FaceKey) on a 3-arc rod r10 less a hole r4.5 at 30 deg, t 1 mm. review-11443/c.py | r1p specs
- candidate: read-back body refuses where the seam comes off for nothing (b.py farA*); native: loop arcs renamed PartOf there.
- MAJOR 1 also on a body main shells: d.py `mixA` (three-arc run, branches at 144.8 and 335.2 deg): main OK F22E54V36, head panics cuts.rs:391. `mir2`: head right, two edges renamed though nothing changed.
- peanut/31/0: main refused with the true UsedUp sentence and its way out, head says CutNotLaid(OtherFaces), "thicker wall" and "turn the wall" do not help.
