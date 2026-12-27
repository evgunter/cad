"""A rod mirrored across its start cap, cut by a disc mated on the rod's axis output."""
import sys, math; sys.path.insert(0,"crates/pncad-py/tests")
from pncad import *
from pncad import m, mm
from placing import plane_on
from measuring import pinned
UP=Pose2Def.moved("y")
def m6(d): return d.insert(Node.path(start((3*mm,0*mm)).line_to((3*mm,.125*mm)).line_to((2.459*mm,.4375*mm)).line_to((2.459*mm,.6875*mm)).line_to((3*mm,1*mm)).end()))
for hand in (1,-1):
    d=Doc(); rod=d.insert(Node.sweep(m6(d),SweepMotion.screw(ScrewStance.around(UP),hand*mm,length=1.5*mm)))
    ev=evaluate(d); one=pinned(ev.value(rod).body()).volume/1.5
    cap=[f for f in ev.all_faces(rod) if ev.face_carrier_kind(rod,f)==SurfaceKind.Plane and abs(ev.face_frame(rod,f).origin[1].meters)<1e-9][0]
    im=d.insert(Node.mirror(d.output(rod,0),PoseDef.plane(d.output(rod,0),cap)))
    half=d.insert(Node.polygon([(x*mm,y*mm) for x,y in ((7,-2),(11,-2),(11,-.9),(7,-.9))]))
    disc=d.insert(Node.revolve(half,Pose2Def.moved("y",(7*mm,0*mm)),Formula.angle_in(math.tau,rad)))
    onto=[Mate(d.output(disc,1),d.output(rod,1),sense=MateSense.Same),MateValue(Coord.slide(),Formula.zero("length")),MateValue(Coord.spin(),Formula.zero("angle"))]
    c=d.insert(Node.place(d.output(disc,0),d.space(rod),onto)); cut=d.insert(Node.subtract(im,c)); ev=evaluate(d)
    try: print(hand,"image",pinned(ev.value(im).body()).volume/one,"cut",pinned(ev.value(cut).body()).volume/one,"want 1.5 and 0.9")
    except EvaluationError as e: print(hand,e)
