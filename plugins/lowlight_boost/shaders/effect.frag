precision mediump float;
uniform sampler2D uTexture;
uniform float uGain;
varying vec2 vTexCoord;

void main() {
    vec4 src = texture2D(uTexture, vTexCoord);
    float g = mix(1.0, 0.52, clamp(uGain, 0.0, 1.0));
    vec3 lifted = pow(max(src.rgb, vec3(0.0)), vec3(g));
    gl_FragColor = vec4(clamp(lifted, 0.0, 1.0), src.a);
}
