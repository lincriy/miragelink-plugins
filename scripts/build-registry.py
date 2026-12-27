#!/usr/bin/env python3
"""Build all official MirageLink .mlplug Wasm plugins and generate registry.json."""

import hashlib
import json
import os
import subprocess
import sys
import zipfile
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"
TARGET_DIR = ROOT / "target" / "wasm32-unknown-unknown" / "release"

REPO = os.environ.get("MLPLUG_REPO", "lincriy/miragelink-plugins")
RELEASE_TAG = os.environ.get("MLPLUG_RELEASE_TAG", "v1.1.0")
CDN_BASE = os.environ.get("MLPLUG_CDN_BASE", "https://download.miragelink.cn/plugins").rstrip("/")
ASSET_BASE = os.environ.get(
    "MLPLUG_ASSET_BASE",
    f"https://raw.githubusercontent.com/{REPO}/main/assets",
).rstrip("/")

CATALOG = [
    {
        "id": "ai_denoise",
        "name": "AI 实时降噪",
        "description": "110Hz 高通去嗡声 + 自适应底噪门限 + 键盘敲击抑制",
        "target_slot": "audio",
        "slot_label": "虚拟麦克风",
        "sensor_types": [],
        "icon_key": "denoise",
        "featured": True,
        "hero_badge": "AUDIO · DSP",
        "hero_subtitle": "双频带实时消除风扇嗡声与键盘敲击",
        "est_latency_ms": 2.1,
        "param_name": "降噪强度",
        "param_min": 0,
        "param_max": 100,
        "param_default": 85,
        "param_unit": "%",
    },
    {
        "id": "film_lut",
        "name": "胶片色彩 LUT",
        "description": "ACES 电影色调曲线 + Kodak 2383 青橙分离与 35mm 微颗粒",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "lut",
        "featured": True,
        "hero_badge": "CAMERA · LUT",
        "hero_subtitle": "Kodak 2383 电影级冷暖色域与微颗粒",
        "est_latency_ms": 1.8,
        "param_name": "LUT 强度",
        "param_min": 0,
        "param_max": 100,
        "param_default": 78,
        "param_unit": "%",
    },
    {
        "id": "studio_beauty",
        "name": "人像柔光美颜",
        "description": "YCbCr 肤色感知双边磨皮 + Pro-Mist 柔光辉光，背景文字锐利",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "lowlight",
        "featured": True,
        "hero_badge": "CAMERA · STUDIO",
        "hero_subtitle": "肤色感知边缘保留磨皮，专为电脑虚拟相机打造",
        "est_latency_ms": 2.6,
        "param_name": "柔光强度",
        "param_min": 0,
        "param_max": 100,
        "param_default": 65,
        "param_unit": "%",
    },
    {
        "id": "privacy_mosaic",
        "name": "隐私马赛克",
        "description": "4-Tap 抗闪烁像素打码 + Fail-Closed 隐私遮断保护",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "mosaic",
        "featured": True,
        "hero_badge": "CAMERA · PRIVACY",
        "hero_subtitle": "异常自动隐私遮断 · 二维码与敏感画面实时打码",
        "est_latency_ms": 3.2,
        "param_name": "马赛克粒度",
        "param_min": 20,
        "param_max": 100,
        "param_default": 68,
        "param_unit": "%",
    },
    {
        "id": "imu_stabilizer",
        "name": "全传感器稳像滤波",
        "description": "One-Euro 自适应滤波覆盖加速度 / 陀螺仪 / 磁力计 / 气压光线",
        "target_slot": "sensor",
        "slot_label": "定位与传感",
        "sensor_types": ["accel", "gyro", "mag", "baro", "light", "proximity"],
        "icon_key": "imu",
        "featured": True,
        "hero_badge": "SENSOR · 9-DOF",
        "hero_subtitle": "低速极稳、高速零滞后的全轴 One-Euro 滤波器",
        "est_latency_ms": 0.6,
        "param_name": "低通滤波强度",
        "param_min": 10,
        "param_max": 100,
        "param_default": 76,
        "param_unit": "%",
    },
    {
        "id": "clipboard_guard",
        "name": "剪贴板隐私脱敏",
        "description": "跨端同步自动拦截私钥、API Key、JWT、手机号与身份证号",
        "target_slot": "sensor",
        "slot_label": "跨端剪贴板",
        "sensor_types": ["gps"],
        "icon_key": "generic",
        "featured": False,
        "hero_badge": "PRIVACY · CLIPBOARD",
        "hero_subtitle": "跨端剪贴板与录屏演示防凭据泄露",
        "est_latency_ms": 0.3,
        "param_name": "脱敏严格度",
        "param_min": 50,
        "param_max": 100,
        "param_default": 100,
        "param_unit": "%",
    },
    {
        "id": "voice_tune",
        "name": "广播级声线塑形",
        "description": "Biquad 暖声低架 + 3.2kHz 清晰度峰 + 广播级人声压限",
        "target_slot": "audio",
        "slot_label": "虚拟麦克风",
        "sensor_types": [],
        "icon_key": "voice",
        "featured": False,
        "est_latency_ms": 2.4,
        "param_name": "基频与暖度",
        "param_min": -60,
        "param_max": 60,
        "param_default": -20,
        "param_unit": "ct",
    },
    {
        "id": "gps_smooth",
        "name": "坐标平滑与防飞点",
        "description": "速度门限剔除 GPS 飞点 + 自适应坐标与圆周航向角平滑",
        "target_slot": "sensor",
        "slot_label": "定位与传感",
        "sensor_types": ["gps"],
        "icon_key": "gps",
        "featured": False,
        "est_latency_ms": 0.4,
        "param_name": "平滑滤波系数",
        "param_min": 10,
        "param_max": 100,
        "param_default": 72,
        "param_unit": "%",
    },
    {
        "id": "frame_watermark",
        "name": "广播取景框浮标",
        "description": "GLSL 安全框对焦标尺 + 脉冲 REC 指示 + Overlay 工程浮标",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "watermark",
        "featured": False,
        "est_latency_ms": 0.9,
        "param_name": "浮标透明度",
        "param_min": 20,
        "param_max": 100,
        "param_default": 88,
        "param_unit": "%",
    },
    {
        "id": "lowlight_boost",
        "name": "暗光动态增亮",
        "description": "3×3 边缘保留双边降噪 + 暗部选择性提亮（高光不过曝）",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "lowlight",
        "featured": False,
        "est_latency_ms": 3.8,
        "param_name": "暗部增益",
        "param_min": 0,
        "param_max": 100,
        "param_default": 75,
        "param_unit": "%",
    },
]


