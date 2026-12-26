import math

def get_loop(a_deg, b_deg, start_check=2000000, dot_r=0.45):
    a, b = math.radians(a_deg), math.radians(b_deg)
    r2 = dot_r * dot_r
    inv = 1.0 / dot_r
    x = y = th = 0.0
    bk = {}
    hits = []
    for i in range(1, start_check + 120):
        bx, by = math.floor(x * inv), math.floor(y * inv)
        bd2, bc, bi = r2, None, -1
        for dx in (-1, 0, 1):
            for dy in (-1, 0, 1):
                v = bk.get((bx + dx, by + dy))
                if v:
                    for idx, (px, py) in enumerate(v):
                        d2 = (x - px) ** 2 + (y - py) ** 2
                        if d2 < bd2:
                            bd2, bc, bi = d2, (bx + dx, by + dy), idx
        if bi != -1:
            v = bk[bc]
            v[bi] = v[-1]
            v.pop()
            th -= b
            h = "B"
        else:
            bk.setdefault((bx, by), []).append((x, y))
            th += a
            h = "W"
        x += math.cos(th)
        y += math.sin(th)
        if i >= start_check:
            hits.append(h)
    w = "".join(hits[:60])
    nw, nb = w.count("W"), w.count("B")
    net = nw * a_deg - nb * b_deg
    print(f"({a_deg}, {b_deg}): P=60 word W={nw} B={nb} | net_turn={net:.6f} deg | word={w}")
    # Check cyclic shift identity!
    return w

w1 = get_loop(117.05, 93.05, 2000000)
w2 = get_loop(117.02, 93.02, 2000000)
same_cyc = w2 in (w1 + w1)
rev_cyc = w2[::-1] in (w1 + w1)
print(f"\nCyclic-shift identical? {same_cyc} | Reversed-cyclic? {rev_cyc}")
