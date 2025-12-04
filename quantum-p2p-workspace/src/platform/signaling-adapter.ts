/**
 * Cross-Device P2P Adapter using WebSocket Signaling + WebRTC
 * 
 * This adapter enables real P2P file sharing between:
 * - iOS Safari → Windows Chrome/Edge
 * - Android Chrome → Windows
 * - Any browser → Any browser (cross-device)
 */

import type {
  PlatformAdapter,
  WorkspaceInfo,
  SharedFile,
  PeerInfo,
  QuantumStats,
  CreateWorkspaceRequest,
} from './types'

// Configuration
const DEFAULT_SIGNALING_URL = 'ws://localhost:8080'
const ICE_SERVERS = [
  { urls: 'stun:stun.l.google.com:19302' },
  { urls: 'stun:stun1.l.google.com:19302' },
  { urls: 'stun:stun2.l.google.com:19302' },
  { urls: 'stun:stun3.l.google.com:19302' },
  { urls: 'stun:stun4.l.google.com:19302' },
]

// Generate random ID
function generateId(length = 32): string {
  const chars = 'abcdef0123456789'
  return Array.from({ length }, () => chars[Math.floor(Math.random() * chars.length)]).join('')
}

// Hash data using Web Crypto API
async function hashData(data: Uint8Array): Promise<string> {
  const hashBuffer = await crypto.subtle.digest('SHA-256', data.buffer as ArrayBuffer)
  return Array.from(new Uint8Array(hashBuffer)).map(b => b.toString(16).padStart(2, '0')).join('')
}

interface PeerConnection {
  id: string
  name: string | null
  pc: RTCPeerConnection
  dc: RTCDataChannel | null
  connected: boolean
  latency_ms: number
  reliability: number
  lastSeen: number
}

interface StoredFile {
  hash: string
  name: string
  size: number
  mime_type: string | null
  data: ArrayBuffer
  created_at: number
}


export class SignalingAdapter implements PlatformAdapter {
  readonly isWeb = true
  readonly isTauri = false

  private nodeId: string = ''
  private nodeName: string = ''
  private workspaceId: string = ''
  private workspaceName: string = ''
  private room: string = ''
  private ws: WebSocket | null = null
  private peers: Map<string, PeerConnection> = new Map()
  private files: Map<string, StoredFile> = new Map()
  private pendingDownloads: Map<string, { chunks: ArrayBuffer[], totalChunks: number, resolve: (data: ArrayBuffer) => void }> = new Map()
  private iteration: number = 0
  private temperature: number = 1.0
  private isConnected: boolean = false
  private signalingUrl: string = DEFAULT_SIGNALING_URL
  private onPeerConnected?: (peerId: string, name: string | null) => void
  private onFileReceived?: (file: SharedFile) => void

  setSignalingUrl(url: string) {
    this.signalingUrl = url
  }

  setCallbacks(callbacks: {
    onPeerConnected?: (peerId: string, name: string | null) => void
    onFileReceived?: (file: SharedFile) => void
  }) {
    this.onPeerConnected = callbacks.onPeerConnected
    this.onFileReceived = callbacks.onFileReceived
  }

  async createWorkspace(request: CreateWorkspaceRequest): Promise<WorkspaceInfo> {
    this.nodeId = generateId(64)
    this.nodeName = request.node_name
    this.workspaceId = generateId(32)
    this.workspaceName = request.name
    this.room = request.name.toLowerCase().replace(/\s+/g, '-')
    this.temperature = 1.0
    this.iteration = 0

    // Connect to signaling server
    await this.connectSignaling()

    return this.getWorkspaceInfo()
  }

