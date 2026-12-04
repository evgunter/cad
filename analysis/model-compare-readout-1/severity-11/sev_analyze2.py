"""Unblind the raters' grades and ranks against key2 (11 units, 2 groups x 4 raters)."""
import json, sys, random, statistics as st, os
S = sys.argv[1]
G = {'MAJOR': 3, 'MINOR': 2, 'NOTE': 1, 'STYLE': 0}
key = json.load(open(f'{S}/key2.json'))['units']
mk = json.load(open(f'{S}/master_key2.json'))
master, uname, groups = mk['master'], mk['unit_names'], mk['groups']
RMODEL = json.load(open(f'{S}/rater_models.json'))          # {"g1-rater0": "Opus", ...}
krow = {(u, r['row']): r for u, rs in key.items() for r in rs}
gof = {u: g for g, us in groups.items() for u in us}
rat = {k: json.load(open(f'{S}/{k}/ratings.json')) for k in RMODEL}
SRC = ['Fable only', 'both', 'Opus only']

items = []
for oid, m in master.items():
    u, row = m['unit'], m['row']; k = krow[(u, row)]; pr = uname[u]
    rs = [r for r in RMODEL if r.startswith(gof[u])]
    grades = {r: G[rat[r][pr]['grades'][oid]] for r in rs}
    pcts = {r: rat[r][pr]['rank'].index(oid) / (len(rat[r][pr]['rank']) - 1) for r in rs}
    acts = {r: rat[r][pr]['act'][oid] == 'yes' for r in rs}
    by = lambda d, mdl: st.mean([d[r] for r in rs if RMODEL[r] == mdl])
    items.append(dict(id=oid, unit=u, row=row, src=k['src'],
                      lab_f=k['label_fable'] if k['src'] != 'Opus only' else None,
                      lab_o=k['label_opus'] if k['src'] != 'Fable only' else None,
                      grade=st.mean(grades.values()), pct=st.mean(pcts.values()), act=st.mean(acts.values()),
                      grade_by={m_: by(grades, m_) for m_ in sorted(set(RMODEL.values()))},
                      pct_by={m_: by(pcts, m_) for m_ in sorted(set(RMODEL.values()))},
                      grades=grades, pcts=pcts))
UNITS = list(key)
out = {'n_units': len(UNITS), 'n_items': len(items), 'rater_models': RMODEL}
for s in SRC:
    I = [i for i in items if i['src'] == s]
    out[s] = dict(n=len(I), mean_grade=round(st.mean(i['grade'] for i in I), 2),
                  mean_grade_by_rater_model={m_: round(st.mean(i['grade_by'][m_] for i in I), 2) for m_ in I[0]['grade_by']},
                  mean_rank_pct=round(st.mean(i['pct'] for i in I), 3),
                  share_bottom_third=round(sum(i['pct'] > 2 / 3 for i in I) / len(I), 3),
                  share_top_third=round(sum(i['pct'] < 1 / 3 for i in I) / len(I), 3),
                  act_share=round(st.mean(i['act'] for i in I), 3),
                  consensus_grade_counts={g: sum(1 for i in I if round(i['grade']) == v) for g, v in G.items()})

def perm(metric, a='Fable only', b='Opus only', N=20000):
    rng = random.Random(7)
    def diff(lab):
        return st.mean([i[metric] for i, l in zip(items, lab) if l == a]) - st.mean([i[metric] for i, l in zip(items, lab) if l == b])
    base = [i['src'] for i in items]; obs = diff(base); cnt = 0
    idxs = {u: [j for j, i in enumerate(items) if i['unit'] == u and i['src'] in (a, b)] for u in UNITS}
    for _ in range(N):
        lab = list(base)
        for u, idx in idxs.items():
            vals = [lab[j] for j in idx]; rng.shuffle(vals)
            for j, v in zip(idx, vals): lab[j] = v
        if abs(diff(lab)) >= abs(obs) - 1e-12: cnt += 1
    return dict(observed=round(obs, 3), p_two_sided=round(cnt / N, 4))

def boot(metric, a='Fable only', b='Opus only', B=4000):
    """Two-stage bootstrap: resample units, then findings within each drawn unit, by source."""
    rng = random.Random(11)
    by = {u: {s: [i[metric] for i in items if i['unit'] == u and i['src'] == s] for s in (a, b)} for u in UNITS}
    def diff(us, resample):
        A, Bv = [], []
        for u in us:
            x, y = by[u][a], by[u][b]
            if resample: x = [rng.choice(x) for _ in x] if x else x; y = [rng.choice(y) for _ in y] if y else y
            A += x; Bv += y
        return st.mean(A) - st.mean(Bv)
    ds = sorted(diff([rng.choice(UNITS) for _ in UNITS], True) for _ in range(B))
    return dict(est=round(diff(UNITS, False), 3), lo=round(ds[int(.05 * B)], 3), hi=round(ds[int(.95 * B)], 3))

