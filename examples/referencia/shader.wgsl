struct Frame { size: vec2f, time: f32, pad: f32 }
@group(0) @binding(0) var<uniform> frame: Frame;

// Un único triángulo que tapa toda la pantalla.
@vertex
fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}

// Se ejecuta una vez por píxel y devuelve su color.
@fragment
fn fs(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    // Píxeles gordos: 240 líneas de alto.
    let block = max(frame.size.y / 240.0, 1.0);
    let pixel = (floor(pos.xy / block) + 0.5) * block;
    // x: 0 en el centro. y: 0 en el horizonte, positivo hacia abajo.
    let p = (pixel - frame.size * 0.5) / frame.size.y;

    let sky = vec3f(0.05, 0.01, 0.07);
    let ground = vec3f(0.008, 0.012, 0.012);
    let glow = vec3f(0.35, 0.03, 0.12) * exp(-abs(p.y) * 14.0) * (0.7 + 0.3 * sin(frame.time * 0.4));

    // TU CARRETERA EMPIEZA AQUÍ

    return vec4f(select(sky, ground, p.y > 0.0) + glow, 1.0);
}
