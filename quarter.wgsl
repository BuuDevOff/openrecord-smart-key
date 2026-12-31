// Pass 0, 4 times smaller: where the screen is, and its color there.
// Each point is the mean of the 16 pixels it covers that look like the screen,
// and its alpha says how many of them did.
const AUTO: i32 = 0; const GREEN: i32 = 1; const BLUE: i32 = 2; const PICKED: i32 = 3;

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// The color without its light: blue and red, each less the light.
fn chroma(c: vec3f, y: f32) -> vec2f { return vec2f((c.b - y) / 1.8556, (c.r - y) / 1.5748); }

// How much a color is of the screen's hue: 1 within 25 degrees, 0 past 45.
fn like(c: vec2f, key: vec2f) -> f32 {
  return smoothstep(0.70, 0.90, dot(c, key) / max(length(c), 0.00001));
}

fn effect(uv: vec2f) -> vec4f {
  let first = vec2i(uv * size()) * 4;
  let mode = i32(param(0u).x);
  let green = vec2f(-0.647, -0.763);
  let blue = vec2f(0.996, -0.091);
  let chosen = param(1u).rgb;
  let own = chroma(chosen, luma(chosen));
  // A grey has no hue to look for: green then.
  let picked = select(green, normalize(own), length(own) > 0.02);
  var sum = vec4f(0.0);
  for (var j = 0; j < 4; j++) {
    for (var i = 0; i < 4; i++) {
      let p = original_pixel(first + vec2i(i, j));
      let rgb = p.rgb / max(p.a, 0.00001);
      let y = luma(rgb);
      let c = chroma(rgb, y);
      let m = length(c);
      // A screen has a color: a white, a grey or a black is not one.
      let colored = smoothstep(0.10, 0.20, m / max(y, 0.02)) * smoothstep(0.008, 0.016, m);
      var hue = like(c, green);
      if (mode == AUTO) { hue = max(hue, like(c, blue)); }
      if (mode == BLUE) { hue = like(c, blue); }
      if (mode == PICKED) { hue = like(c, picked); }
      let w = colored * hue * p.a;
      sum += vec4f(rgb * w, w);
    }
  }
  return sum / 16.0;
}
