<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useWorkspaceStore } from '../stores/workspace'

const store = useWorkspaceStore()

const showShareModal = ref(false)
const showDownloadModal = ref(false)
const shareContent = ref('')
const shareName = ref('')
const downloadTicket = ref('')
const downloadPath = ref('')

onMounted(() => {
  store.refreshFiles()
})

async function shareText() {
  if (!shareContent.value || !shareName.value) return
  try {
    await store.shareText(shareContent.value, shareName.value)
    showShareModal.value = false
    shareContent.value = ''
    shareName.value = ''
  } catch (e) {
    console.error('Failed to share:', e)
  }
}

async function downloadFile() {
  if (!downloadTicket.value) return
  // In web mode, downloadPath is optional (browser handles download)
  const path = store.isWebMode ? 'download' : downloadPath.value
  if (!store.isWebMode && !downloadPath.value) return
  
  try {
    await store.downloadFile(downloadTicket.value, path)
    showDownloadModal.value = false
    downloadTicket.value = ''
    downloadPath.value = ''
  } catch (e) {
    console.error('Failed to download:', e)
  }
}

function copyTicket(ticket: string) {
  navigator.clipboard.writeText(ticket)
}

function formatSize(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`
}

function formatDate(timestamp: number): string {
  return new Date(timestamp).toLocaleString()
}
</script>

<template>
  <div class="files">
    <header class="page-header">
      <h1>Files</h1>
      <div class="actions">
        <button class="secondary" @click="showDownloadModal = true">
          Download
        </button>
        <button @click="showShareModal = true">
          Share New
        </button>
      </div>
    </header>

    <div class="file-list" v-if="store.files.length > 0">
      <div class="file-item card" v-for="file in store.files" :key="file.hash">
        <div class="file-icon">📄</div>
        <div class="file-info">
          <div class="file-name">{{ file.name }}</div>
          <div class="file-meta">
            <span>{{ formatSize(file.size) }}</span>
            <span>•</span>
            <span>{{ formatDate(file.created_at) }}</span>
          </div>
        </div>
        <div class="file-actions">
          <button class="secondary small" @click="copyTicket(file.ticket)">
            Copy Ticket
          </button>
        </div>
      </div>
    </div>

    <div class="empty-state" v-else>
      <span class="empty-icon">📁</span>
      <p>No files shared yet</p>
      <button @click="showShareModal = true">Share your first file</button>
    </div>

    <!-- Share Modal -->
    <div class="modal-overlay" v-if="showShareModal" @click.self="showShareModal = false">
      <div class="modal card">
        <h2>Share Content</h2>
        <div class="form-group">
          <label>File Name</label>
          <input v-model="shareName" placeholder="e.g., notes.txt" />
        </div>
        <div class="form-group">
          <label>Content</label>
          <textarea v-model="shareContent" rows="6" placeholder="Enter text content..."></textarea>
        </div>
        <div class="modal-actions">
          <button class="secondary" @click="showShareModal = false">Cancel</button>
          <button @click="shareText" :disabled="!shareContent || !shareName">Share</button>
        </div>
      </div>
    </div>

    <!-- Download Modal -->
    <div class="modal-overlay" v-if="showDownloadModal" @click.self="showDownloadModal = false">
      <div class="modal card">
        <h2>Download File</h2>
        <div class="form-group">
          <label>Ticket</label>
          <textarea v-model="downloadTicket" rows="3" placeholder="Paste blob ticket..."></textarea>
        </div>
        <div class="form-group" v-if="!store.isWebMode">
          <label>Save Path</label>
          <input v-model="downloadPath" placeholder="e.g., C:\Downloads\file.txt" />
        </div>
        <div v-else class="web-notice">
          In web mode, files will be downloaded through your browser.
        </div>
        <div class="modal-actions">
          <button class="secondary" @click="showDownloadModal = false">Cancel</button>
          <button @click="downloadFile" :disabled="!downloadTicket || (!store.isWebMode && !downloadPath)">Download</button>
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

.actions {
  display: flex;
  gap: 0.5rem;
}

.file-list {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.file-item {
  display: flex;
  align-items: center;
  gap: 1rem;
  padding: 1rem 1.25rem;
}

.file-icon {
  font-size: 1.5rem;
}

.file-info {
  flex: 1;
}

.file-name {
  font-weight: 500;
  margin-bottom: 0.25rem;
}

.file-meta {
  font-size: 0.85rem;
  color: var(--text-secondary);
  display: flex;
  gap: 0.5rem;
}

.file-actions {
  display: flex;
  gap: 0.5rem;
}

button.small {
  padding: 0.5rem 1rem;
  font-size: 0.85rem;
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
  max-width: 500px;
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

.web-notice {
  background: rgba(59, 130, 246, 0.1);
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 8px;
  padding: 0.75rem 1rem;
  font-size: 0.85rem;
  color: var(--text-secondary);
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

  .actions {
    width: 100%;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 0.5rem;
  }

  .actions button {
    width: 100%;
  }

  .file-item {
    flex-direction: column;
    align-items: flex-start;
    gap: 0.75rem;
    padding: 1rem;
  }

  .file-icon {
    font-size: 1.75rem;
  }

  .file-info {
    width: 100%;
  }

  .file-meta {
    flex-wrap: wrap;
  }

  .file-actions {
    width: 100%;
  }

  .file-actions button {
    width: 100%;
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

  .file-name {
    font-size: 0.95rem;
  }

  .file-meta {
    font-size: 0.8rem;
  }

  button.small {
    padding: 0.5rem 0.85rem;
    font-size: 0.8rem;
  }
}
</style>