  private async connectSignaling(): Promise<void> {
    return new Promise((resolve, reject) => {
      console.log(`[Signaling] Connecting to ${this.signalingUrl}...`)
      
      this.ws = new WebSocket(this.signalingUrl)
      
      this.ws.onopen = () => {
        console.log('[Signaling] Connected!')
        this.isConnected = true
        
        // Join room
        this.ws?.send(JSON.stringify({
          type: 'join',
          peer_id: this.nodeId,
          name: this.nodeName,
          room: this.room
        }))
      }

      this.ws.onmessage = async (event) => {
        try {
          const msg = JSON.parse(event.data)
          await this.handleSignalingMessage(msg)
          
          if (msg.type === 'joined') {
            resolve()
          }
        } catch (e) {
          console.error('[Signaling] Message error:', e)
        }
      }

      this.ws.onerror = (e) => {
        console.error('[Signaling] WebSocket error:', e)
        reject(new Error('Failed to connect to signaling server'))
      }

      this.ws.onclose = () => {
        console.log('[Signaling] Disconnected')
        this.isConnected = false
      }

      // Timeout after 10 seconds
      setTimeout(() => {
        if (!this.isConnected) {
          reject(new Error('Connection timeout'))
        }
      }, 10000)
    })
  }

  private async handleSignalingMessage(msg: any) {
    switch (msg.type) {
      case 'joined':
        console.log(`[Signaling] Joined room: ${msg.room}, peers:`, msg.peers?.length || 0)
        // Connect to existing peers
        for (const peer of msg.peers || []) {
          await this.initiateConnection(peer.id, peer.name)
        }
        break

      case 'peer_joined':
        console.log(`[Signaling] Peer joined: ${msg.peer_id.slice(0, 8)}...`)
        // New peer joined, they will initiate connection to us
        break

      case 'peer_left':
        console.log(`[Signaling] Peer left: ${msg.peer_id.slice(0, 8)}...`)
        this.cleanupPeer(msg.peer_id)
        break

      case 'offer':
        await this.handleOffer(msg.from, msg.sdp)
        break

      case 'answer':
        await this.handleAnswer(msg.from, msg.sdp)
        break

      case 'ice_candidate':
        await this.handleIceCandidate(msg.from, msg.candidate, msg.sdp_mid, msg.sdp_m_line_index)
        break

      case 'file_shared':
        console.log(`[Signaling] File shared by ${msg.peer_id.slice(0, 8)}: ${msg.name}`)
        // Notify callback if set
        if (this.onFileReceived) {
          this.onFileReceived({
            hash: msg.hash,
            name: msg.name,
            size: msg.size,
            mime_type: msg.mime_type,
            shared_by: msg.peer_id,
            ticket: `p2p:${this.room}:${msg.hash}`,
            created_at: Date.now(),
          })
        }
        break

      case 'file_request':
        await this.handleFileRequest(msg.from, msg.hash)
        break

      case 'file_data':
        this.handleFileData(msg.from, msg.hash, msg.data, msg.chunk_index, msg.total_chunks)
        break
    }
  }


  private async initiateConnection(peerId: string, peerName: string | null) {
    console.log(`[WebRTC] Initiating connection to ${peerId.slice(0, 8)}...`)
    
    const pc = new RTCPeerConnection({ iceServers: ICE_SERVERS })
    const peerConn: PeerConnection = {
      id: peerId,
      name: peerName,
      pc,
      dc: null,
      connected: false,
      latency_ms: 0,
      reliability: 1.0,
      lastSeen: Date.now()
    }
    this.peers.set(peerId, peerConn)

    // Create data channel
    const dc = pc.createDataChannel('p2p-data', { ordered: true })
    this.setupDataChannel(dc, peerConn)
    peerConn.dc = dc

    // ICE candidate handling
    pc.onicecandidate = (event) => {
      if (event.candidate) {
        this.ws?.send(JSON.stringify({
          type: 'ice_candidate',
          to: peerId,
          candidate: event.candidate.candidate,
          sdp_mid: event.candidate.sdpMid,
          sdp_m_line_index: event.candidate.sdpMLineIndex
        }))
      }
    }

    pc.onconnectionstatechange = () => {
      console.log(`[WebRTC] Connection state (${peerId.slice(0, 8)}): ${pc.connectionState}`)
      if (pc.connectionState === 'connected') {
        peerConn.connected = true
        this.onPeerConnected?.(peerId, peerName)
      } else if (pc.connectionState === 'failed' || pc.connectionState === 'disconnected') {
        peerConn.connected = false
      }
    }

    // Create and send offer
    const offer = await pc.createOffer()
    await pc.setLocalDescription(offer)
    
    this.ws?.send(JSON.stringify({
      type: 'offer',
      to: peerId,
      sdp: offer.sdp
    }))
  }

