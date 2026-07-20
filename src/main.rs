mod framebuffer;
mod line;
mod polygon;

use raylib::prelude::*;
use framebuffer::Framebuffer;
use polygon::draw_polygon;

fn main() {
    let mut framebuffer = Framebuffer::new(800, 600);
    framebuffer.set_background_color(Color::BLACK);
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
        (193.0, 383.0),
    ];

    let vertices2 = vec![
        (321.0, 335.0),
        (288.0, 286.0),
        (339.0, 251.0),
        (374.0, 302.0),
    ];

    let vertices3 = vec![
        (377.0, 249.0),
        (411.0, 197.0),
        (436.0, 249.0),
    ];

    let vertices4 = vec![
        (413.0, 177.0),
        (448.0, 159.0),
        (502.0, 88.0),
        (553.0, 53.0),
        (535.0, 36.0),
        (676.0, 37.0),
        (660.0, 52.0),
        (750.0, 145.0),
        (761.0, 179.0),
        (672.0, 192.0),
        (659.0, 214.0),
        (615.0, 214.0),
        (632.0, 230.0),
        (580.0, 230.0),
        (597.0, 215.0),
        (552.0, 214.0),
        (517.0, 144.0),
        (466.0, 180.0),
    ];

    draw_polygon(&mut framebuffer, &vertices1, Color::YELLOW, true);
    draw_polygon(&mut framebuffer, &vertices2, Color::BLUE, true);
    draw_polygon(&mut framebuffer, &vertices3, Color::RED, true);
    draw_polygon(&mut framebuffer, &vertices4, Color::GREEN, true);

    // Export the rendered framebuffer directly to a PNG file
    let output_file = "out.png";
    framebuffer._render_to_file(output_file);
}
