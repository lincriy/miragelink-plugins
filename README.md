# MirageLink Official Plugins (`miragelink-plugins`)

MirageLink 官方 `.mlplug` Wasm + GLSL ES 3.00 插件单仓库（Monorepo）与在线分发索引。  
所有插件均运行于 MirageLink 本地受限 **Wasmtime 沙盒** 与 **OpenGL ES 3.00 着色器沙盒**，默认零网络权限，安装前强制校验 `SHA-256` 与宿主 ABI 版本门控。

<p align="center">
  <img src="assets/covers/film_lut.webp" width="24%" alt="胶片色彩 LUT" />
  <img src="assets/covers/studio_beauty.webp" width="24%" alt="人像柔光美颜" />
  <img src="assets/covers/privacy_mosaic.webp" width="24%" alt="隐私马赛克" />
  <img src="assets/covers/imu_stabilizer.webp" width="24%" alt="全传感器稳像滤波" />
</p>

---

## 官方插件目录（10 款 · `v1.1.0`）

| 插件 | ID | 槽位 / 通道 | 核心技术实现 | 兜底策略 | 预估耗时 |
| --- | --- | --- | --- | --- | --- |
| **AI 实时降噪** | `ai_denoise` | 虚拟麦克风 (`audio`) | 110Hz Butterworth 高通去嗡声 + 自适应底噪平滑门限 + 键盘瞬态压限 | `fail_open_bypass` | `2.1ms` |
| **广播级声线塑形** | `voice_tune` | 虚拟麦克风 (`audio`) | 85Hz 高通 + 200Hz 暖声低架 + 3.2kHz 清晰度峰 + 2.5:1 软压限 | `fail_open_bypass` | `2.4ms` |
| **胶片色彩 LUT** | `film_lut` | 虚拟相机 (GLSL) | ACES Filmic 色调曲线 + Kodak 2383 青橙分离 + 动态 35mm 微颗粒 + 暗角 | `fail_open_bypass` | `1.8ms` |
| **人像柔光美颜** | `studio_beauty` | 虚拟相机 (GLSL) | YCbCr 肤色掩码 + 8-Tap 边缘保留双边磨皮 + Pro-Mist 柔光辉光 | `fail_open_bypass` | `2.6ms` |
| **隐私马赛克** | `privacy_mosaic` | 虚拟相机 (GLSL) | 4-Tap 抗闪烁像素打码 + 可调矩形遮罩 `uMaskRect` + 陶瓷细缝 | `fail_closed_mask` | `3.2ms` |
| **暗光动态增亮** | `lowlight_boost` | 虚拟相机 (GLSL) | 3×3 边缘保留双边降噪 + 暗部选择性提亮（保留高光不过曝） | `fail_open_bypass` | `3.8ms` |
| **广播取景框浮标** | `frame_watermark` | 虚拟相机 (GLSL + Overlay) | 纯 SDF 四角 L 型取景安全框 + 脉冲 REC 指示 + `mirage:overlay/v1` 工程浮标 | `fail_open_bypass` | `0.9ms` |
| **全传感器稳像滤波** | `imu_stabilizer` | 定位与传感 (`sensor`) | 覆盖加速度 / 陀螺仪 / 磁力计 / 气压 / 光线 / 距离的分通道 One-Euro Filter | `hold_last_frame` | `0.6ms` |
| **坐标平滑与防飞点** | `gps_smooth` | 定位与传感 (`gps`) | 速度门限防飞点钳制 + 自适应平滑 + 359°↔1° 圆周最短弧航向角平滑 | `hold_last_frame` | `0.4ms` |
| **剪贴板隐私脱敏** | `clipboard_guard` | 跨端剪贴板 (`clipboard`) | 零依赖拦截私钥块、API Key、JWT、Bearer、手机号与身份证号并记录审计日志 | `fail_open_bypass` | `0.3ms` |

---

## 仓库结构