  private async handleOffer(fromPeerId: string, sdp: string) {
    console.log(`[WebRTC] Received offer from ${fromPeerId.slice(0, 8)}...`)
    
    const pc = new RTCPeerConnection({ iceServers: ICE_SERVERS })
    const peerConn: PeerConnection = {
      id: fromPeerId,
      name: null,
      pc,
      dc: null,
      connected: false,
      latency_ms: 0,
      reliability: 1.0,
      lastSeen: Date.now()
    }
    this.peers.set(fromPeerId, peerConn)


    // Handle incoming data channel
    pc.ondatachannel = (event) => {
      console.log(`[WebRTC] Data channel received from ${fromPeerId.slice(0, 8)}`)
      this.setupDataChannel(event.channel, peerConn)
      peerConn.dc = event.channel
    }

    // ICE candidate handling
    pc.onicecandidate = (event) => {
      if (event.candidate) {
        this.ws?.send(JSON.stringify({
          type: 'ice_candidate',
          to: fromPeerId,
          candidate: event.candidate.candidate,
          sdp_mid: event.candidate.sdpMid,
          sdp_m_line_index: event.candidate.sdpMLineIndex
        }))
      }
    }

    pc.onconnectionstatechange = () => {
      console.log(`[WebRTC] Connection state (${fromPeerId.slice(0, 8)}): ${pc.connectionState}`)
      if (pc.connectionState === 'connected') {
        peerConn.connected = true
        this.onPeerConnected?.(fromPeerId, peerConn.name)
      }
    }

    // Set remote description and create answer
    await pc.setRemoteDescription(new RTCSessionDescription({ type: 'offer', sdp }))
    const answer = await pc.createAnswer()
    await pc.setLocalDescription(answer)

    this.ws?.send(JSON.stringify({
      type: 'answer',
      to: fromPeerId,
      sdp: answer.sdp
    }))
  }

  private async handleAnswer(fromPeerId: string, sdp: string) {
    const peer = this.peers.get(fromPeerId)
    if (peer) {
      await peer.pc.setRemoteDescription(new RTCSessionDescription({ type: 'answer', sdp }))
      console.log(`[WebRTC] Answer processed from ${fromPeerId.slice(0, 8)}`)
    }
  }

  private async handleIceCandidate(fromPeerId: string, candidate: string, sdpMid: string | null, sdpMLineIndex: number | null) {
    const peer = this.peers.get(fromPeerId)
    if (peer) {
      try {
        await peer.pc.addIceCandidate(new RTCIceCandidate({
          candidate,
          sdpMid: sdpMid || undefined,
          sdpMLineIndex: sdpMLineIndex || undefined
        }))
      } catch (e) {
        console.warn('[WebRTC] Failed to add ICE candidate:', e)
      }
    }
  }


  private setupDataChannel(dc: RTCDataChannel, peer: PeerConnection) {
    dc.binaryType = 'arraybuffer'

    dc.onopen = () => {
      console.log(`[WebRTC] Data channel open with ${peer.id.slice(0, 8)}`)
      peer.connected = true
      peer.lastSeen = Date.now()
      
      // Send our file list
      this.sendFileList(peer)
    }

    dc.onclose = () => {
      console.log(`[WebRTC] Data channel closed with ${peer.id.slice(0, 8)}`)
      peer.connected = false
    }

    dc.onmessage = (event) => {
      this.handleDataChannelMessage(peer, event.data)
    }

    dc.onerror = (e) => {
      console.error(`[WebRTC] Data channel error with ${peer.id.slice(0, 8)}:`, e)
    }
  }

