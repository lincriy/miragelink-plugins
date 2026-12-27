#!/usr/bin/env python3
"""Generate crisp Ceramic-Obsidian editorial WebP covers (640x360) and icons (192x192)
for all official MirageLink plugins via vector SVG -> rsvg-convert -> Pillow WebP."""

import io
import math
import subprocess
from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
COVERS_DIR = ROOT / "assets" / "covers"
ICONS_DIR = ROOT / "assets" / "icons"


def render_svg_to_webp(svg: str, out_path: Path, width: int, height: int, quality: int = 88):
    out_path.parent.mkdir(parents=True, exist_ok=True)
    proc = subprocess.run(
        ["rsvg-convert", "-w", str(width), "-h", str(height), "-f", "png"],
        input=svg.encode("utf-8"),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=True,
    )
    img = Image.open(io.BytesIO(proc.stdout)).convert("RGBA")
    img.save(out_path, format="WEBP", quality=quality, method=6)


def cover_shell(defs: str, body: str) -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 640 360" width="640" height="360">
  <defs>
    <linearGradient id="bgBase" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0%" stop-color="#171B24"/>
      <stop offset="100%" stop-color="#0B0D12"/>
    </linearGradient>
    <pattern id="microGrid" width="24" height="24" patternUnits="userSpaceOnUse">
      <circle cx="12" cy="12" r="0.9" fill="#FFFFFF" fill-opacity="0.06"/>
    </pattern>
    {defs}
  </defs>
  <rect width="640" height="360" fill="url(#bgBase)"/>
  <rect width="640" height="360" fill="url(#microGrid)"/>
  {body}
</svg>"""


def icon_shell(defs: str, glyph: str, accent: str = "#10B981") -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 192 192" width="192" height="192">
  <defs>
    <linearGradient id="ib" x1="0" y1="0" x2="0.8" y2="1">
      <stop offset="0%" stop-color="#222734"/>
      <stop offset="100%" stop-color="#0D1017"/>
    </linearGradient>
    <radialGradient id="iglow" cx="50%" cy="32%" r="60%">
      <stop offset="0%" stop-color="{accent}" stop-opacity="0.24"/>
      <stop offset="100%" stop-color="{accent}" stop-opacity="0"/>
    </radialGradient>
    {defs}
  </defs>
  <rect x="4" y="4" width="184" height="184" rx="44" fill="url(#ib)" stroke="#FFFFFF" stroke-opacity="0.14" stroke-width="2"/>
  <rect x="4" y="4" width="184" height="184" rx="44" fill="url(#iglow)"/>
  {glyph}
</svg>"""


