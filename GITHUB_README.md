# Defender Ethereum Repository

## Project Status: ✅ Production Ready

### 🎮 Game Features
- **16-bit Defender-style arcade gameplay**
- **Rapid-fire combat system** (10 shots/second)
- **Three animated UFO enemy variants**
- **Professional pixel art graphics**
- **Ethereum blockchain integration** framework
- **Smart contract for high scores and NFT rewards**

## Quick Start

### Play the Game
```bash
git clone https://github.com/yourusername/defender-eth.git
cd defender-eth
cargo run
```

### Development Setup
```bash
# Install dependencies
sudo apt install libsdl2-dev libudev-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# Clone and build
git clone https://github.com/yourusername/defender-eth.git
cd defender-eth
cargo build --release
```

## Architecture

### Core Components
- **`src/main.rs`** - Game loop, input handling, collision detection
- **`src/sprites.rs`** - 16-bit pixel art rendering system
- **`src/ethereum.rs`** - Blockchain integration module
- **`contracts/DefenderGame.sol`** - Smart contract for high scores
- **`scripts/deploy.js`** - Contract deployment script

### Graphics System
- **Modular sprite manager** for easy customization
- **16-bit color palette** with authentic retro aesthetics
- **Animation system** with 30 FPS UFO cycling
- **Performance optimized** rectangle-based rendering

## Controls
- **WASD/Arrows** - Move Defender ship
- **Spacebar** - Rapid-fire laser shooting
- **Escape** - Quit game

## Screenshots & Demos

### Gameplay
![Defender Ethereum Gameplay](https://github.com/yourusername/defender-eth/raw/main/screenshots/gameplay.png)

### 16-bit Graphics
![Player Ship](https://github.com/yourusername/defender-eth/raw/main/screenshots/ship.png)
![UFO Enemies](https://github.com/yourusername/defender-eth/raw/main/screenshots/ufos.png)

## Performance Metrics

- **60 FPS** target gameplay
- **10 shots/second** fire rate
- **30 FPS** UFO animation cycle
- **Sub-10ms** input latency
- **Hardware acceleration** via OpenGL

## Blockchain Integration

### Smart Contract Features
- **ERC721 NFTs** for high score achievements
- **Global leaderboard** stored on-chain
- **Player authentication** via wallet connection
- **Secure score submission** with reentrancy protection

### Web3 Configuration
```rust
// Update src/ethereum.rs with your RPC
let rpc_url = "https://your-ethereum-node.com";
let contract_address = "0xdeployed_contract_address";
```

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

### Areas for Contribution
- [ ] **Sound effects** and retro music system
- [ ] **Power-up mechanics** with visual effects
- [ ] **Additional enemy types** and boss battles
- [ ] **Background parallax** scrolling
- [ ] **Multiplayer support** for competitive play
- [ ] **Mobile porting** for wider accessibility
- [ ] **Web deployment** for browser-based play

## Development Workflow

### Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test
```

### Blockchain Development
```bash
# Install Node.js dependencies
npm install

# Start local blockchain
npx hardhat node

# Deploy contract
npx hardhat run scripts/deploy.js --network localhost

# Run tests
npx hardhat test
```

## Project Structure
```
defender-eth/
├── 📁 src/                    # Rust source code
├── 📁 contracts/              # Solidity smart contracts  
├── 📁 scripts/                # Deployment utilities
├── 📁 assets/                 # Game assets
├── 📄 Cargo.toml             # Rust dependencies
├── 📄 package.json            # Node.js dependencies
├── 📄 hardhat.config.js       # Blockchain configuration
├── 📄 README.md               # Project documentation
├── 📄 LICENSE                 # MIT License
├── 📄 CHANGELOG.md            # Version history
└── 📄 .gitignore            # Version control rules
```

## Community & Support

- **Issues**: [GitHub Issues](https://github.com/yourusername/defender-eth/issues)
- **Discussions**: [GitHub Discussions](https://github.com/yourusername/defender-eth/discussions)
- **Documentation**: [Wiki](https://github.com/yourusername/defender-eth/wiki)

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

---

**Built with ❤️ using Rust + Ethereum for the ultimate retro arcade experience!** 🚀🕹️