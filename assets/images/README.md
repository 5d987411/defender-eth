# Sprite Graphics for Defender Ethereum

## Custom Spaceship and Bullet Graphics

### Creating Custom Sprites

#### Option 1: Use Image Files
1. Create PNG images (32x32 for ships, 4x16 for bullets)
2. Place in `assets/images/` directory
3. Update code to load images

#### Option 2: Generate Sprites with Code (Easier)
Create pixel art programmatically using ggez graphics

## Sprite Design Guidelines

### Player Ship
- **Size**: 40x30 pixels
- **Style**: Blue/ cyan color scheme
- **Shape**: Triangle/arrow pointing upward

### Enemy Ship  
- **Size**: 30x20 pixels
- **Style**: Red/orange color scheme
- **Shape**: Angular, threatening appearance

### Player Bullets
- **Size**: 4x10 pixels
- **Style**: Yellow/white laser
- **Shape**: Vertical line with glow

### Enemy Bullets
- **Size**: 4x8 pixels
- **Style**: Magenta/purple energy
- **Shape**: Small energy ball

## File Naming Convention
- `player_ship.png` - Player spaceship
- `enemy_ship.png` - Enemy spaceship
- `player_bullet.png` - Player projectile
- `enemy_bullet.png` - Enemy projectile

## Resolution
- Use 16-bit retro style (limited colors)
- Pixel perfect (no anti-aliasing)
- Transparent background (PNG)