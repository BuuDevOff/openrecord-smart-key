// Pass 7, 16 times smaller: the color of the screen at each place, smoothed over
// three cells, and held from frame to frame. It is opaque; black where the
// picture has no screen.
fn effect(uv: vec2f) -> vec4f {
  let at = vec2i(uv * size());
  var sum = vec4f(0.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let g = f32((2 - abs(i)) * (2 - abs(j)));
      sum += pixel(at + vec2i(i, j)) * g;
    }
  }
  var now = vec3f(0.0);
  if (sum.a > 0.0001) { now = sum.rgb / sum.a; }
  let was = before(uv);
  if (was.a < 0.5) { return vec4f(now, 1.0); }
  // The noise of a camera moves the color a little: an eighth of the way then,
  // which 8 bits round to nothing once it is close. A real change is taken at
  // once.
  let d = abs(now - was.rgb);
  let apart = max(d.r, max(d.g, d.b));
  let rate = mix(0.125, 1.0, smoothstep(0.03, 0.09, apart));
  return vec4f(mix(was.rgb, now, rate), 1.0);
}
