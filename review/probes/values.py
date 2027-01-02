"""Values of head and base against the oracle, and the rate in the ratio of both."""
import sys
sys.path.insert(0, __file__.rsplit('/', 1)[0])
from oracle import *
S = sys.argv[1]
def toks(l):
    f = l.split(); i = 1; g = []
    for n in (2, 4, 2, 4):
        if f[i].startswith('E'): g.append(None); i += 1
        else: g.append(tuple(map(float, f[i:i+n]))); i += n
    return g
for m in sys.argv[2:]:
    w = {'head': [0, 0], 'base': [0, 0]}; out = {'head': 0, 'base': 0}; n = 0
    for a, b, c in zip(open(S+'/in_'+m), open(S+'/v_head_'+m), open(S+'/v_base_'+m)):
        h, g = toks(b), toks(c)
        if not h[0] or not g[0]: continue
        i = a.split(); L = int(i[4]); loops = [int(x) for x in i[5:5+L]]; N = 8+3*sum(loops); P = [float(x) for x in i[5+L:5+L+N]]
        val = gradient(loops, P)[0]; sg = -1 if i[1] == '1' else 1; val[1] *= sg; n += 1
        for name, r in (('head', h), ('base', g)):
            for k in range(2): w[name][k] = max(w[name][k], float(abs(r[0][k]-val[k])/max(1, abs(val[k]))))
            if r[1] and not all(r[1][2*k] <= val[k] <= r[1][2*k+1] for k in range(2)): out[name] += 1
    print(m, n, 'faces; worst f64 error', w, 'truth outside the Interval', out)