```text
miragelink-plugins/
├── crates/
│   └── mlplug-sdk/          # 零依赖 Rust ABI SDK（内存、事件/音频/GPS/传感编解码、mirage:host/v1、Biquad/One-Euro）
├── plugins/
│   ├── ai_denoise/          # 音频 DSP 示例：双频带降噪 + 单元测试
│   ├── voice_tune/          # 音频 EQ 示例：Biquad 人声塑形 + 单元测试
│   ├── film_lut/            # GLSL ES 3.00 示例：Kodak 2383 电影 LUT
│   ├── studio_beauty/       # GLSL ES 3.00 示例：肤色感知双边磨皮
│   ├── privacy_mosaic/      # 安全兜底示例：fail_closed_mask + vec4 uniform
│   ├── lowlight_boost/      # 暗光双边降噪 + 曝光补偿着色器
│   ├── frame_watermark/     # GLSL + mirage:overlay/v1 混合示例
│   ├── imu_stabilizer/      # 全传感器 One-Euro 自适应滤波示例
│   ├── gps_smooth/          # GPS 轨迹防飞点与圆周航向滤波示例
│   └── clipboard_guard/     # 跨端剪贴板隐私脱敏 + ml_log 宿主调用示例
├── assets/
│   ├── covers/*.webp        # 640×360 陶瓷暗黑风封面插图（2–8 KB）
│   └── icons/*.webp         # 192×192 硬件徽章图标（3–5 KB）
├── scripts/
│   ├── generate-assets.py   # SVG → WebP 官方插图生成脚本
│   └── build-registry.py    # 编译 wasm32 + 打包 .mlplug + 计算 SHA-256 + 生成 registry.json
├── registry.json            # 在线索引（客户端主备镜像自动拉取）
└── .github/workflows/release-registry.yml
```

---

## 插件开发规范速览

### 1. Wasm 导出与 `mirage:host/v1` 宿主能力
使用 `mlplug-sdk` 即可零依赖实现 `.mlplug`：
- 必选导出：`memory`、`ml_alloc(i32) -> i32`、`ml_dealloc(i32, i32)`
- 按通道实现：`ml_on_audio_pcm(ptr, len) -> i64` 或 `ml_on_event(ptr, len) -> i64`（返回 `0` 表示零拷贝直通）
- 宿主能力：`host_log`、`host_overlay_commit`（需 `allow_overlay: true`）、`host_shader_set_uniform` / `host_shader_set_uniform_v`（需 `allow_shader_uniforms: true`）

### 2. GLSL ES 3.00 着色器沙盒规范（`GlShaderSandbox`）
插件内的 `.frag` 文件会被宿主自动包裹 `#version 300 es` 前缀与 `void main()` 入口：
- **禁止**手写 `#version`、`#extension`、`samplerExternalOES`、`void main()`、`texture2D`、`gl_FragColor`。
- 直接声明 `manifest.json` 中定义的 `uniform`，并实现：
  ```glsl
  vec4 mirage_effect(vec2 uv) {
      vec4 src = sampleVideo(uv); // 可同时使用 uResolution / uTimeSec / uFrameIndex / sampleAux(uv)
      return vec4(src.rgb, 1.0);
  }
  ```

---

## 本地构建与验证

```bash
# 1. 运行全部 Rust 单元测试
cargo test --workspace

# 2. 重新生成 WebP 封面与图标插图（可选）
python3 scripts/generate-assets.py

# 3. 编译全部 wasm32 插件并生成 dist/*.mlplug 与 registry.json
python3 scripts/build-registry.py
```

## 在线分发与第三方源订阅
- 主源（Cloudflare R2 边缘镜像）：`https://download.miragelink.cn/plugins/registry.json`
- 回退源（GitHub Raw）：`https://raw.githubusercontent.com/lincriy/miragelink-plugins/main/registry.json`
- 在 MirageLink 客户端「插件中心 → `•••` → 管理插件源」中，可随时订阅任何符合本仓库 `registry.json` 规范的第三方插件源。
