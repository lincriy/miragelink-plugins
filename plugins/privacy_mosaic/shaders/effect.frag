// Official MirageLink GLSL ES 3.00 Shader: `privacy_mosaic` (Fail-Closed Privacy Mask)
// Compiled inside GlShaderSandbox (`sampleVideo`, `uResolution`, `uTimeSec`, `uFrameIndex`).

uniform float uBlockScale;
uniform vec4 uMaskRect;

vec4 mirage_effect(vec2 uv) {
    vec4 src = sampleVideo(uv);

    // Active protection region (defaults to full frame [0, 0, 1, 1])
    vec2 rMin = clamp(uMaskRect.xy, 0.0, 1.0);
    vec2 rMax = clamp(uMaskRect.xy + uMaskRect.zw, 0.0, 1.0);
    bool inside = uv.x >= rMin.x && uv.x <= rMax.x && uv.y >= rMin.y && uv.y <= rMax.y;
    if (!inside) {
        return vec4(src.rgb, 1.0);
    }

    // Aspect-preserving square mosaic cells
    float density = mix(96.0, 18.0, clamp(uBlockScale, 0.0, 1.0));
    float aspect = max(uResolution.x, 1.0) / max(uResolution.y, 1.0);
    vec2 grid = vec2(density * aspect, density);
    vec2 cellCenter = (floor(uv * grid) + vec2(0.5)) / grid;

    // 4-tap sub-block average to eliminate shimmer on moving text / QR codes
    vec2 stepUv = vec2(0.25) / grid;
    vec3 avg = (
        sampleVideo(cellCenter + vec2(-stepUv.x, -stepUv.y)).rgb +
        sampleVideo(cellCenter + vec2( stepUv.x, -stepUv.y)).rgb +
        sampleVideo(cellCenter + vec2(-stepUv.x,  stepUv.y)).rgb +
        sampleVideo(cellCenter + vec2( stepUv.x,  stepUv.y)).rgb
    ) * 0.25;

    // Subtle frosted grid seam for crisp ceramic visual feedback
    vec2 cellFrac = fract(uv * grid);
    float seam = smoothstep(0.0, 0.06, cellFrac.x) * smoothstep(0.0, 0.06, cellFrac.y);
    vec3 outRgb = mix(avg * 0.94, avg, seam);

    return vec4(outRgb, 1.0);
}
