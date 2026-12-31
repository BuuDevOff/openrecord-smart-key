// Pass 1, 32 times smaller: the color of the screen, learned from the picture.
// 160 cells spread over the picture are sorted by hue. The hue that the most
// cells share is the screen's, and the mean color of those cells is the color
// every point of this pass gives. Black when there is no screen: with the
// automatic color, when no hue covers an eighth of the picture.
const AUTO: i32 = 0; const GREEN: i32 = 1; const BLUE: i32 = 2; const PICKED: i32 = 3;

fn effect(uv: vec2f) -> vec4f {
  let cells = vec2i(size());
  let mode = i32(param(0u).x);
  // Where a screen is looked for: a hue, and how far from it in radians.
  // Automatic: from yellow-green to blue. Skin, wood, beige and red are
  // outside; a yellow as green as it is red is the first hue inside.
  var toward = vec2f(0.0262, -0.9997);
  var reach = 1.824;
  if (mode == GREEN) { toward = vec2f(-0.647, -0.763); reach = 0.87; }
  if (mode == BLUE) { toward = vec2f(0.996, -0.091); reach = 0.79; }
  if (mode == PICKED) {
    let chosen = param(1u).rgb;
    let light = dot(chosen, vec3f(0.2126, 0.7152, 0.0722));
    let own = vec2f((chosen.b - light) / 1.8556, (chosen.r - light) / 1.5748);
    // A grey has no hue to look for: green then.
    toward = vec2f(-0.647, -0.763);
    if (length(own) > 0.02) { toward = normalize(own); }
    reach = 0.70;
  }
  // 24 hues of 15 degrees: the colors of the cells of each, and their count.
  var colors: array<vec4f, 24>;
  var shares: array<f32, 24>;
  var seen = 0.0;
  for (var j = 0; j < 10; j++) {
    for (var i = 0; i < 16; i++) {
      let v = pixel(vec2i((2 * i + 1) * cells.x / 32, (2 * j + 1) * cells.y / 20));
      if (v.a < 0.5) { continue; }
      seen += 1.0;
      let rgb = v.rgb / v.a;
      let y = dot(rgb, vec3f(0.2126, 0.7152, 0.0722));
      let c = vec2f((rgb.b - y) / 1.8556, (rgb.r - y) / 1.5748);
      let m = length(c);
      // A screen has a color: a white, a grey or a black is not one.
      let strong = m / max(y, 0.02);
      let colored = smoothstep(0.12, 0.20, strong) * smoothstep(0.02, 0.035, m);
      let apart = acos(clamp(dot(c, toward) / max(m, 0.00001), -1.0, 1.0));
      let w = colored * (1.0 - smoothstep(reach, reach + 0.087, apart));
      let k = clamp(i32((atan2(c.y, c.x) + 3.14159265) * 3.8197186), 0, 23);
      // The more colored a cell, the more it says of the screen's color.
      colors[k] += vec4f(rgb, 1.0) * w * strong;
      shares[k] += w;
    }
  }
  // The three hues side by side that the most cells share.
  var most = 0.0;
  var found = vec4f(0.0);
  for (var k = 0; k < 24; k++) {
    let before = (k + 23) % 24;
    let after = (k + 1) % 24;
    let share = shares[before] + shares[k] + shares[after];
    if (share > most) {
      most = share;
      found = colors[before] + colors[k] + colors[after];
    }
  }
  // Automatic: a color that less than an eighth of the picture shares is a
  // thing in a room, not a screen. A color that the user named is looked for
  // however small it is.
  var least = 0.125;
  if (mode != AUTO) { least = 0.004; }
  if (most < least * max(seen, 1.0) || found.a <= 0.0) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  return vec4f(found.rgb / found.a, 1.0);
}
