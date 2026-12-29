/**
 * WebRTC Signaling Server for Quantum P2P
 * 
 * This server facilitates WebRTC connection establishment between peers
 * by relaying SDP offers/answers and ICE candidates.
 * 
 * Run: node server.js
 * Default port: 8080 (or set PORT env variable)
 */

import { WebSocketServer } from 'ws';
import { createServer } from 'http';
import { networkInterfaces } from 'os';

const PORT = process.env.PORT || 8080;

// Store connected peers: Map<peerId, WebSocket>
const peers = new Map();
// Store rooms: Map<roomId, Set<peerId>>
const rooms = new Map();
// Store peer info: Map<peerId, { name, room, files }>
const peerInfo = new Map();

// Get local IP addresses for display
function getLocalIPs() {
  const nets = networkInterfaces();
  const results = [];
  for (const name of Object.keys(nets)) {
    for (const net of nets[name]) {
      if (net.family === 'IPv4' && !net.internal) {
        results.push(net.address);
      }
    }
  }
  return results;
}

const server = createServer((req, res) => {
  // Simple HTTP endpoint for health check and peer list
  if (req.url === '/health') {
    res.writeHead(200, { 'Content-Type': 'application/json' });
    res.end(JSON.stringify({ status: 'ok', peers: peers.size }));
    return;
  }
  
  if (req.url === '/peers') {
    res.writeHead(200, { 
      'Content-Type': 'application/json',
      'Access-Control-Allow-Origin': '*'
    });
    const peerList = Array.from(peerInfo.entries()).map(([id, info]) => ({
      id,
      name: info.name,
      room: info.room,
      fileCount: info.files?.length || 0
    }));
    res.end(JSON.stringify(peerList));
    return;
  }

  if (req.url === '/rooms') {
    res.writeHead(200, { 
      'Content-Type': 'application/json',
      'Access-Control-Allow-Origin': '*'
    });
    const roomList = Array.from(rooms.entries()).map(([id, members]) => ({
      id,
      memberCount: members.size,
      members: Array.from(members)
    }));
    res.end(JSON.stringify(roomList));
    return;
  }

  res.writeHead(200, { 'Content-Type': 'text/html' });
  res.end(`
    <!DOCTYPE html>
    <html>
    <head><title>Quantum P2P Signaling Server</title></head>
    <body style="font-family: system-ui; padding: 2rem; background: #1a1a2e; color: #eee;">
      <h1>⚛️ Quantum P2P Signaling Server</h1>
      <p>WebSocket endpoint: <code>ws://YOUR_IP:${PORT}</code></p>
      <p>Connected peers: <strong>${peers.size}</strong></p>
      <p>Active rooms: <strong>${rooms.size}</strong></p>
      <h3>Endpoints:</h3>
      <ul>
        <li><a href="/health">/health</a> - Server health check</li>
        <li><a href="/peers">/peers</a> - List connected peers</li>
        <li><a href="/rooms">/rooms</a> - List active rooms</li>
      </ul>
    </body>
    </html>
  `);
});

const wss = new WebSocketServer({ server, maxPayload: 1024 * 1024 });

