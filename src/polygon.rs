use raylib::prelude::*;
use crate::framebuffer::Framebuffer;

pub fn draw_polygon(
    framebuffer: &mut Framebuffer,
    vertices: &Vec<(f32, f32)>,
) {
    let num_vertices = vertices.len();
    if num_vertices < 3 {
        return; // Not enough vertices to form a polygon
    }

    for i in 0..num_vertices {
        let (x1, y1) = vertices[i];
        let (x2, y2) = vertices[(i + 1) % num_vertices]; // Wrap around to the first vertex

        draw_line(framebuffer, x1 as u32, y1 as u32, x2 as u32, y2 as u32);
    }
}