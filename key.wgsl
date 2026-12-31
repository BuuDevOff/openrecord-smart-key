// Pass 11, full size: each pixel against the color of the screen at its place.
// It is the pass that remembers: `before_pixel` is what it gave for the frame
// before.
// Settings, in the order of effect.json:
// 0 screen color, 1 picked color, 2 strength, 3 edge softness, 4 spill removal,
// 5 keep shadows, 6 clean-up, 7 show the mask.

fn luma(c: vec3f) -> f32 { return dot(c, vec3f(0.2126, 0.7152, 0.0722)); }
// The color without its light: blue and red, each less the light.
fn chroma(c: vec3f, y: f32) -> vec2f { return vec2f((c.b - y) / 1.8556, (c.r - y) / 1.5748); }
fn color(y: f32, c: vec2f) -> vec3f {
  let r = y + 1.5748 * c.y;
  let b = y + 1.8556 * c.x;
  return vec3f(r, (y - 0.2126 * r - 0.0722 * b) / 0.7152, b);
}

// How much of the screen's color a color has: 1 for the screen (`cs`, of
// squared length `ss`), 0 for a grey, less for another hue.
fn shows(c: vec2f, cs: vec2f, ss: f32) -> f32 {
  let along = dot(c, cs) / ss;
  return along - 0.5 * length(c - along * cs) / sqrt(ss);
}

