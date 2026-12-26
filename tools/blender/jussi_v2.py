"""Builds Jussi, version 2, in Blender 5.2.

Trunk, hind legs and tail use the measurements of the family's version 1. The
head, ears, forelegs and paws are shaped after the approved drawings.

    blender --background --factory-startup --python-exit-code 1 \
        --python tools/blender/jussi_v2.py -- OUTPUT_FOLDER

Writes Jussi-v2.blend and Jussi-v2.glb. Units while shaping: centimetres, nose
towards -y, z up, like version 1.
"""

import math
import os
import sys

import bpy
import numpy as np
from mathutils import Vector

OUT = os.path.abspath(sys.argv[sys.argv.index("--") + 1])
CELL = 0.32
TEXTURE = 2048
FACES = 19000  # four-sided; twice as many triangles


# ---------------------------------------------------------------- shapes
def ellipsoid(center, radii, tilt=0.0, turn=0.0, roll=0.0):
    c, r = np.array(center, float), np.array(radii, float)
    rot = rotation(tilt, turn, roll)

    def distance(p):
        q = (p - c) @ rot
        k0 = np.linalg.norm(q / r, axis=-1)
        k1 = np.linalg.norm(q / (r * r), axis=-1)
        return np.where(k0 < 1e-4, -r.min(), k0 * (k0 - 1.0) / np.maximum(k1, 1e-9))

    return distance, c - r.max(), c + r.max()


def rotation(tilt, turn, roll):
    """Around x, y and z, in that order (like Blender's XYZ)."""
    cx, sx, cy, sy, cz, sz = (f(a) for a in (tilt, turn, roll) for f in (math.cos, math.sin))
    x = np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    y = np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]])
    z = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]])
    return z @ y @ x


def link(a, b, ra, rb):
    a, b = np.array(a, float), np.array(b, float)
    ab = b - a

    def distance(p):
        t = np.clip(((p - a) @ ab) / (ab @ ab), 0.0, 1.0)
        return np.linalg.norm(p - (a + t[..., None] * ab), axis=-1) - (ra + (rb - ra) * t)

    r = max(ra, rb)
    return distance, np.minimum(a, b) - r, np.maximum(a, b) + r


PARTS = []  # (distance, low corner, high corner, blend, carve)


def add(shape, blend=2.0, carve=False):
    PARTS.append((*shape, blend, carve))


def combine(d, e, k, carve):
    if carve:
        e = -e
        h = np.maximum(k - np.abs(d - e), 0.0) / k
        return np.maximum(d, e) + h * h * k * 0.25
    h = np.maximum(k - np.abs(d - e), 0.0) / k
    return np.minimum(d, e) - h * h * k * 0.25


def distance(p):
    d = np.full(p.shape[:-1], 50.0)
    for shape, _, _, k, carve in PARTS:
        d = combine(d, shape(p), k, carve)
    return d


