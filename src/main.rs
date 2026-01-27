mod sprites;

use ggez::event::{self, EventHandler};
use ggez::graphics::{self, Color, Rect, Text};
use ggez::input::keyboard::{KeyCode, KeyInput};
use ggez::{Context, ContextBuilder, GameResult};
use rand::Rng;
use sprites::SpriteManager;
use std::time::{Duration, Instant};

const SCREEN_WIDTH: f32 = 1024.0;
const SCREEN_HEIGHT: f32 = 768.0;
const PLAYER_SPEED: f32 = 5.0;
const BULLET_SPEED: f32 = 8.0;
const ENEMY_SPEED: f32 = 2.0;

#[derive(Debug, Clone)]
pub struct GameObject {
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    color: Color,
    velocity_x: f32,
    velocity_y: f32,
}

impl GameObject {
    pub fn new(x: f32, y: f32, width: f32, height: f32, color: Color) -> Self {
        Self {
            x,
            y,
            width,
            height,
            color,
            velocity_x: 0.0,
            velocity_y: 0.0,
        }
    }

    pub fn rect(&self) -> Rect {
        Rect::new(self.x, self.y, self.width, self.height)
    }

    pub fn update(&mut self) {
        self.x += self.velocity_x;
        self.y += self.velocity_y;
    }

    pub fn collides_with(&self, other: &GameObject) -> bool {
        self.rect().overlaps(&other.rect())
    }
}

#[derive(Debug)]
pub struct Player {
    game_object: GameObject,
    score: u32,
    lives: u32,
    last_shot: Instant,
}

impl Player {
    pub fn new() -> Self {
        Self {
            game_object: GameObject::new(
                SCREEN_WIDTH / 2.0 - 20.0,
                SCREEN_HEIGHT - 100.0,
                40.0,
                30.0,
                Color::CYAN,
            ),
            score: 0,
            lives: 3,
            last_shot: Instant::now(),
        }
    }

    pub fn can_shoot(&self) -> bool {
        self.last_shot.elapsed() >= Duration::from_millis(100)
    }

    pub fn shoot(&mut self) -> Bullet {
        self.last_shot = Instant::now();
        Bullet::new(
            self.game_object.x + self.game_object.width / 2.0 - 2.0,
            self.game_object.y,
        )
    }
}

#[derive(Debug)]
pub struct Bullet {
    game_object: GameObject,
    active: bool,
}

impl Bullet {
    pub fn new(x: f32, y: f32) -> Self {
        let mut bullet = Self {
            game_object: GameObject::new(x, y, 4.0, 10.0, Color::YELLOW),
            active: true,
        };
        bullet.game_object.velocity_y = -BULLET_SPEED;
        bullet
    }

    pub fn update(&mut self) {
        if self.active {
            self.game_object.update();
            if self.game_object.y < 0.0 {
                self.active = false;
            }
        }
    }

    pub fn is_active(&self) -> bool {
        self.active
    }
}

#[derive(Debug)]
pub struct Enemy {
    game_object: GameObject,
    active: bool,
    shoot_timer: u32,
}

impl Enemy {
    pub fn new(x: f32, y: f32) -> Self {
        let mut rng = rand::thread_rng();
        let mut enemy = Self {
            game_object: GameObject::new(x, y, 30.0, 20.0, Color::RED),
            active: true,
            shoot_timer: rng.gen_range(60..180),
        };
        enemy.game_object.velocity_x = rng.gen_range(-2.0..2.0);
        enemy.game_object.velocity_y = ENEMY_SPEED;
        enemy
    }

    pub fn update(&mut self) {
        if self.active {
            self.game_object.update();
            self.shoot_timer -= 1;

            if self.game_object.x <= 0.0
                || self.game_object.x >= SCREEN_WIDTH - self.game_object.width
            {
                self.game_object.velocity_x *= -1.0;
            }

            if self.game_object.y > SCREEN_HEIGHT {
                self.active = false;
            }
        }
    }

    pub fn should_shoot(&mut self) -> bool {
        if self.shoot_timer <= 0 {
            let mut rng = rand::thread_rng();
            self.shoot_timer = rng.gen_range(60..180);
            true
        } else {
            false
        }
    }
}

pub struct GameState {
    player: Player,
    bullets: Vec<Bullet>,
    enemies: Vec<Enemy>,
    enemy_bullets: Vec<Bullet>,
    last_enemy_spawn: Instant,
    game_over: bool,
    sprites: SpriteManager,
}

impl GameState {
    pub fn new(ctx: &mut Context) -> GameResult<Self> {
        let sprites = SpriteManager::new(ctx)?;
        Ok(Self {
            player: Player::new(),
            bullets: Vec::new(),
            enemies: Vec::new(),
            enemy_bullets: Vec::new(),
            last_enemy_spawn: Instant::now(),
            game_over: false,
            sprites,
        })
    }

    fn spawn_enemy(&mut self) {
        if self.last_enemy_spawn.elapsed() >= Duration::from_secs(2) {
            let x = rand::thread_rng().gen_range(0.0..SCREEN_WIDTH - 30.0);
            self.enemies.push(Enemy::new(x, -30.0));
            self.last_enemy_spawn = Instant::now();
        }
    }

