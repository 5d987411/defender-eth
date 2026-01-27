use ggez::graphics::{self, Canvas, Color, DrawParam, Rect};
use ggez::{Context, GameResult};

pub struct SpriteManager {
    // Animation frame counters for dynamic UFOs
    ufo_animation_timer: u32,
    current_ufo_frame: u32,
}

impl SpriteManager {
    pub fn new(_ctx: &mut Context) -> GameResult<Self> {
        Ok(Self {
            ufo_animation_timer: 0,
            current_ufo_frame: 0,
        })
    }

    pub fn draw_player_ship(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // 16-bit Defender-style spaceship - detailed pixel art
        self.draw_defender_ship(canvas, x, y);
    }

    pub fn draw_enemy_ship(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Animated UFO enemy - cycles through different designs
        match self.current_ufo_frame {
            0 => self.draw_basic_ufo(canvas, x, y),
            1 => self.draw_advanced_ufo(canvas, x, y),
            2 => self.draw_mother_ship(canvas, x, y),
            _ => self.draw_basic_ufo(canvas, x, y),
        }
    }

    pub fn draw_player_bullet(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // 16-bit laser bullet
        self.draw_laser(canvas, x, y);
    }

    pub fn draw_enemy_bullet(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // 16-bit energy bolt
        self.draw_energy_bolt(canvas, x, y);
    }

    pub fn update_animation(&mut self) {
        self.ufo_animation_timer += 1;
        if self.ufo_animation_timer >= 30 {
            self.ufo_animation_timer = 0;
            self.current_ufo_frame = (self.current_ufo_frame + 1) % 3;
        }
    }