# -- trunk, hind legs, tail: version 1's measurements
add(ellipsoid((0, -13, 44), (12, 22, 15.6), tilt=-0.10))
add(ellipsoid((0, 6, 48), (9.7, 23, 11)), 5)
add(ellipsoid((0, 21, 47), (10, 12, 12)), 5)
add(ellipsoid((0, -25, 49), (10, 10, 14), tilt=0.36), 4)
add(link((0, -19, 47), (0, -36.5, 65), 10.4, 8.6), 5)
add(link((0, -10, 53), (0, -30, 67), 4.6, 5.4), 7)
for s in (-1, 1):
    x = 8 * s
    add(ellipsoid((6 * s, -20, 45), (6.4, 8, 13), tilt=-0.25), 3)
    # Shoulder blade, upper arm and breast muscles.
    add(link((5.6 * s, -11, 56), (8.6 * s, -25, 44), 3.4, 4.0), 2.6)
    add(link((8.6 * s, -25, 43), (8.6 * s, -15.5, 35), 3.8, 3.6), 2.4)
    add(ellipsoid((3.6 * s, -31.5, 42), (4.2, 4.0, 6.0)), 2.4)
    # Forelegs: clearly stronger than in version 1.
    add(link((8 * s, -22, 43), (8.4 * s, -18, 31), 5.0, 4.5), 3)
    add(link((8.4 * s, -18, 31.0), (8.4 * s, -20.2, 13), 4.2, 2.9), 1.5)
    add(link((8.4 * s, -20.2, 13), (8.4 * s, -21.6, 4.6), 3.3, 2.95), 1.0)
    add(ellipsoid((8.4 * s, -14.6, 31.5), (2.1, 2.0, 2.6)), 1.6)  # elbow
    # Hind legs: thigh, stifle, hock.
    add(ellipsoid((6 * s, 20.5, 42), (6.0, 9.6, 13), tilt=-0.22), 4)
    add(link((x, 20, 42), (8.4 * s, 14.5, 30.5), 7.4, 5.2), 4)
    add(link((8.4 * s, 15, 31), (8.4 * s, 31, 16.5), 4.9, 2.9), 2)
    add(link((8.4 * s, 33.0, 17.4), (8.4 * s, 32.0, 15), 1.9, 2.6), 1.2)
    add(link((8.4 * s, 32.0, 16), (8.4 * s, 30.8, 4.6), 2.7, 2.7), 1.2)
    for y in (-22.6, 29.8):
        add(link((8.4 * s, y + 1.2, 3.2), (8.4 * s, y - 2.6, 3.0), 3.2, 2.9), 1.4)
        for t in (-2.95, -1.0, 1.0, 2.95):
            reach = y - 3.4 - (2.95 - abs(t)) * 0.45
            toe_x = 8.4 * s + t
            add(link((toe_x, reach + 0.6, 2.6), (toe_x + t * 0.08, reach - 1.6, 1.5), 1.5, 1.32), 0.35)
tail = [(0, 29 + 16 * math.sin(2.8 * a), 52 + 23 * a) for a in np.linspace(0, 1, 26)]
for i in range(25):
    add(link(tail[i], tail[i + 1], 2.9 - 1.6 * (i / 25) ** 0.8, 2.9 - 1.6 * ((i + 1) / 25) ** 0.8), 0.8 if i else 3)

# -- head: measured on the "relaxed" drawing (front) and the turnaround (side)
LIPS, EARS = [], []
add(ellipsoid((0, -37.5, 67.4), (8.3, 10.0, 9.4)), 2.6)
for s in (-1, 1):
    add(ellipsoid((3.2 * s, -42.0, 70.9), (4.8, 5.0, 5.2)), 3)
    add(ellipsoid((4.9 * s, -41.0, 63.2), (3.9, 6.2, 6.2)), 3)
    add(link((2.3 * s, -46.4, 70.7), (6.2 * s, -44.8, 69.6), 1.35, 1.45), 1.8)
    add(link((2.5 * s, -45, 61.4), (2.6 * s, -50.6, 61.6), 3.9, 3.5), 2.0)
    # Lips: hanging in front beside the chin, and further back at the side.
    LIPS += [
        link((2.7 * s, -51.0, 61.0), (4.25 * s, -50.4, 54.4), 3.3, 1.95),
        link((4.2 * s, -45.8, 60.0), (4.7 * s, -46.6, 53.2), 3.1, 1.95),
    ]
    add(LIPS[-2], 1.6)
    add(LIPS[-1], 2.4)
add(link((0, -45, 65.0), (0, -51.0, 64.2), 2.5, 2.2), 1.6)
add(link((0, -43, 56.5), (0, -51.0, 56.8), 3.0, 2.45), 0.5)  # chin
NOSE, NOSE_SIZE = np.array([0, -53.3, 64.3]), np.array([3.2, 2.4, 2.25])
add(ellipsoid(NOSE, NOSE_SIZE), 0.35)
for s in (-1, 1):
    add(ellipsoid((1.55 * s, -55.6, 64.1), (0.80, 1.5, 0.66), turn=0.5 * s), 0.25, carve=True)
    # The fold beside the nose, down to the cheek.
    add(link((3.5 * s, -51.2, 65.8), (6.7 * s, -47.2, 61.6), 0.30, 0.35), 0.9, carve=True)
