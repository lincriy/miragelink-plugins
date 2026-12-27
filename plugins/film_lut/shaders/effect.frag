// Official MirageLink GLSL ES 3.00 Shader: `film_lut` (Kodak 2383 Teal-Orange Cinema)
// Compiled inside GlShaderSandbox (`sampleVideo`, `uResolution`, `uTimeSec`, `uFrameIndex`).

uniform float uStrength;

vec3 acesFilm(vec3 x) {
    float a = 2.51;
    float b = 0.03;
    float c = 2.43;
    float d = 0.59;
    float e = 0.14;
    return clamp((x * (a * x + b)) / (x * (c * x + d) + e), 0.0, 1.0);
}

float filmHash(vec2 p) {
    vec3 p3 = fract(vec3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

vec4 mirage_effect(vec2 uv) {
    vec4 src = sampleVideo(uv);
    vec3 c = src.rgb;
    float k = clamp(uStrength, 0.0, 1.0);

    // 1. Filmic S-curve contrast & gentle exposure lift
    vec3 film = acesFilm(c * 1.12);

    // 2. Kodak 2383 split-toning: cool teal shadows + warm amber highlights
    float luma = dot(film, vec3(0.2126, 0.7152, 0.0722));
    vec3 shadowLift = vec3(-0.025, 0.018, 0.045) * (1.0 - smoothstep(0.0, 0.55, luma));
    vec3 highlightWarm = vec3(1.06, 1.00, 0.90);
    vec3 graded = mix(film + shadowLift, film * highlightWarm, smoothstep(0.32, 0.88, luma));

    // 3. Subtle optical vignette
    vec2 centered = uv - vec2(0.5);
    float vig = 1.0 - dot(centered, centered) * 0.42;
    graded *= clamp(vig, 0.72, 1.0);

    // 4. Micro 35mm film grain (luma-weighted, strongest in midtones)
    float grain = (filmHash(floor(uv * uResolution * 0.5) + fract(uTimeSec * 17.0)) - 0.5) * 0.035;
    float midWeight = 4.0 * luma * (1.0 - luma);
    graded = clamp(graded + grain * midWeight, 0.0, 1.0);

    return vec4(mix(c, graded, k), 1.0);
}
