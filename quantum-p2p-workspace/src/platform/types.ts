// Platform-agnostic types for P2P operations

export interface WorkspaceInfo {
  id: string
  name: string
  node: {
    node_id: string
    name: string
    addresses: string[]
    relay_url: string | null
  }
  peer_count: number
  file_count: number
}

export interface SharedFile {
  hash: string
  name: string
  size: number
  mime_type: string | null
  shared_by: string
  ticket: string
  created_at: number
}

export interface PeerInfo {
  id: string
  name: string | null
  score: number
  latency_ms: number
  reliability: number
  connected: boolean
}

export interface QuantumStats {
  num_peers: number
  avg_probability: number
  max_probability: number
  avg_score: number
  temperature: number
  iteration: number
}

export interface CreateWorkspaceRequest {
  name: string
  node_name: string
  enable_relay?: boolean
}

export interface PlatformAdapter {
  readonly isWeb: boolean
  readonly isTauri: boolean
  
  createWorkspace(request: CreateWorkspaceRequest): Promise<WorkspaceInfo>
  getWorkspaceInfo(): Promise<WorkspaceInfo>
  shareFile(path: string): Promise<SharedFile>
  shareText(content: string, name: string): Promise<SharedFile>
  downloadFile(ticket: string, outputPath: string): Promise<void>
  getSharedFiles(): Promise<SharedFile[]>
  addPeer(peerId: string, name?: string): Promise<void>
  getPeers(): Promise<PeerInfo[]>
  getQuantumStats(): Promise<QuantumStats>
  optimizePeers(): Promise<QuantumStats>
  getNodeId(): Promise<string>
  shutdownWorkspace(): Promise<void>
}
