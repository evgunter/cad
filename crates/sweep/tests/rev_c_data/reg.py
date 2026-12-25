"""shrink: drop pieces while head refuses and base right. args expr"""
import sys
from run import *; from oracle import *; import gen
def test(L):
    open('s/shr.tsv','w').write('\n'.join('%d\t%s'%(i,e) for i,e in enumerate(L))+'\n')
    h,b=go('head','s/shr.tsv'),go('base','s/shr.tsv')
    return [(judge(h[str(i)],want(e)),judge(b[str(i)],want(e)),h[str(i)][0],e) for i,e in enumerate(L)]
e=parse(toks(sys.argv[1])); a=[e[1]] if e[1][0]=='b' else e[1][1:]; b=[e[2]] if e[2][0]=='b' else e[2][1:]
L=[]
import itertools
for k in range(1,len(b)+1):
    for c in itertools.permutations(b,k): L.append('(%s %s %s)'%(e[0],show(e[1]),gen.asm([show(x) for x in c])))
for r in test(L): print(r[0],r[1],r[3],r[2][:330] if r[0]!='RIGHT' else '')
