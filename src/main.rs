mod framebuffer;
mod polygon;

use raylib::prelude::*;
use framebuffer::Framebuffer;
use polygon::draw_polygon;

fn main() {
    let (mut rl, thread) = raylib::init()
        .size(800, 600)
        .title("Polygon Drawing")
        .build();

    let mut framebuffer = Framebuffer::new(800, 600);
    framebuffer.set_background_color(Color::RAYWHITE);
    framebuffer.clear();

    let vertices1 = vec![
        (165.0, 380.0),
        (185.0, 360.0),
        (180.0, 330.0),
        (207.0, 345.0),
        (233.0, 330.0),
        (230.0, 360.0),
        (250.0, 380.0),
        (220.0, 385.0),
        (205.0, 410.0),
        (193.0, 383.0)
    ];

    draw_polygon(&mut framebuffer, &vertices1);

    while !rl.window_should_close() {
        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::RAYWHITE);
        d.draw_texture(&framebuffer.color_buffer.to_texture(&thread), 0, 0, Color::WHITE);
    }

    let output_file = "out.png";
    framebuffer._render_to_file(output_file);
}