def build_wasm():
    cmd = [
        "cargo",
        "build",
        "--release",
        "--target",
        "wasm32-unknown-unknown",
        "--workspace",
    ]
    subprocess.run(cmd, cwd=ROOT, check=True)


def pack_plugin(meta: dict) -> dict:
    pid = meta["id"]
    pdir = ROOT / "plugins" / pid
    manifest_path = pdir / "manifest.json"
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    wasm_path = TARGET_DIR / f"{pid}.wasm"
    if not wasm_path.is_file():
        raise FileNotFoundError(f"missing compiled wasm: {wasm_path}")

    DIST.mkdir(parents=True, exist_ok=True)
    archive_name = f"{pid}-{manifest['version']}.mlplug"
    archive_path = DIST / archive_name

    with zipfile.ZipFile(archive_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        zf.write(manifest_path, "manifest.json")
        zf.write(wasm_path, manifest.get("entry_wasm", "plugin.wasm"))
        for shader in manifest.get("shaders", []):
            entry = shader["entry"]
            shader_src = pdir / entry
            if not shader_src.is_file():
                raise FileNotFoundError(f"missing shader {shader_src}")
            zf.write(shader_src, entry)

    data = archive_path.read_bytes()
    sha256 = hashlib.sha256(data).hexdigest()

    signature = ""
    signing_key_hex = os.environ.get("MLPLUG_SIGNING_KEY", "").strip()
    if signing_key_hex:
        try:
            from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
            key = Ed25519PrivateKey.from_private_bytes(bytes.fromhex(signing_key_hex))
            signature = "ed25519:" + key.sign(data).hex()
        except Exception as exc:
            print(f"[warn] skipping ed25519 signing: {exc}", file=sys.stderr)

    gh_url = f"https://github.com/{REPO}/releases/download/{RELEASE_TAG}/{archive_name}"
    cdn_url = f"{CDN_BASE}/{RELEASE_TAG}/{archive_name}"
    icon_file = ROOT / "assets" / "icons" / f"{pid}.webp"
    cover_file = ROOT / "assets" / "covers" / f"{pid}.webp"

    return {
        "id": pid,
        "name": meta["name"],
        "version": manifest["version"],
        "description": meta["description"],
        "target_slot": meta["target_slot"],
        "slot_label": meta["slot_label"],
        "channels": manifest.get("channels", []),
        "sensor_types": meta.get("sensor_types", []),
        "has_shader": len(manifest.get("shaders", [])) > 0,
        "allow_overlay": bool(manifest.get("permissions", {}).get("allow_overlay", False)),
        "placement": manifest.get("placement", "edge_capable"),
        "fail_policy": manifest.get("fail_policy", "fail_open_bypass"),
        "min_host_api": 1,
        "abi_version": 1,
        "size_bytes": len(data),
        "sha256": sha256,
        "signature": signature,
        "download_url": gh_url,
        "mirror_url": cdn_url,
        "icon_key": meta["icon_key"],
        "icon_url": f"{ASSET_BASE}/icons/{pid}.webp" if icon_file.is_file() else "",
        "cover_url": f"{ASSET_BASE}/covers/{pid}.webp" if cover_file.is_file() else "",
        "featured": bool(meta.get("featured", False)),
        "hero_badge": meta.get("hero_badge", ""),
        "hero_subtitle": meta.get("hero_subtitle", ""),
        "est_latency_ms": meta["est_latency_ms"],
        "param_name": meta["param_name"],
        "param_min": meta["param_min"],
        "param_max": meta["param_max"],
        "param_default": meta["param_default"],
        "param_unit": meta["param_unit"],
        "official": True,
    }


def main():
    build_wasm()
    plugins = [pack_plugin(m) for m in CATALOG]
    registry = {
        "schema_version": 1,
        "generated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "release_tag": RELEASE_TAG,
        "mirrors": {
            "primary": f"{CDN_BASE}/registry.json",
            "fallback": f"https://raw.githubusercontent.com/{REPO}/main/registry.json",
        },
        "plugins": plugins,
    }
    raw = json.dumps(registry, ensure_ascii=False, indent=2) + "\n"
    (ROOT / "registry.json").write_text(raw, encoding="utf-8")
    (DIST / "registry.json").write_text(raw, encoding="utf-8")
    print(f"Built {len(plugins)} official .mlplug archives into {DIST}")
    for p in plugins:
        print(f"  - {p['id']} v{p['version']} ({p['size_bytes']} B) sha256={p['sha256'][:12]}...")


if __name__ == "__main__":
    main()
