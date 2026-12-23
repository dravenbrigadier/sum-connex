#!/usr/bin/env python3
"""Trasforma i caratteri originali dei terminali, punto per punto, in ui/fonts/<nome>.woff2.
Ogni punto del carattere diventa un rettangolo con le proporzioni che aveva sullo schermo 4:3
(80 colonne per 25 o 24 righe), quindi le lettere sono alte e strette come allora.
Serve anche tools/cornici.py, per linee e blocchi che la ROM non aveva.
Uso: python3 tools/rom.py MDA9.F14 14 9 11 mda         ROM IBM: 256 segni da 8 punti, codifica CP437
     python3 tools/rom.py Glass_TTY_VT220.ttf 10 10 8 vt220   DEC VT220
Argomenti: file, righe per segno, colonne della cella, righe sopra la linea di base, nome."""
import sys
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

path, rows, cols, base, name = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5]
G = {}  # codice Unicode -> righe di bit
LOW = " ☺☻♥♦♣♠•◘○◙♂♀♪♫☼►◄↕‼¶§▬↨↑↓→←∟↔▲▼"
if path.lower().endswith(".ttf"):
    from fontTools.ttLib import TTFont
    from PIL import Image, ImageDraw, ImageFont
    f, cm = ImageFont.truetype(path, 20, layout_engine=ImageFont.Layout.BASIC), TTFont(path).getBestCmap()
    for c in cm:
        if c < 32 or 0x300 <= c < 0x400: continue
        im = Image.new("L", (cols, 20)); ImageDraw.Draw(im).text((0, 16), chr(c), font=f, fill=255, anchor="ls")
        G[c] = [[im.getpixel((x, y * 2)) > 127 or im.getpixel((x, y * 2 + 1)) > 127 for x in range(cols)] for y in range(rows)]
else:
    d = open(path, "rb").read()
    for i in range(256):
        u = ord(LOW[i]) if i < 32 else 0x2302 if i == 127 else ord(bytes([i]).decode("cp437"))
        g = []
        for b in d[i * rows:(i + 1) * rows]:
            r = [bool(b >> (7 - x) & 1) for x in range(8)]
            # La scheda ripeteva l'ottava colonna solo per le linee, per farle toccare
            if cols == 9: r.append(r[7] if 0xC0 <= i <= 0xDF else False)
            g.append(r)
        G[u] = g
    # Le maiuscole accentate non erano nella ROM: accento della minuscola sopra la maiuscola accorciata
    for up, acc, low in (("ÀA", "à", "a"), ("ÈE", "è", "e"), ("ÌI", "ì", "i"), ("ÒO", "ò", "o"), ("ÙU", "ù", "u")):
        cap, a, l = G[ord(up[1])], G[ord(acc)], G[ord(low)]
        top = next(y for y in range(rows) if any(l[y])) if low != "i" else next(y for y in range(rows) if any(cap[y])) + 2
        mark = [r for r in a[:top] if any(r)][:3 if rows > 10 else 1]
        body = [r for r in cap if any(r)]; bottom = max(y for y in range(rows) if any(cap[y]))
        room = bottom + 1 - len(mark) - (1 if rows > 10 else 0)
        while len(body) > room:
            k = next((k for k in range(1, len(body)) if body[k] == body[k - 1]), len(body) // 2); del body[k]
        E = [False] * cols; g = mark + body
        if rows > 10: g = mark + [E] * (bottom + 1 - len(mark) - len(body)) + body
        G[ord(up[0])] = [E] * (bottom + 1 - len(g)) + g + [E] * (rows - bottom - 1)
for c, s in {"‘": "'", "’": "'", "“": '"', "”": '"', "–": "-", "—": "-", "\u00a0": " ", "\u00ad": "-", "‐": "-", "‑": "-", "×": "x"}.items():
    G.setdefault(ord(c), G[ord(s)])

H, W = 1400, 583  # 80 x 25 su 4:3: larghezza/altezza della cella = 0,4167
px, py = W / cols, H / rows
glyphs, cmap, metrics = {".notdef": TTGlyphPen(None).glyph()}, {}, {".notdef": (W, 0)}
for c, g in sorted(G.items()):
    p = TTGlyphPen(None)
    for y, r in enumerate(g):
        x = 0
        while x < cols:
            if not r[x]: x += 1; continue
            e = x
            while e < cols and r[e]: e += 1
            # Un filo di sovrapposizione evita fessure tra una riga e l'altra
            low = -4 if y + 1 < rows and any(g[y + 1][x:e]) else 0
            x0, x1, y1, y0 = round(x * px), round(e * px), round((base - y) * py), round((base - y - 1) * py) + low
            p.moveTo((x0, y0)); p.lineTo((x0, y1)); p.lineTo((x1, y1)); p.lineTo((x1, y0)); p.closePath(); x = e
    n = f"uni{c:04X}"; glyphs[n] = p.glyph(); cmap[c] = n
    metrics[n] = (W, min((x for x, _ in glyphs[n].coordinates), default=0))
A, D = round(base * py), -round((rows - base) * py)
fb = FontBuilder(H, isTTF=True); fb.setupGlyphOrder(list(glyphs)); fb.setupCharacterMap(cmap); fb.setupGlyf(glyphs)
fb.setupHorizontalMetrics(metrics); fb.setupHorizontalHeader(ascent=A, descent=D)
fb.setupNameTable({"familyName": "Sum " + name, "styleName": "Regular"})
fb.setupOS2(sTypoAscender=A, sTypoDescender=D, usWinAscent=A, usWinDescent=-D); fb.setupPost()
fb.font.save(f"/tmp/{name}.ttf"); fb.font.flavor = "woff2"; fb.save(f"ui/fonts/{name}.woff2"); print(name, len(cmap), "caratteri")
