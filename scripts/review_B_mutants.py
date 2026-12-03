import sys,re
p='crates/geom-brep/src/pcurve_cache/projected.rs'
r='crates/geom-brep/src/pcurve_cache/rate.rs'
m=sys.argv[1]
def sub(path, old, new, after=None):
    s=open(path).read()
    start = s.index(after) if after else 0
    i=s.index(old,start)
    s=s[:i]+new+s[i+len(old):]
    open(path,'w').write(s)
if m=='torus_m':
    sub(p,'let m = (rho.0 - major, rho.1 - major);','let m = rho;', after='fn rate_box')
elif m=='net_sigma':
    sub(p,'rotate_box(theta, scale(x, sigma), scale(y, sigma))','rotate_box(theta, x, y)', after='fn frame_rate_clipped')
elif m=='net_degree':
    sub(r,'* p / width','/ width')
elif m=='conic_theta':
    sub(p,'let (x, y) = theta.rotate(v.x * sigma, v.y * sigma);','let (x, y) = (v.x * sigma, v.y * sigma);', after='fn frame_rate_clipped')
elif m=='net_theta':
    sub(p,'rotate_box(theta, scale(x, sigma), scale(y, sigma))','rotate_box(Quarter(0), scale(x, sigma), scale(y, sigma))', after='fn frame_rate_clipped')
elif m=='weight_max':
    sub(r,'div_pos(sub(diff(k), mul(point, dw)), w)','div_pos(sub(diff(k), mul(point, dw)), (w.1, w.1))')
elif m=='rho_rate_unsigned':
    sub(p,'let rho_rate = div_pos(add(mul(b.x, d.x), mul(b.y, d.y)), rho);','let rho_rate = div_pos(add(mul(b.x, d.x), mul(b.y, d.y)), (rho.1, rho.1));', after='fn rate_box')
