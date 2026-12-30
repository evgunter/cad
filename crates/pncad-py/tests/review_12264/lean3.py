exec(open("lean2.py").read().split("import itertools")[0])
for o,t in ((0,3),(3,0),(3,3),(13,10),(46,44),(45,45),(10,10.0000001),(10,-10),(-10,10),(10,170),(5e-9*57.3,10),(1e-8*57.3,10),(1e-6*57.3,2e-6*57.3),(1e-9*57.3*.5,1e-9*57.3*.4),(0,60),(2,87)):
    try: go(o,t)
    except Exception as e: print(o,t,type(e).__name__,str(e)[:200])