    // Defender-style spaceship (40x30 pixels) - Enhanced detail
    fn draw_defender_ship(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Main hull - trapezoid shape (cyan)
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 5.0, y, 30.0, 20.0))
                .color(Color::new(0.0, 0.8, 1.0, 1.0)),
        );

        // Top fin assembly
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 18.0, y - 5.0, 4.0, 8.0))
                .color(Color::new(0.0, 0.6, 0.8, 1.0)),
        );

        // Fin details (darker)
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 19.0, y - 3.0, 2.0, 3.0))
                .color(Color::new(0.0, 0.4, 0.6, 1.0)),
        );

        // Cockpit section
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 15.0, y + 5.0, 10.0, 8.0))
                .color(Color::new(0.3, 0.7, 0.9, 1.0)),
        );

        // Cockpit glass reflection
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 17.0, y + 6.0, 4.0, 2.0))
                .color(Color::new(0.8, 0.9, 1.0, 1.0)),
        );

        // Main body details
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 8.0, y + 10.0, 24.0, 10.0))
                .color(Color::new(0.0, 0.7, 0.9, 1.0)),
        );

        // Engine exhausts (animated colors)
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 8.0, y + 20.0, 6.0, 6.0))
                .color(Color::new(1.0, 0.7, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 26.0, y + 20.0, 6.0, 6.0))
                .color(Color::new(1.0, 0.7, 0.0, 1.0)),
        );

        // Engine flames
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 9.0, y + 26.0, 4.0, 3.0))
                .color(Color::new(1.0, 0.4, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 27.0, y + 26.0, 4.0, 3.0))
                .color(Color::new(1.0, 0.4, 0.0, 1.0)),
        );

        // Wing stabilizers
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y + 12.0, 5.0, 3.0))
                .color(Color::new(0.0, 0.5, 0.7, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 35.0, y + 12.0, 5.0, 3.0))
                .color(Color::new(0.0, 0.5, 0.7, 1.0)),
        );

        // Weapon details
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 12.0, y + 14.0, 2.0, 4.0))
                .color(Color::new(0.8, 0.8, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 26.0, y + 14.0, 2.0, 4.0))
                .color(Color::new(0.8, 0.8, 0.0, 1.0)),
        );
    }

    // Basic UFO design (30x20 pixels)
    fn draw_basic_ufo(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Main dome structure
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 5.0, y, 20.0, 10.0))
                .color(Color::new(0.8, 0.2, 0.2, 1.0)),
        );

        // Dome highlight
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 8.0, y + 2.0, 14.0, 4.0))
                .color(Color::new(0.9, 0.4, 0.4, 1.0)),
        );

        // Saucer bottom
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y + 10.0, 30.0, 10.0))
                .color(Color::new(0.6, 0.1, 0.1, 1.0)),
        );

        // Saucer rim
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y + 15.0, 30.0, 2.0))
                .color(Color::new(0.8, 0.2, 0.2, 1.0)),
        );

        // UFO lights (animated)
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 2.0, y + 12.0, 2.0, 2.0))
                .color(Color::new(1.0, 1.0, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 10.0, y + 12.0, 2.0, 2.0))
                .color(Color::new(0.0, 1.0, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 18.0, y + 12.0, 2.0, 2.0))
                .color(Color::new(1.0, 0.5, 0.0, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 26.0, y + 12.0, 2.0, 2.0))
                .color(Color::new(0.0, 1.0, 0.0, 1.0)),
        );

        // Central beam emitter
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 13.0, y + 17.0, 4.0, 2.0))
                .color(Color::new(0.6, 0.0, 0.8, 1.0)),
        );
    }

    // Advanced UFO design (30x20 pixels) - More aggressive looking
    fn draw_advanced_ufo(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Main body - angular shape
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 3.0, y, 24.0, 12.0))
                .color(Color::new(0.9, 0.1, 0.1, 1.0)),
        );

        // Angular dome
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 7.0, y - 2.0, 16.0, 8.0))
                .color(Color::new(0.8, 0.0, 0.0, 1.0)),
        );

        // Weapon pods
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y + 8.0, 4.0, 4.0))
                .color(Color::new(0.7, 0.0, 0.2, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 26.0, y + 8.0, 4.0, 4.0))
                .color(Color::new(0.7, 0.0, 0.2, 1.0)),
        );

        // Energy core
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 12.0, y + 12.0, 6.0, 6.0))
                .color(Color::new(1.0, 0.0, 1.0, 1.0)),
        );

        // Bottom section
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 5.0, y + 15.0, 20.0, 5.0))
                .color(Color::new(0.6, 0.0, 0.2, 1.0)),
        );
    }

    // Mother ship UFO design (30x20 pixels) - Boss style
    fn draw_mother_ship(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Large main structure
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y, 30.0, 15.0))
                .color(Color::new(0.5, 0.0, 0.5, 1.0)),
        );

        // Command bridge
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 8.0, y + 3.0, 14.0, 6.0))
                .color(Color::new(0.7, 0.2, 0.2, 1.0)),
        );

        // Bridge windows
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 10.0, y + 4.0, 10.0, 2.0))
                .color(Color::new(1.0, 1.0, 0.0, 1.0)),
        );

        // Energy cannon
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 13.0, y, 4.0, 4.0))
                .color(Color::new(1.0, 0.0, 0.0, 1.0)),
        );

        // Side pods
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 2.0, y + 10.0, 3.0, 5.0))
                .color(Color::new(0.4, 0.0, 0.4, 1.0)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 25.0, y + 10.0, 3.0, 5.0))
                .color(Color::new(0.4, 0.0, 0.4, 1.0)),
        );

        // Bottom engine
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 10.0, y + 15.0, 10.0, 5.0))
                .color(Color::new(0.3, 0.0, 0.6, 1.0)),
        );
    }

    // Enhanced laser bullet (4x10 pixels)
    fn draw_laser(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Main beam core
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 1.0, y, 2.0, 10.0))
                .color(Color::new(1.0, 1.0, 0.0, 1.0)),
        );

        // Energy glow
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y + 1.0, 4.0, 8.0))
                .color(Color::new(1.0, 0.6, 0.0, 0.7)),
        );

        // Outer aura
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x - 0.5, y + 2.0, 5.0, 6.0))
                .color(Color::new(1.0, 0.4, 0.0, 0.4)),
        );
    }

    // Enhanced energy bolt (4x8 pixels)
    fn draw_energy_bolt(&self, canvas: &mut Canvas, x: f32, y: f32) {
        // Plasma core
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 1.0, y + 1.0, 2.0, 6.0))
                .color(Color::new(0.8, 0.0, 1.0, 1.0)),
        );

        // Energy tendrils
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x, y, 1.0, 8.0))
                .color(Color::new(0.6, 0.0, 0.8, 0.6)),
        );
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 3.0, y, 1.0, 8.0))
                .color(Color::new(0.6, 0.0, 0.8, 0.6)),
        );

        // Pulsing ring
        canvas.draw(
            &graphics::Quad,
            DrawParam::new()
                .dest_rect(Rect::new(x + 0.5, y + 2.5, 3.0, 3.0))
                .color(Color::new(0.4, 0.0, 0.6, 1.0)),
        );
    }
}
