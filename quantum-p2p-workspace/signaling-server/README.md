# Quantum P2P Signaling Server

This is a WebSocket signaling server that enables cross-device P2P file sharing between browsers.

## Quick Start

1. **Install dependencies:**
   ```bash
   cd signaling-server
   npm install
   ```

2. **Start the server:**
   ```bash
   npm start
   ```

3. **Note your IP address** - The server will display your local network IP:
   ```
   ⚛️  Quantum P2P Signaling Server
   ================================
   Local:    http://localhost:8080
   Network:  http://192.168.1.100:8080
             ws://192.168.1.100:8080
   ```

## Connecting from Mobile

1. On your PC, start the signaling server
2. Open the Quantum P2P app in your browser
3. Enable "Cross-Device P2P" in Advanced Settings
4. Enter the signaling server URL: `ws://YOUR_PC_IP:8080`
5. Create a workspace
6. Copy the connection URL shown on the workspace page
7. Open that URL on your iOS/Android device

## How It Works

The signaling server facilitates WebRTC connection establishment:

1. **Peer Discovery**: When a peer joins, the server notifies other peers in the same room
2. **SDP Exchange**: The server relays WebRTC offers and answers between peers
3. **ICE Candidates**: The server relays ICE candidates for NAT traversal
4. **File Sharing**: Once WebRTC is established, files transfer directly peer-to-peer

## API Endpoints

- `GET /` - Server status page
- `GET /health` - Health check (JSON)
- `GET /peers` - List connected peers (JSON)
- `GET /rooms` - List active rooms (JSON)

## WebSocket Messages

### Client → Server

```json
{ "type": "join", "peer_id": "...", "name": "...", "room": "..." }
{ "type": "offer", "to": "peer_id", "sdp": "..." }
{ "type": "answer", "to": "peer_id", "sdp": "..." }
{ "type": "ice_candidate", "to": "peer_id", "candidate": "...", "sdp_mid": "...", "sdp_m_line_index": 0 }
{ "type": "share_file", "hash": "...", "name": "...", "size": 1234 }
```

### Server → Client

```json
{ "type": "joined", "peer_id": "...", "room": "...", "peers": [...] }
{ "type": "peer_joined", "peer_id": "...", "name": "..." }
{ "type": "peer_left", "peer_id": "..." }
{ "type": "offer", "from": "peer_id", "sdp": "..." }
{ "type": "answer", "from": "peer_id", "sdp": "..." }
{ "type": "ice_candidate", "from": "peer_id", "candidate": "...", ... }
```

## Troubleshooting

### Can't connect from mobile?

1. Make sure both devices are on the same WiFi network
2. Check your PC's firewall allows port 8080
3. Try using your PC's actual IP, not `localhost`
4. On Windows, you may need to allow Node.js through the firewall

### Connection drops?

- WebRTC connections may fail if devices are on different subnets
- Some corporate networks block WebRTC
- Try using a mobile hotspot as a workaround
