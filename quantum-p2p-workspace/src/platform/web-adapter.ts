// Web platform adapter - browser-based P2P simulation
// In production, this would integrate with iroh-js or WebRTC
import type {
  PlatformAdapter,
  WorkspaceInfo,
  SharedFile,
  PeerInfo,
  QuantumStats,
  CreateWorkspaceRequest,
} from './types'

// Generate a random ID
function generateId(length = 32): string {
  const chars = 'abcdef0123456789'
  return Array.from({ length }, () => chars[Math.floor(Math.random() * chars.length)]).join('')
}

// Simple quantum-inspired peer scoring
function quantumScore(peer: WebPeer): number {
  const latencyFactor = Math.exp(-peer.latency_ms / 1000)
  const reliabilityFactor = peer.reliability
  const freshnessDecay = Math.exp(-(Date.now() - peer.lastSeen) / 60000)
  return latencyFactor * reliabilityFactor * freshnessDecay
}

interface WebPeer {
  id: string
  name: string | null
  latency_ms: number
  reliability: number
  lastSeen: number
  connected: boolean
}

interface WebFile {
  hash: string
  name: string
  size: number
  mime_type: string | null
  data: ArrayBuffer
  created_at: number
}

// In-memory state for web mode
class WebP2PState {
  nodeId: string = ''
  nodeName: string = ''
  workspaceId: string = ''
  workspaceName: string = ''
  peers: Map<string, WebPeer> = new Map()
  files: Map<string, WebFile> = new Map()
  iteration: number = 0
  temperature: number = 1.0
  isConnected: boolean = false
}

const state = new WebP2PState()

export class WebAdapter implements PlatformAdapter {
  readonly isWeb = true
  readonly isTauri = false

  async createWorkspace(request: CreateWorkspaceRequest): Promise<WorkspaceInfo> {
    state.nodeId = generateId(64)
    state.nodeName = request.node_name
    state.workspaceId = generateId(32)
    state.workspaceName = request.name
    state.isConnected = true
    state.temperature = 1.0
    state.iteration = 0

    // No mock peers - only real connections
    return this.getWorkspaceInfo()
  }

  async getWorkspaceInfo(): Promise<WorkspaceInfo> {
    if (!state.isConnected) {
      throw new Error('No workspace created')
    }

    return {
      id: state.workspaceId,
      name: state.workspaceName,
      node: {
        node_id: state.nodeId,
        name: state.nodeName,
        addresses: ['127.0.0.1:0'],
        relay_url: 'https://relay.iroh.network',
      },
      peer_count: state.peers.size,
      file_count: state.files.size,
    }
  }

  async shareFile(_path: string): Promise<SharedFile> {
    // In web mode, we can't access local files directly
    // This would need File API integration
    throw new Error('File sharing from path not supported in web mode. Use shareText or drag-and-drop.')
  }

  async shareText(content: string, name: string): Promise<SharedFile> {
    const encoder = new TextEncoder()
    const data = encoder.encode(content)
    const hash = await this.hashData(data)
    
    const file: WebFile = {
      hash,
      name,
      size: data.byteLength,
      mime_type: 'text/plain',
      data: data.buffer,
      created_at: Date.now(),
    }

    state.files.set(hash, file)

    return {
      hash,
      name,
      size: file.size,
      mime_type: file.mime_type,
      shared_by: state.nodeId,
      ticket: `web:${hash}`,
      created_at: file.created_at,
    }
  }

  private async hashData(data: Uint8Array): Promise<string> {
    const hashBuffer = await crypto.subtle.digest('SHA-256', data.buffer as ArrayBuffer)
    const hashArray = Array.from(new Uint8Array(hashBuffer))
    return hashArray.map(b => b.toString(16).padStart(2, '0')).join('')
  }

  async downloadFile(ticket: string, _outputPath: string): Promise<void> {
    const hash = ticket.replace('web:', '')
    const file = state.files.get(hash)
    
    if (!file) {
      throw new Error('File not found')
    }

    // In web mode, trigger browser download
    const blob = new Blob([file.data], { type: file.mime_type || 'application/octet-stream' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = file.name
    a.click()
    URL.revokeObjectURL(url)
  }

  async getSharedFiles(): Promise<SharedFile[]> {
    return Array.from(state.files.values()).map(f => ({
      hash: f.hash,
      name: f.name,
      size: f.size,
      mime_type: f.mime_type,
      shared_by: state.nodeId,
      ticket: `web:${f.hash}`,
      created_at: f.created_at,
    }))
  }

  async addPeer(peerId: string, name?: string): Promise<void> {
    state.peers.set(peerId, {
      id: peerId,
      name: name || null,
      latency_ms: Math.random() * 300 + 50,
      reliability: Math.random() * 0.3 + 0.7,
      lastSeen: Date.now(),
      connected: true,
    })
  }

  async getPeers(): Promise<PeerInfo[]> {
    return Array.from(state.peers.values()).map(p => ({
      id: p.id,
      name: p.name,
      score: quantumScore(p),
      latency_ms: p.latency_ms,
      reliability: p.reliability,
      connected: p.connected,
    }))
  }

  async getQuantumStats(): Promise<QuantumStats> {
    const peers = Array.from(state.peers.values())
    const scores = peers.map(p => quantumScore(p))
    const probabilities = this.softmax(scores, state.temperature)

    return {
      num_peers: peers.length,
      avg_probability: probabilities.length > 0 ? 1 / probabilities.length : 0,
      max_probability: Math.max(...probabilities, 0),
      avg_score: scores.length > 0 ? scores.reduce((a, b) => a + b, 0) / scores.length : 0,
      temperature: state.temperature,
      iteration: state.iteration,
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
    // Simulate quantum annealing - reduce temperature
    state.temperature = Math.max(0.01, state.temperature * 0.95)
    state.iteration++

    // Update peer scores based on simulated interactions
    for (const peer of state.peers.values()) {
      peer.lastSeen = Date.now()
      // Simulate some variance
      peer.latency_ms = Math.max(10, peer.latency_ms + (Math.random() - 0.5) * 20)
      peer.reliability = Math.min(1, Math.max(0.5, peer.reliability + (Math.random() - 0.5) * 0.05))
    }

    return this.getQuantumStats()
  }

  async getNodeId(): Promise<string> {
    return state.nodeId
  }

  async shutdownWorkspace(): Promise<void> {
    state.isConnected = false
    state.peers.clear()
    state.files.clear()
    state.nodeId = ''
    state.workspaceId = ''
  }
}
