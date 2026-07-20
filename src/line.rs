use crate::framebuffer::Framebuffer;

pub fn draw_line(
    framebuffer: &mut Framebuffer,
    x0: u32,
    y0: u32,
    x1: u32,
    y1: u32,
) {
    let mut x0_i = x0 as i32;
    let mut y0_i = y0 as i32;
    let x1_i = x1 as i32;
    let y1_i = y1 as i32;

    let dx = (x1_i - x0_i).abs();
    let dy = -(y1_i - y0_i).abs();
    let sx = if x0_i < x1_i { 1 } else { -1 };
    let sy = if y0_i < y1_i { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        if x0_i >= 0 && y0_i >= 0 {
            framebuffer.set_pixel(x0_i as u32, y0_i as u32);
        }

        if x0_i == x1_i && y0_i == y1_i {
            break;
        }

        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x0_i += sx;
        }
        if e2 <= dx {
            err += dx;
            y0_i += sy;
        }
    }
}