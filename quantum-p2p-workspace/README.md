# Quantum P2P Workspace

A decentralized P2P workspace application powered by quantum-inspired algorithms, built with Rust, Iroh, Tauri, and Vue.js.

## 🌟 Features

- **Decentralized P2P Networking**: Direct peer-to-peer connections using Iroh and QUIC
- **Quantum-Inspired Optimization**: Intelligent peer selection using Grover amplification, quantum annealing, and interference
- **Content-Addressed Storage**: Secure file sharing with BLAKE3 hashing
- **Cross-Platform Desktop App**: Built with Tauri for Windows, macOS, and Linux

## 🏗️ Architecture

```
quantum-p2p-workspace/
├── crates/
│   ├── quantum-peer/       # Quantum-inspired algorithms crate
│   │   ├── complex.rs      # Complex number math
│   │   ├── state_vector.rs # Quantum state simulation
│   │   ├── peer_manager.rs # Quantum peer selection
│   │   ├── download_optimizer.rs # QAOA download optimization
│   │   └── network_discovery.rs  # Quantum walk discovery
│   │
│   ├── p2p-core/           # P2P networking crate (native)
│   │   ├── node.rs         # Iroh node wrapper
│   │   ├── workspace.rs    # Workspace management
│   │   ├── file_sharing.rs # File transfer
│   │   └── events.rs       # Event system
│   │
│   └── p2p-web/            # WebAssembly P2P crate (browser)
│       ├── node.rs         # Web P2P node
│       ├── storage.rs      # OPFS storage
│       ├── webrtc.rs       # WebRTC transport
│       ├── signaling.rs    # Signaling client
│       └── file_sync.rs    # File synchronization
│
├── src-tauri/              # Tauri backend
│   └── src/
│       ├── commands.rs     # Tauri commands
│       └── state.rs        # App state
│
└── src/                    # Vue.js frontend
    ├── platform/           # Platform adapters
    │   ├── tauri-adapter.ts  # Native Tauri
    │   ├── wasm-adapter.ts   # WebAssembly P2P
    │   └── web-adapter.ts    # Fallback simulation
    ├── views/
    └── stores/
```

## 🧬 Quantum-Inspired Algorithms

### 1. Grover Amplification
Amplifies the probability of selecting high-quality peers:
- Oracle marks "good" peers (high reliability, low latency)
- Diffusion operator inverts amplitudes about the mean
- Results in quadratic speedup for finding optimal peers

### 2. Quantum Interference
Similar peers constructively interfere:
- Peers with similar quality scores reinforce each other
- Dissimilar peers destructively interfere
- Naturally clusters and promotes good peer groups

### 3. Quantum Annealing
Escapes local optima through simulated tunneling:
- Temperature decreases over time
- Random perturbations allow exploration
- Converges to global optimum

### 4. QAOA Download Optimization
Optimizes provider selection for downloads:
- Problem Hamiltonian encodes download costs
- Mixer Hamiltonian enables state transitions
- Samples near-optimal provider assignments

## 🚀 Getting Started

### Prerequisites

- Rust 1.75+ with cargo
- Node.js 18+ with pnpm
- Tauri prerequisites: https://tauri.app/start/prerequisites/

### Development

```bash
# Clone the repository
git clone https://github.com/HautlyS/PARALLEL.git
cd PARALLEL/quantum-p2p-workspace

# Install frontend dependencies
pnpm install

# Run in development mode (desktop app)
pnpm tauri dev

# Run in web-only mode (browser)
pnpm dev:web

# Web P2P needs the signaling server (ws://localhost:8080 by default):
pnpm signaling:install   # once: installs signaling-server deps (ws)
pnpm dev:p2p             # signaling server + web frontend together
```

### Building

```bash
# Build desktop app (Windows/Linux/macOS depending on your OS)
pnpm tauri build

# Build web-only version (browser P2P)
pnpm build:web

# Preview web build
pnpm preview:web
```

The desktop build will create installers in `src-tauri/target/release/bundle/`:
- **Windows**: `.msi` and `.exe` installers
- **Linux**: `.deb`, `.rpm`, and `.AppImage`
- **macOS**: `.dmg` and `.app`

The web build outputs to `dist-web/` and can be deployed to any static hosting.

### Running Tests

```bash
# Run Rust tests
cargo test --workspace

# Run benchmarks
cargo bench -p quantum-peer
```

## 🌐 Cross-Platform Support

The app supports three modes for maximum compatibility:

| Feature | Desktop (Tauri) | Web WASM | Web Fallback |
|---------|-----------------|----------|--------------|
| P2P Networking | Iroh/QUIC | WebRTC | Simulated |
| File Storage | Native FS | OPFS | In-memory |
| Performance | Native Rust | WASM Rust | JavaScript |
| Persistence | Full | Full | Session only |
| Mobile Support | No | Yes (Chrome) | Yes |

### Browser P2P with WASM

The `p2p-web` crate compiles to WebAssembly and provides real P2P functionality in browsers:

- **WebRTC Data Channels**: Direct peer-to-peer connections
- **OPFS Storage**: Persistent file storage without downloads
- **IndexedDB**: Metadata and peer information
- **BroadcastChannel**: Cross-tab communication

```bash
# Build WASM module
pnpm build:wasm

# Build full web version with WASM
pnpm build:web:full
```

### Mobile Browser Support

Works on Android Chrome and other modern mobile browsers:
- OPFS provides persistent storage
- WebRTC enables P2P connections
- No app installation required

## 📖 Usage

### Creating a Workspace

1. Launch the application
2. Enter a workspace name and your display name
3. Click "Create & Connect"

### Sharing Files

1. Go to the Files tab
2. Click "Share New"
3. Enter content and filename
4. Copy the generated ticket to share with peers

### Adding Peers

1. Go to the Peers tab
2. Click "Add Peer"
3. Paste the peer's Node ID
4. Optionally add a display name

### Monitoring Quantum Optimization

1. Go to the Quantum tab
2. View real-time optimization metrics
3. Click "Run Optimization" to manually trigger

## 🔧 Configuration

### Workspace Config

```rust
WorkspaceConfig {
    name: "My Workspace".to_string(),
    node: NodeConfig {
        name: "MyNode".to_string(),
        enable_relay: true,
        ..Default::default()
    },
    optimize_interval: 30, // seconds
    ..Default::default()
}
```

### Quantum Parameters

```rust
// In QuantumPeerManager
manager.grover_threshold = 0.6;  // Score threshold for "good" peers
manager.cooling_rate = 0.01;     // Annealing cooling rate
```

## 📊 Benchmarks

Run benchmarks to compare quantum vs random selection:

```bash
cargo bench -p quantum-peer
```

Expected results:
- Peer selection: ~1-5μs per selection
- Grover amplification: ~10-50μs per iteration
- Full optimization cycle: ~50-200μs

## 🤝 Contributing

Contributions are welcome! Please read our contributing guidelines before submitting PRs.

## 📄 License

MIT License - see LICENSE file for details.

## 🙏 Acknowledgments

- [Iroh](https://iroh.computer/) - P2P networking
- [Tauri](https://tauri.app/) - Desktop framework
- [Vue.js](https://vuejs.org/) - Frontend framework
- Quantum computing research papers on Grover's algorithm and QAOA
