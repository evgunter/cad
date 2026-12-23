import gapform as g, ref, collections, time, sys, pickle, multiprocessing as mp_
def one(p):
    v, info = g.sweep(p)
    z60 = None
    r = ref.reference(p)
    return dict(p=p, v=v, info=info, z60=z60, gap=float(r['gap']), dmin=float(r['dmin']))
def judge(rows, out=sys.stdout):
    c = collections.Counter(); cost = collections.defaultdict(list)
    for r in rows:
        p = r['p']; z, e, k = p.zero, p.esc, (p.kind, '%.0e' % p.zero)
        c[k + ('today %s -> new %s' % (p.today, r['v']),)] += 1
        cost[k].append(r['info']['reads'])
        gp = r['gap']
        truth = 'Z' if gp <= z else ('T' if gp >= e else 'band')
        for who, v in (('new', r['v']), ('today', p.today)):
            if v == 'T' and truth != 'T': c[k + ('%s WRONG: transverse, a critical value %s' % (who, 'inside zero' if truth == 'Z' else 'in the band'),)] += 1
            if v == 'Z' and truth == 'T': c[k + ('%s: tangent, no critical value within esc' % who,)] += 1
            if v == 'Z' and truth == 'band': c[k + ('%s: tangent, nearest critical value in (zero, esc)' % who,)] += 1
            if v == 'U' and truth == 'T': c[k + ('%s undecided past the band' % who,)] += 1
            if v == 'U' and truth == 'Z': c[k + ('%s undecided inside zero' % who,)] += 1
    for k in sorted(c): print(k, c[k], file=out)
    for k in sorted(cost):
        v = sorted(cost[k]); print(k, 'poses', len(v), 'reads median', v[len(v)//2], 'mean', sum(v)/len(v), file=out)
if __name__ == '__main__':
    files = sys.argv[2:]; tag = sys.argv[1]
    P = g.load(files); t = time.time()
    with mp_.Pool(4) as pool: rows = pool.map(one, P, chunksize=8)
    print('time', time.time() - t, 'poses', len(P))
    pickle.dump(rows, open('rows_%s.pkl' % tag, 'wb'))
    judge(rows)
