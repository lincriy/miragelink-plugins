precision mediump float;
uniform sampler2D uTexture;
uniform float uStrength;
varying vec2 vTexCoord;

void main() {
    vec4 src = texture2D(uTexture, vTexCoord);
    vec3 c = src.rgb;
    float luma = dot(c, vec3(0.299, 0.587, 0.114));
    vec3 shadowTint = vec3(0.04, 0.09, 0.14);
    vec3 hiTint = vec3(1.06, 0.98, 0.88);
    vec3 graded = mix(c + shadowTint * (1.0 - luma), c * hiTint, smoothstep(0.25, 0.85, luma));
    graded = clamp((graded - 0.5) * 1.12 + 0.5, 0.0, 1.0);
    gl_FragColor = vec4(mix(c, graded, clamp(uStrength, 0.0, 1.0)), src.a);
}
