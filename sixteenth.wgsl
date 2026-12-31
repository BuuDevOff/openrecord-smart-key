// Pass 1, 16 times smaller: one point for 16 x 16 pixels. A cell counts in full
// when nearly all of it is screen, and not at all when half of it is something
// else: the edge of a subject must not tint the screen's color.
fn effect(uv: vec2f) -> vec4f {
  let first = vec2i(uv * size()) * 4;
  var sum = vec4f(0.0);
  for (var j = 0; j < 4; j++) {
    for (var i = 0; i < 4; i++) {
      sum += pixel(first + vec2i(i, j));
    }
  }
  sum /= 16.0;
  if (sum.a <= 0.0) { return vec4f(0.0); }
  let w = smoothstep(0.5, 0.95, sum.a);
  return vec4f(sum.rgb / sum.a * w, w);
}
