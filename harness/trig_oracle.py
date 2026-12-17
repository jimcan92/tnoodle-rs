#!/usr/bin/env python3
"""One-off generator for crates/tnoodle/tests/data/trig_oracle.txt (phase 15a).

Independent high-precision reference for the correctly rounded sin/cos/acos in
crates/tnoodle/src/java/math.rs: Python `decimal` with 110 significant digits,
exact reduction modulo pi/2, Taylor series, Newton for acos, then Python's
correctly rounded decimal -> float conversion. Run once from the repo root:

    python3 harness/trig_oracle.py > crates/tnoodle/tests/data/trig_oracle.txt

Output lines: `<fn> <x as 16 hex digits> <correctly rounded result as 16 hex digits>`.
"""
import math
import random
import struct
from decimal import Decimal as D, getcontext

getcontext().prec = 110
EPS = D(10) ** -105


def bits(x: float) -> str:
    return "%016x" % struct.unpack("<Q", struct.pack("<d", x))[0]


def pi() -> D:
    # Python decimal documentation recipe
    getcontext().prec += 2
    three = D(3)
    lasts, t, s, n, na, d, da = 0, three, 3, 1, 0, 0, 24
    while s != lasts:
        lasts = s
        n, na = n + na, na + 8
        d, da = d + da, da + 32
        t = (t * n) / d
        s += t
    getcontext().prec -= 2
    return +s


PI = pi()
PIO2 = PI / 2


def sin_cos(x: D):
    k = (x / PIO2).to_integral_value()
    r = x - k * PIO2
    r2 = r * r
    s, t, n = D(0), r, 1
    while t != 0 and (s == 0 or abs(t) > EPS * abs(s)):
        s += t
        t = -t * r2 / ((n + 1) * (n + 2))
        n += 2
    c, t, n = D(0), D(1), 0
    while t != 0 and (c == 0 or abs(t) > EPS * abs(c)):
        c += t
        t = -t * r2 / ((n + 1) * (n + 2))
        n += 2
    q = int(k) % 4
    return [(s, c), (c, -s), (-s, -c), (-c, s)][q]


def acos(x: float) -> D:
    xd = D(x)
    if x == 1.0:
        return D(0)
    if x == -1.0:
        return PI
    y = D(math.acos(x))
    for _ in range(12):
        s, c = sin_cos(y)
        y = y + (c - xd) / s
    return y


def main():
    rnd = random.Random(15)
    out = []
    xs = [rnd.uniform(-4 * math.pi, 4 * math.pi) for _ in range(1500)]
    # drawing arguments: Java toRadians(d) = d * 0.017453292519943295, multiples of pi
    xs += [d * 0.017453292519943295 for d in range(-720, 721, 15)]
    for a in [0.1, 0.2, 0.3, 0.6, 1.3, 1.7, 0.5, 0.9, 7.0 / 6.0, 11.0 / 6.0]:
        xs += [a * math.pi, (a - 0.2) * math.pi, (a + 1.0 / 3.0) * math.pi]
    for k in range(-8, 9):
        m = k * math.pi / 2
        xs += [m, math.nextafter(m, math.inf), math.nextafter(m, -math.inf)]
    xs += [2.0 ** -26, 2.0 ** -20, 1e-5, 0.5, 1.0, 2.0, 3.0, 100.0, 12345.678]
    for x in xs:
        if x == 0.0:
            continue
        s, c = sin_cos(D(x))
        out.append(f"sin {bits(x)} {bits(float(s))}")
        out.append(f"cos {bits(x)} {bits(float(c))}")
    ys = [rnd.uniform(-1.0, 1.0) for _ in range(500)]
    ys += [0.2, 0.0, 0.5, -0.5, 1.0, -1.0, 0.1, 0.9, -0.9, 1 - 2.0 ** -53, -1 + 2.0 ** -53, 1 - 2.0 ** -30, 1e-300]
    for y in ys:
        out.append(f"acos {bits(y)} {bits(float(acos(y)))}")
    print("\n".join(out))


main()
