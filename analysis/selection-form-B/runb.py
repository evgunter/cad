import breakers, run, gapform as g, sys, pickle, time, collections, multiprocessing as mp_
def genone(a): return breakers.gen(*a)
def one(p):
    r = run.one(p)
    r['tag'] = p.tag
    return r
if __name__ == '__main__':
    eps = float(sys.argv[1]); t = time.time()
    with mp_.Pool(4) as pool:
        P = sum(pool.map(genone, [(eps, s, 3) for s in (11, 12, 13, 14)]), [])
        print('poses', len(P), time.time() - t, flush=True)
        rows = pool.map(one, P, chunksize=8)
    pickle.dump(rows, open('brk_%g.pkl' % eps, 'wb'))
    print('time', time.time() - t)
    run.judge(rows)
    c = collections.Counter()
    for r in rows:
        p = r['p']; fam = r['tag'].split(' k=')[0].split(' dt=')[0].split(' theta')[0].split(' tilt')[0].split(' far')[0].split(',')[0]
        gp = r['gap']; truth = 'Z' if gp <= p.zero else ('T' if gp >= p.esc else 'band')
        c[(p.kind, fam, 'far' in r['tag'], 'truth ' + truth, 'new ' + r['v'])] += 1
    for k in sorted(c): print(k, c[k])
