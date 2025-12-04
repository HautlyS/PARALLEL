<script setup lang="ts">
import { ref, onMounted, computed } from 'vue'
import { useWorkspaceStore } from '../stores/workspace'
import { getConfiguredSignalingUrl } from '../platform'

const store = useWorkspaceStore()
const copied = ref(false)
const signalingUrl = ref('')

onMounted(() => {
  store.refreshAll()
  signalingUrl.value = getConfiguredSignalingUrl() || ''
})

const shortNodeId = computed(() => {
  const id = store.nodeId
  if (!id) return ''
  return `${id.slice(0, 8)}...${id.slice(-8)}`
})

const isCrossDeviceMode = computed(() => !!signalingUrl.value)

const connectionUrl = computed(() => {
  if (!signalingUrl.value) return ''
  const base = window.location.origin + window.location.pathname
  return `${base}?signaling=${encodeURIComponent(signalingUrl.value)}`
})

function copyNodeId() {
  navigator.clipboard.writeText(store.nodeId)
  copied.value = true
  setTimeout(() => copied.value = false, 2000)
}

function copyConnectionUrl() {
  navigator.clipboard.writeText(connectionUrl.value)
  copied.value = true
  setTimeout(() => copied.value = false, 2000)
}
</script>

<template>
  <div class="workspace">
    <header class="page-header">
      <h1>Workspace</h1>
      <span class="badge success" v-if="store.isConnected">Connected</span>
    </header>

    <!-- Cross-device connection info -->
    <div v-if="isCrossDeviceMode" class="card connection-card">
      <div class="card-header">
        <span class="card-title">📱 Connect from Mobile</span>
        <span class="badge success">Cross-Device</span>
      </div>
      <div class="connection-info">
        <p>Open this URL on your iOS/Android device to connect:</p>
        <div class="url-box" @click="copyConnectionUrl">
          <code>{{ connectionUrl }}</code>
          <span class="copy-hint">{{ copied ? '✓ Copied!' : 'Click to copy' }}</span>
        </div>
        <p class="help-text">Both devices must be on the same network</p>
      </div>
    </div>

    <div class="grid grid-2">
      <div class="card">
        <div class="card-header">
          <span class="card-title">Node Info</span>
        </div>
        <div class="info-grid">
          <div class="info-item">
            <span class="info-label">Name</span>
            <span class="info-value">{{ store.info?.node.name }}</span>
          </div>
          <div class="info-item">
            <span class="info-label">Node ID</span>
            <div class="info-value mono clickable" @click="copyNodeId">
              {{ shortNodeId }}
              <span class="copy-icon">{{ copied ? '✓' : '📋' }}</span>
            </div>
          </div>
          <div class="info-item">
            <span class="info-label">Mode</span>
            <span class="info-value">{{ isCrossDeviceMode ? 'Cross-Device P2P' : 'Local Simulation' }}</span>
          </div>
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <span class="card-title">Statistics</span>
        </div>
        <div class="stats-grid">
          <div class="stat">
            <span class="stat-value">{{ store.info?.peer_count ?? 0 }}</span>
            <span class="stat-label">Peers</span>
          </div>
          <div class="stat">
            <span class="stat-value">{{ store.info?.file_count ?? 0 }}</span>
            <span class="stat-label">Files</span>
          </div>
          <div class="stat">
            <span class="stat-value">{{ store.quantumStats?.iteration ?? 0 }}</span>
            <span class="stat-label">Optimizations</span>
          </div>
        </div>
      </div>
    </div>

    <div class="card" style="margin-top: 1rem;">
      <div class="card-header">
        <span class="card-title">Quantum Optimization Status</span>
        <span class="badge quantum">Active</span>
      </div>
      <div class="quantum-info">
        <div class="quantum-stat">
          <span class="quantum-label">Temperature</span>
          <div class="progress-bar">
            <div 
              class="progress-bar-fill" 
              :style="{ width: `${(store.quantumStats?.temperature ?? 0) * 100}%` }"
            ></div>
          </div>
          <span class="quantum-value">{{ (store.quantumStats?.temperature ?? 0).toFixed(3) }}</span>
        </div>
        <div class="quantum-stat">
          <span class="quantum-label">Avg Score</span>
          <div class="progress-bar">
            <div 
              class="progress-bar-fill" 
              :style="{ width: `${(store.quantumStats?.avg_score ?? 0) * 100}%` }"
            ></div>
          </div>
          <span class="quantum-value">{{ (store.quantumStats?.avg_score ?? 0).toFixed(3) }}</span>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.page-header {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 1.5rem;
}