wss.on('connection', (ws) => {
  let peerId = null;
  let currentRoom = null;

  console.log('[WS] New connection');

  ws.on('message', (data) => {
    try {
      const message = JSON.parse(data.toString());
      handleMessage(ws, message);
    } catch (e) {
      console.error('[WS] Invalid message:', e.message);
    }
  });

  ws.on('close', () => {
    if (peerId && peers.get(peerId) === ws) {
      console.log(`[WS] Peer disconnected: ${peerId.slice(0, 8)}...`);
      
      // Remove from room
      if (currentRoom && rooms.has(currentRoom)) {
        rooms.get(currentRoom).delete(peerId);
        // Notify others in room
        broadcastToRoom(currentRoom, {
          type: 'peer_left',
          peer_id: peerId
        }, peerId);
        
        // Clean up empty rooms
        if (rooms.get(currentRoom).size === 0) {
          rooms.delete(currentRoom);
        }
      }
      
      peers.delete(peerId);
      peerInfo.delete(peerId);
    }
  });

  function handleMessage(ws, msg) {
    switch (msg.type) {
      case 'join':
        handleJoin(ws, msg);
        break;
      case 'offer':
        handleOffer(msg);
        break;
      case 'answer':
        handleAnswer(msg);
        break;
      case 'ice_candidate':
        handleIceCandidate(msg);
        break;
      case 'share_file':
        handleShareFile(msg);
        break;
      case 'request_file':
        handleRequestFile(msg);
        break;
      case 'file_data':
        handleFileData(msg);
        break;
      case 'ping':
        ws.send(JSON.stringify({ type: 'pong', timestamp: Date.now() }));
        break;
      default:
        console.log('[WS] Unknown message type:', msg.type);
    }
  }

  function handleJoin(ws, msg) {
    if (typeof msg.peer_id !== 'string' || !msg.peer_id) {
      ws.send(JSON.stringify({ type: 'error', message: 'peer_id (string) is required' }));
      return;
    }
    // Re-join on the same socket: leave the previous room first.
    if (peerId && currentRoom && rooms.has(currentRoom)) {
      rooms.get(currentRoom).delete(peerId);
      if (rooms.get(currentRoom).size === 0) rooms.delete(currentRoom);
    }
    // A reconnect with the same peer_id replaces the stale socket;
    // its close handler must not delete this registration (guarded above).
    const stale = peers.get(msg.peer_id);
    if (stale && stale !== ws) stale.close();
    peerId = msg.peer_id;
    currentRoom = typeof msg.room === 'string' && msg.room ? msg.room : 'default';
    
    console.log(`[WS] Peer joined: ${peerId.slice(0, 8)}... in room: ${currentRoom}`);
    
    // Store peer
    peers.set(peerId, ws);
    peerInfo.set(peerId, {
      name: msg.name || 'Anonymous',
      room: currentRoom,
      files: []
    });
    
    // Add to room
    if (!rooms.has(currentRoom)) {
      rooms.set(currentRoom, new Set());
    }
    rooms.get(currentRoom).add(peerId);
    
    // Send current peers in room
    const roomPeers = Array.from(rooms.get(currentRoom))
      .filter(id => id !== peerId)
      .map(id => ({
        id,
        name: peerInfo.get(id)?.name,
        files: peerInfo.get(id)?.files || []
      }));
    
    ws.send(JSON.stringify({
      type: 'joined',
      peer_id: peerId,
      room: currentRoom,
      peers: roomPeers
    }));
    
    // Notify others in room
    broadcastToRoom(currentRoom, {
      type: 'peer_joined',
      peer_id: peerId,
      name: msg.name || 'Anonymous'
    }, peerId);
  }

  function handleOffer(msg) {
    const targetWs = typeof msg.to === 'string' ? peers.get(msg.to) : undefined;
    if (targetWs && targetWs.readyState === 1) {
      targetWs.send(JSON.stringify({
        type: 'offer',
        sdp: msg.sdp,
        from: peerId
      }));
      console.log(`[WS] Offer relayed: ${peerId?.slice(0, 8)} -> ${String(msg.to).slice(0, 8)}`);
    }
  }

  function handleAnswer(msg) {
    const targetWs = typeof msg.to === 'string' ? peers.get(msg.to) : undefined;
    if (targetWs && targetWs.readyState === 1) {
      targetWs.send(JSON.stringify({
        type: 'answer',
        sdp: msg.sdp,
        from: peerId
      }));
      console.log(`[WS] Answer relayed: ${peerId?.slice(0, 8)} -> ${String(msg.to).slice(0, 8)}`);
    }
  }

  function handleIceCandidate(msg) {
    const targetWs = typeof msg.to === 'string' ? peers.get(msg.to) : undefined;
    if (targetWs && targetWs.readyState === 1) {
      targetWs.send(JSON.stringify({
        type: 'ice_candidate',
        candidate: msg.candidate,
        sdp_mid: msg.sdp_mid,
        sdp_m_line_index: msg.sdp_m_line_index,
        from: peerId
      }));
    }
  }

  function handleShareFile(msg) {
    if (!peerId || !currentRoom) return;
    // Update peer's file list
    const info = peerInfo.get(peerId);
    if (info) {
      if (!info.files) info.files = [];
      info.files.push({
        hash: msg.hash,
        name: msg.name,
        size: msg.size,
        mime_type: msg.mime_type
      });
    }
    
    // Broadcast to room
    broadcastToRoom(currentRoom, {
      type: 'file_shared',
      peer_id: peerId,
      hash: msg.hash,
      name: msg.name,
      size: msg.size,
      mime_type: msg.mime_type
    }, peerId);
    
    console.log(`[WS] File shared: ${msg.name} by ${peerId?.slice(0, 8)}`);
  }

  function handleRequestFile(msg) {
    const targetWs = typeof msg.from_peer === 'string' ? peers.get(msg.from_peer) : undefined;
    if (targetWs && targetWs.readyState === 1) {
      targetWs.send(JSON.stringify({
        type: 'file_request',
        hash: msg.hash,
        from: peerId
      }));
    }
  }

  function handleFileData(msg) {
    const targetWs = typeof msg.to === 'string' ? peers.get(msg.to) : undefined;
    if (targetWs && targetWs.readyState === 1) {
      targetWs.send(JSON.stringify({
        type: 'file_data',
        hash: msg.hash,
        data: msg.data,
        chunk_index: msg.chunk_index,
        total_chunks: msg.total_chunks,
        from: peerId
      }));
    }
  }
});

function broadcastToRoom(room, message, excludePeerId = null) {
  if (!rooms.has(room)) return;
  
  for (const memberId of rooms.get(room)) {
    if (memberId !== excludePeerId) {
      const ws = peers.get(memberId);
      if (ws && ws.readyState === 1) {
        ws.send(JSON.stringify(message));
      }
    }
  }
}

server.listen(PORT, '0.0.0.0', () => {
  const ips = getLocalIPs();
  console.log('\n⚛️  Quantum P2P Signaling Server');
  console.log('================================');
  console.log(`Local:    http://localhost:${PORT}`);
  ips.forEach(ip => {
    console.log(`Network:  http://${ip}:${PORT}`);
    console.log(`          ws://${ip}:${PORT}`);
  });
  console.log('\nWaiting for peer connections...\n');
});
