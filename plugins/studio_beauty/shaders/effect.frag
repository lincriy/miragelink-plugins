// Official MirageLink GLSL ES 3.00 Shader: `studio_beauty` (Skin-Aware Softening + Pro-Mist Glow)
// Compiled inside GlShaderSandbox (`sampleVideo`, `uResolution`, `uTimeSec`, `uFrameIndex`).

uniform float uStrength;

float skinMask(vec3 rgb) {
    // YCbCr skin-tone probability mask (keeps hair, glasses, and text sharp)
    float cb = -0.168736 * rgb.r - 0.331264 * rgb.g + 0.5 * rgb.b + 0.5;
    float cr =  0.5 * rgb.r - 0.418688 * rgb.g - 0.081312 * rgb.b + 0.5;
    float cbOk = smoothstep(0.28, 0.36, cb) * (1.0 - smoothstep(0.47, 0.54, cb));
    float crOk = smoothstep(0.51, 0.57, cr) * (1.0 - smoothstep(0.69, 0.76, cr));
    return clamp(cbOk * crOk, 0.0, 1.0);
}

vec4 mirage_effect(vec2 uv) {
    vec4 src = sampleVideo(uv);
    vec3 center = src.rgb;
    float k = clamp(uStrength, 0.0, 1.0);
    if (k <= 0.001) {
        return vec4(center, 1.0);
    }

    vec2 px = vec2(1.0) / max(uResolution, vec2(1.0));
    float mask = skinMask(center);

    // 8-tap bilateral skin smoother (preserves facial contours & eyes)
    vec3 smoothRgb = center;
    float wSum = 1.0;
    float rad = mix(1.5, 3.2, k);
    float colorSigma = 0.11;

    vec2 offsets[8];
    offsets[0] = vec2( 1.0,  0.0);
    offsets[1] = vec2(-1.0,  0.0);
    offsets[2] = vec2( 0.0,  1.0);
    offsets[3] = vec2( 0.0, -1.0);
    offsets[4] = vec2( 0.7,  0.7);
    offsets[5] = vec2(-0.7,  0.7);
    offsets[6] = vec2( 0.7, -0.7);
    offsets[7] = vec2(-0.7, -0.7);

    for (int i = 0; i < 8; i++) {
        vec3 s = sampleVideo(uv + offsets[i] * px * rad).rgb;
        vec3 d = s - center;
        float w = exp(-dot(d, d) / (2.0 * colorSigma * colorSigma));
        smoothRgb += s * w;
        wSum += w;
    }
    smoothRgb /= wSum;

    // Blend skin smoothing strictly by skinMask * strength
    vec3 result = mix(center, smoothRgb, mask * k * 0.78);

    // Gentle studio key-light & subtle warm rosy tone on skin
    vec3 studioFill = result * vec3(1.03, 1.01, 0.99) + vec3(0.018, 0.012, 0.008) * mask;
    result = mix(result, studioFill, k * 0.55);

    // Subtle Pro-Mist highlight bloom
    float luma = dot(result, vec3(0.2126, 0.7152, 0.0722));
    float hi = smoothstep(0.68, 1.0, luma);
    result += smoothRgb * hi * 0.08 * k;

    return vec4(clamp(result, 0.0, 1.0), 1.0);
}