.page-header h1 {
  font-size: 1.75rem;
  font-weight: 600;
}

.info-grid {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.info-item {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.info-label {
  font-size: 0.8rem;
  color: var(--text-muted);
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.info-value {
  color: var(--text-primary);
}

.clickable {
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.clickable:hover {
  color: var(--accent-color);
}

.copy-icon {
  font-size: 0.9rem;
  opacity: 0.5;
}

.connection-card {
  margin-bottom: 1rem;
  background: linear-gradient(135deg, rgba(34, 197, 94, 0.1), rgba(59, 130, 246, 0.1));
  border: 1px solid rgba(34, 197, 94, 0.3);
}

.connection-info {
  text-align: center;
}

.connection-info p {
  margin-bottom: 0.75rem;
  color: var(--text-secondary);
}

.url-box {
  background: var(--bg-tertiary);
  border-radius: 8px;
  padding: 1rem;
  cursor: pointer;
  transition: all 0.2s;
  margin-bottom: 0.5rem;
}

.url-box:hover {
  background: var(--bg-secondary);
}

.url-box code {
  display: block;
  word-break: break-all;
  font-size: 0.85rem;
  color: var(--accent-color);
  margin-bottom: 0.5rem;
}

.copy-hint {
  font-size: 0.75rem;
  color: var(--text-muted);
}

.help-text {
  font-size: 0.8rem;
  color: var(--text-muted);
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
  text-align: center;
}

.stat-value {
  font-size: 2rem;
  font-weight: 700;
  color: var(--accent-color);
  display: block;
}

.stat-label {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.quantum-info {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.quantum-stat {
  display: grid;
  grid-template-columns: 120px 1fr 60px;
  align-items: center;
  gap: 1rem;
}

.quantum-label {
  font-size: 0.9rem;
  color: var(--text-secondary);
}

.quantum-value {
  font-family: monospace;
  font-size: 0.9rem;
  text-align: right;
}

/* Mobile Responsiveness */
@media (max-width: 768px) {
  .page-header {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.5rem;
  }

  .page-header h1 {
    font-size: 1.5rem;
  }

  .info-grid {
    gap: 0.85rem;
  }

  .info-label {
    font-size: 0.75rem;
  }

  .info-value {
    font-size: 0.95rem;
  }

  .stats-grid {
    grid-template-columns: repeat(3, 1fr);
    gap: 0.75rem;
  }

  .stat-value {
    font-size: 1.5rem;
  }

  .stat-label {
    font-size: 0.8rem;
  }

  .quantum-stat {
    grid-template-columns: 100px 1fr 50px;
    gap: 0.75rem;
  }

  .quantum-label {
    font-size: 0.85rem;
  }

  .quantum-value {
    font-size: 0.85rem;
  }
}

@media (max-width: 480px) {
  .page-header h1 {
    font-size: 1.35rem;
  }

  .stats-grid {
    grid-template-columns: 1fr;
    gap: 0.5rem;
  }

  .stat-value {
    font-size: 1.75rem;
  }

  .quantum-stat {
    grid-template-columns: 1fr;
    gap: 0.5rem;
    text-align: center;
  }

  .quantum-value {
    text-align: center;
  }

  .copy-icon {
    font-size: 0.85rem;
  }
}
</style>