  private handleDataChannelMessage(peer: PeerConnection, data: string | ArrayBuffer) {
    peer.lastSeen = Date.now()

    if (typeof data === 'string') {
      try {
        const msg = JSON.parse(data)
        this.handleP2PMessage(peer, msg)
      } catch (e) {
        console.error('[P2P] Invalid message:', e)
      }
    } else {
      // Binary data - file chunk
      this.handleBinaryData(peer, data as ArrayBuffer)
    }
  }

  private handleP2PMessage(peer: PeerConnection, msg: any) {
    switch (msg.type) {
      case 'file_list':
        console.log(`[P2P] Received file list from ${peer.id.slice(0, 8)}:`, msg.files?.length || 0)
        break

      case 'file_request':
        this.sendFile(peer, msg.hash)
        break

      case 'file_meta':
        this.prepareFileDownload(peer, msg)
        break

      case 'ping':
        peer.dc?.send(JSON.stringify({ type: 'pong', timestamp: msg.timestamp }))
        break

      case 'pong':
        peer.latency_ms = Date.now() - msg.timestamp
        break
    }
  }

  private handleBinaryData(_peer: PeerConnection, data: ArrayBuffer) {
    // First 32 bytes are the hash, rest is chunk data
    const hashBytes = new Uint8Array(data, 0, 32)
    const hash = Array.from(hashBytes).map(b => b.toString(16).padStart(2, '0')).join('')
    const chunkData = data.slice(32)

    const download = this.pendingDownloads.get(hash)
    if (download) {
      download.chunks.push(chunkData)
      if (download.chunks.length === download.totalChunks) {
        // Combine chunks
        const totalSize = download.chunks.reduce((sum, c) => sum + c.byteLength, 0)
        const combined = new Uint8Array(totalSize)
        let offset = 0
        for (const chunk of download.chunks) {
          combined.set(new Uint8Array(chunk), offset)
          offset += chunk.byteLength
        }
        download.resolve(combined.buffer)
        this.pendingDownloads.delete(hash)
      }
    }
  }


  private sendFileList(peer: PeerConnection) {
    const fileList = Array.from(this.files.values()).map(f => ({
      hash: f.hash,
      name: f.name,
      size: f.size,
      mime_type: f.mime_type
    }))

    peer.dc?.send(JSON.stringify({
      type: 'file_list',
      files: fileList
    }))
  }

  private async sendFile(peer: PeerConnection, hash: string) {
    const file = this.files.get(hash)
    if (!file || !peer.dc) return

    const CHUNK_SIZE = 16384 // 16KB chunks for WebRTC
    const data = new Uint8Array(file.data)
    const totalChunks = Math.ceil(data.length / CHUNK_SIZE)

    // Send metadata first
    peer.dc.send(JSON.stringify({
      type: 'file_meta',
      hash: file.hash,
      name: file.name,
      size: file.size,
      mime_type: file.mime_type,
      total_chunks: totalChunks
    }))

    // Send chunks with hash prefix
    const hashBytes = new Uint8Array(32)
    for (let i = 0; i < 32 && i < hash.length / 2; i++) {
      hashBytes[i] = parseInt(hash.substr(i * 2, 2), 16)
    }

    for (let i = 0; i < totalChunks; i++) {
      const start = i * CHUNK_SIZE
      const end = Math.min(start + CHUNK_SIZE, data.length)
      const chunk = data.slice(start, end)

      // Combine hash + chunk
      const combined = new Uint8Array(32 + chunk.length)
      combined.set(hashBytes, 0)
      combined.set(chunk, 32)

      // Wait for buffer to clear if needed
      while (peer.dc.bufferedAmount > 1024 * 1024) {
        await new Promise(r => setTimeout(r, 10))
      }

      peer.dc.send(combined.buffer)
    }

    console.log(`[P2P] Sent file ${file.name} to ${peer.id.slice(0, 8)} (${totalChunks} chunks)`)
  }

  private prepareFileDownload(_peer: PeerConnection, meta: any) {
    this.pendingDownloads.set(meta.hash, {
      chunks: [],
      totalChunks: meta.total_chunks,
      resolve: () => {}
    })
  }

