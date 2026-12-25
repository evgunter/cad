import pncad
from pncad import *
O=(0*m,0*m)
def t(what,f):
    try: r=f(); print("OK  ",what,type(r).__name__, getattr(r,"vertex_count",""))
    except Exception as e: print("ERR ",what,type(e).__name__,getattr(e,"variant",""),str(e)[:330])
t("angle on",lambda:Open.at(O).angle(0*deg).line_to((3*m,0*m)))
t("angle off",lambda:Open.at(O).angle(0*deg).line_to((3*m,1*m)))
t("angle behind",lambda:Open.at(O).angle(0*deg).line_to((-3*m,0*m)))
t("entry start",lambda:Open.at(O).angle(0*deg).line_to(Start))
t("entry start arr",lambda:Open.at(O).angle(0*deg).line_to(Start.arrives_tangent()))
t("undeclared straight",lambda:Open.at(O).line_to((3*m,0*m)).line_to((5*m,0*m)))
t("cusp",lambda:Open.at(O).line_to((3*m,0*m)).cusp().line_to((1*m,0*m)).line_to((1*m,2*m)).line_to(Start))
sq=lambda e:Open.at(O).toward(1.0,0.0).line(2*m).line_to((2*m,2*m)).line_to((-1*m,2*m)).line_to((-1*m,0*m)).turn(90*deg).line_to(e)
t("seam undeclared",lambda:sq(Start)); t("seam declared",lambda:sq(Start.arrives_tangent()))
t("fillet arrival",lambda:Open.at(O).toward(1.0,0.0).fillet(0.5*m).at((2*m,1*m)).toward(0.0,1.0).line_to((2*m,2*m)).line_to((0*m,2*m)).line_to(Start))
t("fillet arrival inside",lambda:Open.at(O).toward(1.0,0.0).fillet(0.5*m).at((2*m,1*m)).toward(0.0,1.0).line_to((2*m,0.6*m)))
