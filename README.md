# Defender Ethereum

A 16-bit Defender-style arcade game with Ethereum blockchain integration for high scores and NFT rewards.

## Features

### 🎮 Classic Arcade Gameplay
- **Defender-style mechanics**: Side-scrolling shooter with player ship defense
- **16-bit pixel graphics**: Professional retro aesthetic
- **Rapid-fire combat**: 10 shots per second
- **Animated enemies**: Three UFO variants cycling
- **Enhanced weapons**: Detailed laser and plasma effects

### 🔗 Ethereum Integration
- **On-chain high scores**: Submit scores to smart contract
- **NFT rewards**: Earn unique NFTs for high scores (>1000 points)
- **Player rankings**: Global leaderboard on blockchain
- **Web3 connectivity**: Secure wallet integration framework

### 🎯 Game Features
- **Lives system**: Start with 3 lives
- **Enemy AI**: UFOs with shooting patterns and animation
- **Score tracking**: 100 points per enemy destroyed
- **Game over screen**: Displays final score
- **Rapid fire**: Hold spacebar for continuous shooting

## Screenshots

### Game Window
![Defender Ethereum Game](screenshots/gameplay.png)

### 16-bit Graphics
- **Defender Ship**: Cyan detailed pixel art with engine effects
- **UFO Variants**: Basic, Advanced, and Mother Ship designs
- **Weapons**: Enhanced laser beams and plasma bolts

## Technical Stack

### Game Engine
- **Language**: Rust
- **Graphics**: ggez 2D game engine
- **Rendering**: Hardware-accelerated OpenGL
- **Input**: Keyboard controls with rapid fire

### Blockchain
- **Smart Contracts**: Solidity with OpenZeppelin
- **Network**: Ethereum compatible
- **NFTs**: ERC721 tokens for achievements
- **Development**: Hardhat framework

## Requirements

### System Requirements
- **OS**: Linux, Windows, macOS
- **Graphics**: OpenGL 3.3+ support
- **RAM**: 512MB minimum
- **Storage**: 50MB free space

### Development Dependencies
- **Rust 1.70+**
- **Node.js 16+** (for blockchain)
- **SDL2** (graphics library)

## Installation

### From Source
```bash
# Clone repository
git clone https://github.com/yourusername/defender-eth.git
cd defender-eth

# Build and run
cargo build
cargo run
```

### Binary Release
```bash
# Download latest release
wget https://github.com/yourusername/defender-eth/releases/latest/defender-eth-linux.tar.gz
tar -xzf defender-eth-linux.tar.gz
./defender-eth
```

## Controls

- **WASD/Arrow Keys**: Move player ship
- **Spacebar**: Shoot rapid-fire lasers (hold for continuous)
- **Escape**: Quit game

## Gameplay

### Objective
Defend Earth from waves of UFO invaders by shooting them down and achieving high scores!

### Mechanics
- **Movement**: Navigate your cyan Defender ship across the screen
- **Combat**: Hold spacebar to unleash rapid-fire laser bolts
- **Enemies**: Destroy red UFOs before they shoot you down
- **Scoring**: 100 points per UFO, NFT reward for 1000+ points
- **Lives**: 3 chances - game ends when all lost

### Enemy Types
1. **Basic UFO**: Standard flying saucer with red dome
2. **Advanced UFO**: Military black/red angular design
3. **Mother Ship**: Boss-class purple command ship

## Development

### Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test
```

### Project Structure
```
defender-eth/
├── src/
│   ├── main.rs              # Main game logic
│   ├── sprites.rs           # 16-bit graphics system
│   └── ethereum.rs          # Web3 integration
├── contracts/
│   └── DefenderGame.sol     # Smart contract
├── scripts/
│   └── deploy.js           # Contract deployment
├── assets/
│   ├── images/            # Custom graphics directory
│   └── sounds/            # Audio assets
├── Cargo.toml              # Rust dependencies
├── package.json            # Node.js dependencies
└── hardhat.config.js       # Blockchain development
```

### Adding Custom Graphics
1. Create PNG sprites (40x30 for ship, 30x20 for UFOs)
2. Save to `assets/images/`
3. Update `src/sprites.rs` to load files
4. Rebuild with `cargo build`

## Blockchain Integration

### Smart Contract Features
- **High score storage**: Immutable on-chain records
- **NFT minting**: Achievement tokens for players
- **Player identification**: Wallet-based authentication
- **Ranking system**: Global leaderboard

### Deployment
```bash
# Start local blockchain
npx hardhat node

# Deploy contract
npx hardhat run scripts/deploy.js --network localhost

# Configure game with contract address
export CONTRACT_ADDRESS="0x..."
```

## Contributing

1. Fork repository
2. Create feature branch
3. Implement changes
4. Add tests
5. Submit pull request

### Code Style
- **Rust**: `cargo fmt` and `cargo clippy`
- **Solidity**: Standard style guide
- **Comments**: Document complex logic

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Acknowledgments

- **ggez** for excellent game engine
- **OpenZeppelin** for secure smart contracts
- **Hardhat** for development tools
- **Defender** arcade game inspiration

## Roadmap

### Version 1.1
- [ ] Sound effects and music
- [ ] Power-up system
- [ ] More enemy types
- [ ] Background parallax scrolling

### Version 1.2
- [ ] Multiplayer support
- [ ] Tournament mode
- [ ] Leaderboard UI
- [ ] Achievement system

### Version 2.0
- [ ] Mobile port
- [ ] Web version
- [ ] Cross-chain NFTs
- [ ] Tournament prizes

---

**Built with ❤️ using Rust and Ethereum**

[![Rust](https://img.shields.io/badge/rust-1.70+-orange.svg)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Ethereum](https://img.shields.io/badge/Ethereum-3C3CFF.svg)](https://ethereum.org)