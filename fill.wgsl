// Passes 4 to 8, 16 times smaller: what hides the screen is filled with the
// screen's color around it. Each pass looks twice as far as the one before, and
// what it fills counts half as much as what it was filled from, so the nearest
// screen wins.
fn effect(uv: vec2f) -> vec4f {
  let at = vec2i(uv * size());
  let turn = i32(pass_index()) - 4;
  // A cell is 16 pixels: a step is one cell up to 1080 lines, more above.
  let unit = max(1, i32(round(size().y / 67.5)));
  let stride = unit << u32(clamp(turn, 0, 5));
  let own = pixel(at);
  if (own.a >= 0.99) { return own; }
  var sum = own * own.a * 2.0;
  var best = 0.0;
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      if (i == 0 && j == 0) { continue; }
      let near = pixel(at + vec2i(i, j) * stride);
      sum += near * near.a;
      best = max(best, near.a);
    }
  }
  if (sum.a <= 0.00001) { return vec4f(0.0); }
  let w = max(own.a, best * 0.5);
  return vec4f(sum.rgb / sum.a * w, w);
}
