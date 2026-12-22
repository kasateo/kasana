#!/usr/bin/env python3
"""Draws the app icon variants Kasana can switch between at runtime.

Every variant is the equalizer mark of the stock icon (assets/icon.svg) restyled: another shape,
colours, number of bars. For each one this writes assets/app-icons/<id>/icon.svg, which About
draws, and icon-<size>.png for every size the platforms ask for, which the window, the taskbar,
X11 and the Dock use. It also writes crates/kasana/src/app_icons.rs, the table that embeds them.

Needs Pillow and numpy. Run from anywhere: python scripts/generate-app-icons.py
"""

import math
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "app-icons"
TABLE = ROOT / "crates" / "kasana" / "src" / "app_icons.rs"

SIZES = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256, 512]
VIEW = 64.0
SCALE = 16  # supersampling: the master is drawn at VIEW * SCALE and reduced per size
# A thicker mark at the small sizes, as the stock icon does, so bars survive 16 px.
OPTICAL = [(16, 1.5), (20, 1.4), (24, 1.3), (32, 1.15)]

STOCK_X = [13.3333, 22.6667, 32.0, 41.3333, 50.6667]
STOCK_HALF = [4.6667, 11.6667, 18.6667, 11.6667, 4.6667]


def spread(count, left, right):
    step = (right - left) / (count - 1)
    return [left + step * i for i in range(count)]


# id, label, shape, radius, background, bar colours, bar width, xs, half heights, ring
VARIANTS = [
    dict(
        id="classic",
        shape="rect",
        radius=12,
        bg="#ffffff",
        bars="#000000",
        width=4.0,
        xs=STOCK_X,
        half=STOCK_HALF,
    ),
    dict(
        id="midnight",
        shape="rect",
        radius=12,
        bg=("#24222d", "#0d0c11", 135),
        bars=("#ff8a98", "#ff3d5e", 90),
        width=4.2,
        xs=STOCK_X,
        half=STOCK_HALF,
    ),
    dict(
        id="kasateo",
        shape="rect",
        radius=12,
        bg=("#f45b78", "#9b2238", 135),
        bars="#ffffff",
        width=4.4,
        xs=STOCK_X,
        half=[6.0, 13.0, 20.5, 13.0, 6.0],
    ),
    dict(
        id="ocean",
        shape="rect",
        radius=12,
        bg=("#2f7dff", "#10d6c9", 135),
        bars="#ffffff",
        width=3.3,
        xs=spread(7, 16.0, 48.0),
        half=[4.5, 9.5, 14.5, 19.0, 14.5, 9.5, 4.5],
    ),
    dict(
        id="sunset",
        shape="rect",
        radius=12,
        bg=("#ffb347", "#ff3d77", 135),
        bars="#ffffff",
        width=7.5,
        xs=[19.0, 32.0, 45.0],
        half=[12.0, 21.0, 14.0],
    ),
    dict(
        id="mono",
        shape="rect",
        radius=12,
        bg="#0a0a0a",
        bars="#ffffff",
        width=4.0,
        xs=STOCK_X,
        half=STOCK_HALF,
    ),
    dict(
        id="neon",
        shape="rect",
        radius=12,
        bg="#0b0716",
        bars=("#00e5ff", "#b44bff", 90),
        width=3.6,
        xs=spread(6, 15.0, 49.0),
        half=[7.0, 15.0, 10.0, 20.0, 12.0, 6.0],
    ),
    dict(
        id="mint",
        shape="rect",
        radius=12,
        bg="#d6f5e5",
        bars="#0e7a53",
        width=5.2,
        xs=spread(5, 14.0, 50.0),
        half=[8.0, 15.0, 21.0, 12.0, 6.0],
    ),
]

# Every variant keeps the stock mark's five bars; only the colours differ.
for variant in VARIANTS:
    variant.update(width=4.0, xs=STOCK_X, half=STOCK_HALF)


def rgb(color):
    return tuple(int(color[i : i + 2], 16) for i in (1, 3, 5))


def gradient(size, start, end, angle):
    """A CSS-style linear gradient over a square of `size` pixels, as float RGB."""
    theta = math.radians(angle)
    dx, dy = math.sin(theta), -math.cos(theta)
    ys, xs = np.mgrid[0:size, 0:size].astype(np.float32)
    along = ((xs - size / 2) * dx + (ys - size / 2) * dy) / (abs(dx) + abs(dy)) / size + 0.5
    along = np.clip(along, 0, 1)[..., None]
    a, b = np.array(rgb(start), np.float32), np.array(rgb(end), np.float32)
    return a + (b - a) * along


def fill(paint, size):
    if isinstance(paint, str):
        return np.broadcast_to(np.array(rgb(paint), np.float32), (size, size, 3))
    return gradient(size, *paint)


def shape_mask(variant, size):
    mask = Image.new("L", (size, size), 0)
    draw = ImageDraw.Draw(mask)
    box = [0, 0, size - 1, size - 1]
    radius = variant["radius"] * size / VIEW
    match variant["shape"]:
        case "circle":
            draw.ellipse(box, fill=255)
        case "squircle":
            # a superellipse, which reads softer than a rounded rectangle of the same size
            half = size / 2
            points = []
            for step in range(360):
                t = step / 360 * 2 * math.pi
                c, s = math.cos(t), math.sin(t)
                points.append(
                    (
                        half + half * math.copysign(abs(c) ** 0.4, c),
                        half + half * math.copysign(abs(s) ** 0.4, s),
                    )
                )
            draw.polygon(points, fill=255)
        case _:
            draw.rounded_rectangle(box, radius=radius, fill=255)
    return mask


