struct VertexOut {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
}

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VertexOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );

    var out: VertexOut;
    out.position = vec4<f32>(positions[i], 0.0, 1.0);

    // UVs cover the viewport. The oversized triangle is clipped to it.
    out.uv = positions[i] * 0.5 + vec2<f32>(0.5, 0.5);
    return out;
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let p_size = 5.0;
    let i_space = 1.0;
    let e_space = 5.0;
    let glyph_width = 5.0;
    let glyph_height = 8.0;
    let margin = 20.0;

    let char_width = (p_size + i_space) * glyph_width - i_space + e_space;
    let char_height = (p_size + i_space) * glyph_height - i_space + e_space;

    // Convert UV into LCD layout coordinates.
    let lcd_x = in.uv.x * 579.0;
    let lcd_y = (1.0 - in.uv.y) * 139.0;

    // For now, display one glyph in the first cell.
    let x = lcd_x - margin;
    let y = lcd_y - margin;

    if x < 0.0 || y < 0.0 || x >= char_width || y >= char_height {
        return vec4<f32>(0.0, 0.2, 1.0, 1.0);
    }

    let pixel_step = p_size + i_space;
    let col = i32(floor(x / pixel_step));
    let row = i32(floor(y / pixel_step));

    if col < 0 || col >= 5 || row < 0 || row >= 8 {
        return vec4<f32>(0.0, 0.2, 1.0, 1.0);
    }

    let pixel_local = vec2<f32>(x, y) - vec2<f32>(f32(col), f32(row)) * pixel_step;

    if pixel_local.x >= p_size || pixel_local.y >= p_size {
        return vec4<f32>(0.0, 0.2, 1.0, 1.0);
    }

    // Temporary test pattern.
    let lit = (row == 0 || row == 7 || col == 0 || col == 4 || row == col);

    if lit {
        return vec4<f32>(1.0, 1.0, 1.0, 1.0);
    }
    return vec4<f32>(0.0, 0.2, 1.0, 1.0);
}
