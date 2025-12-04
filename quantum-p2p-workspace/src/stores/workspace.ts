import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import { getPlatformAdapter } from '../platform'
import type { WorkspaceInfo, SharedFile, PeerInfo, QuantumStats } from '../platform'

// Re-export types for convenience
export type { WorkspaceInfo, SharedFile, PeerInfo, QuantumStats }

export const useWorkspaceStore = defineStore('workspace', () => {
  const platform = getPlatformAdapter()
  
  const info = ref<WorkspaceInfo | null>(null)
  const files = ref<SharedFile[]>([])
  const peers = ref<PeerInfo[]>([])
  const quantumStats = ref<QuantumStats | null>(null)
  const isConnected = ref(false)
  const error = ref<string | null>(null)
  const loading = ref(false)
  const isWebMode = ref(platform.isWeb)

  const nodeId = computed(() => info.value?.node.node_id ?? '')

  async function createWorkspace(name: string, nodeName: string) {
    loading.value = true
    error.value = null
    try {
      const result = await platform.createWorkspace({
        name,
        node_name: nodeName,
        enable_relay: true,
      })
      info.value = result
      isConnected.value = true
      await refreshAll()
    } catch (e) {
      error.value = String(e)
      throw e
    } finally {
      loading.value = false
    }
  }

  async function refreshInfo() {
    try {
      info.value = await platform.getWorkspaceInfo()
    } catch (e) {
      console.error('Failed to refresh info:', e)
    }
  }

  async function refreshFiles() {
    try {
      files.value = await platform.getSharedFiles()
    } catch (e) {
      console.error('Failed to refresh files:', e)
    }
  }

  async function refreshPeers() {
    try {
      peers.value = await platform.getPeers()
    } catch (e) {
      console.error('Failed to refresh peers:', e)
    }
  }

  async function refreshQuantumStats() {
    try {
      quantumStats.value = await platform.getQuantumStats()
    } catch (e) {
      console.error('Failed to refresh quantum stats:', e)
    }
  }

  async function refreshAll() {
    await Promise.all([
      refreshInfo(),
      refreshFiles(),
      refreshPeers(),
      refreshQuantumStats(),
    ])
  }

  async function shareFile(path: string) {
    loading.value = true
    try {
      const file = await platform.shareFile(path)
      files.value.push(file)
      return file
    } finally {
      loading.value = false
    }
  }

  async function shareText(content: string, name: string) {
    loading.value = true
    try {
      const file = await platform.shareText(content, name)
      files.value.push(file)
      return file
    } finally {
      loading.value = false
    }
  }

  async function downloadFile(ticket: string, outputPath: string) {
    loading.value = true
    try {
      await platform.downloadFile(ticket, outputPath)
    } finally {
      loading.value = false
    }
  }

  async function addPeer(peerId: string, name?: string) {
    try {
      await platform.addPeer(peerId, name)
      await refreshPeers()
    } catch (e) {
      error.value = String(e)
      throw e
    }
  }

  async function optimizePeers() {
    try {
      quantumStats.value = await platform.optimizePeers()
      await refreshPeers()
    } catch (e) {
      console.error('Failed to optimize peers:', e)
    }
  }

  async function shutdown() {
    try {
      await platform.shutdownWorkspace()
      info.value = null
      isConnected.value = false
      files.value = []
      peers.value = []
      quantumStats.value = null
    } catch (e) {
      console.error('Failed to shutdown:', e)
    }
  }

  return {
    info,
    files,
    peers,
    quantumStats,
    isConnected,
    error,
    loading,
    nodeId,
    isWebMode,
    createWorkspace,
    refreshInfo,
    refreshFiles,
    refreshPeers,
    refreshQuantumStats,
    refreshAll,
    shareFile,
    shareText,
    downloadFile,
    addPeer,
    optimizePeers,
    shutdown,
  }
})
