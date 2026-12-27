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
RELEASE_TAG = os.environ.get("MLPLUG_RELEASE_TAG", "v1.0.0")
CDN_BASE = os.environ.get("MLPLUG_CDN_BASE", "https://download.miragelink.cn/plugins").rstrip("/")

CATALOG = [
    {
        "id": "ai_denoise",
        "name": "AI 实时降噪",
        "description": "消除风扇底噪与键盘敲击声",
        "target_slot": "audio",
        "slot_label": "虚拟麦克风",
        "sensor_types": [],
        "icon_key": "denoise",
        "featured": True,
        "hero_badge": "AUDIO · DSP",
        "hero_subtitle": "实时消除风扇底噪与键盘敲击声",
        "est_latency_ms": 2.1,
        "param_name": "降噪强度",
        "param_min": 0,
        "param_max": 100,
        "param_default": 85,
        "param_unit": "%",
    },
    {
        "id": "privacy_mosaic",
        "name": "隐私马赛克",
        "description": "自动模糊二维码与人脸敏感区域",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "mosaic",
        "featured": True,
        "hero_badge": "CAMERA · PRIVACY",
        "hero_subtitle": "二维码与人脸敏感区域自动打码保护",
        "est_latency_ms": 3.4,
        "param_name": "马赛克粒度",
        "param_min": 20,
        "param_max": 100,
        "param_default": 68,
        "param_unit": "%",
    },
    {
        "id": "film_lut",
        "name": "胶片色彩 LUT",
        "description": "实时加载电影级冷暖色域映射",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "lut",
        "featured": True,
        "hero_badge": "CAMERA · LUT",
        "hero_subtitle": "电影级冷暖胶片色域实时映射",
        "est_latency_ms": 1.8,
        "param_name": "LUT 强度",
        "param_min": 0,
        "param_max": 100,
        "param_default": 78,
        "param_unit": "%",
    },
    {
        "id": "voice_tune",
        "name": "声线微调",
        "description": "低延迟基频与人声温暖度调节",
        "target_slot": "audio",
        "slot_label": "虚拟麦克风",
        "sensor_types": [],
        "icon_key": "voice",
        "featured": False,
        "est_latency_ms": 2.8,
        "param_name": "基频偏移",
        "param_min": -60,
        "param_max": 60,
        "param_default": -25,
        "param_unit": "ct",
    },
    {
        "id": "gps_smooth",
        "name": "坐标平滑偏移",
        "description": "抑制 GPS 定位漂移与跳点毛刺",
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
        "id": "imu_stabilizer",
        "name": "全传感器稳像滤波",
        "description": "加速度 / 陀螺仪 / 磁力计 / 气压光线全轴降噪",
        "target_slot": "sensor",
        "slot_label": "定位与传感",
        "sensor_types": ["accel", "gyro", "mag", "baro", "light", "proximity"],
        "icon_key": "imu",
        "featured": True,
        "hero_badge": "SENSOR · 9-DOF",
        "hero_subtitle": "加速度 / 陀螺仪 / 磁力计 / 气压光线全轴滤波",
        "est_latency_ms": 0.6,
        "param_name": "低通滤波强度",
        "param_min": 10,
        "param_max": 100,
        "param_default": 76,
        "param_unit": "%",
    },
    {
        "id": "frame_watermark",
        "name": "画面时间戳水印",
        "description": "叠加广播级时间与帧率工程浮标",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "watermark",
        "featured": False,
        "est_latency_ms": 0.9,
        "param_name": "水印透明度",
        "param_min": 20,
        "param_max": 100,
        "param_default": 88,
        "param_unit": "%",
    },
    {
        "id": "lowlight_boost",
        "name": "暗光动态增亮",
        "description": "弱光环境下低噪点曝光补偿",
        "target_slot": "camera",
        "slot_label": "虚拟相机",
        "sensor_types": [],
        "icon_key": "lowlight",
        "featured": False,
        "est_latency_ms": 4.1,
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

    # Optional Ed25519 signature when MLPLUG_SIGNING_KEY (hex 32-byte seed) is provided in CI.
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
        "icon_url": "",
        "cover_url": "",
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
    entries = [pack_plugin(item) for item in CATALOG]
    registry = {
        "schema_version": 1,
        "repo": REPO,
        "release_tag": RELEASE_TAG,
        "updated_at": datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "mirrors": [
            {"id": "r2", "label": "R2 边缘镜像", "registry_url": f"{CDN_BASE}/registry.json"},
            {
                "id": "github",
                "label": "GitHub 官方源",
                "registry_url": f"https://raw.githubusercontent.com/{REPO}/main/registry.json",
            },
        ],
        "plugins": entries,
    }
    reg_path = ROOT / "registry.json"
    reg_path.write_text(json.dumps(registry, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    (DIST / "registry.json").write_text(reg_path.read_text(encoding="utf-8"), encoding="utf-8")
    print(f"Built {len(entries)} official .mlplug packages -> {DIST}")
    for e in entries:
        print(f"  - {e['id']} v{e['version']} ({e['size_bytes']} B, sha256={e['sha256'][:12]}...)")


if __name__ == "__main__":
    main()
