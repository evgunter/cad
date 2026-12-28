# 50-digit re-derivation of `parting` from the principal bends that the probe drew.
import sys
from mpmath import mp, mpf, cos, sin, sqrt, atan2, pi, matrix
mp.dps = 60
ZERO, ESC = mpf('1e-9'), mpf('1e-8')
def form(tok):
    kind, k1, k2, th, s = tok.split()
    if kind == 'plane': return None
    return (mpf(k1), mpf(k2), mpf(th))
def Q(f):
    if f is None: return (mpf(0), mpf(0), mpf(0))
    k1, k2, th = f
    c, s = cos(th), sin(th)
    # e1 = (c, s), e2 = (-s, c) in the (t, s) frame
    return (k1*c*c + k2*s*s, (k1-k2)*c*s, k1*s*s + k2*c*c)  # xx, xy, yy
def apart(a, b):
    d = abs(a-b) % pi
    return min(d, pi-d)
bad = amb = n = 0
kinds = {}
for line in open(sys.argv[1]):
    parts = [p.strip() for p in line.split('|')]
    cid, fa, fb, reach, got = parts[0], form(parts[1]), form(parts[2]), mpf(parts[3]), parts[4]
    n += 1
    a, b = Q(fa), Q(fb)
    xx, xy, yy = a[0]-b[0], a[1]-b[1], a[2]-b[2]
    mean = (xx+yy)/2; swing = sqrt(((xx-yy)/2)**2 + xy**2)
    most, least = mean+swing, mean-swing
    radii = [1/max(abs(f[0]), abs(f[1])) for f in (fa, fb) if f is not None]
    arm = min([reach]+radii)
    def cls(x, lever):
        m = abs(x)*lever*lever/2
        if m < ZERO*mpf('0.5'): return 0
        if m > ESC*2: return 1 if x > 0 else -1
        return None
    hi, lo = cls(most, arm), cls(least, arm)
    if hi is None or lo is None:
        # in or near the band at the arm: the reach may still say zero; not held here
        amb += 1; kinds['band'] = kinds.get('band', 0)+1
        if not (got.startswith('Err') or True): pass
        continue
    if (hi, lo) == (0, 0): want = 'Same'
    elif lo > 0: want = 'Clear +'
    elif hi < 0: want = 'Clear -'
    elif (hi, lo) == (1, 0): want = 'Touch +'
    elif (hi, lo) == (0, -1): want = 'Touch -'
    else: want = 'Cross'
    kinds[want] = kinds.get(want, 0)+1
    g = got.split()
    head = ' '.join(g[:2]) if g[0] in ('Clear', 'Touch') else g[0]
    if head != want:
        bad += 1; print('KIND', cid, 'want', want, 'got', got[:80], 'most', mp.nstr(most, 8), 'least', mp.nstr(least, 8), 'arm', mp.nstr(arm, 5)); continue
    # axes: the bearing of the most's axis
    v1 = (xy, most - xx); v2 = (most - yy, xy)
    v = v1 if abs(v1[0])+abs(v1[1]) >= abs(v2[0])+abs(v2[1]) else v2
    if abs(v[0]) + abs(v[1]) == 0:
        continue
    ax_most = atan2(v[1], v[0])
    ax_least = ax_most + pi/2
    if want.startswith('Touch'):
        # they touch along the axis of the extreme that is zero
        line = ax_least if want == 'Touch +' else ax_most
        if swing*arm*arm/2 > ESC and apart(mpf(g[2]), line % pi) > mpf('1e-6'):
            bad += 1; print('LINE', cid, got[:80], 'want', mp.nstr(line % pi, 12))
    if want == 'Cross':
        # q = most*cos^2 + least*sin^2 about the most's axis vanishes at tan^2 = most/(-least)
        ang = atan2(sqrt(most), sqrt(-least))
        want_lines = sorted([(ax_most+ang) % pi, (ax_most-ang) % pi])
        got_lines = [mpf(g[1]), mpf(g[2])]
        d = min(max(apart(got_lines[0], want_lines[0]), apart(got_lines[1], want_lines[1])), max(apart(got_lines[0], want_lines[1]), apart(got_lines[1], want_lines[0])))
        if d > mpf('1e-7'):
            bad += 1; print('LINES', cid, got[:90], 'want', [mp.nstr(x, 12) for x in want_lines], 'err', mp.nstr(d, 4))
        if apart(mpf(g[3]), ax_most % pi) > mpf('1e-6') and swing > 0:
            bad += 1; print('OVER', cid, got[:90], 'want', mp.nstr(ax_most % pi, 12))
    for extra in parts[5:]:
        if 'PARTS' in extra:
            bad += 1; print('BOX', cid, extra, '|', got[:60])
print('cases', n, 'held', n-amb, 'in band', amb, 'bad', bad, kinds)
