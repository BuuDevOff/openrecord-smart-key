// Pass 10, 4 times smaller: what is around each pixel, from 64 pixels at once.
// One pixel of a camera with little light says little: its grain is as large
// as the color of a dark screen. Sixty-four of them say whether the place is
// the screen all over, and how large the grain is there. The key then asks
// less of a pixel there to be the screen. Where the place is part the screen
// and part something else, an edge, a cable, a hair, nothing is said: each
// pixel is on its own, as in a clean picture.
// The alpha is 0.5 for nothing, and up to 0.9 to ask less. The color is the
// screen's at that place.

fn effect(uv: vec2f) -> vec4f {
  let screen = picture(uv).rgb;
  let ys = dot(screen, vec3f(0.2126, 0.7152, 0.0722));
  let cs = vec2f((screen.b - ys) / 1.8556, (screen.r - ys) / 1.5748);
  let ss = dot(cs, cs);
  if (ss < 0.0002) { return vec4f(screen * 0.5, 0.5); }
  let much = sqrt(ss);
  // The hue across the screen's. A hair, a cable or a shadow over the screen
  // takes color away along the screen's hue and none across it: what moves
  // across it is the grain.
  let across = vec2f(-cs.y, cs.x) / much;
  // The 8 x 8 pixels around the 4 x 4 this point covers, in four quarters and
  // in sixteen squares of four pixels.
  let first = vec2i(uv * size()) * 4 - vec2i(2);
  var squares: array<vec3f, 16>;
  var side: array<vec4f, 4>;
  for (var j = 0; j < 8; j++) {
    for (var i = 0; i < 8; i++) {
      let p = original_pixel(first + vec2i(i, j));
      let rgb = p.rgb / max(p.a, 0.00001);
      let y = dot(rgb, vec3f(0.2126, 0.7152, 0.0722));
      let c = vec2f((rgb.b - y) / 1.8556, (rgb.r - y) / 1.5748);
      squares[(i >> 1u) + 4 * (j >> 1u)] += vec3f(c, y);
      let s = dot(c, across);
      side[(i >> 2u) + 2 * (j >> 2u)] += vec4f(s, s * s, y, y * y);
    }
  }
  // The grain is what the quietest quarter has, in color and in light: an
  // edge is in three at most.
  var grain = 1.0;
  var grain_of_light = 1.0;
  for (var q = 0; q < 4; q++) {
    let m = side[q] / 16.0;
    grain = min(grain, max(m.y - m.x * m.x, 0.0));
    grain_of_light = min(grain_of_light, max(m.w - m.z * m.z, 0.0));
  }
  // How much of the screen's color each square has: 1 for the screen, 0 for a
  // grey, less for another hue.
  var all = vec3f(0.0);
  var least = 1000.0;
  var darkest = 1000.0;
  for (var k = 0; k < 16; k++) {
    let m = squares[k] / 4.0;
    let shows = dot(m.xy, cs) / ss - 0.5 * abs(dot(m.xy, across)) / much;
    least = min(least, shows);
    darkest = min(darkest, m.z);
    all += m / 16.0;
  }
  // The same of the whole place, for its light: a shadow of the screen has as
  // much as the screen in the light.
  let shown = dot(all.xy, cs) / ss - 0.5 * abs(dot(all.xy, across)) / much;
  let is = shown / clamp(all.z / max(ys, 0.004), 0.4, 3.0);
  // What the grain moves a pixel by, against the color of the screen: the
  // darker the screen, the more. A square of four pixels moves half as much.
  let moves = sqrt(grain / ss);
  // All of it is the screen: no square has much less of its color than the
  // place has, and none is much darker. A thin dark thing, a cable or a hair,
  // takes both away from the squares it crosses, and the light says it better
  // than the color: its grain is smaller.
  let pale = smoothstep(1.0 - 7.0 * moves - 0.25, 1.0 - 5.0 * moves - 0.10, least / max(shown, 0.05));
  let dims = sqrt(grain_of_light) / max(all.z, 0.004);
  let dark = smoothstep(2.0 * dims + 0.02, 4.0 * dims + 0.05, 1.0 - darkest / max(all.z, 0.004));
  let even = pale * (1.0 - dark);
  // 1 where three quarters of it are the screen, 0 where half is.
  let which = clamp(4.0 * is - 2.0, 0.0, 1.0) * even;
  let a = 0.5 + 0.5 * min(6.5 * moves, 0.8) * which;
  return vec4f(screen * a, a);
}
