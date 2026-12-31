// Pass 2, 4 times smaller: where the screen is, and its color there.
// Each point is the mean of the 16 pixels it covers that look like the screen,
// and its alpha says how many of them did. What the screen looks like was
// learned from the picture by the pass before.

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// The color without its light: blue and red, each less the light.
fn chroma(c: vec3f, y: f32) -> vec2f { return vec2f((c.b - y) / 1.8556, (c.r - y) / 1.5748); }

fn effect(uv: vec2f) -> vec4f {
  let first = vec2i(uv * size()) * 4;
  // Every point of the pass before holds the same color.
  let learned = pixel(vec2i(0, 0)).rgb;
  let light = luma(learned);
  let key = chroma(learned, light);
  let much = length(key);
  // No screen in the picture.
  if (much < 0.01) { return vec4f(0.0); }
  let hue_of_screen = key / much;
  // How much color the screen has for its light. A shadow or a fold of the
  // screen has as much as the screen in the light.
  let strong = much / max(light, 0.02);
  var sum = vec4f(0.0);
  for (var j = 0; j < 4; j++) {
    for (var i = 0; i < 4; i++) {
      let p = original_pixel(first + vec2i(i, j));
      let rgb = p.rgb / max(p.a, 0.00001);
      let y = luma(rgb);
      let c = chroma(rgb, y);
      let m = length(c);
      let own = m / max(y, 0.02);
      // A screen has a color: a white, a grey or a black is not one. Nor is
      // what has much less color than the screen: something the screen
      // lights, or something pale of the screen's hue.
      let colored = smoothstep(0.10, 0.20, own) * smoothstep(0.02, 0.035, m)
        * smoothstep(0.22, 0.32, own / strong);
      // Of the screen's hue: 1 within 25 degrees, 0 past 45.
      let hue = smoothstep(0.70, 0.90, dot(c, hue_of_screen) / max(m, 0.00001));
      let w = colored * hue * p.a;
      sum += vec4f(rgb * w, w);
    }
  }
  return sum / 16.0;
}
