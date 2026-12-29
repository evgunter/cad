import io,contextlib
with contextlib.redirect_stdout(io.StringIO()):
    from multi import *
    from user import two,rp,sq
S={'plates':two(rp,1,rp,.5,(0,0,1)),'plates 30eps in':two(rp,1,rp,.5,(0,0,1-30*EPS)),
 'post over edge':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,1)),'post 30eps in':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,1-30*EPS)),
 'post 5eps in':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,1-5*EPS)),
 'post let in flush':two(sq,1,lambda:circ(4,1.5,.5),.5,(0,0,.5)),
 'stairs .01 in':stairround(0,-.01),'riser tangent':stairround(0,0)}
print(' '.join(f'{n}={check(b,1)[0]}' for n,b in S.items()))