add(link((0, -55.0, 62.3), (0, -54.4, 59.4), 0.32, 0.30), 0.6, carve=True)

# -- ears: thick at the fold, hanging outside the cheeks
for s in (-1, 1):
    EARS += [
        link((6.9 * s, -37.6, 74.0), (9.4 * s, -38.6, 73.4), 1.6, 1.3),
        ellipsoid((10.9 * s, -39.2, 69.6), (1.05, 4.5, 5.2), turn=-0.30 * s, roll=0.45 * s),
        ellipsoid((11.7 * s, -40.4, 65.2), (0.95, 3.0, 4.3), turn=0.02 * s, roll=0.45 * s),
    ]
    add(EARS[-3], 1.6)
    add(EARS[-2], 0.9)
    add(EARS[-1], 1.4)

# -- eyes: a small opening in front of a separate ball, so he can look around
BALL = 1.40
EYES = []
for s in (-1, 1):
    look = np.array([0.26 * s, -1.0, 0.0])
    look /= np.linalg.norm(look)
    p = np.array([5.1 * s, -60.0, 66.9])
    for _ in range(200):
        p = p + np.array([0.0, 1.0, 0.0]) * float(distance(p[None])[0]) * 0.6
    EYES.append((p - look * 1.12, look))
for center, _ in EYES:
    add(ellipsoid(center, (1.26, 2.0, 0.80), turn=0.16 * s), 0.35, carve=True)


def near(shapes, p):
    return np.min([shape[0](p) for shape in shapes], axis=0)


# ---------------------------------------------------------------- noise
def noise(p):
    i = np.floor(p).astype(np.int64)
    f = p - i
    f = f * f * (3 - 2 * f)
    total = np.zeros(p.shape[:-1])
    for dx in (0, 1):
        for dy in (0, 1):
            for dz in (0, 1):
                h = (i[..., 0] + dx) * 374761393 + (i[..., 1] + dy) * 668265263 + (i[..., 2] + dz) * 2147483647 % 1000003
                h = (h ^ (h >> 13)) * 1274126177 & 0x7FFFFFFF
                h = (h ^ (h >> 16)) & 0xFFFF
                w = (f[..., 0] if dx else 1 - f[..., 0]) * (f[..., 1] if dy else 1 - f[..., 1]) * (f[..., 2] if dz else 1 - f[..., 2])
                total += w * h / 65535.0
    return total


def fbm(p, octaves=3):
    return sum(noise(p * 2**o + 17.3 * o) * 0.5**o for o in range(octaves)) / sum(0.5**o for o in range(octaves))


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def band(x, a, b, soft):
    return step(a - soft, a, x) * (1 - step(b, b + soft, x))


# ---------------------------------------------------------------- surface
def close_pinches(d):
    """Fills cells where two skins touch only at an edge or a corner, so that
    every edge of the surface gets exactly two faces."""

    def view(a, offset):
        return a[tuple(slice(o, a.shape[i] - span[i] + o) for i, o in enumerate(offset))]

    while True:
        filled = 0
        for axis in (0, 1, 2, None):
            if axis is None:
                span = (1, 1, 1)
                corner = [(x, y, z) for x in (0, 1) for y in (0, 1) for z in (0, 1)]
                pairs = [(c, tuple(1 - i for i in c)) for c in corner[:4]]
            else:
                u, v = np.eye(3, dtype=int)[[(axis + 1) % 3, (axis + 2) % 3]]
                span = tuple(u + v)
                corner = [tuple(c) for c in (0 * u, u, v, u + v)]
                pairs = [(corner[0], corner[3]), (corner[1], corner[2])]
            inside = d < 0
            count = sum(view(inside, c).astype(np.int8) for c in corner)
            for a, b in pairs:
                alone = view(inside, a) & view(inside, b) & (count == 2)
                hole = ~view(inside, a) & ~view(inside, b) & (count == len(corner) - 2)
                other = next(c for c in corner if c not in (a, b))
                for where, target in ((alone, other), (hole, a)):
                    at = np.argwhere(where) + target
                    d[tuple(at.T)] = -0.02
                    filled += len(at)
        if not filled:
            return