def build_covers() -> dict:
    covers = {}

    # 1. ai_denoise — dual-band spectrum + clean emerald vocal envelope
    bars = []
    for i in range(28):
        x = 76 + i * 18
        raw_h = 26 + int(78 * abs(math.sin(i * 0.55 + 0.4)) + (18 if i % 4 == 0 else 0))
        clean_h = int(raw_h * (0.88 if 7 <= i <= 20 else 0.16))
        bars.append(
            f'<rect x="{x}" y="{182 - raw_h // 2}" width="8" height="{raw_h}" rx="4" fill="#64748B" fill-opacity="0.28"/>'
        )
        bars.append(
            f'<rect x="{x}" y="{182 - clean_h // 2}" width="8" height="{clean_h}" rx="4" fill="url(#emBar)"/>'
        )
    covers["ai_denoise"] = cover_shell(
        """<radialGradient id="g1" cx="50%" cy="48%" r="52%">
             <stop offset="0%" stop-color="#10B981" stop-opacity="0.26"/>
             <stop offset="100%" stop-color="#10B981" stop-opacity="0"/>
           </radialGradient>
           <linearGradient id="emBar" x1="0" y1="0" x2="0" y2="1">
             <stop offset="0%" stop-color="#6EE7B7"/>
             <stop offset="100%" stop-color="#059669"/>
           </linearGradient>""",
        f'<rect width="640" height="360" fill="url(#g1)"/>'
        f'<line x1="64" y1="182" x2="576" y2="182" stroke="#10B981" stroke-opacity="0.25" stroke-dasharray="4 6"/>'
        + "".join(bars),
    )

    # 2. film_lut — centered split studio frame (cool raw vs Kodak 2383 warm cinema)
    covers["film_lut"] = cover_shell(
        """<linearGradient id="coolHalf" x1="0" y1="0" x2="1" y2="1">
             <stop offset="0%" stop-color="#1E293B"/><stop offset="100%" stop-color="#0F172A"/>
           </linearGradient>
           <linearGradient id="warmHalf" x1="0" y1="0" x2="1" y2="1">
             <stop offset="0%" stop-color="#452719"/><stop offset="100%" stop-color="#1A110C"/>
           </linearGradient>
           <radialGradient id="sunWarm" cx="50%" cy="45%" r="48%">
             <stop offset="0%" stop-color="#F59E0B" stop-opacity="0.48"/>
             <stop offset="100%" stop-color="#F59E0B" stop-opacity="0"/>
           </radialGradient>""",
        """<rect x="0" y="0" width="320" height="360" fill="url(#coolHalf)"/>
           <rect x="320" y="0" width="320" height="360" fill="url(#warmHalf)"/>
           <rect x="320" y="0" width="320" height="360" fill="url(#sunWarm)"/>
           <circle cx="320" cy="176" r="88" fill="#1E293B" stroke="#94A3B8" stroke-opacity="0.35" stroke-width="2"/>
           <path d="M320 88 A88 88 0 0 1 320 264 Z" fill="#D97706" fill-opacity="0.72"/>
           <circle cx="320" cy="176" r="46" fill="#0F131A" stroke="#FFFFFF" stroke-opacity="0.25" stroke-width="1.5"/>
           <circle cx="320" cy="176" r="18" fill="#FBBF24" fill-opacity="0.85"/>
           <line x1="320" y1="24" x2="320" y2="336" stroke="#FFFFFF" stroke-opacity="0.7" stroke-width="1.5"/>
           <circle cx="320" cy="176" r="5" fill="#FFFFFF"/>""",
    )

    # 3. privacy_mosaic — centered ceramic mosaic grid + privacy lock shield
    tiles = []
    shades = ["#E2E8F0", "#64748B", "#94A3B8", "#334155", "#CBD5E1", "#475569", "#1E293B", "#10B981"]
    for r in range(6):
        for c in range(10):
            x = 140 + c * 36
            y = 74 + r * 36
            col = shades[(r * 7 + c * 3) % len(shades)]
            op = "0.85" if (2 <= r <= 3 and 4 <= c <= 5) else "0.34"
            tiles.append(f'<rect x="{x}" y="{y}" width="31" height="31" rx="7" fill="{col}" fill-opacity="{op}"/>')
    covers["privacy_mosaic"] = cover_shell(
        """<radialGradient id="pg" cx="50%" cy="50%" r="48%">
             <stop offset="0%" stop-color="#10B981" stop-opacity="0.24"/>
             <stop offset="100%" stop-color="#10B981" stop-opacity="0"/>
           </radialGradient>""",
        '<rect width="640" height="360" fill="url(#pg)"/>'
        + "".join(tiles)
        + """<rect x="268" y="132" width="104" height="104" rx="26" fill="#0F131A" fill-opacity="0.92" stroke="#10B981" stroke-width="2"/>
             <path d="M320 156 L346 167 V187 C346 204 335 217 320 223 C305 217 294 204 294 187 V167 Z" fill="#10B981" fill-opacity="0.18" stroke="#34D399" stroke-width="3"/>
             <path d="M309 189 L317 197 L333 179" fill="none" stroke="#FFFFFF" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>""",
    )

    # 4. studio_beauty — warm portrait key-light halo + soft Pro-Mist rings
    covers["studio_beauty"] = cover_shell(
        """<radialGradient id="sb1" cx="50%" cy="46%" r="46%">
             <stop offset="0%" stop-color="#F9A8D4" stop-opacity="0.34"/>
             <stop offset="50%" stop-color="#F59E0B" stop-opacity="0.16"/>
             <stop offset="100%" stop-color="#0B0D12" stop-opacity="0"/>
           </radialGradient>
           <linearGradient id="ring" x1="0" y1="0" x2="1" y2="1">
             <stop offset="0%" stop-color="#FDE68A"/>
             <stop offset="50%" stop-color="#F9A8D4"/>
             <stop offset="100%" stop-color="#FDBA74"/>
           </linearGradient>""",
        """<rect width="640" height="360" fill="url(#sb1)"/>
           <circle cx="320" cy="176" r="102" fill="none" stroke="url(#ring)" stroke-opacity="0.28" stroke-width="18"/>
           <circle cx="320" cy="176" r="76" fill="none" stroke="url(#ring)" stroke-width="3.5"/>
           <circle cx="320" cy="160" r="24" fill="#FDE68A" fill-opacity="0.88"/>
           <path d="M276 226 C282 198 358 198 364 226" fill="#FDBA74" fill-opacity="0.72"/>
           <path d="M402 108 L408 122 L422 128 L408 134 L402 148 L396 134 L382 128 L396 122 Z" fill="#FEF3C7"/>
           <path d="M236 128 L240 136 L248 140 L240 144 L236 152 L232 144 L224 140 L232 136 Z" fill="#FBCFE8" fill-opacity="0.9"/>""",
    )

    # 5. imu_stabilizer — 9-DOF orbital rings + dual raw vs One-Euro smooth wave
    raw_pts = []
    smooth_pts = []
    for i in range(44):
        x = 64 + i * 11.8
        base = 186 + math.sin(i * 0.24) * 44
        jitter = math.sin(i * 2.3) * 24 + (26 if i in (14, 29) else 0)
        raw_pts.append(f"{x:.1f},{base + jitter:.1f}")
        smooth_pts.append(f"{x:.1f},{base:.1f}")
    covers["imu_stabilizer"] = cover_shell(
        """<radialGradient id="ig" cx="50%" cy="50%" r="48%">
             <stop offset="0%" stop-color="#38BDF8" stop-opacity="0.22"/>
             <stop offset="100%" stop-color="#10B981" stop-opacity="0"/>
           </radialGradient>""",
        f'<rect width="640" height="360" fill="url(#ig)"/>'
        f'<ellipse cx="320" cy="180" rx="145" ry="52" fill="none" stroke="#94A3B8" stroke-opacity="0.22" stroke-width="1.5" transform="rotate(-18 320 180)"/>'
        f'<ellipse cx="320" cy="180" rx="145" ry="52" fill="none" stroke="#38BDF8" stroke-opacity="0.26" stroke-width="1.5" transform="rotate(18 320 180)"/>'
        f'<polyline points="{" ".join(raw_pts)}" fill="none" stroke="#94A3B8" stroke-opacity="0.45" stroke-width="2" stroke-dasharray="5 5"/>'
        f'<polyline points="{" ".join(smooth_pts)}" fill="none" stroke="#10B981" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"/>'
        f'<circle cx="320" cy="180" r="8" fill="#10B981" stroke="#FFFFFF" stroke-width="2.5"/>',
    )

    # 6. clipboard_guard — floating ceramic redacted token cards + lock
    covers["clipboard_guard"] = cover_shell(
        """<radialGradient id="cg" cx="50%" cy="48%" r="48%">
             <stop offset="0%" stop-color="#10B981" stop-opacity="0.24"/>
             <stop offset="100%" stop-color="#10B981" stop-opacity="0"/>
           </radialGradient>""",
        """<rect width="640" height="360" fill="url(#cg)"/>
           <rect x="130" y="96" width="380" height="168" rx="22" fill="#141821" stroke="#FFFFFF" stroke-opacity="0.14" stroke-width="1.5"/>
           <rect x="162" y="130" width="112" height="18" rx="9" fill="#334155"/>
           <rect x="286" y="130" width="164" height="18" rx="9" fill="#10B981" fill-opacity="0.28" stroke="#10B981" stroke-opacity="0.65"/>
           <rect x="162" y="168" width="144" height="18" rx="9" fill="#334155"/>
           <rect x="318" y="168" width="132" height="18" rx="9" fill="#F59E0B" fill-opacity="0.25" stroke="#F59E0B" stroke-opacity="0.6"/>
           <rect x="162" y="206" width="210" height="18" rx="9" fill="#1E293B"/>
           <circle cx="486" cy="240" r="36" fill="#0F131A" stroke="#10B981" stroke-width="2.5"/>
           <rect x="472" y="236" width="28" height="22" rx="6" fill="#10B981"/>
           <path d="M478 236 V229 A8 8 0 0 1 494 229 V236" fill="none" stroke="#6EE7B7" stroke-width="3"/>""",
    )

    # 7. voice_tune — harmonic acoustic ribbons
    covers["voice_tune"] = cover_shell(
        """<radialGradient id="vg" cx="50%" cy="50%" r="48%">
             <stop offset="0%" stop-color="#818CF8" stop-opacity="0.28"/>
             <stop offset="100%" stop-color="#818CF8" stop-opacity="0"/>
           </radialGradient>""",
        """<rect width="640" height="360" fill="url(#vg)"/>
           <path d="M60 190 C140 90, 210 270, 320 180 C430 90, 500 260, 580 170" fill="none" stroke="#94A3B8" stroke-opacity="0.38" stroke-width="2.5" stroke-dasharray="6 6"/>
           <path d="M60 185 C150 115, 220 245, 320 175 C420 105, 495 235, 580 175" fill="none" stroke="#A5B4FC" stroke-width="4" stroke-linecap="round"/>
           <path d="M60 185 C150 140, 220 220, 320 180 C420 140, 495 215, 580 180" fill="none" stroke="#FFFFFF" stroke-opacity="0.82" stroke-width="2" stroke-linecap="round"/>""",
    )

    # 8. gps_smooth — clean trajectory path with clamped outlier pin
    covers["gps_smooth"] = cover_shell(
        """<radialGradient id="gg" cx="50%" cy="50%" r="50%">
             <stop offset="0%" stop-color="#10B981" stop-opacity="0.22"/>
             <stop offset="100%" stop-color="#10B981" stop-opacity="0"/>
           </radialGradient>""",
        """<rect width="640" height="360" fill="url(#gg)"/>
           <path d="M88 242 L180 198 L252 108 L322 214 L416 112 L532 142" fill="none" stroke="#94A3B8" stroke-opacity="0.42" stroke-width="2" stroke-dasharray="5 5"/>
           <circle cx="252" cy="108" r="6" fill="#EF4444" fill-opacity="0.75"/>
           <circle cx="416" cy="112" r="6" fill="#EF4444" fill-opacity="0.75"/>
           <path d="M88 242 C180 218, 250 182, 336 174 C418 166, 470 156, 536 142" fill="none" stroke="#10B981" stroke-width="4" stroke-linecap="round"/>
           <circle cx="336" cy="174" r="18" fill="#10B981" fill-opacity="0.22"/>
           <circle cx="336" cy="174" r="7" fill="#FFFFFF" stroke="#10B981" stroke-width="3"/>""",
    )

    # 9. frame_watermark — broadcast viewfinder L-brackets + REC pulse
    covers["frame_watermark"] = cover_shell(
        "",
        """<path d="M96 114 V72 H138 M502 72 H544 V114 M96 246 V288 H138 M502 288 H544 V246" fill="none" stroke="#E2E8F0" stroke-width="3.5" stroke-linecap="round"/>
           <line x1="304" y1="180" x2="336" y2="180" stroke="#FFFFFF" stroke-opacity="0.5" stroke-width="1.5"/>
           <line x1="320" y1="164" x2="320" y2="196" stroke="#FFFFFF" stroke-opacity="0.5" stroke-width="1.5"/>
           <circle cx="144" cy="110" r="14" fill="#EF4444" fill-opacity="0.28"/>
           <circle cx="144" cy="110" r="6" fill="#EF4444"/>
           <rect x="164" y="102" width="112" height="16" rx="8" fill="#FFFFFF" fill-opacity="0.16"/>
           <rect x="116" y="250" width="408" height="22" rx="11" fill="#0F131A" stroke="#FFFFFF" stroke-opacity="0.14"/>
           <rect x="128" y="258" width="248" height="6" rx="3" fill="#10B981"/>""",
    )

    # 10. lowlight_boost — nocturnal aperture + shadow lift curve
    covers["lowlight_boost"] = cover_shell(
        """<radialGradient id="lg" cx="50%" cy="48%" r="48%">
             <stop offset="0%" stop-color="#FDE68A" stop-opacity="0.34"/>
             <stop offset="60%" stop-color="#38BDF8" stop-opacity="0.12"/>
             <stop offset="100%" stop-color="#0B0D12" stop-opacity="0"/>
           </radialGradient>""",
        """<rect width="640" height="360" fill="url(#lg)"/>
           <circle cx="320" cy="176" r="90" fill="none" stroke="#94A3B8" stroke-opacity="0.28" stroke-width="2" stroke-dasharray="6 8"/>
           <circle cx="320" cy="176" r="60" fill="#FEF3C7" fill-opacity="0.12" stroke="#FDE68A" stroke-width="2.5"/>
           <path d="M332 138 A42 42 0 1 0 356 202 A32 32 0 1 1 332 138 Z" fill="#FDE68A"/>
           <circle cx="358" cy="150" r="4" fill="#FFFFFF"/>
           <circle cx="272" cy="136" r="2.5" fill="#FFFFFF" fill-opacity="0.7"/>""",
    )
    return covers


