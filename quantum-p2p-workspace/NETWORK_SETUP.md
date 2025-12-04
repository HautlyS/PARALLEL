# Cross-Device P2P File Sharing Setup

This guide explains how to share files between your Windows PC and iOS/Android devices using the Quantum P2P app.

## Quick Start (5 minutes)

### Step 1: Start the Signaling Server on Windows

```bash
cd quantum-p2p-workspace

# Install dependencies (first time only)
cd signaling-server && npm install && cd ..

# Start the signaling server
npm run signaling
```

You'll see output like:
```
⚛️  Quantum P2P Signaling Server
================================
Local:    http://localhost:8080
Network:  http://192.168.1.100:8080
          ws://192.168.1.100:8080
```

**Note your Network IP address** (e.g., `192.168.1.100`)

### Step 2: Start the Web App

In a new terminal:
```bash
cd quantum-p2p-workspace
npm run dev:web
```

### Step 3: Open the App on Windows

1. Open Chrome/Edge: `http://localhost:5174`
2. Click "Advanced Settings"
3. Enable "Cross-Device P2P"
4. Enter signaling URL: `ws://192.168.1.100:8080` (use YOUR IP)
5. Click "Create & Connect"

### Step 4: Connect from iOS/Android

1. Make sure your phone is on the **same WiFi network**
2. On the Windows app, copy the "Connect from Mobile" URL
3. Open Safari (iOS) or Chrome (Android)
4. Paste the URL and open it
5. Enter your name and create workspace

### Step 5: Share Files!

1. Go to "Files" tab
2. Click "Share New"
3. Enter content and name
4. The file appears on both devices!

---

## Troubleshooting

### "Failed to connect to signaling server"

1. **Check firewall**: Windows Firewall may block port 8080
   - Open Windows Defender Firewall
   - Click "Allow an app through firewall"
   - Add Node.js or allow port 8080

2. **Check IP address**: Make sure you're using the correct IP
   - Run `ipconfig` in Command Prompt
   - Look for "IPv4 Address" under your WiFi adapter

3. **Same network**: Both devices must be on the same WiFi

### "Peers not connecting"

WebRTC may fail if:
- Devices are on different subnets
- Corporate network blocks WebRTC
- Router has strict NAT

**Solution**: Try using your phone as a mobile hotspot and connect your PC to it.

### iOS Safari Issues

- Make sure you're using HTTPS or localhost
- Safari may block WebRTC on HTTP (except localhost)
- Try Chrome on iOS as an alternative

---

## Architecture

```
┌─────────────────┐         ┌─────────────────┐
│   Windows PC    │         │   iOS/Android   │
│                 │         │                 │
│  ┌───────────┐  │         │  ┌───────────┐  │
│  │  Browser  │  │◄───────►│  │  Browser  │  │
│  │  (Vue)    │  │ WebRTC  │  │  (Vue)    │  │
│  └───────────┘  │         │  └───────────┘  │
│        │        │         │        │        │
│        ▼        │         │        ▼        │
│  ┌───────────┐  │         │  ┌───────────┐  │
│  │ Signaling │◄─┼─────────┼─►│ Signaling │  │
│  │  Client   │  │   WS    │  │  Client   │  │
│  └───────────┘  │         │  └───────────┘  │
└────────┬────────┘         └─────────────────┘
         │
         ▼
┌─────────────────┐
│ Signaling Server│
│   (Node.js)     │
│   Port 8080     │
└─────────────────┘
```

1. **Signaling Server**: Helps peers discover each other and exchange WebRTC connection info
2. **WebRTC**: Direct peer-to-peer connection for file transfer (no server in the middle)
3. **STUN Servers**: Help with NAT traversal (using Google's public STUN servers)

---

## Advanced Configuration

### Custom Port

```bash
PORT=9000 npm run signaling
```

### Run Everything Together

```bash
npm run dev:p2p
```

This starts both the signaling server and web app concurrently.

### Production Deployment

For production, you'd want:
1. HTTPS for the web app
2. WSS (WebSocket Secure) for signaling
3. TURN servers for reliable NAT traversal

Example with nginx reverse proxy:
```nginx
server {
    listen 443 ssl;
    server_name p2p.example.com;
    
    location / {
        proxy_pass http://localhost:5174;
    }
    
    location /ws {
        proxy_pass http://localhost:8080;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection "upgrade";
    }
}
```
