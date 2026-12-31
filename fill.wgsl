// Passes 2 to 6, 16 times smaller: what hides the screen is filled with the
// screen's color around it. Each pass looks twice as far as the one before, and
// what it fills counts half as much as what it was filled from, so the nearest
// screen wins.
const AUTO: i32 = 0;

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
fn chroma(c: vec3f, y: f32) -> vec2f { return vec2f((c.b - y) / 1.8556, (c.r - y) / 1.5748); }

// How much color a cell has for its light. A shadow or a fold of the screen
// has as much as the screen in the light.
fn colored(v: vec4f) -> f32 {
  let y = luma(v.rgb);
  return length(chroma(v.rgb, y)) / max(y, 0.00001);
}

// What the whole picture says of its screen, from 96 cells spread over it.
// x: the hue that is not the screen, when the color is automatic: 1 leaves
// blue out, -1 green. y: how much color the screen has for its light.
fn whole() -> vec2f {
  let cells = vec2i(size());
  var green = 0.0;
  var blue = 0.0;
  var sum = vec2f(0.0);
  for (var j = 0; j < 8; j++) {
    for (var i = 0; i < 12; i++) {
      let v = pixel(vec2i((2 * i + 1) * cells.x / 24, (2 * j + 1) * cells.y / 16));
      if (v.b < luma(v.rgb)) { green += v.a; } else { blue += v.a; }
      // The more colored a cell, the more it says: the screen is what has the
      // most color.
      let c = colored(v);
      sum += vec2f(c, 1.0) * c * v.a;
    }
  }
  let left_out = select(-1.0, 1.0, green >= blue);
  return vec2f(select(0.0, left_out, i32(param(0u).x) == AUTO), sum.x / max(sum.y, 0.00001));
}

// A cell, or nothing when it is not the screen: it is of the hue left out, or
// it has much less color than the screen has. Something the screen lights, or
// something pale of the screen's hue, is not the screen.
fn kept(v: vec4f, screen: vec2f) -> vec4f {
  if (v.a <= 0.0 || screen.x * (v.b - luma(v.rgb)) > 0.0) { return vec4f(0.0); }
  return v * smoothstep(0.45, 0.65, colored(v) / max(screen.y, 0.00001));
}

fn effect(uv: vec2f) -> vec4f {
  let at = vec2i(uv * size());
  let turn = i32(pass_index()) - 2;
  // A cell is 16 pixels: a step is one cell up to 1080 lines, more above.
  let unit = max(1, i32(round(size().y / 67.5)));
  let stride = unit << u32(clamp(turn, 0, 5));
  // The first of these passes is the one that sorts the cells.
  var screen = vec2f(0.0);
  if (turn == 0) { screen = whole(); }
  var own = pixel(at);
  if (turn == 0) { own = kept(own, screen); }
  if (own.a >= 0.99) { return own; }
  var sum = own * own.a * 2.0;
  var best = 0.0;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      if (i == 0 && j == 0) { continue; }
      var near = pixel(at + vec2i(i, j) * stride);
      if (turn == 0) { near = kept(near, screen); }
      sum += near * near.a;
      best = max(best, near.a);
    }
  }
  if (sum.a <= 0.00001) { return vec4f(0.0); }
  let w = max(own.a, best * 0.5);
  return vec4f(sum.rgb / sum.a * w, w);
}
