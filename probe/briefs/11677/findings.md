# Review of PR 11677 at 9bfb2063537' in l:
      def walk(o):
          global best
          if isinstance(o,str):
              if '# Review of PR 11677 at 9bfb2063537' in o and 'What I ran, and what I only read' in o:
                  best=o
          elif isinstance(o,dict): [walk(v) for v in o.values()]
          elif isinstance(o,list): [walk(v) for v in o]
      walk(json.loads(l))
s=best[best.index('# Review of PR 11677'):]
k=s.index('its target directory.
