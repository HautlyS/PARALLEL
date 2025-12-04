<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useWorkspaceStore } from '../stores/workspace'

const store = useWorkspaceStore()

const showAddModal = ref(false)
const newPeerId = ref('')
const newPeerName = ref('')

onMounted(() => {
  store.refreshPeers()
})

async function addPeer() {
  if (!newPeerId.value) return
  try {
    await store.addPeer(newPeerId.value, newPeerName.value || undefined)
    showAddModal.value = false
    newPeerId.value = ''
    newPeerName.value = ''
  } catch (e) {
    console.error('Failed to add peer:', e)
  }
}

function getScoreColor(score: number): string {
  if (score >= 0.7) return 'var(--success-color)'
  if (score >= 0.4) return 'var(--warning-color)'
  return 'var(--error-color)'
}

function shortId(id: string): string {
  return `${id.slice(0, 8)}...${id.slice(-8)}`
}
</script>

<template>
  <div class="peers">
    <header class="page-header">
      <h1>Peers</h1>
      <button @click="showAddModal = true">Add Peer</button>
    </header>

    <div class="peer-list" v-if="store.peers.length > 0">
      <div class="peer-item card" v-for="peer in store.peers" :key="peer.id">
        <div class="peer-avatar">
          <span class="avatar-icon">👤</span>
          <span 
            class="status-indicator" 
            :class="{ connected: peer.connected }"
          ></span>
        </div>
        
        <div class="peer-info">
          <div class="peer-name">{{ peer.name || 'Anonymous' }}</div>
          <div class="peer-id mono">{{ shortId(peer.id) }}</div>
        </div>

        <div class="peer-stats">
          <div class="stat-item">
            <span class="stat-label">Score</span>
            <span class="stat-value" :style="{ color: getScoreColor(peer.score) }">
              {{ (peer.score * 100).toFixed(0) }}%
            </span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Latency</span>
            <span class="stat-value">{{ peer.latency_ms.toFixed(0) }}ms</span>
          </div>
          <div class="stat-item">
            <span class="stat-label">Reliability</span>
            <span class="stat-value">{{ (peer.reliability * 100).toFixed(0) }}%</span>
          </div>
        </div>

        <div class="peer-score-bar">
          <div 
            class="score-fill" 
            :style="{ 
              width: `${peer.score * 100}%`,
              background: getScoreColor(peer.score)
            }"
          ></div>
        </div>
      </div>
    </div>

    <div class="empty-state" v-else>
      <span class="empty-icon">👥</span>
      <p>No peers connected</p>
      <button @click="showAddModal = true">Add your first peer</button>
    </div>

    <!-- Add Peer Modal -->
    <div class="modal-overlay" v-if="showAddModal" @click.self="showAddModal = false">
      <div class="modal card">
        <h2>Add Peer</h2>
        <div class="form-group">
          <label>Peer ID (Node ID)</label>
          <input v-model="newPeerId" placeholder="Enter peer's node ID" />
        </div>
        <div class="form-group">
          <label>Name (optional)</label>
          <input v-model="newPeerName" placeholder="Give this peer a name" />
        </div>
        <div class="modal-actions">
          <button class="secondary" @click="showAddModal = false">Cancel</button>
          <button @click="addPeer" :disabled="!newPeerId">Add Peer</button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 1.5rem;
}

.page-header h1 {
  font-size: 1.75rem;
  font-weight: 600;
}

.peer-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.peer-item {
  display: grid;
  grid-template-columns: auto 1fr auto;
  grid-template-rows: auto auto;
  gap: 1rem;
  padding: 1.25rem;
}

.peer-avatar {
  position: relative;
  grid-row: span 2;
}

.avatar-icon {
  font-size: 2rem;
  display: block;
  width: 48px;
  height: 48px;
  background: var(--bg-tertiary);
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.status-indicator {
  position: absolute;
  bottom: 2px;
  right: 2px;
  width: 12px;
  height: 12px;
  border-radius: 50%;
  background: var(--text-muted);
  border: 2px solid var(--bg-secondary);
}

.status-indicator.connected {
  background: var(--success-color);
}

.peer-info {
  align-self: center;
}

.peer-name {
  font-weight: 500;
  margin-bottom: 0.25rem;
}

.peer-id {
  font-size: 0.8rem;
  color: var(--text-secondary);
}

.peer-stats {
  display: flex;
  gap: 1.5rem;
  align-self: center;
}

.stat-item {
  text-align: center;
}

.stat-label {
  display: block;
  font-size: 0.75rem;
  color: var(--text-muted);
  margin-bottom: 0.25rem;
}

.stat-value {
  font-weight: 600;
  font-size: 0.9rem;
}

.peer-score-bar {
  grid-column: 2 / -1;
  height: 4px;
  background: var(--bg-tertiary);
  border-radius: 2px;
  overflow: hidden;
}

.score-fill {
  height: 100%;
  transition: width 0.3s;
}

.empty-state {
  text-align: center;
  padding: 4rem 2rem;
  color: var(--text-secondary);
}

.empty-icon {
  font-size: 3rem;
  display: block;
  margin-bottom: 1rem;
  opacity: 0.5;
}

.empty-state p {
  margin-bottom: 1.5rem;
}

.modal-overlay {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.7);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
}

.modal {
  width: 100%;
  max-width: 450px;
  margin: 1rem;
}

.modal h2 {
  margin-bottom: 1.5rem;
}

.form-group {
  margin-bottom: 1rem;
}

.form-group label {
  display: block;
  margin-bottom: 0.5rem;
  font-size: 0.9rem;
  color: var(--text-secondary);
}

.modal-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
  margin-top: 1.5rem;
}

/* Mobile Responsiveness */
@media (max-width: 768px) {
  .page-header {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.75rem;
  }

  .page-header h1 {
    font-size: 1.5rem;
  }

  .peer-item {
    grid-template-columns: auto 1fr;
    grid-template-rows: auto auto auto;
    gap: 0.75rem;
    padding: 1rem;
  }

  .peer-avatar {
    grid-row: 1;
  }

  .avatar-icon {
    width: 40px;
    height: 40px;
    font-size: 1.75rem;
  }

  .peer-info {
    grid-column: 2;
    grid-row: 1;
  }

  .peer-stats {
    grid-column: 1 / -1;
    grid-row: 2;
    justify-content: space-around;
    gap: 1rem;
  }

  .stat-item {
    flex: 1;
  }

  .peer-score-bar {
    grid-column: 1 / -1;
    grid-row: 3;
  }

  .empty-state {
    padding: 3rem 1.5rem;
  }

  .empty-icon {
    font-size: 2.5rem;
  }

  .modal {
    max-width: 90%;
  }

  .modal-actions {
    flex-direction: column-reverse;
  }

  .modal-actions button {
    width: 100%;
  }
}

@media (max-width: 480px) {
  .page-header h1 {
    font-size: 1.35rem;
  }

  .peer-name {
    font-size: 0.95rem;
  }

  .peer-id {
    font-size: 0.75rem;
  }

  .stat-label {
    font-size: 0.7rem;
  }

  .stat-value {
    font-size: 0.85rem;
  }

  .avatar-icon {
    width: 36px;
    height: 36px;
    font-size: 1.5rem;
  }
}
</style>
