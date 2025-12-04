# Setup Guide

## Prerequisites

### Windows

1. **Install Rust**
   ```powershell
   winget install Rustlang.Rust.MSVC
   # Or download from https://rustup.rs
   ```

2. **Install Node.js**
   ```powershell
   winget install OpenJS.NodeJS.LTS
   ```

3. **Install Tauri CLI**
   ```powershell
   cargo install tauri-cli
   ```

4. **Install Visual Studio Build Tools** (if not already installed)
   - Download from https://visualstudio.microsoft.com/visual-cpp-build-tools/
   - Select "Desktop development with C++"

### macOS

```bash
# Install Xcode Command Line Tools
xcode-select --install

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js (via Homebrew)
brew install node

# Install Tauri CLI
cargo install tauri-cli
```

### Linux (Ubuntu/Debian)

```bash
# Install dependencies
sudo apt update
sudo apt install -y libwebkit2gtk-4.1-dev build-essential curl wget \
    libssl-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev

# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Node.js
curl -fsSL https://deb.nodesource.com/setup_lts.x | sudo -E bash -
sudo apt install -y nodejs

# Install Tauri CLI
cargo install tauri-cli
```

## Quick Start

```bash
# Clone and enter directory
cd quantum-p2p-workspace

# Install frontend dependencies
npm install

# Run in development mode
npm run tauri dev

# Or build for production
npm run tauri build
```

## Running Just the Rust Example

```bash
# Run the basic usage example
cargo run --example basic_usage

# Run tests
cargo test --workspace

# Run benchmarks
cargo bench -p quantum-peer
```

## Project Structure

```
quantum-p2p-workspace/
├── crates/
│   ├── quantum-peer/     # Quantum algorithms (standalone crate)
│   └── p2p-core/         # P2P networking with Iroh
├── src-tauri/            # Tauri backend
├── src/                  # Vue.js frontend
├── examples/             # Rust examples
└── package.json          # Node.js config
```

## Troubleshooting

### "cargo: command not found"
Add Rust to your PATH:
```bash
source $HOME/.cargo/env
```

### Tauri build fails on Windows
Ensure you have the Visual Studio Build Tools installed with the "Desktop development with C++" workload.

### WebKit errors on Linux
Install the required WebKit development packages:
```bash
sudo apt install libwebkit2gtk-4.1-dev
```

### Port 5173 already in use
Change the port in `vite.config.ts` or kill the process using that port.
