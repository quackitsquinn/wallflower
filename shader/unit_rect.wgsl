@vertex
fn vs_main(@builtin(vertex_index) vtx_idx: u32) -> @builtin(position) vec4f {
    const pos = array(
            vec2(-1.0, 1.0),
            vec2(-1.0, -1.0),
            vec2(1.0, -1.0),
            vec2(1.0, 1.0),
            vec2(-1.0, 1.0),
            vec2(1.0, -1.0),
            //vec2(-1.0, -1.0),
        );

    return vec4(pos[vtx_idx], 0.0, 1.0);
}

@fragment
fn fs_main(@builtin(position) pos: vec4f) -> @location(0) vec4f {
    return vec4(0.0, 0.5, 0.5, 1.0);
}
