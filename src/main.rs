use macroquad::prelude::*;

#[macroquad::main("Bouchon !")]
async fn main() {
    loop {
        clear_background(Color::from_rgba(120, 140, 190, 255));
        draw_text("Bouchon !", 40.0, 80.0, 60.0, WHITE);
        next_frame().await
    }
}
