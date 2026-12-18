struct LCDParams {
    display: vec4<f32>,    // width, height, margin, e_space
    pixels: vec4<f32>,     // p_size, i_space, glyph_width, glyph_height
    grid: vec4<f32>,       // chars_x, chars_y, unused, unused
    background: vec4<f32>,
    foreground: vec4<f32>,
};

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@group(0) @binding(0)
var<uniform> params: LCDParams;

@group(0) @binding(1)
var<storage, read> font: array<u32>;

@group(0) @binding(2)
var<storage, read> text: array<u32>;

fn font_byte(index: u32) -> u32 {
    let word = font[index / 4u];
    let shift = (index % 4u) * 8u;
    return (word >> shift) & 255u;
}

// fn glyph_pixel(code: u32, gx: u32, gy: u32) -> bool {
//     // Assumes glyphs 32–127, each 8 pixels wide and 8 rows tall.
//     if (code < 32u || code > 127u || gx >= 8u || gy >= 8u) {
//         return false;
//     }

//     let glyph_index = code - 32u;
//     let row_byte_index = glyph_index * 8u + gy;
//     let row = font_byte(row_byte_index);

//     // This assumes the leftmost pixel is bit 7.
//     return ((row >> (7u - gx)) & 1u) != 0u;
// }

fn glyph_pixel(code: u32, gx: u32, gy: u32, glyph_width: u32, glyph_height: u32) -> bool {
    if (code >= 16 * 16 || gx >= glyph_width || gy >= glyph_height || glyph_height > 8u) {
        return false;
    }

    let tile_col = code / 16;
    let tile_row = code % 16;

    let tile = tile_row * 16 + tile_col;

    let column = font_byte(tile * glyph_width + gx);
    return ((column >> gy) & 1u) != 0u;
}

@vertex
fn vs_main(@builtin(vertex_index) i: u32) -> VertexOutput {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>( 3.0, -1.0),
        vec2<f32>(-1.0,  3.0),
    );

    var out: VertexOutput;
    out.position = vec4<f32>(positions[i], 0.0, 1.0);

    // UVs cover the viewport. The oversized triangle is clipped to it.
    out.uv = positions[i] * 0.5 + vec2<f32>(0.5, 0.5);
    return out;
}

@fragment
fn fs_main(input: VertexOutput) -> @location(0) vec4<f32> {
    // return vec4<f32>(
    //     input.lcd_pixel_pos.x / params.display.x,
    //     input.lcd_pixel_pos.y / params.display.y,
    //     0.0,
    //     1.0
    // );
    let p_size = params.pixels.x;
    let i_space = params.pixels.y;
    let glyph_width = u32(params.pixels.z);
    let glyph_height = u32(params.pixels.w);
    let chars_x = u32(params.grid.x);
    let chars_y = u32(params.grid.y);
    let e_space = params.display.w;
    let margin = params.display.z;

    let char_width =
        (p_size + i_space) * f32(glyph_width) - i_space + e_space;
    let char_height =
        (p_size + i_space) * f32(glyph_height) - i_space + e_space;

    let screen_pixel = vec2<f32>(
        input.uv.x * params.display.x,
        (1.0 - input.uv.y) * params.display.y
    );
    let local = screen_pixel - vec2<f32>(margin, margin);



//     if (local.x >= 0.0 &&
//     local.y >= 0.0 &&
//     local.x < params.display.x - 2.0 * margin &&
//     local.y < params.display.y - 2.0 * margin) {
//     return params.foreground;
// }
// return params.background;


    if (local.x < 0.0 || local.y < 0.0) {
        return params.background;
    }

    let cell_x = u32(local.x / char_width);
    let cell_y = u32(local.y / char_height);

    if (cell_x >= chars_x || cell_y >= chars_y) {
        return params.background;
    }

    let in_cell_x = local.x - f32(cell_x) * char_width;
    let in_cell_y = local.y - f32(cell_y) * char_height;

    let glyph_x = u32(in_cell_x / (p_size + i_space));
    let glyph_y = u32(in_cell_y / (p_size + i_space));

    if (glyph_x >= glyph_width || glyph_y >= glyph_height) {
        return params.background;
    }

    let pixel_x = in_cell_x - f32(glyph_x) * (p_size + i_space);
    let pixel_y = in_cell_y - f32(glyph_y) * (p_size + i_space);

    if (pixel_x >= p_size || pixel_y >= p_size) {
        return params.background;
    }

    let cell_index = cell_y * chars_x + cell_x;
    let code = text[cell_index];

    // Assumes ASCII 32–127, 8 rows per glyph, and five low bits per row.
    if (code < 32u || code > 127u || glyph_width != 5u || glyph_height != 8u) {
        return params.background;
    }

    let glyph_index = code - 32u;
    let row = font_byte(glyph_index * 8u + glyph_y);
    let bit_is_set = f32((row >> (4u - glyph_x)) & 1u);

    return mix(params.background, params.foreground, f32(glyph_pixel(code, glyph_x, glyph_y, 5, 8)));
}