  private async handleFileRequest(fromPeerId: string, hash: string) {
    const file = this.files.get(hash)
    if (!file) return

    // Send via signaling server as fallback
    const CHUNK_SIZE = 32768
    const data = new Uint8Array(file.data)
    const totalChunks = Math.ceil(data.length / CHUNK_SIZE)

    for (let i = 0; i < totalChunks; i++) {
      const start = i * CHUNK_SIZE
      const end = Math.min(start + CHUNK_SIZE, data.length)
      const chunk = data.slice(start, end)
      const base64 = btoa(String.fromCharCode(...chunk))

      this.ws?.send(JSON.stringify({
        type: 'file_data',
        to: fromPeerId,
        hash,
        data: base64,
        chunk_index: i,
        total_chunks: totalChunks
      }))

      await new Promise(r => setTimeout(r, 10))
    }
  }

  private handleFileData(_fromPeerId: string, hash: string, base64Data: string, chunkIndex: number, totalChunks: number) {
    let download = this.pendingDownloads.get(hash)
    if (!download) {
      download = {
        chunks: new Array(totalChunks),
        totalChunks,
        resolve: () => {}
      }
      this.pendingDownloads.set(hash, download)
    }

    const binary = atob(base64Data)
    const bytes = new Uint8Array(binary.length)
    for (let i = 0; i < binary.length; i++) {
      bytes[i] = binary.charCodeAt(i)
    }
    download.chunks[chunkIndex] = bytes.buffer

    const receivedCount = download.chunks.filter(c => c).length
    if (receivedCount === totalChunks) {
      const totalSize = download.chunks.reduce((sum, c) => sum + c.byteLength, 0)
      const combined = new Uint8Array(totalSize)
      let offset = 0
      for (const chunk of download.chunks) {
        combined.set(new Uint8Array(chunk), offset)
        offset += chunk.byteLength
      }
      download.resolve(combined.buffer)
    }
  }

  private cleanupPeer(peerId: string) {
    const peer = this.peers.get(peerId)
    if (peer) {
      peer.dc?.close()
      peer.pc.close()
      this.peers.delete(peerId)
    }
  }


  // PlatformAdapter interface implementation

  async getWorkspaceInfo(): Promise<WorkspaceInfo> {
    return {
      id: this.workspaceId,
      name: this.workspaceName,
      node: {
        node_id: this.nodeId,
        name: this.nodeName,
        addresses: [this.signalingUrl],
        relay_url: this.signalingUrl,
      },
      peer_count: this.peers.size,
      file_count: this.files.size,
    }
  }

  async shareFile(_path: string): Promise<SharedFile> {
    throw new Error('Use shareText or drag-and-drop in web mode')
  }

  async shareText(content: string, name: string): Promise<SharedFile> {
    const encoder = new TextEncoder()
    const data = encoder.encode(content)
    const hash = await hashData(data)

    const file: StoredFile = {
      hash,
      name,
      size: data.byteLength,
      mime_type: 'text/plain',
      data: data.buffer as ArrayBuffer,
      created_at: Date.now(),
    }

    this.files.set(hash, file)

    // Notify signaling server
    this.ws?.send(JSON.stringify({
      type: 'share_file',
      hash,
      name,
      size: file.size,
      mime_type: file.mime_type
    }))

    // Notify connected peers via data channel
    for (const peer of this.peers.values()) {
      if (peer.connected && peer.dc?.readyState === 'open') {
        this.sendFileList(peer)
      }
    }

    const sharedFile: SharedFile = {
      hash,
      name,
      size: file.size,
      mime_type: file.mime_type,
      shared_by: this.nodeId,
      ticket: `p2p:${this.room}:${hash}`,
      created_at: file.created_at,
    }

    return sharedFile
  }

