from lib import ask
import glob
for f,ts in [('deleted',['abc','b','ab','cba']),('point',['abc','b']),('sliver',['abc']),('swapblank',['abc']),('swapblank_wide',['abc']),('swapblank_one',['abc','b']),('nest1',['ab']),('nest2',['ab']),('nest3',['ab']),('ring',['ab']),('nocap',['a','H']),('null',['a\U0001d159','a\u2800a','a\U00016fe4','a\ufffc','a b','a\0','a\tb','\t']),('filler',['a\u115f','\u200b','a\u3164a','a\u200b','\u180ea']),('cff1000',['a']),('cff_mix',['a']),('cff_mix2',['a']),('cff_slant',['a']),('bomb10',['b']),('bomb16',['b']),('bomb20',['b']),('bomb30',['b'])]:
    p=glob.glob(f'fonts/{f}.*')[0]
    for t in ts:
        a=ask([(p,t)])[0]
        print(f,ascii(t),a['ms'],'ms',a.get('err') or (a['cap'],[(g[0],g[1],len(g[4]),str(g[4])[:110]) for g in a['glyphs']]))