def surface():
    """Surface nets over a grid. Parts only touch the cells near them."""
    low = np.array([-18.0, -60.0, -1.5]) 
    high = np.array([18.0, 50.0, 81.0])
    n = np.ceil((high - low) / CELL).astype(int)
    axes = [low[i] + np.arange(n[i]) * CELL for i in range(3)]
    d = np.full(n, 50.0, np.float32)
    for shape, a, b, k, carve in PARTS:
        i0 = np.maximum(((a - k - 1 - low) / CELL).astype(int), 0)
        i1 = np.minimum(((b + k + 1 - low) / CELL).astype(int) + 2, n)
        box = tuple(slice(i0[i], i1[i]) for i in range(3))
        p = np.stack(np.meshgrid(*(axes[i][box[i]] for i in range(3)), indexing="ij"), -1)
        d[box] = combine(d[box], shape(p), k, carve)
    close_pinches(d)
    inside = d < 0
    corner = [(x, y, z) for x in (0, 1) for y in (0, 1) for z in (0, 1)]
    view = lambda g, c: g[c[0] : n[0] - 1 + c[0], c[1] : n[1] - 1 + c[1], c[2] : n[2] - 1 + c[2]]
    count = sum(view(inside, c).astype(np.int8) for c in corner)
    cells = np.argwhere((count > 0) & (count < 8))
    index = np.full(np.array(n) - 1, -1, np.int64)
    index[tuple(cells.T)] = np.arange(len(cells))
    total, hits = np.zeros((len(cells), 3)), np.zeros(len(cells))
    for a in corner:
        for axis in range(3):
            if a[axis]:
                continue
            b = tuple(1 if i == axis else a[i] for i in range(3))
            va, vb = d[tuple((cells + a).T)], d[tuple((cells + b).T)]
            cross = (va < 0) != (vb < 0)
            t = np.where(cross, va / np.where(cross, va - vb, 1), 0)
            total += np.where(cross[:, None], np.array(a) + t[:, None] * np.eye(3)[axis], 0)
            hits += cross
    points = low + (cells + total / hits[:, None]) * CELL
    faces = []
    for axis in range(3):
        u, v = (axis + 1) % 3, (axis + 2) % 3
        e = np.eye(3, dtype=int)
        size = [slice(1, m - 1) for m in n]
        here = inside[tuple(size)]
        there = np.roll(inside, -1, axis)[tuple(size)]
        for flip in (False, True):
            at = np.argwhere(here & ~there if not flip else ~here & there) + 1
            quad = [index[tuple((at - o).T)] for o in (e[u] + e[v], e[v], 0 * e[u], e[u])]
            faces.append(np.stack(quad[::-1] if flip else quad, -1))
    faces = np.concatenate(faces)
    assert (faces >= 0).all(), "the shape touches the edge of the grid"
    return points, faces


def object_from(name, points, faces):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(points.tolist(), [], faces.tolist())
    mesh.validate()
    o = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(o)
    mesh.shade_smooth()
    return o


def coordinates(mesh):
    p = np.empty(len(mesh.vertices) * 3)
    mesh.vertices.foreach_get("co", p)
    return p.reshape(-1, 3)


def select(active, *others):
    bpy.ops.object.select_all(action="DESELECT")
    for o in (active, *others):
        o.select_set(True)
    bpy.context.view_layer.objects.active = active


def modifier(o, kind, **settings):
    m = o.modifiers.new(kind.title(), kind)
    for k, v in settings.items():
        setattr(m, k, v)
    select(o)
    bpy.ops.object.modifier_apply(modifier=m.name)


