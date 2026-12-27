# MirageLink Official Plugins (`miragelink-plugins`)

官方单仓库（Monorepo）托管 MirageLink 全平台 `.mlplug` Wasm 沙盒插件，包含音频 DSP、虚拟相机 GLSL 着色器以及全品类传感器滤波插件。

## 插件清单

| 插件 ID | 名称 | 硬件槽位 | 说明 |
| --- | --- | --- | --- |
| `ai_denoise` | AI 实时降噪 | 虚拟麦克风 (`audio`) | 自适应门控消除风扇底噪与键盘敲击声 |
| `privacy_mosaic` | 隐私马赛克 | 虚拟相机 (`camera`) | GLSL 像素块打码保护二维码与人脸区域 |
| `film_lut` | 胶片色彩 LUT | 虚拟相机 (`camera`) | 电影级冷暖胶片色域映射 |
| `voice_tune` | 声线微调 | 虚拟麦克风 (`audio`) | 低延迟人声温暖度与存在感塑形 |
| `gps_smooth` | 坐标平滑偏移 | 定位与传感 (`sensor/gps`) | GPS 跳点限幅与平滑滤波 |
| `imu_stabilizer` | 全传感器稳像滤波 | 定位与传感 (`sensor`) | 加速度 / 陀螺仪 / 磁力计 / 气压 / 光线全轴低通降噪 |
| `frame_watermark` | 画面时间戳水印 | 虚拟相机 (`camera`) | 广播级时间与帧率工程浮标 |
| `lowlight_boost` | 暗光动态增亮 | 虚拟相机 (`camera`) | 弱光环境动态伽马提亮 |

## 本地构建

```bash
python3 scripts/build-registry.py
```

产物输出至 `dist/*.mlplug` 与根目录 `registry.json`。
