import struct, math, sys
def hx(x): return struct.pack('>d', x).hex()
def aa(case, r):
    a_in, r_in, t_in, d_in, a_out, r_out, t_out, d_out = case
    c1 = (-r_in*math.cos(a_in), -r_in*math.sin(a_in)); c2 = (-r_out*math.cos(a_out), -r_out*math.sin(a_out))
    on = lambda c, R, a: (c[0]+R*math.cos(a), c[1]+R*math.sin(a))
    h = on(c1, r_in, a_in - t_in*d_in); n = on(c2, r_out, a_out + t_out*d_out)
    w = lambda t: '1' if t > 0 else '0'
    return ' '.join(['AA', hx(c1[0]), hx(c1[1]), w(t_in), hx(h[0]), hx(h[1]), hx(r), hx(c2[0]), hx(c2[1]), w(t_out), hx(n[0]), hx(n[1])])
if __name__ == '__main__':
    case = [float(x) for x in sys.argv[1].split(',')]
    for r in sys.argv[2:]: print(aa(case, float(r)))