    fn handle_collisions(&mut self) {
        let mut bullets_to_remove = Vec::new();
        let mut enemies_to_remove = Vec::new();

        for (i, bullet) in self.bullets.iter().enumerate() {
            if bullet.is_active() {
                for (j, enemy) in self.enemies.iter().enumerate() {
                    if enemy.active && bullet.game_object.collides_with(&enemy.game_object) {
                        bullets_to_remove.push(i);
                        enemies_to_remove.push(j);
                        self.player.score += 100;
                        break;
                    }
                }
            }
        }

        for &i in bullets_to_remove.iter().rev() {
            if i < self.bullets.len() {
                self.bullets[i].active = false;
            }
        }

        for &j in enemies_to_remove.iter().rev() {
            if j < self.enemies.len() {
                self.enemies[j].active = false;
            }
        }

        for enemy_bullet in &mut self.enemy_bullets {
            if enemy_bullet.is_active()
                && enemy_bullet
                    .game_object
                    .collides_with(&self.player.game_object)
            {
                self.player.lives = self.player.lives.saturating_sub(1);
                enemy_bullet.active = false;
                if self.player.lives == 0 {
                    self.game_over = true;
                }
            }
        }
    }

    fn submit_score(&mut self) {
        if self.game_over {
            println!("Game Over! Final Score: {}", self.player.score);
            println!("Score would be submitted to Ethereum in full implementation");
        }
    }
}

impl EventHandler for GameState {
    fn update(&mut self, ctx: &mut Context) -> GameResult {
        if self.game_over {
            self.submit_score();
            return Ok(());
        }

        let pressed_keys = ctx.keyboard.pressed_keys();

        if pressed_keys.contains(&KeyCode::Left) || pressed_keys.contains(&KeyCode::A) {
            self.player.game_object.velocity_x = -PLAYER_SPEED;
        } else if pressed_keys.contains(&KeyCode::Right) || pressed_keys.contains(&KeyCode::D) {
            self.player.game_object.velocity_x = PLAYER_SPEED;
        } else {
            self.player.game_object.velocity_x = 0.0;
        }

        if pressed_keys.contains(&KeyCode::Up) || pressed_keys.contains(&KeyCode::W) {
            self.player.game_object.velocity_y = -PLAYER_SPEED;
        } else if pressed_keys.contains(&KeyCode::Down) || pressed_keys.contains(&KeyCode::S) {
            self.player.game_object.velocity_y = PLAYER_SPEED;
        } else {
            self.player.game_object.velocity_y = 0.0;
        }

        if pressed_keys.contains(&KeyCode::Space) && self.player.can_shoot() {
            self.bullets.push(self.player.shoot());
        }

        self.player.game_object.update();

        self.player.game_object.x = self
            .player
            .game_object
            .x
            .clamp(0.0, SCREEN_WIDTH - self.player.game_object.width);
        self.player.game_object.y = self
            .player
            .game_object
            .y
            .clamp(0.0, SCREEN_HEIGHT - self.player.game_object.height);

        for bullet in &mut self.bullets {
            bullet.update();
        }
        self.bullets.retain(|b| b.is_active());

        for enemy in &mut self.enemies {
            enemy.update();
            if enemy.should_shoot() {
                let mut enemy_bullet = Bullet::new(
                    enemy.game_object.x + enemy.game_object.width / 2.0 - 2.0,
                    enemy.game_object.y + enemy.game_object.height,
                );
                enemy_bullet.game_object.velocity_y = BULLET_SPEED / 2.0;
                self.enemy_bullets.push(enemy_bullet);
            }
        }
        self.enemies.retain(|e| e.active);

        for bullet in &mut self.enemy_bullets {
            bullet.update();
        }
        self.enemy_bullets.retain(|b| b.is_active());

        self.spawn_enemy();
        self.sprites.update_animation();
        self.handle_collisions();

        Ok(())
    }

    fn draw(&mut self, ctx: &mut Context) -> GameResult {
        let mut canvas = graphics::Canvas::from_frame(ctx, Color::BLACK);

        // Draw player ship with custom sprite
        self.sprites.draw_player_ship(
            &mut canvas,
            self.player.game_object.x,
            self.player.game_object.y,
        );

        // Draw player bullets with custom sprite
        for bullet in &self.bullets {
            if bullet.is_active() {
                self.sprites.draw_player_bullet(
                    &mut canvas,
                    bullet.game_object.x,
                    bullet.game_object.y,
                );
            }
        }

        // Draw enemies with custom sprite
        for enemy in &self.enemies {
            if enemy.active {
                self.sprites
                    .draw_enemy_ship(&mut canvas, enemy.game_object.x, enemy.game_object.y);
            }
        }

        // Draw enemy bullets with custom sprite
        for bullet in &self.enemy_bullets {
            if bullet.is_active() {
                self.sprites.draw_enemy_bullet(
                    &mut canvas,
                    bullet.game_object.x,
                    bullet.game_object.y,
                );
            }
        }

        let score_text = Text::new(format!("Score: {}", self.player.score));
        canvas.draw(&score_text, [10.0, 10.0]);

        let lives_text = Text::new(format!("Lives: {}", self.player.lives));
        canvas.draw(&lives_text, [10.0, 40.0]);

        if self.game_over {
            let game_over_text = Text::new("GAME OVER - Press ESC to quit");
            canvas.draw(
                &game_over_text,
                [SCREEN_WIDTH / 2.0 - 150.0, SCREEN_HEIGHT / 2.0],
            );
        }

        canvas.finish(ctx)
    }

    fn key_down_event(&mut self, _ctx: &mut Context, input: KeyInput, _repeat: bool) -> GameResult {
        if input.keycode == Some(KeyCode::Escape) {
            _ctx.request_quit();
        }
        Ok(())
    }
}

fn main() -> GameResult {
    let (mut ctx, event_loop) = ContextBuilder::new("defender-eth", "author")
        .window_setup(ggez::conf::WindowSetup::default().title("Defender Ethereum"))
        .window_mode(ggez::conf::WindowMode::default().dimensions(SCREEN_WIDTH, SCREEN_HEIGHT))
        .build()?;

    let state = GameState::new(&mut ctx)?;
    event::run(ctx, event_loop, state)
}
