import pickle, sys, ref, run, collections, multiprocessing as mp_
def gp(p):
    r = ref.reference(p); return float(r['gap']), float(r['dmin'])
if __name__ == '__main__':
    for f in sys.argv[1:]:
        rows = pickle.load(open(f, 'rb'))
        with mp_.Pool(4) as pool: G = pool.map(gp, [r['p'] for r in rows], chunksize=16)
        for r, (a, b) in zip(rows, G): r['gap'], r['dmin'] = a, b
        pickle.dump(rows, open(f, 'wb'))
        print('==', f); run.judge(rows)
