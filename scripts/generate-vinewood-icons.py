"""Generates the custom VINEWOOD dark monochrome geometric emblem (SVG + PNG + ICO)."""

from pathlib import Path
from PIL import Image, ImageDraw

ICONS_DIR = Path(__file__).resolve().parent.parent / "launcher" / "src-tauri" / "icons"
ICONS_DIR.mkdir(parents=True, exist_ok=True)

SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512" fill="none">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="512" y2="512" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#111114"/>
      <stop offset="100%" stop-color="#09090b"/>
    </linearGradient>
    <linearGradient id="silver" x1="120" y1="100" x2="392" y2="412" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ffffff"/>
      <stop offset="100%" stop-color="#a1a1aa"/>
    </linearGradient>
  </defs>
  <rect x="16" y="16" width="480" height="480" rx="104" fill="url(#bg)" stroke="#27272a" stroke-width="10"/>
  <!-- Outer geometric V monogram -->
  <path d="M116 132 L176 132 L256 326 L336 132 L396 132 L280 398 L232 398 Z" fill="url(#silver)"/>
  <!-- Inner organic-tech vine-node stem & branches -->
  <path d="M256 116 L256 244 M256 184 L208 148 M256 212 L304 176" stroke="#e4e4e7" stroke-width="16" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="256" cy="112" r="14" fill="#fafafa"/>
  <circle cx="204" cy="145" r="10" fill="#d4d4d8"/>
  <circle cx="308" cy="173" r="10" fill="#d4d4d8"/>
  <circle cx="256" cy="252" r="11" fill="#09090b" stroke="#fafafa" stroke-width="6"/>
</svg>
"""


def render_png(size: int) -> Image.Image:
    # Supersample 4x for crisp anti-aliased edges
    ss = size * 4
    img = Image.new("RGBA", (ss, ss), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    pad = int(ss * (16 / 512))
    radius = int(ss * (104 / 512))
    stroke_w = max(2, int(ss * (10 / 512)))

    # Matte charcoal background + subtle border
    draw.rounded_rectangle(
        [pad, pad, ss - pad, ss - pad],
        radius=radius,
        fill=(14, 14, 17, 255),
        outline=(39, 39, 42, 255),
        width=stroke_w,
    )

    def pt(x: float, y: float) -> tuple[float, float]:
        return (x / 512.0 * ss, y / 512.0 * ss)

    # Sharp geometric V monogram in crisp silver-white
    v_poly = [
        pt(116, 132),
        pt(176, 132),
        pt(256, 326),
        pt(336, 132),
        pt(396, 132),
        pt(280, 398),
        pt(232, 398),
    ]
    draw.polygon(v_poly, fill=(244, 244, 245, 255))

    # Vine-node stem & angled tech branches
    w = max(2, int(ss * (16 / 512)))
    draw.line([pt(256, 116), pt(256, 244)], fill=(228, 228, 231, 255), width=w)
    draw.line([pt(256, 184), pt(208, 148)], fill=(228, 228, 231, 255), width=w)
    draw.line([pt(256, 212), pt(304, 176)], fill=(228, 228, 231, 255), width=w)

    def node(cx: float, cy: float, r: float, fill: tuple[int, int, int, int], outline=None, ow: int = 0) -> None:
        px, py = pt(cx, cy)
        pr = r / 512.0 * ss
        draw.ellipse([px - pr, py - pr, px + pr, py + pr], fill=fill, outline=outline, width=ow)

    node(256, 112, 14, (250, 250, 250, 255))
    node(204, 145, 10, (212, 212, 216, 255))
    node(308, 173, 10, (212, 212, 216, 255))
    node(256, 252, 11, (9, 9, 11, 255), outline=(250, 250, 250, 255), ow=max(2, int(ss * (6 / 512))))

    return img.resize((size, size), Image.Resampling.LANCZOS)


def main() -> None:
    (ICONS_DIR / "icon.svg").write_text(SVG, encoding="utf-8")
    for name, sz in [
        ("icon.png", 512),
        ("32x32.png", 32),
        ("128x128.png", 128),
        ("128x128@2x.png", 256),
    ]:
        render_png(sz).save(ICONS_DIR / name, format="PNG")

    ico_base = render_png(256)
    ico_base.save(
        ICONS_DIR / "icon.ico",
        format="ICO",
        sizes=[(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print(f"Generated VINEWOOD icons in {ICONS_DIR}")


if __name__ == "__main__":
    main()