  async downloadFile(ticket: string, _outputPath: string): Promise<void> {
    // Parse ticket: p2p:room:hash or just hash
    const parts = ticket.split(':')
    const hash = parts[parts.length - 1]

    // Check if we have it locally
    const localFile = this.files.get(hash)
    if (localFile) {
      this.triggerDownload(localFile)
      return
    }

    // Request from peers
    return new Promise((resolve, reject) => {
      const timeout = setTimeout(() => {
        reject(new Error('Download timeout'))
      }, 30000)

      this.pendingDownloads.set(hash, {
        chunks: [],
        totalChunks: 0,
        resolve: (data) => {
          clearTimeout(timeout)
          // Trigger browser download
          const blob = new Blob([data])
          const url = URL.createObjectURL(blob)
          const a = document.createElement('a')
          a.href = url
          a.download = hash
          a.click()
          URL.revokeObjectURL(url)
          resolve()
        }
      })

      // Request from connected peers
      for (const peer of this.peers.values()) {
        if (peer.connected && peer.dc?.readyState === 'open') {
          peer.dc.send(JSON.stringify({ type: 'file_request', hash }))
        }
      }

      // Also request via signaling server
      for (const peer of this.peers.values()) {
        this.ws?.send(JSON.stringify({
          type: 'request_file',
          from_peer: peer.id,
          hash
        }))
      }
    })
  }

  private triggerDownload(file: StoredFile) {
    const blob = new Blob([file.data], { type: file.mime_type || 'application/octet-stream' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = file.name
    a.click()
    URL.revokeObjectURL(url)
  }

  async getSharedFiles(): Promise<SharedFile[]> {
    return Array.from(this.files.values()).map(f => ({
      hash: f.hash,
      name: f.name,
      size: f.size,
      mime_type: f.mime_type,
      shared_by: this.nodeId,
      ticket: `p2p:${this.room}:${f.hash}`,
      created_at: f.created_at,
    }))
  }

  async addPeer(peerId: string, name?: string): Promise<void> {
    if (!this.peers.has(peerId)) {
      await this.initiateConnection(peerId, name || null)
    }
  }

  async getPeers(): Promise<PeerInfo[]> {
    return Array.from(this.peers.values()).map(p => ({
      id: p.id,
      name: p.name,
      score: this.calculateScore(p),
      latency_ms: p.latency_ms,
      reliability: p.reliability,
      connected: p.connected,
    }))
  }

  private calculateScore(peer: PeerConnection): number {
    const latencyFactor = Math.exp(-peer.latency_ms / 1000)
    const reliabilityFactor = peer.reliability
    const freshnessDecay = Math.exp(-(Date.now() - peer.lastSeen) / 60000)
    return latencyFactor * reliabilityFactor * freshnessDecay
  }

  async getQuantumStats(): Promise<QuantumStats> {
    const peers = Array.from(this.peers.values())
    const scores = peers.map(p => this.calculateScore(p))
    const probabilities = this.softmax(scores, this.temperature)

    return {
      num_peers: peers.length,
      avg_probability: probabilities.length > 0 ? 1 / probabilities.length : 0,
      max_probability: Math.max(...probabilities, 0),
      avg_score: scores.length > 0 ? scores.reduce((a, b) => a + b, 0) / scores.length : 0,
      temperature: this.temperature,
      iteration: this.iteration,
    }
  }

  private softmax(scores: number[], temperature: number): number[] {
    if (scores.length === 0) return []
    const maxScore = Math.max(...scores)
    const expScores = scores.map(s => Math.exp((s - maxScore) / temperature))
    const sumExp = expScores.reduce((a, b) => a + b, 0)
    return expScores.map(e => e / sumExp)
  }

  async optimizePeers(): Promise<QuantumStats> {
    this.temperature = Math.max(0.01, this.temperature * 0.95)
    this.iteration++

    // Ping all peers to update latency
    for (const peer of this.peers.values()) {
      if (peer.connected && peer.dc?.readyState === 'open') {
        peer.dc.send(JSON.stringify({ type: 'ping', timestamp: Date.now() }))
      }
    }

    return this.getQuantumStats()
  }

  async getNodeId(): Promise<string> {
    return this.nodeId
  }

  async shutdownWorkspace(): Promise<void> {
    for (const peer of this.peers.values()) {
      peer.dc?.close()
      peer.pc.close()
    }
    this.peers.clear()
    this.files.clear()
    this.ws?.close()
    this.ws = null
    this.isConnected = false
  }
}
