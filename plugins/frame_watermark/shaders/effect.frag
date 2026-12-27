precision mediump float;
uniform sampler2D uTexture;
uniform float uOpacity;
varying vec2 vTexCoord;

void main() {
    vec4 src = texture2D(uTexture, vTexCoord);
    float bar = step(0.84, vTexCoord.y) * step(0.04, vTexCoord.x) * step(vTexCoord.x, 0.96);
    vec3 mixed = mix(src.rgb, vec3(0.06, 0.08, 0.11), bar * clamp(uOpacity, 0.0, 1.0) * 0.65);
    gl_FragColor = vec4(mixed, src.a);
}