def build_icons() -> dict:
    icons = {}
    icons["ai_denoise"] = icon_shell(
        "",
        """<rect x="46" y="80" width="12" height="36" rx="6" fill="#64748B"/>
           <rect x="68" y="64" width="12" height="68" rx="6" fill="#94A3B8"/>
           <rect x="90" y="46" width="12" height="104" rx="6" fill="#FFFFFF"/>
           <rect x="112" y="58" width="12" height="80" rx="6" fill="#34D399"/>
           <rect x="134" y="76" width="12" height="44" rx="6" fill="#94A3B8"/>""",
        "#10B981",
    )
    icons["film_lut"] = icon_shell(
        "",
        """<circle cx="96" cy="96" r="52" fill="#475569"/>
           <path d="M96 44 A52 52 0 0 1 96 148 Z" fill="#D99B66"/>
           <circle cx="96" cy="96" r="20" fill="#12161F"/>
           <circle cx="96" cy="96" r="52" fill="none" stroke="#FFFFFF" stroke-opacity="0.35" stroke-width="3"/>""",
        "#F59E0B",
    )
    icons["privacy_mosaic"] = icon_shell(
        "",
        """<rect x="46" y="46" width="28" height="28" rx="7" fill="#E2E8F0"/>
           <rect x="82" y="46" width="28" height="28" rx="7" fill="#475569"/>
           <rect x="118" y="46" width="28" height="28" rx="7" fill="#94A3B8"/>
           <rect x="46" y="82" width="28" height="28" rx="7" fill="#64748B"/>
           <rect x="82" y="82" width="28" height="28" rx="7" fill="#FFFFFF"/>
           <rect x="118" y="82" width="28" height="28" rx="7" fill="#334155"/>
           <rect x="46" y="118" width="28" height="28" rx="7" fill="#94A3B8"/>
           <rect x="82" y="118" width="28" height="28" rx="7" fill="#10B981"/>
           <rect x="118" y="118" width="28" height="28" rx="7" fill="#E2E8F0"/>""",
        "#10B981",
    )
    icons["studio_beauty"] = icon_shell(
        "",
        """<circle cx="96" cy="96" r="46" fill="none" stroke="#FDE68A" stroke-width="6"/>
           <path d="M96 58 L104 82 L128 90 L104 98 L96 122 L88 98 L64 90 L88 82 Z" fill="#FFFFFF"/>
           <circle cx="132" cy="60" r="6" fill="#F9A8D4"/>""",
        "#F472B6",
    )
    icons["voice_tune"] = icon_shell(
        "",
        """<path d="M36 104 C62 52, 82 52, 96 96 C110 140, 130 140, 156 88" fill="none" stroke="#64748B" stroke-width="7" stroke-linecap="round"/>
           <path d="M36 96 C62 66, 82 66, 96 96 C110 126, 130 126, 156 96" fill="none" stroke="#A5B4FC" stroke-width="8" stroke-linecap="round"/>""",
        "#818CF8",
    )
    icons["gps_smooth"] = icon_shell(
        "",
        """<path d="M42 134 C72 128, 86 98, 108 88 C126 80, 138 72, 150 58" fill="none" stroke="#10B981" stroke-width="8" stroke-linecap="round"/>
           <circle cx="108" cy="88" r="18" fill="#10B981" fill-opacity="0.25"/>
           <circle cx="108" cy="88" r="9" fill="#FFFFFF"/>""",
        "#10B981",
    )
    icons["imu_stabilizer"] = icon_shell(
        "",
        """<ellipse cx="96" cy="96" rx="54" ry="24" fill="none" stroke="#94A3B8" stroke-width="5" transform="rotate(-32 96 96)"/>
           <ellipse cx="96" cy="96" rx="54" ry="24" fill="none" stroke="#38BDF8" stroke-width="5" transform="rotate(32 96 96)"/>
           <circle cx="96" cy="96" r="12" fill="#10B981" stroke="#FFFFFF" stroke-width="4"/>""",
        "#38BDF8",
    )
    icons["clipboard_guard"] = icon_shell(
        "",
        """<rect x="52" y="42" width="88" height="108" rx="18" fill="none" stroke="#CBD5E1" stroke-width="6"/>
           <rect x="74" y="34" width="44" height="18" rx="9" fill="#FFFFFF"/>
           <rect x="68" y="76" width="56" height="10" rx="5" fill="#64748B"/>
           <rect x="68" y="98" width="56" height="10" rx="5" fill="#10B981"/>
           <rect x="68" y="120" width="36" height="10" rx="5" fill="#64748B"/>""",
        "#10B981",
    )
    icons["frame_watermark"] = icon_shell(
        "",
        """<path d="M52 74 V52 H74 M118 52 H140 V74 M52 118 V140 H74 M118 140 H140 V118" fill="none" stroke="#E2E8F0" stroke-width="7" stroke-linecap="round"/>
           <circle cx="74" cy="76" r="8" fill="#EF4444"/>
           <rect x="66" y="116" width="60" height="10" rx="5" fill="#10B981"/>""",
        "#EF4444",
    )
    icons["lowlight_boost"] = icon_shell(
        "",
        """<circle cx="96" cy="96" r="46" fill="none" stroke="#94A3B8" stroke-opacity="0.45" stroke-width="5" stroke-dasharray="10 10"/>
           <path d="M106 60 A36 36 0 1 0 128 118 A28 28 0 1 1 106 60 Z" fill="#FDE68A"/>
           <circle cx="126" cy="72" r="5" fill="#FFFFFF"/>""",
        "#FDE68A",
    )
    return icons


def main():
    for pid, svg in build_covers().items():
        out = COVERS_DIR / f"{pid}.webp"
        render_svg_to_webp(svg, out, 640, 360)
        print(f"cover: {out.relative_to(ROOT)} ({out.stat().st_size} bytes)")
    for pid, svg in build_icons().items():
        out = ICONS_DIR / f"{pid}.webp"
        render_svg_to_webp(svg, out, 192, 192)
        print(f"icon:  {out.relative_to(ROOT)} ({out.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
