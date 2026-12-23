import pickle, move, sys, random, collections, multiprocessing as mp_
def one(a):
    f, i = a; r = pickle.load(open(f + '.pkl', 'rb'))[i]; p = r['p']
    return (f, i, p.kind, r.get('tag', ''), min(move.least_move(p), float(r['gap'])) / p.zero, float(r['gap']) / p.zero)
if __name__ == '__main__':
    cand = [c for c in pickle.load(open('cand.pkl', 'rb')) if '1e-12' not in c[0]]
    random.seed(4); random.shuffle(cand); by = collections.Counter(); pick = []
    for f, i in cand:
        k = f.split('_')[0]
        if by[k] < 420: by[k] += 1; pick.append((f, i))
    print(len(cand), by, flush=True)
    with mp_.Pool(4) as pool: out = pool.map(one, pick, chunksize=4)
    pickle.dump(out, open('movecand.pkl', 'wb'))
