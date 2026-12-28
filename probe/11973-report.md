# Review of PR 11973 at 57a2ec3b2f9' in l:
      def walk(o):
          global best
          if isinstance(o,str):
              if '# Review of PR 11973 at 57a2ec3b2f9' in o and 'worth keeping for the M2 row' in o: best=o
          elif isinstance(o,dict): [walk(v) for v in o.values()]
          elif isinstance(o,list): [walk(v) for v in o]
      walk(json.loads(l))
i=best.index('# Review of PR 11973'); j=best.index('worth keeping for the M2 row.
