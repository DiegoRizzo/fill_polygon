use raylib::prelude::*;
use crate::framebuffer::Framebuffer;
use crate::line::draw_line;

pub fn draw_polygon(
    framebuffer: &mut Framebuffer,
    vertices: &Vec<(f32, f32)>,
    color: Color,
    filled: bool,
) {
    let num_vertices = vertices.len();
    if num_vertices < 3 {
        return; // Not enough vertices to form a polygon
    }

    // Set fill color
    framebuffer.set_current_color(color);

    if filled {
        // Scanline fill algorithm
        let ys: Vec<i32> = vertices.iter().map(|(_, y)| *y as i32).collect();
        let min_y = *ys.iter().min().unwrap_or(&0);
        let max_y = *ys.iter().max().unwrap_or(&0);

        for y in min_y..=max_y {
            let mut intersections: Vec<f32> = Vec::new();

            for i in 0..num_vertices {
                let (x0f, y0f) = vertices[i];
                let (x1f, y1f) = vertices[(i + 1) % num_vertices];
                let y0 = y0f as i32;
                let y1 = y1f as i32;

                if (y0 <= y && y1 > y) || (y1 <= y && y0 > y) {
                    // compute intersection x coordinate
                    let x = x0f + ( (y as f32 - y0f) * (x1f - x0f) ) / (y1f - y0f);
                    intersections.push(x);
                }
            }

            if intersections.is_empty() {
                continue;
            }

            intersections.sort_by(|a, b| a.partial_cmp(b).unwrap());

            let mut i = 0;
            while i + 1 < intersections.len() {
                let x_start = intersections[i].ceil() as i32;
                let x_end = intersections[i + 1].floor() as i32;
                for x in x_start..=x_end {
                    if x >= 0 && y >= 0 {
                        framebuffer.set_pixel(x as u32, y as u32);
                    }
                }
                i += 2;
            }
        }
    }

    // Draw polygon outline (use current color)
    for i in 0..num_vertices {
        let (x1, y1) = vertices[i];
        let (x2, y2) = vertices[(i + 1) % num_vertices]; // Wrap around

        draw_line(framebuffer, x1 as u32, y1 as u32, x2 as u32, y2 as u32);
    }
}