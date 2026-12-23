"""Drill and end mill sets, as published.

Drills: Irwin Industrial catalog, general purpose HSS jobber length, series
601 (fraction), 811 (number) and 401 (letter). Fraction and number overall
lengths were checked against Chicago-Latrobe and Pro-Edge listings and agree.
Metric drills are DIN 338, from Tenyu Tool's table, checked at 3, 6, 10 and
13 mm against Ruko and at 8 mm against Wuerth.

End mills: Millstar solid carbide catalog, series EIS4 and EMS4 (4 flute, square)
with their long versions, and Boss Hog high speed steel, 4 flute, regular length.

Columns: size, decimal inches, length of cut, overall length, item number.
Drills here have straight shanks, so the shank is the drill size.
"""
from fractions import Fraction as F

IRWIN = 'https://assets.unilogcorp.com/187/ITEM/DOC/Irwin_100000670_Catalog.pdf'
TENYU = 'https://www.tenyutool.com/din338-hss-straight-shank-twist-drill-bit/'
MILLSTAR = 'http://www.millstar.com/MillstarCatalog/solid-carbide-catalog-section.pdf'
BOSS = 'https://www.drillbitwarehouse.com/product/four-flute-single-end-regular-length-high-speed/'

FRACTION = """
1/64 .0156 3/16 3/4 60101
1/32 .0313 1/2 1-3/8 60102
3/64 .0469 3/4 1-3/4 60103
1/16 .0625 7/8 1-7/8 60104
5/64 .0781 1 2 60105
3/32 .0938 1-1/8 2-1/4 60106
7/64 .1094 1-1/2 2-5/8 60107
1/8 .1250 1-5/8 2-3/4 60108
9/64 .1406 1-3/4 2-7/8 60109
5/32 .1563 2 3-1/8 60110
11/64 .1719 2-1/8 3-1/4 60111
3/16 .1875 2-5/16 3-1/2 60112
13/64 .2031 2-7/16 3-5/8 60113
7/32 .2188 2-1/2 3-3/4 60114
15/64 .2344 2-5/8 3-7/8 60115
1/4 .2500 2-3/4 4 60116
17/64 .2656 2-7/8 4-1/8 60117
9/32 .2813 2-15/16 4-1/4 60118
19/64 .2969 3-1/16 4-3/8 60119
5/16 .3125 3-3/16 4-1/2 60120
21/64 .3281 3-5/16 4-5/8 60121
11/32 .3438 3-7/16 4-3/4 60122
23/64 .3594 3-1/2 4-7/8 60123
3/8 .3750 3-5/8 5 60124
25/64 .3906 3-3/4 5-1/8 60125
13/32 .4063 3-7/8 5-1/4 60126
27/64 .4219 3-15/16 5-3/8 60127
7/16 .4375 4-1/16 5-1/2 60128
29/64 .4531 4-3/16 5-5/8 60129
15/32 .4688 4-5/16 5-3/4 60130
31/64 .4844 4-3/8 5-7/8 60131
1/2 .5000 4-1/2 6 60132
"""
NUMBER = """
1 .2280 2-5/8 3-7/8 80101
2 .2210 2-5/8 3-7/8 80102
3 .2130 2-1/2 3-3/4 80103
4 .2090 2-1/2 3-3/4 80104
5 .2055 2-1/2 3-3/4 80105
6 .2040 2-1/2 3-3/4 80106
7 .2010 2-7/16 3-5/8 80107
8 .1990 2-7/16 3-5/8 80108
9 .1960 2-7/16 3-5/8 80109
10 .1935 2-7/16 3-5/8 80110
11 .1910 2-5/16 3-1/2 80111
12 .1890 2-5/16 3-1/2 80112
13 .1850 2-5/16 3-1/2 80113
14 .1820 2-3/16 3-3/8 80114
15 .1800 2-3/16 3-3/8 80115
16 .1770 2-3/16 3-3/8 80116
17 .1730 2-3/16 3-3/8 80117
18 .1695 2-1/8 3-1/4 80118
19 .1660 2-1/8 3-1/4 80119
20 .1610 2-1/8 3-1/4 80120
21 .1590 2-1/8 3-1/4 80121
22 .1570 2 3-1/8 80122
23 .1540 2 3-1/8 80123
24 .1520 2 3-1/8 80124
25 .1495 1-7/8 3 80125
26 .1470 1-7/8 3 80126
27 .1440 1-7/8 3 80127
28 .1405 1-3/4 2-7/8 80128
29 .1360 1-3/4 2-7/8 80129
30 .1285 1-5/8 2-3/4 80130
31 .1200 1-5/8 2-3/4 80131
32 .1160 1-5/8 2-3/4 80132
33 .1130 1-1/2 2-5/8 80133
34 .1110 1-1/2 2-5/8 80134
35 .1100 1-1/2 2-5/8 80135
36 .1065 1-7/16 2-1/2 80136
37 .1040 1-7/16 2-1/2 80137
38 .1015 1-7/16 2-1/2 80138
39 .0995 1-3/8 2-3/8 80139
40 .0980 1-3/8 2-3/8 80140
41 .0960 1-3/8 2-3/8 80141
42 .0935 1-1/8 2-1/4 80142
43 .0890 1-1/8 2-1/4 80143
44 .0860 1-1/8 2-1/8 80144
45 .0820 1-1/8 2-1/8 80145
46 .0810 1-1/8 2-1/8 80146
47 .0785 1 2 80147
48 .0760 1 2 80148
49 .0730 1 2 80149
50 .0700 1 2 80150
51 .0670 1 2 80151
52 .0635 7/8 1-7/8 80152
53 .0595 7/8 1-7/8 80153
54 .0550 7/8 1-7/8 80154
55 .0520 7/8 1-7/8 80155
56 .0465 3/4 1-3/4 80156
57 .0430 3/4 1-3/4 80157
58 .0420 11/16 1-5/8 80158
59 .0410 11/16 1-5/8 80159
60 .0400 11/16 1-5/8 80160
61 .0390 11/16 1-5/8 80161
62 .0380 5/8 1-1/2 80162
63 .0370 5/8 1-1/2 80163
64 .0360 5/8 1-1/2 80164
65 .0350 5/8 1-1/2 80165
66 .0330 1/2 1-3/8 80166
67 .0320 1/2 1-3/8 80167
68 .0310 1/2 1-3/8 80168
69 .0292 1/2 1-3/8 80169
70 .0280 3/8 1-1/4 80170
71 .0260 3/8 1-1/4 80171
72 .0250 5/16 1-1/8 80172
73 .0240 5/16 1-1/8 80173
74 .0225 1/4 1 80174
75 .0210 1/4 1 80175
76 .0200 3/16 7/8 80176
77 .0180 3/16 7/8 80177
78 .0160 3/16 7/8 80178
79 .0145 1/8 3/4 80179
80 .0135 1/8 3/4 80180
"""
LETTER = """
A .2340 2-5/8 3-7/8 40101
B .2380 2-3/4 4 40102
C .2420 2-3/4 4 40103
D .2460 2-3/4 4 40104
E .2500 2-3/4 4 40105
F .2570 2-7/8 4-1/8 40106
G .2610 2-7/8 4-1/8 40107
H .2660 2-7/8 4-1/8 40108
I .2720 2-7/8 4-1/8 40109
J .2770 2-7/8 4-1/8 40110
K .2810 2-15/16 4-1/4 40111
L .2900 2-15/16 4-1/4 40112
M .2950 3-1/16 4-3/8 40113
N .3020 3-1/16 4-3/8 40114
O .3160 3-3/16 4-1/2 40115
P .3230 3-5/16 4-5/8 40116
Q .3320 3-7/16 4-3/4 40117
R .3390 3-7/16 4-3/4 40118
S .3480 3-1/2 4-7/8 40119
T .3580 3-1/2 4-7/8 40120
U .3680 3-5/8 5 40121
V .3770 3-5/8 5 40122
W .3860 3-3/4 5-1/8 40123
X .3970 3-3/4 5-1/8 40124
Y .4040 3-7/8 5-1/4 40125
Z .4130 3-7/8 5-1/4 40126
"""
# Diameter, length of cut, overall length.
DIN338 = """
1.0 12 34
1.5 20 43
2.0 24 49
2.5 30 57
3.0 33 61
3.2 36 65
3.5 39 70
4.0 43 75
4.2 43 75
4.5 47 80
4.8 52 86
5.0 52 86
5.2 52 86
5.5 57 93
6.0 57 93
6.5 63 101
7.0 69 109
7.5 69 109
8.0 75 117
8.5 75 117
9.0 81 125
9.5 81 125
10.0 87 133
10.5 87 133
11.0 94 142
11.5 94 142
12.0 101 151
12.5 101 151
13.0 101 151
"""
# Size, shank, length of cut, overall length, item number.
EIS4 = """
1/32 .125 .094 1.5 EIS4-031
1/16 .125 .250 1.5 EIS4-062
3/32 .125 .375 1.5 EIS4-093
1/8 .125 .500 1.5 EIS4-0125
3/16 .187 .625 2 EIS4-0187
1/4 .250 .750 2.5 EIS4-0250
5/16 .312 .750 2.5 EIS4-0312
3/8 .375 .875 2.5 EIS4-0375
7/16 .437 .875 2.5 EIS4-0437
1/2 .500 1.250 3 EIS4-0500
5/8 .625 1.250 3.5 EIS4-0625
3/4 .750 1.500 4 EIS4-0750
7/8 .875 1.500 4 EIS4-0875
"""
EIS4LL = """
1/8 .125 .625 2 EIS4-0125-LL
3/16 .187 1 3 EIS4-0187-LL
1/4 .250 1 3 EIS4-0250-LL
5/16 .312 1 3 EIS4-0312-LL
3/8 .375 1 4 EIS4-0375-LL
7/16 .437 1 4 EIS4-0437-LL
1/2 .500 1.5 4 EIS4-0500-LL
5/8 .625 2 6 EIS4-0625-LL
3/4 .750 2 6 EIS4-0750-LL
1 1 2 6 EIS4-1000-LL
"""
EMS4 = """
3 3 12 38 EMS4-03
4 4 14 50 EMS4-04
6 6 19 63 EMS4-06
8 8 22 63 EMS4-08
10 10 25 63 EMS4-10
12 12 25 76 EMS4-12
16 16 38 92 EMS4-16
20 20 38 101 EMS4-20
"""
EMS4LL = """
3 3 16 50 EMS4-03-LL
4 4 20 76 EMS4-04-LL
6 6 25 76 EMS4-06-LL
8 8 25 76 EMS4-08-LL
10 10 25 101 EMS4-10-LL
12 12 25 101 EMS4-12-LL
16 16 50 152 EMS4-16-LL
20 20 50 152 EMS4-20-LL
"""
HSS4 = """
1/8 3/8 3/8 2-5/16 EM-HS4FSE18
3/16 3/8 1/2 2-3/8 EM-HS4FSE316
1/4 3/8 5/8 2-1/2 EM-HS4FSE14
5/16 3/8 3/4 2-1/2 EM-HS4FSE516
3/8 3/8 3/4 2-1/2 EM-HS4FSE38
7/16 3/8 3/4 2-1/2 EM-HS4FSE716
1/2 1/2 1-1/4 3-1/4 EM-HS4FSE12
5/8 5/8 1-5/8 3-3/4 EM-HS4FSE58
3/4 3/4 1-5/8 3-7/8 EM-HS4FSE34
1 3/4 1-7/8 4-1/8 EM-HS4FSE1
"""


