precision mediump float;
uniform sampler2D uTexture;
uniform vec2 uResolution;
uniform float uBlockScale;
varying vec2 vTexCoord;

void main() {
    float blocks = mix(120.0, 24.0, clamp(uBlockScale, 0.0, 1.0));
    vec2 cell = floor(vTexCoord * blocks) / blocks;
    gl_FragColor = texture2D(uTexture, cell);
}