def render(variant, size):
    """The variant drawn at `size` pixels square, RGBA."""
    big = size * 4 if size < 128 else size * 2
    unit = big / VIEW
    boost = next((b for s, b in OPTICAL if size <= s), 1.0)
    width = variant["width"] * (boost if variant["id"] != "sunset" else 1.0)

    background = fill(variant["bg"], big)
    canvas = np.zeros((big, big, 4), np.float32)
    canvas[..., :3] = background
    canvas[..., 3] = 255

    bars = Image.new("L", (big, big), 0)
    draw = ImageDraw.Draw(bars)
    for x, half in zip(variant["xs"], variant["half"]):
        draw.rounded_rectangle(
            [
                (x - width / 2) * unit,
                (32 - half - width / 2) * unit,
                (x + width / 2) * unit,
                (32 + half + width / 2) * unit,
            ],
            radius=width / 2 * unit,
            fill=255,
        )
    paint = fill(variant["bars"], big)
    amount = (np.asarray(bars, np.float32) / 255.0)[..., None]
    canvas[..., :3] = canvas[..., :3] * (1 - amount) + paint * amount

    if "ring" in variant:
        colour, thickness = variant["ring"]
        ring = Image.new("L", (big, big), 0)
        draw = ImageDraw.Draw(ring)
        inset = thickness * unit / 2
        draw.ellipse([inset, inset, big - 1 - inset, big - 1 - inset], outline=255, width=max(1, round(thickness * unit)))
        amount = (np.asarray(ring, np.float32) / 255.0)[..., None] * 0.55
        canvas[..., :3] = canvas[..., :3] * (1 - amount) + np.array(rgb(colour), np.float32) * amount

    image = Image.fromarray(np.clip(canvas, 0, 255).astype(np.uint8), "RGBA")
    image.putalpha(shape_mask(variant, big))
    return image.resize((size, size), Image.LANCZOS)


def svg(variant):
    """The variant as the SVG About draws, the same drawing as `render`."""
    defs, uses = [], {}

    def paint(name, value, vertical_box):
        if isinstance(value, str):
            return value
        start, end, angle = value
        theta = math.radians(angle)
        dx, dy = math.sin(theta), -math.cos(theta)
        scale = VIEW / (abs(dx) + abs(dy)) / 2
        x1, y1 = 32 - dx * scale, 32 - dy * scale
        x2, y2 = 32 + dx * scale, 32 + dy * scale
        defs.append(
            f'<linearGradient id="{name}" gradientUnits="userSpaceOnUse" x1="{x1:.2f}" y1="{y1:.2f}" '
            f'x2="{x2:.2f}" y2="{y2:.2f}"><stop offset="0" stop-color="{start}"/>'
            f'<stop offset="1" stop-color="{end}"/></linearGradient>'
        )
        return f"url(#{name})"

    background = paint("bg", variant["bg"], False)
    bars = paint("bars", variant["bars"], True)
    match variant["shape"]:
        case "circle":
            shape = f'<circle cx="32" cy="32" r="32" fill="{background}"/>'
        case "squircle":
            points = []
            for step in range(120):
                t = step / 120 * 2 * math.pi
                c, s = math.cos(t), math.sin(t)
                points.append(
                    f"{32 + 32 * math.copysign(abs(c) ** 0.4, c):.2f},"
                    f"{32 + 32 * math.copysign(abs(s) ** 0.4, s):.2f}"
                )
            shape = f'<polygon points="{" ".join(points)}" fill="{background}"/>'
        case _:
            radius = variant["radius"]
            shape = f'<rect width="64" height="64" rx="{radius}" ry="{radius}" fill="{background}"/>'
    lines = []
    for x, half in zip(variant["xs"], variant["half"]):
        lines.append(
            f'<path d="M{x:.2f} {32 - half:.2f}V{32 + half:.2f}" stroke="{bars}" '
            f'stroke-width="{variant["width"]}" stroke-linecap="round"/>'
        )
    ring = ""
    if "ring" in variant:
        colour, thickness = variant["ring"]
        ring = (
            f'<circle cx="32" cy="32" r="{32 - thickness / 2:.2f}" fill="none" stroke="{colour}" '
            f'stroke-opacity=".55" stroke-width="{thickness}"/>'
        )
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" width="64" height="64" viewBox="0 0 64 64">'
        + (f"<defs>{''.join(defs)}</defs>" if defs else "")
        + shape
        + "".join(lines)
        + ring
        + "</svg>\n"
    )


def main():
    rows = []
    for variant in VARIANTS:
        folder = OUT / variant["id"]
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "icon.svg").write_text(svg(variant), encoding="utf-8")
        for size in SIZES:
            render(variant, size).save(folder / f"icon-{size}.png", optimize=True)
        rows.append(variant["id"])
        print("icons:", variant["id"])

    lines = [
        "// Generated by scripts/generate-app-icons.py. Do not edit.",
        "",
        "/// An app icon the user can pick: its id, the drawing About shows and the PNG of each size.",
        "pub struct AppIcon {",
        "    pub id: &'static str,",
        "    pub svg: &'static [u8],",
        "    pub sizes: &'static [(u32, &'static [u8])],",
        "}",
        "",
        "pub const ICONS: &[AppIcon] = &[",
    ]
    for id in rows:
        base = f"../../../assets/app-icons/{id}"
        lines += [
            "    AppIcon {",
            f'        id: "{id}",',
            f'        svg: include_bytes!("{base}/icon.svg"),',
            "        sizes: &[",
        ]
        lines += [f'            ({s}, include_bytes!("{base}/icon-{s}.png")),' for s in SIZES]
        lines += ["        ],", "    },"]
    lines += ["];", ""]
    TABLE.write_text("\n".join(lines), encoding="utf-8")


if __name__ == "__main__":
    main()
