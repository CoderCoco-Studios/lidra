struct Eye { sees: mat4x4f, sun: vec3f }
struct Corner { place: vec3f, faces: vec3f }
@group(0) @binding(0) var<uniform> eye: Eye;
@group(0) @binding(1) var<storage, read> corners: array<Corner>;

struct Dot { @builtin(position) at: vec4f, @location(0) faces: vec3f }

@vertex fn corner(@builtin(vertex_index) which: u32) -> Dot {
  let one = corners[which];
  return Dot(eye.sees * vec4f(one.place, 1), one.faces);
}

@fragment fn color(dot: Dot) -> @location(0) vec4f {
  let light = 0.25 + 0.75 * max(dot3(dot.faces), 0.0);
  return vec4f(vec3f(0.25, 0.5, 0.95) * light, 1);
}
fn dot3(faces: vec3f) -> f32 { return dot(faces, eye.sun); }