def inches(t):
    whole, _, rest = t.rpartition('-')
    return float(F(rest)) + int(whole or 0)


lines = lambda t: [l.split() for l in t.strip().splitlines()]


def drills(text, name=lambda s: s):
    out = []
    for size, dia, flute, length, pn in lines(text):
        # A fraction is exact; its printed decimal is rounded.
        d = inches(size) if '/' in size else float(dia)
        assert abs(d - float(dia)) < 1e-4, (size, dia)
        assert inches(flute) < inches(length), size
        out.append(dict(size=name(size), pn=pn, dims=dict(shank=round(d * 25.4, 4), length=round(inches(length) * 25.4, 4), flute=round(inches(flute) * 25.4, 4)),
                        printed=dict(shank=dia, length=length, flute=flute)))
    return sorted(out, key=lambda r: r['dims']['shank'])


def mills(text, scale):
    out = []
    for size, shank, flute, length, pn in lines(text):
        assert inches(flute) < inches(length), size
        out.append(dict(size=size, pn=pn, dims=dict(shank=round(inches(shank) * scale, 4), length=round(inches(length) * scale, 4), flute=round(inches(flute) * scale, 4)),
                        printed=dict(shank=shank, length=length, flute=flute)))
    return out


def sets():
    make = lambda id, name, maker, cutter, system, source, rows: dict(id=id, kind='cutter', cutter=cutter, name=name, maker=maker, points=0, drive=0, system=system, source=source, read='2026-12-23', rows=rows)
    fraction, number, letter = drills(FRACTION), drills(NUMBER, lambda s: '#' + s), drills(LETTER)
    assert (len(fraction), len(number), len(letter)) == (32, 80, 26)
    din = [dict(size=f'{float(d):g}', pn='', dims=dict(shank=float(d), length=float(l), flute=float(f)), printed=dict(shank=d, length=l, flute=f)) for d, f, l in lines(DIN338)]
    return [
        make('mill-carbide-inch', 'End mills, carbide, inch', 'Millstar', 'mill', 'in', MILLSTAR, mills(EIS4, 25.4)),
        make('mill-carbide-inch-long', 'End mills, carbide long, inch', 'Millstar', 'mill', 'in', MILLSTAR, mills(EIS4LL, 25.4)),
        make('mill-hss-inch', 'End mills, high speed steel, inch', 'Boss Hog', 'mill', 'in', BOSS, mills(HSS4, 25.4)),
        make('mill-carbide-metric', 'End mills, carbide, metric', 'Millstar', 'mill', 'mm', MILLSTAR, mills(EMS4, 1)),
        make('mill-carbide-metric-long', 'End mills, carbide long, metric', 'Millstar', 'mill', 'mm', MILLSTAR, mills(EMS4LL, 1)),
        make('drill-fraction', 'Drills, fraction, 1/16 to 1/2', 'Irwin', 'drill', 'in', IRWIN, fraction[3:]),
        make('drill-number', 'Drills, number, #1 to #60', 'Irwin', 'drill', 'in', IRWIN, number[20:]),
        make('drill-number-small', 'Drills, number, #61 to #80', 'Irwin', 'drill', 'in', IRWIN, number[:20]),
        make('drill-letter', 'Drills, letter, A to Z', 'Irwin', 'drill', 'in', IRWIN, letter),
        make('drill-metric', 'Drills, metric, 1 to 13 mm', 'Tenyu Tool, DIN 338', 'drill', 'mm', TENYU, din),
    ]


if __name__ == '__main__':
    # Puts these sets into an existing tools.json: python tools/cutters.py core/data/tools.json
    import json, sys
    old = json.load(open(sys.argv[1], encoding='utf-8'))
    json.dump([s for s in old if s['kind'] != 'cutter'] + sets(), open(sys.argv[1], 'w', encoding='utf-8', newline='\n'), separators=(',', ':'))
    for s in sets():
        print(s['id'], len(s['rows']), s['rows'][0]['size'], 'to', s['rows'][-1]['size'])