# ---------------------------------------------------------------- coat
def srgb(r, g, b):
    c = np.array([r, g, b]) / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def coat(p, n):
    """Colour (linear) and height of the hair relief at points on the skin."""
    x, y, z = p[..., 0], p[..., 1], p[..., 2]
    u = np.abs(x)
    # Hair lies along the body, and downwards on legs, chest and face.
    down = np.clip(step(34, 26, z) + step(-26, -34, y), 0, 1)
    along = noise(p * [3.4, 0.62, 3.4] + 5) * 0.6 + noise(p * [7.5, 1.3, 7.5]) * 0.4
    falling = noise(p * [3.4, 3.4, 0.62] + 9) * 0.6 + noise(p * [7.5, 7.5, 1.3]) * 0.4
    hair = along * (1 - down) + falling * down
    lump = fbm(p * 0.16) - 0.5
    rag = fbm(p * 0.75) - 0.5
    fine = noise(p * 4.5) - 0.5

    def mix(c, to, w):
        w = np.clip(w, 0, 1)[..., None]
        return c * (1 - w) + to * w

    c = np.broadcast_to(srgb(146, 82, 45), p.shape).copy()
    c = mix(c, srgb(70, 39, 27), step(-0.15, 0.95, n[..., 2]) * step(30, 46, z) * 0.80 + lump * 0.6)
    c = mix(c, srgb(178, 118, 72), step(0.2, 0.9, -n[..., 2]) * 0.5)
    c = mix(c, srgb(182, 122, 76), step(26, 33, y) * step(58, 44, z) * step(0.3, 0.9, n[..., 1]) * 0.45)

    head = step(-31, -37, y + (z - 60) * 0.10) * step(47, 50, z)
    white = srgb(240, 233, 222)
    black = srgb(47, 42, 41)
    # Worried folds on the forehead.
    folds = band(z, 70.5, 77, 1.5) * step(-39, -43, y) * head
    c = mix(c, srgb(72, 43, 31), folds * (0.30 + 0.18 * np.maximum(np.sin((z - u * 0.45 + rag * 1.2) * 4.2), 0)))
    eye = np.min([np.linalg.norm(p - e, axis=-1) for e, _ in EYES], axis=0)
    around = step(4.9, 2.3, eye * 0.95 + rag * 1.3)
    muzzle = step(-43.4, -47.6, y + (62 - z) * 0.22 * (z > 56) + rag * 2.6) * step(67.4, 65.4, z - u * 0.10 + rag * 1.6)
    lips = step(1.1, 0.4, near(LIPS, p) + rag * 1.2) * step(-41, -43, y)
    mask = np.clip(np.maximum(np.maximum(around, muzzle) * head, lips), 0, 1)
    c = mix(c, black, mask)
    # Worn, slightly lighter skin over the top of the muzzle and the lips.
    c = mix(c, srgb(92, 86, 84), mask * step(0.1, 0.9, n[..., 2]) * step(-43, -46, y) * 0.55)
    # Silver jowls: single pale hairs, densest at the sides.
    silver = step(2.0, 4.6, u + rag) * step(50.5, 54.0, z) * step(64.0, 57.0, z + rag * 5) * mask
    hairs = step(0.50, 0.74, noise(p * [10.0, 10.0, 2.4] + 3))
    c = mix(c, srgb(158, 152, 147), silver * (0.12 + 0.50 * hairs))
    chin = step(2.5, 1.9, u + rag) * band(z, 53, 59.2, 0.6) * step(-49.0, -50.6, y) * step(0.0, 0.5, near(LIPS, p))
    c = mix(c, srgb(196, 184, 172), chin * (0.55 + 0.4 * hairs))
    # Leaf-shaped blaze, drawn out to a thread between the eyes.
    t = (z - 66.8) / (76.6 - 66.8)
    leaf = 0.13 + 0.92 * np.sin(np.pi * np.clip((t - 0.30) / 0.70, 0, 1)) ** 0.8
    c = mix(c, white, step(leaf + 0.22, leaf - 0.05, u + fine * 0.35) * band(t, 0.0, 0.97, 0.03) * step(-37, -39, y) * head)
    over = np.abs(z - 66.5 + u * 0.20 + fine * 0.2)
    c = mix(c, white, step(0.36, 0.12, over) * step(4.0, 2.6, u) * step(-47.5, -48.5, y) * step(-52.6, -51.8, y) * 0.75)
    nose = step(1.12, 1.03, np.linalg.norm((p - NOSE) / NOSE_SIZE, axis=-1)) * step(-51.8, -52.4, y)
    c = mix(c, srgb(43, 41, 43), nose)
    for s in (-1, 1):
        hole = np.linalg.norm((p - [1.6 * s, -55.4, 64.0]) / [0.95, 1.2, 0.75], axis=-1)
        c = mix(c, srgb(8, 7, 7), step(1.15, 0.8, hole))
    seam = step(0.22, 0.08, u) * band(z, 59.6, 64.2, 0.2) * step(-52.5, -53.0, y)
    c = mix(c, srgb(12, 10, 10), seam)
    c = mix(c, srgb(24, 20, 20), step(1.85, 1.60, eye))

    # Ears. The flap is dark brown, darkest at the edge.
    ear = step(0.75, 0.50, near(EARS, p)) * step(8.0, 8.8, u)
    c = mix(c, srgb(66, 45, 36), ear)

    # Bib: the larger lobe is on the viewer's left (-x).
    t = (z - 34.0) / 26.0
    left = 4.2 + 5.6 * np.exp(-(((t - 0.36) / 0.17) ** 2))
    right = 4.0 + 2.4 * np.exp(-(((t - 0.44) / 0.27) ** 2))
    side = np.where(x < 0, -x - left, x - right) + rag * 3.4 + (noise(p * [2.6, 2.6, 0.7]) - 0.5) * 1.5
    foot = 0.02 + 0.22 * np.abs(np.cos(x * 0.50 + 0.4))
    bib = step(0.35, -0.25, side) * step(foot - 0.04, foot + 0.05, t + rag * 0.2) * step(-22, -25, y) * step(0.0, 0.3, -n[..., 1])
    bib = bib * (1 - np.clip(mask, 0, 1)) * step(64, 60, z)
    c = mix(c, white, bib)
    for sx, sz in ((-1.1, 52.5), (0.9, 49.8)):
        c = mix(c, srgb(150, 88, 50), step(0.75, 0.35, np.hypot(x - sx, (z - sz) * 0.7) + fine * 0.3) * bib)

    # White toes, dark nails and dark lines between the toes.
    front = y < 0
    top = np.where(front, 5.0, 4.0)
    c = mix(c, white, step(top + 0.5, top - 0.3, z + rag * 3.0 + (y - np.where(front, -23, 29.6)) * 0.18))
    for s in (-1, 1):
        for py in (-22.6, 29.8):
            for tx in (-2.95, -1.0, 1.0, 2.95):
                tip = np.array([8.4 * s + tx * 1.09, py - 3.4 - (2.95 - abs(tx)) * 0.45 - 2.75, 1.25])
                c = mix(c, srgb(58, 47, 42), step(0.80, 0.50, np.linalg.norm((p - tip) * [1.2, 0.8, 1.0], axis=-1)))
    c = mix(c, white, step(69.6, 71.0, z + rag * 2.5) * step(20, 24, y))

    smooth = np.clip(nose + step(1.9, 1.6, eye), 0, 1)
    c = c * (1 + (hair - 0.5) * 0.95 * (1 - smooth) + fine * 0.10)[..., None]
    relief = hair * (1 - smooth) * 0.050
    relief += folds * np.sin((z - u * 0.45 + rag * 1.2) * 4.2) * 0.035
    # Leather grain on the nose.
    relief += nose * noise(p * 6.0) * 0.045
    return np.clip(c, 0.0, 1.0), relief


