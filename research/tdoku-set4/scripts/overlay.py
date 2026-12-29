"""Reconstruct legacy candidates and enumerate every single-digit template at POM steps."""
import csv
import re
import sys
from itertools import groupby

grids = dict(map(str.split,sys.stdin))
peers = [{j for j in range(81) if i//9==j//9 or i%9==j%9 or
          (i//27,i%9//3)==(j//27,j%9//3)} for i in range(81)]


def initial(puzzle):
    return [set('123456789')-{puzzle[j] for j in peers[i]} if c=='0' else {c}
            for i,c in enumerate(puzzle)]


def templates(options,digit):
    allowed = [[9*r+c for c in range(9) if digit in options[9*r+c]] for r in range(9)]

    def visit(path,cols,boxes):
        if len(path)==9:
            yield path
            return
        for i in allowed[len(path)]:
            c,b = i%9,(i//27)*3+i%9//3
            if c not in cols and b not in boxes:
                yield from visit(path+[i],cols|{c},boxes|{b})

    return list(visit([],set(),set()))


with open('data/legacy.csv') as f:
    for (i,mode),steps in groupby(csv.DictReader(f),lambda r:(r['id'],r['mode'])):
        grid = list(grids[i])
        candidates = initial(grid)
        for number,step in enumerate(steps,1):
            assert int(step['step'])==number
            for action in step['changes'].split():
                r,c,d = re.fullmatch(r'r([1-9])c([1-9])=([1-9])',action).groups()
                q = 9*(int(r)-1)+int(c)-1
                assert grid[q]=='0' and d in candidates[q]
                if step['technique']=='pom':
                    valid = templates(candidates,d)
                    assert valid and step['action']=='eliminate' and all(q not in p for p in valid)
                    print(i,number,action,len(valid),'templates, zero support')
                if step['action']=='fill':
                    grid[q] = d
                    for j in peers[q]-{q}:
                        candidates[j].discard(d)
                    candidates[q] = {d}
                else:
                    assert step['action']=='eliminate'
                    candidates[q].remove(d)
                assert all(candidates)
        assert ('0' in grid)==(mode=='ablated')
