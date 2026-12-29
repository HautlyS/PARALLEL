# PARALLEL

Experimentos de workspace P2P descentralizado com algoritmos
quantum-inspired (Grover, annealing, interferência, QAOA) sobre
Rust + Iroh/QUIC, Tauri e Vue 3.

## Estrutura

- `quantum-p2p-workspace/` — a aplicação (crates Rust `quantum-peer`,
  `p2p-core`, `p2p-web`/WASM, frontend Vue, app Tauri e o
  `signaling-server/` WebRTC). Comece pelo README de lá.
- `plan.md` — fundamentos e arquitetura proposta.
- `quantum_enhanced_iroh.md` — notas de desenho quantum + Iroh.

## Rodar (resumo)

```bash
git clone https://github.com/HautlyS/PARALLEL.git
cd PARALLEL/quantum-p2p-workspace
pnpm install
pnpm tauri dev   # desktop
pnpm dev:p2p     # web + signaling server (ws://localhost:8080)
```

Pré-requisitos: Rust 1.75+, Node.js 18+ com pnpm e as dependências
do Tauri (https://tauri.app/start/prerequisites/).
