// Tauri platform adapter - uses native Rust backend
import { invoke } from '@tauri-apps/api/core'
import type {
  PlatformAdapter,
  WorkspaceInfo,
  SharedFile,
  PeerInfo,
  QuantumStats,
  CreateWorkspaceRequest,
} from './types'

export class TauriAdapter implements PlatformAdapter {
  readonly isWeb = false
  readonly isTauri = true

  async createWorkspace(request: CreateWorkspaceRequest): Promise<WorkspaceInfo> {
    return invoke<WorkspaceInfo>('create_workspace', { request })
  }

  async getWorkspaceInfo(): Promise<WorkspaceInfo> {
    return invoke<WorkspaceInfo>('get_workspace_info')
  }

  async shareFile(path: string): Promise<SharedFile> {
    return invoke<SharedFile>('share_file', { path })
  }

  async shareText(content: string, name: string): Promise<SharedFile> {
    return invoke<SharedFile>('share_text', { content, name })
  }

  async downloadFile(ticket: string, outputPath: string): Promise<void> {
    return invoke('download_file', { ticket, outputPath })
  }

  async getSharedFiles(): Promise<SharedFile[]> {
    return invoke<SharedFile[]>('get_shared_files')
  }

  async addPeer(peerId: string, name?: string): Promise<void> {
    return invoke('add_peer', { peerId, name })
  }

  async getPeers(): Promise<PeerInfo[]> {
    return invoke<PeerInfo[]>('get_peers')
  }

  async getQuantumStats(): Promise<QuantumStats> {
    return invoke<QuantumStats>('get_quantum_stats')
  }

  async optimizePeers(): Promise<QuantumStats> {
    return invoke<QuantumStats>('optimize_peers')
  }

  async getNodeId(): Promise<string> {
    return invoke<string>('get_node_id')
  }

  async shutdownWorkspace(): Promise<void> {
    return invoke('shutdown_workspace')
  }
}
