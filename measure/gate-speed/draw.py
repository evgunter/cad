import json,random
S='<scratch>/'
def names(p): return set(json.load(open(p))['rust-suites']['sweep::all']['testcases'])
c=sorted(names(S+'list-gmain.json')&names(S+'list-gnew.json')); random.seed(20261223); random.shuffle(c)
open(S+'sample.txt','w').write('\n'.join(c[:300])+'\n'); print(len(c))
