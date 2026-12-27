// Official MirageLink GLSL ES 3.00 Shader: `frame_watermark` (Broadcast Studio Viewfinder HUD)
// Compiled inside GlShaderSandbox (`sampleVideo`, `uResolution`, `uTimeSec`, `uFrameIndex`).

uniform float uOpacity;

float boxMask(vec2 p, vec2 bMin, vec2 bMax) {
    vec2 s = step(bMin, p) * step(p, bMax);
    return s.x * s.y;
}

vec4 mirage_effect(vec2 uv) {
    vec4 src = sampleVideo(uv);
    vec3 rgb = src.rgb;
    float alpha = clamp(uOpacity, 0.0, 1.0);
    float aspect = max(uResolution.x, 1.0) / max(uResolution.y, 1.0);

    // 1. Subtle 4-corner cinema L-brackets (safe action margin at 5%)
    float m = 0.05;
    float arm = 0.045;
    float thickX = 0.0028 / max(aspect, 0.5);
    float thickY = 0.0028;

    float bracket = 0.0;
    // Top-left
    bracket = max(bracket, boxMask(uv, vec2(m, m), vec2(m + arm, m + thickY)));
    bracket = max(bracket, boxMask(uv, vec2(m, m), vec2(m + thickX, m + arm * aspect)));
    // Top-right
    bracket = max(bracket, boxMask(uv, vec2(1.0 - m - arm, m), vec2(1.0 - m, m + thickY)));
    bracket = max(bracket, boxMask(uv, vec2(1.0 - m - thickX, m), vec2(1.0 - m, m + arm * aspect)));
    // Bottom-left
    bracket = max(bracket, boxMask(uv, vec2(m, 1.0 - m - thickY), vec2(m + arm, 1.0 - m)));
    bracket = max(bracket, boxMask(uv, vec2(m, 1.0 - m - arm * aspect), vec2(m + thickX, 1.0 - m)));
    // Bottom-right
    bracket = max(bracket, boxMask(uv, vec2(1.0 - m - arm, 1.0 - m - thickY), vec2(1.0 - m, 1.0 - m)));
    bracket = max(bracket, boxMask(uv, vec2(1.0 - m - thickX, 1.0 - m - arm * aspect), vec2(1.0 - m, 1.0 - m)));

    // 2. Center micro crosshair
    float crossH = boxMask(uv, vec2(0.486, 0.5 - thickY * 0.6), vec2(0.514, 0.5 + thickY * 0.6));
    float crossV = boxMask(uv, vec2(0.5 - thickX * 0.6, 0.482), vec2(0.5 + thickX * 0.6, 0.518));
    float reticle = max(bracket * 0.85, max(crossH, crossV) * 0.35);
    rgb = mix(rgb, vec3(0.96, 0.98, 1.0), reticle * alpha);

    // 3. Pulsing studio REC indicator (top-left inside safe frame)
    vec2 dotCenter = vec2(m + 0.022, m + 0.032);
    vec2 d = (uv - dotCenter) * vec2(aspect, 1.0);
    float dist = length(d);
    float pulse = 0.55 + 0.45 * sin(uTimeSec * 4.2);
    float recDot = 1.0 - smoothstep(0.008, 0.011, dist);
    float recGlow = (1.0 - smoothstep(0.010, 0.026, dist)) * 0.35 * pulse;
    rgb = mix(rgb, vec3(0.94, 0.25, 0.27), clamp((recDot * (0.65 + 0.35 * pulse) + recGlow) * alpha, 0.0, 1.0));

    // 4. Lower studio telemetry glass bar
    float bar = boxMask(uv, vec2(m, 1.0 - m - 0.052), vec2(1.0 - m, 1.0 - m - 0.010));
    rgb = mix(rgb, vec3(0.06, 0.07, 0.09), bar * alpha * 0.52);

    // Animated frame progress tick along the lower bar
    float progress = fract(float(uFrameIndex) / 180.0);
    float tick = boxMask(
        uv,
        vec2(m + 0.012, 1.0 - m - 0.020),
        vec2(m + 0.012 + (1.0 - 2.0 * m - 0.024) * progress, 1.0 - m - 0.015)
    );
    rgb = mix(rgb, vec3(0.063, 0.725, 0.506), tick * alpha * 0.90);

    return vec4(rgb, 1.0);
}
