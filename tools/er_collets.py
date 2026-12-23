"""ER collet sets by grip size, as published.

Sets and grip sizes: Techniks catalog 1132, pages 50 to 53. Its set tables give
a range and a piece count, and every set below matches both. ER8 and ER50 inch
have no set, so those list every collet sold. ER50 metric is printed as "6 -
34mm by 2 mm, 17 pieces", which only the individual listings explain: 6 to 10
by 1, then 12 to 34 by 2.

Outside sizes: Techniks, except ER25 length, where ISCAR prints 35 mm against
34. The longer one is used so the pocket always clears.
"""
from fractions import Fraction as F

SOURCE = 'https://www.marssupply.com/userfiles/AD/documents/TECHNIKS_1132_0000_Catalog.pdf'
BODY = {8: (8.5, 13), 11: (11.5, 18), 16: (17, 27.5), 20: (21, 31.5), 25: (26, 35), 32: (33, 40), 40: (41, 46), 50: (52, 60)}
span = lambda a, b, s=1: [a + s * i for i in range(round((b - a) / s) + 1)]
METRIC = {8: span(1, 5, .5), 11: span(1, 7, .5), 16: span(1, 10), 20: span(2, 13), 25: span(2, 16), 32: span(3, 20), 40: span(4, 26), 50: span(6, 10) + span(12, 34, 2)}
parts = lambda a, b, n: [F(i, n) for i in range(a, b + 1)]
INCH = {8: [F(1, 16), F(1, 8), F(3, 16)], 11: parts(2, 8, 32), 16: parts(3, 12, 32), 20: parts(5, 16, 32), 25: parts(5, 20, 32), 32: parts(7, 24, 32),
        40: [f for f in parts(2, 16, 16) if f not in (F(13, 16), F(15, 16))], 50: [F(1, 2), F(5, 8), F(3, 4), F(7, 8), F(1), F(5, 4)]}
PIECES = {'mm': {8: 9, 11: 13, 16: 10, 20: 12, 25: 15, 32: 18, 40: 23, 50: 17}, 'in': {11: 7, 16: 10, 20: 12, 25: 16, 32: 18, 40: 13}}


def name(v):
    if not isinstance(v, F):
        return f'{v:g}'
    whole, rest = divmod(v, 1)
    return '-'.join(str(x) for x in (whole, rest) if x)


def sets():
    out = []
    for n, (od, length) in BODY.items():
        for system, sizes in (('mm', METRIC[n]), ('in', INCH[n])):
            assert PIECES[system].get(n, len(sizes)) == len(sizes), (n, system)
            code = f'{n:02d}'
            out.append(dict(id=f'er{n}-' + ('metric' if system == 'mm' else 'inch'), kind='collet', series=f'ER{n}',
                            name=f'ER{n}, ' + ('metric' if system == 'mm' else 'inch'), maker='Techniks', points=0, drive=0, system=system,
                            source=SOURCE, read='2026-12-23',
                            rows=[dict(size=name(v), pn=f'042{code}-' + (name(v) if system == 'in' else f'{v:04.1f}' if v % 1 or n in (8, 11) else f'{v:02.0f}'),
                                       dims=dict(od=od, length=length), printed={}) for v in sizes]))
    return out


if __name__ == '__main__':
    # Puts these sets into an existing tools.json: python tools/er_collets.py core/data/tools.json
    import json, sys
    old = json.load(open(sys.argv[1], encoding='utf-8'))
    json.dump([s for s in old if s['kind'] != 'collet'] + sets(), open(sys.argv[1], 'w', encoding='utf-8', newline='\n'), separators=(',', ':'))
