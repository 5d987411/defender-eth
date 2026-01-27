# Custom Graphics Guide for Defender Ethereum

## Adding Your Own Sprites

### Method 1: Use PNG Image Files (Recommended)

1. **Create or download sprite images**
   - Player ship: `assets/images/player_ship.png` (40x30px)
   - Enemy ship: `assets/images/enemy_ship.png` (30x20px)  
   - Player bullet: `assets/images/player_bullet.png` (4x10px)
   - Enemy bullet: `assets/images/enemy_bullet.png` (4x8px)

2. **Update sprite loading code**
```rust
// In sprites.rs, replace the create_*_sprite functions with:

fn load_player_ship_sprite(ctx: &mut Context) -> GameResult<Image> {
    let image_bytes = std::fs::read("assets/images/player_ship.png")?;
    let image = Image::from_bytes(ctx, &image_bytes)?;
    Ok(image)
}
```

3. **Update SpriteManager::new()**
```rust
let player_ship = load_player_ship_sprite(ctx)?;
```

### Method 2: Use Current Code-Generated Sprites

The game already includes programmatically generated sprites:

#### Player Ship (Cyan Triangle)
- Triangle shape pointing upward
- Black cockpit circle
- Blue engine glow at bottom

#### Enemy Ship (Red Hexagon)  
- Angular 6-sided shape
- Dark red center detail

#### Player Bullet (Yellow Laser)
- Yellow vertical line
- Semi-transparent yellow glow

#### Enemy Bullet (Magenta Energy Ball)
- Magenta circle
- White inner core

## Creating Your Own Pixel Art

### Tools
- **Aseprite** (paid, professional)
- **Piskel** (free, web-based)
- **GIMP** (free, with pixel art plugins)
- **Photoshop** (paid, with pencil tool)

### Guidelines
1. **Resolution**: Keep small (16x16 to 64x64 pixels)
2. **Colors**: Use limited palette (16-bit style)
3. **Transparency**: Save as PNG with transparent background
4. **No Anti-Aliasing**: Keep pixel-perfect edges

### Example Process with Aseprite:
```
1. Create new canvas (40x30 for player ship)
2. Enable pixel grid
3. Use pencil tool to draw spaceship
4. Add engine glow effects
5. Export as PNG with transparency
6. Save to assets/images/
```

## Click-to-Change Feature Idea

### Current Implementation:
- Game uses programmatically generated sprites
- Different graphics for player vs enemies
- Custom laser/bullet designs

### Enhanced Click Feature (Future Addition):
```rust
// Add to GameState
current_sprite_set: usize, // 0, 1, 2 for different themes

// In key_down_event
if input.keycode == Some(KeyCode::G) {
    self.current_sprite_set = (self.current_sprite_set + 1) % 3;
    self.load_sprite_set(ctx, self.current_sprite_set)?;
}

// Load different sprite sets
fn load_sprite_set(&mut self, ctx: &mut Context, set_id: usize) -> GameResult {
    match set_id {
        0 => self.sprites = SpriteManager::new(ctx)?, // Current cyan/red theme
        1 => self.sprites = GreenThemeManager::new(ctx)?, // Green theme
        2 => self.sprites = PurpleThemeManager::new(ctx)?, // Purple theme
        _ => unreachable!(),
    }
    Ok(())
}
```

## File Structure After Adding Custom Images:
```
defender-eth/
├── assets/
│   ├── images/
│   │   ├── player_ship.png      # Your custom player sprite
│   │   ├── enemy_ship.png       # Your custom enemy sprite  
│   │   ├── player_bullet.png    # Your custom bullet sprite
│   │   └── enemy_bullet.png    # Your custom enemy bullet
│   └── sounds/
└── src/
    ├── main.rs
    ├── sprites.rs              # Modify to load PNG files
    └── ethereum.rs
```

## Color Schemes for Themes

### Classic Theme (Current)
- Player: Cyan + Blue
- Enemy: Red + Dark Red  
- Bullets: Yellow + Magenta

### Space Marine Theme
- Player: Green + Dark Green
- Enemy: Purple + Dark Purple
- Bullets: Orange + Red

### Cyberpunk Theme
- Player: Neon Blue + Pink
- Enemy: Yellow + Orange
- Bullets: Cyan + White

## Testing Your Sprites
```bash
cd defender-eth
cargo run

# Test with different sprites:
# 1. Replace generated sprites with your PNG files
# 2. Update loading code to use files instead of generation
# 3. Run and verify appearance
```

The current implementation provides a solid foundation that's immediately playable with custom programmatically generated sprites, plus clear paths for adding your own pixel art!