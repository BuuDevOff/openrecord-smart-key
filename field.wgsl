// Pass 7, 16 times smaller: the color of the screen at each place, smoothed over
// three cells. It is opaque; black where the picture has no screen.
fn effect(uv: vec2f) -> vec4f {
  let at = vec2i(uv * size());
  var sum = vec4f(0.0);
  for (var j = -1; j <= 1; j++) {
    for (var i = -1; i <= 1; i++) {
      let g = f32((2 - abs(i)) * (2 - abs(j)));
      sum += pixel(at + vec2i(i, j)) * g;
    }
  }
  if (sum.a <= 0.0001) { return vec4f(0.0, 0.0, 0.0, 1.0); }
  return vec4f(sum.rgb / sum.a, 1.0);
}