fn effect(uv: vec2f) -> vec4f {
  let at = vec2i(uv * size());
  let p = original_pixel(at);
  if (p.a <= 0.0) { return vec4f(0.0); }
  let rgb = p.rgb / p.a;
  let mask = param(7u).x > 0.5;
  // The pass before: the color of the screen here, and in its alpha what the
  // 64 pixels around say: 0.5 for nothing, more where they are all the
  // screen, by the grain they have.
  let around_here = picture(uv);
  let screen = around_here.rgb / max(around_here.a, 0.00001);
  let said = 2.0 * around_here.a - 1.0;
  let ys = luma(screen);
  let cs = chroma(screen, ys);
  let ss = dot(cs, cs);
  // No screen found, or one with no color: the source as it is.
  if (ss < 0.0002) { return select(p, vec4f(p.a, p.a, p.a, 1.0), mask); }

  let y = luma(rgb);
  let cp = chroma(rgb, y);
  var t = shows(cp, cs, ss);
  let keep = param(5u).x > 0.5;
  let clean = param(6u).x / 100.0;
  // The light of the screen around the pixel, against the light of the
  // screen's color found for its place.
  var around = 1.0;
  if (!keep || clean > 0.0) {
    // Four pixels around, three pixels away at 1080 lines.
    let reach = 3 * max(1, i32(round(original_size().y / 1080.0)));
    var light: array<f32, 4>;
    var part: array<f32, 4>;
    var most = 0.0;
    for (var k = 0; k < 4; k++) {
      let q = original_pixel(at + vec2i(2 * (k & 1) - 1, (k & 2) - 1) * reach);
      let near = q.rgb / max(q.a, 0.00001);
      let yq = luma(near);
      part[k] = shows(chroma(near, yq), cs, ss);
      // The screen in a shadow or in a fold is darker, and as much less
      // colored: it is told by the color it has for its light.
      let ratio = yq / max(ys, 0.004);
      let is_screen = ratio > 0.2 && ratio < 2.5 && part[k] > 0.7 * ratio;
      light[k] = select(0.0, ratio, is_screen);
      most = max(most, light[k]);
    }
    // A hair is thinner than the four pixels are apart, so they see the
    // screen behind it; a shadow or a fold is wider, so they are in it too.
    if (!keep && most > 0.0) {
      var sum = 0.0;
      var count = 0.0;
      for (var k = 0; k < 4; k++) {
        if (light[k] >= 0.85 * most) { sum += light[k]; count += 1.0; }
      }
      around = clamp(sum / count, 0.25, 2.0);
    }
    if (clean > 0.0) {
      // A speck or a hole is a pixel far from the four around it: it is
      // brought back to them, the more so the higher the setting.
      var low = 1000.0;
      var high = -1000.0;
      for (var k = 0; k < 4; k++) {
        low = min(low, part[k]);
        high = max(high, part[k]);
      }
      let slack = 1.0 - clean;
      t = clamp(t, low - slack, high + slack);
    }
  }
  // A pixel brighter than the screen is there would have more of its color
  // if it were the screen: a bright thing the screen lights is not the screen.
  t /= around * clamp(y / max(ys * around, 0.004), 1.0, 3.0);

  // The grain of a camera is as large on a dark screen as on a bright one,
  // and the color of a dark screen is small: the same grain moves it more.
  // What is asked of a pixel to be the screen comes down as much, where the
  // pixels around are all the screen. A grain too small to count is left
  // out: a clean picture is keyed pixel by pixel.
  let asked = clamp(said * param(2u).x / 50.0 - 0.05, 0.0, 0.45);
  t += asked;

  // A camera mixes a hair and the screen in light, and the picture holds the
  // square root of light, about: the square brings the mix back.
  let seen = t * abs(t);
  let top = mix(1.0, 0.5, param(2u).x / 100.0);
  let bottom = top - mix(0.15, 0.85, param(3u).x / 100.0);
  var a = 1.0 - clamp((seen - bottom) / (top - bottom), 0.0, 1.0);
  // Nearly transparent and nearly opaque become so.
  let clip = 0.15 * clean;
  a = clamp((a - clip) / (1.0 - 2.0 * clip), 0.0, 1.0);

  // The screen's color is taken out of the pixel's, its light is kept: a
  // reflection of the screen turns grey.
  let along = max(dot(cp, cs) / ss, 0.0);
  // Only what a color has of the screen's beyond what it has of another hue
  // is a reflection: skin in front of a yellow-green wall keeps its yellow.
  let lent = max(along - length(cp - along * cs) / sqrt(ss), 0.0);
  // Beside the screen it is not so: a lens mixes the screen into the two
  // pixels at the rim of a red or a white thing, which stay opaque. There all
  // that the color has of the screen's goes.
  var beside = 0.0;
  if (lent < along) {
    let step = 2 * max(1, i32(round(original_size().y / 1080.0)));
    for (var k = 0; k < 4; k++) {
      let q = original_pixel(at + vec2i((k & 1) * (k - 2), (1 - (k & 1)) * (k - 1)) * step);
      let near = q.rgb / max(q.a, 0.00001);
      let yq = luma(near);
      beside = max(beside, shows(chroma(near, yq), cs, ss));
    }
  }
  let taken = mix(lent, along, smoothstep(0.6, 0.9, beside));
  let neutral = color(y, cp - param(4u).x / 100.0 * taken * cs);
  // On an edge the pixel is part screen: that part of the screen's light goes
  // too, so a hair is not left with a bright rim.
  let through = min(along, 0.95);
  let alone = (neutral - through * ys) / (1.0 - through);
  let front = clamp(mix(alone, neutral, a), vec3f(0.0), vec3f(1.0));

  // A screen with little color is trusted little.
  let sure = smoothstep(0.0002, 0.0008, ss);
  a = mix(1.0, a, sure);

  // The noise of a camera moves the mask a little at each frame, most on the
  // edges: a small move goes a quarter of the way, which 8 bits round to
  // nothing once it is close, so a still edge stays still. A large move is
  // something that moved: it is taken at once.
  let was = before_pixel(at);
  let old = min(select(was.a, was.r, mask) / p.a, 1.0);
  a = mix(old, a, mix(0.25, 1.0, smoothstep(0.08, 0.3, abs(a - old))));
  if (mask) { return vec4f(a * p.a, a * p.a, a * p.a, 1.0); }
  return vec4f(mix(rgb, front, sure) * a, a) * p.a;
}
