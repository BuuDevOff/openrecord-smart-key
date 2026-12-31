// Pass 0, 32 times smaller: the picture in large cells, to learn the color of
// the screen from. Each cell is the mean of 64 pixels spread over it.
fn effect(uv: vec2f) -> vec4f {
  let first = vec2i(uv * size()) * 32 + vec2i(2);
  var sum = vec4f(0.0);
  for (var j = 0; j < 8; j++) {
    for (var i = 0; i < 8; i++) {
      sum += original_pixel(first + vec2i(i, j) * 4);
    }
  }
  return sum / 64.0;
}