out['tests'] = {f'{m} {a} minus Opus only': dict(permutation=perm(m, a), two_stage_bootstrap_90=boot(m, a))
                for m in ('grade', 'pct', 'act') for a in ('Fable only', 'both')}

# per unit
pu = {}
for u in UNITS:
    I = [i for i in items if i['unit'] == u]
    row = dict(n=len(I))
    for s in SRC:
        J = [i for i in I if i['src'] == s]
        row[s] = dict(n=len(J), grade=round(st.mean(i['grade'] for i in J), 2) if J else None,
                      bottom_third=round(sum(i['pct'] > 2 / 3 for i in J) / len(J), 2) if J else None)
    pu[u] = row
out['per unit'] = pu

# own-model favouritism: does each rater model grade its own model's unilateral findings higher?
fav = {}
for m_ in sorted(set(RMODEL.values())):
    fav[f'{m_} raters'] = {s: round(st.mean(i['grade_by'][m_] for i in items if i['src'] == s), 2) for s in SRC}
    fav[f'{m_} raters'].update({f'pct {s}': round(st.mean(i['pct_by'][m_] for i in items if i['src'] == s), 3) for s in SRC})
out['by rater model'] = fav

harsh = {}
for side, lk in (('Fable', 'lab_f'), ('Opus', 'lab_o')):
    for scope in ('unilateral', 'bilateral', 'all'):
        I = [i for i in items if i[lk] in G and (scope == 'all' or (scope == 'bilateral') == (i['src'] == 'both'))]
        harsh[f'{side} reviewer, {scope}'] = dict(n=len(I), own_label_mean=round(st.mean(G[i[lk]] for i in I), 2),
                                                  blind_grade_mean=round(st.mean(i['grade'] for i in I), 2),
                                                  inflation=round(st.mean(G[i[lk]] - i['grade'] for i in I), 2))
    I = [i for i in items if i[lk] == 'MAJOR']
    harsh[f'{side} MAJORs: blind grade'] = dict(n=len(I), mean=round(st.mean(i['grade'] for i in I), 2),
                                                 share_blind_major=round(sum(i['grade'] >= 2.5 for i in I) / len(I), 2),
                                                 share_blind_minor_or_above=round(sum(i['grade'] >= 1.5 for i in I) / len(I), 2))
out['harshness (own label minus blind consensus; MAJOR=3 .. STYLE=0)'] = harsh

bl = [i for i in items if i['src'] == 'both' and i['lab_f'] in G and i['lab_o'] in G]
out['bilateral, labelled by both'] = dict(
    n=len(bl), fable_higher=sum(G[i['lab_f']] > G[i['lab_o']] for i in bl), opus_higher=sum(G[i['lab_o']] > G[i['lab_f']] for i in bl),
    same=sum(G[i['lab_o']] == G[i['lab_f']] for i in bl),
    fable_abs_err=round(st.mean(abs(G[i['lab_f']] - i['grade']) for i in bl), 2), opus_abs_err=round(st.mean(abs(G[i['lab_o']] - i['grade']) for i in bl), 2),
    fable_signed=round(st.mean(G[i['lab_f']] - i['grade'] for i in bl), 2), opus_signed=round(st.mean(G[i['lab_o']] - i['grade'] for i in bl), 2))

# MAJOR-level coverage: findings the blind consensus grades MAJOR, by who raised them
bm = [i for i in items if i['grade'] >= 2.5]
out['blind-consensus MAJORs (mean grade >= 2.5) by who raised them'] = {s: sum(i['src'] == s for i in bm) for s in SRC}

def spearman(a, b):
    n = len(a); ra = {x: i for i, x in enumerate(a)}; rb = {x: i for i, x in enumerate(b)}
    return 1 - 6 * sum((ra[x] - rb[x]) ** 2 for x in a) / (n * (n * n - 1))
sp = []
for u in UNITS:
    rs = [r for r in RMODEL if r.startswith(gof[u])]
    for x in rs:
        for y in rs:
            if x < y: sp.append(spearman(rat[x][uname[u]]['rank'], rat[y][uname[u]]['rank']))
out['rater agreement: Spearman on ranks, min / median / max'] = [round(min(sp), 2), round(st.median(sp), 2), round(max(sp), 2)]
out['grade agreement: all four within one grade'] = round(sum(max(i['grades'].values()) - min(i['grades'].values()) <= 1 for i in items) / len(items), 3)
json.dump(dict(summary=out, items=items), open(f'{S}/sev_results2.json', 'w'), indent=1)
print(json.dumps(out, indent=1))