def bake(target, kind, name, source=None, samples=4, **settings):
    """Bakes to a float image and returns its pixels, bottom row first."""
    image = bpy.data.images.new(name, TEXTURE, TEXTURE, float_buffer=True, is_data=True)
    node = target.data.materials[0].node_tree.nodes.new("ShaderNodeTexImage")
    node.image = image
    target.data.materials[0].node_tree.nodes.active = node
    bpy.context.scene.cycles.samples = samples
    if source:
        select(target, source)
    else:
        select(target)
    bpy.ops.object.bake(type=kind, margin=12, use_selected_to_active=bool(source), **settings)
    pixels = np.empty(TEXTURE * TEXTURE * 4, np.float32)
    image.pixels.foreach_get(pixels)
    target.data.materials[0].node_tree.nodes.remove(node)
    bpy.data.images.remove(image)
    return pixels.reshape(-1, 4)[:, :3].astype(float)


def picture(name, rgb, color):
    image = bpy.data.images.new(name, TEXTURE, TEXTURE, is_data=not color)
    if color:
        rgb = np.where(rgb <= 0.0031308, rgb * 12.92, 1.055 * np.maximum(rgb, 1e-9) ** (1 / 2.4) - 0.055)
    pixels = np.ones((TEXTURE * TEXTURE, 4), np.float32)
    pixels[:, :3] = np.clip(rgb, 0, 1)
    image.pixels.foreach_set(pixels.ravel())
    image.pack()
    return image


