// Official MirageLink GLSL ES 3.00 Shader: `lowlight_boost` (Adaptive Night Vision & Bilateral Denoise)
// Compiled inside GlShaderSandbox (`sampleVideo`, `uResolution`, `uTimeSec`, `uFrameIndex`).

uniform float uGain;

vec4 mirage_effect(vec2 uv) {
    vec4 src = sampleVideo(uv);
    vec3 center = src.rgb;
    float k = clamp(uGain, 0.0, 1.0);

    // 1. Edge-preserving 3x3 bilateral denoise before boosting shadows (prevents amplified chroma noise)
    vec2 px = vec2(1.0) / max(uResolution, vec2(1.0));
    vec3 accum = center;
    float weightSum = 1.0;
    float sigmaColor = mix(0.04, 0.14, k);

    for (int dx = -1; dx <= 1; dx++) {
        for (int dy = -1; dy <= 1; dy++) {
            if (dx == 0 && dy == 0) continue;
            vec3 n = sampleVideo(uv + vec2(float(dx), float(dy)) * px * 1.5).rgb;
            vec3 diff = n - center;
            float w = exp(-dot(diff, diff) / (2.0 * sigmaColor * sigmaColor));
            accum += n * w;
            weightSum += w;
        }
    }
    vec3 denoised = accum / weightSum;

    // 2. Shadow-selective luminance lift (leaves bright highlights intact)
    float luma = dot(denoised, vec3(0.2126, 0.7152, 0.0722));
    float shadowMask = pow(1.0 - clamp(luma, 0.0, 1.0), 1.65);
    float boostFactor = 1.0 + k * 2.4 * shadowMask;
    vec3 lifted = denoised * boostFactor;

    // Soft knee highlight shoulder compression
    lifted = lifted / (vec3(1.0) + lifted * 0.22 * k);

    // Gentle saturation recovery in lifted shadows
    float newLuma = dot(lifted, vec3(0.2126, 0.7152, 0.0722));
    lifted = mix(vec3(newLuma), lifted, 1.0 + 0.15 * k);

    return vec4(clamp(mix(center, lifted, k), 0.0, 1.0), 1.0);
}
