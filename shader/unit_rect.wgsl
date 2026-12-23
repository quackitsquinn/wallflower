@vertex
fn vs_main(@builtin(vertex_index) vtx_idx: u32) -> @builtin(position) vec4f {
    const pos = array(vec2(-1.0, -1.0), vec2(-1.0, 1.0), vec2(1.0, -1.0), vec2(1.0, 1.0));

    const idx = array(0, 1, 2, 1, 3, 0);

    return vec4(pos[idx[vtx_idx]], 0.0, 0.0);
}