def material(name, color=None, roughness=0.8):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Roughness"].default_value = roughness
    if color is not None:
        b.inputs["Base Color"].default_value = (*color, 1)
    return m


# ---------------------------------------------------------------- build
def build():
    os.makedirs(OUT, exist_ok=True)
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene = bpy.context.scene
    scene.render.engine = "CYCLES"
    scene.cycles.use_denoising = False

    points, faces = surface()
    detailed = object_from("Detailed", points, faces)
    print("STEP sculpt", len(points), "points")
    modifier(detailed, "SMOOTH", factor=0.5, iterations=3)

    body = detailed.copy()
    body.data = detailed.data.copy()
    body.name = body.data.name = "Jussi"
    scene.collection.objects.link(body)
    select(body)
    result = bpy.ops.object.quadriflow_remesh(mode="FACES", target_faces=FACES, use_mesh_symmetry=False)
    assert result == {"FINISHED"}, "the surface could not be rebuilt"
    modifier(body, "SHRINKWRAP", target=detailed, wrap_method="NEAREST_SURFACEPOINT")
    body.data.shade_smooth()
    print("STEP clean surface", len(body.data.polygons), "faces")

    # Hair and folds become real relief on the detailed surface.
    m = material("Coat")
    for o in (body, detailed):
        o.data.materials.clear()
        o.data.materials.append(m)
    select(body)
    while body.data.uv_layers:
        body.data.uv_layers.remove(body.data.uv_layers[0])
    bpy.ops.object.mode_set(mode="EDIT")
    bpy.ops.mesh.select_all(action="SELECT")
    bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=0.004)
    bpy.ops.object.mode_set(mode="OBJECT")

    where = bake(body, "POSITION", "position", samples=1)
    facing = bake(body, "NORMAL", "normal", detailed, samples=1, cage_extrusion=0.35, normal_space="OBJECT") * 2 - 1
    facing /= np.maximum(np.linalg.norm(facing, axis=1, keepdims=True), 1e-6)
    fine_shape = bake(body, "NORMAL", "fine", detailed, samples=1, cage_extrusion=0.35) * 2 - 1
    # Around thin rims a ray can miss, or meet the inside of the other side.
    # Use the surface as it is there.
    fine_shape[fine_shape[:, 2] < 0.25] = (0, 0, 1)
    detailed.hide_render = True
    shade = bake(body, "AO", "shade", samples=24)[:, :1]
    print("STEP baked")
    color = np.zeros_like(where)
    height = np.zeros(len(where))
    for i in range(0, len(where), 400_000):
        color[i : i + 400_000], height[i : i + 400_000] = coat(where[i : i + 400_000], facing[i : i + 400_000])
    color *= 0.55 + 0.45 * shade ** 0.8

    nodes, links = m.node_tree.nodes, m.node_tree.links
    shader = nodes["Principled BSDF"]
    texture = nodes.new("ShaderNodeTexImage")
    texture.image = picture("Jussi coat", color, True)
    links.new(texture.outputs["Color"], shader.inputs["Base Color"])

    # Relief as a tangent-space normal map: slope of the height in the texture,
    # measured in real centimetres with the position map.
    size = (TEXTURE, TEXTURE)
    h, w = height.reshape(size), where.reshape(*size, 3)
    slopes = []
    for axis in (1, 0):
        dh = np.roll(h, -1, axis) - np.roll(h, 1, axis)
        ds = np.linalg.norm(np.roll(w, -1, axis) - np.roll(w, 1, axis), axis=-1)
        slopes.append(np.where((ds > 1e-4) & (ds < 0.6), -dh / np.maximum(ds, 0.02), 0))
    # Added to the folds and nostrils that the clean surface is too coarse for.
    normal = fine_shape.reshape(*size, 3) + np.stack([*slopes, np.zeros(size)], -1)
    normal /= np.maximum(np.linalg.norm(normal, axis=-1, keepdims=True), 1e-6)
    bump = nodes.new("ShaderNodeTexImage")
    bump.image = picture("Jussi relief", normal.reshape(-1, 3) * 0.5 + 0.5, False)
    to_normal = nodes.new("ShaderNodeNormalMap")
    links.new(bump.outputs["Color"], to_normal.inputs["Color"])
    links.new(to_normal.outputs["Normal"], shader.inputs["Normal"])
    shader.inputs["Roughness"].default_value = 0.72
    print("STEP painted")

    # Eyes, each a ball that can turn.
    looks = [
        material("Eye white", srgb(120, 98, 86), 0.2),
        material("Iris", srgb(98, 52, 22), 0.15),
        material("Pupil", srgb(8, 6, 6), 0.08),
        material("Spark", (1, 1, 1), 0.3),
    ]
    looks[3].node_tree.nodes["Principled BSDF"].inputs["Emission Color"].default_value = (1, 1, 1, 1)
    looks[3].node_tree.nodes["Principled BSDF"].inputs["Emission Strength"].default_value = 1.0
    parts = [body]
    for (center, look), name in zip(EYES, ("Eye.R", "Eye.L")):
        bpy.ops.mesh.primitive_uv_sphere_add(segments=32, ring_count=24, radius=BALL, location=center)
        o = bpy.context.object
        o.name = o.data.name = name
        for l in looks:
            o.data.materials.append(l)
        # The poles of the ball point forward, so the rings become the iris.
        o.rotation_mode = "QUATERNION"
        turn = Vector(look).to_track_quat("Z", "Y")
        o.rotation_quaternion = turn
        spark = turn.inverted() @ (Vector(look) + Vector((-0.22, 0, 0.24))).normalized()
        for f in o.data.polygons:
            c = f.center.normalized()
            f.material_index = 3 if c.dot(spark) > 0.985 else 2 if c.z > 0.91 else 1 if c.z > 0.55 else 0
        o.data.shade_smooth()
        parts.append(o)

    # Centimetres to metres, paws on the ground.
    lowest = coordinates(body.data)[:, 2].min()
    for o in parts:
        select(o)
        bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
        o.data.vertices.foreach_set("co", ((coordinates(o.data) - [0, 0, lowest]) * 0.01).ravel())
        o.data.update()
        select(o)
        bpy.ops.object.origin_set(type="ORIGIN_GEOMETRY") if o is not body else None
    bpy.data.objects.remove(detailed)

    select(*parts)
    bpy.ops.wm.save_as_mainfile(filepath=os.path.join(OUT, "Jussi-v2.blend"), compress=True)
    bpy.ops.export_scene.gltf(
        filepath=os.path.join(OUT, "Jussi-v2.glb"),
        export_format="GLB",
        export_image_format="JPEG",
        export_image_quality=88,
        use_selection=True,
    )
    p = coordinates(body.data)
    print("DONE triangles", sum(len(f.vertices) - 2 for f in body.data.polygons), "size", p.min(0).round(3), p.max(0).round(3))


build()
