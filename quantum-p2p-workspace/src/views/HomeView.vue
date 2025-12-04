<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useWorkspaceStore } from '../stores/workspace'
import { enableCrossDeviceMode, getConfiguredSignalingUrl } from '../platform'

const router = useRouter()
const store = useWorkspaceStore()

const workspaceName = ref('My Workspace')
const nodeName = ref('Anonymous')
const isCreating = ref(false)
const showAdvanced = ref(false)
const signalingUrl = ref('')
const crossDeviceEnabled = ref(false)

onMounted(() => {
  // Check if cross-device mode is already configured
  const savedUrl = getConfiguredSignalingUrl()
  if (savedUrl) {
    signalingUrl.value = savedUrl
    crossDeviceEnabled.value = true
  }
  
  // Check URL params
  const params = new URLSearchParams(window.location.search)
  if (params.has('signaling')) {
    signalingUrl.value = params.get('signaling') || ''
    crossDeviceEnabled.value = true
  }
})

function toggleCrossDevice() {
  crossDeviceEnabled.value = !crossDeviceEnabled.value
  if (crossDeviceEnabled.value && !signalingUrl.value) {
    // Default to current host
    const host = window.location.hostname
    signalingUrl.value = `ws://${host}:8080`
  }
}

async function createWorkspace() {
  isCreating.value = true
  try {
    // Enable cross-device mode if configured
    if (crossDeviceEnabled.value && signalingUrl.value) {
      enableCrossDeviceMode(signalingUrl.value)
      // Reload to apply new adapter
      window.location.href = `${window.location.pathname}?signaling=${encodeURIComponent(signalingUrl.value)}`
      return
    }
    
    await store.createWorkspace(workspaceName.value, nodeName.value)
    router.push('/workspace')
  } catch (e) {
    console.error('Failed to create workspace:', e)
    store.error = String(e)
  } finally {
    isCreating.value = false
  }
}
</script>

<template>
  <div class="home">
    <div class="hero">
      <div class="hero-icon">⚛</div>
      <h1>Quantum P2P Workspace</h1>
      <p class="subtitle">
        Decentralized collaboration powered by quantum-inspired algorithms
      </p>
      <span v-if="store.isWebMode" class="mode-badge web">🌐 Web Mode</span>
      <span v-else class="mode-badge native">🖥️ Native Mode</span>
    </div>

    <div class="create-form card">
      <h2>Create Workspace</h2>
      
      <div v-if="store.isWebMode && !crossDeviceEnabled" class="web-notice">
        Running in browser mode with simulated P2P. Enable cross-device mode below to connect to other devices.
      </div>

      <div v-if="crossDeviceEnabled" class="cross-device-notice">
        🌐 Cross-device mode enabled! You can connect from iOS/Android browsers.
      </div>
      
      <div class="form-group">
        <label>Workspace Name</label>
        <input 
          v-model="workspaceName" 
          placeholder="Enter workspace name"
          :disabled="isCreating"
        />
      </div>

      <div class="form-group">
        <label>Your Name</label>
        <input 
          v-model="nodeName" 
          placeholder="Enter your display name"
          :disabled="isCreating"
        />
      </div>

      <div class="advanced-toggle" @click="showAdvanced = !showAdvanced">
        <span>{{ showAdvanced ? '▼' : '▶' }} Advanced Settings</span>
      </div>

      <div v-if="showAdvanced" class="advanced-settings">
        <div class="form-group">
          <label class="checkbox-label">
            <input type="checkbox" v-model="crossDeviceEnabled" @change="toggleCrossDevice" />
            Enable Cross-Device P2P
          </label>
          <p class="help-text">Connect from iOS Safari, Android Chrome, or other browsers</p>
        </div>

        <div v-if="crossDeviceEnabled" class="form-group">
          <label>Signaling Server URL</label>
          <input 
            v-model="signalingUrl" 
            placeholder="ws://192.168.1.100:8080"
            :disabled="isCreating"
          />
          <p class="help-text">Run the signaling server on your PC and enter its address</p>
        </div>
      </div>

      <button 
        @click="createWorkspace" 
        :disabled="isCreating || !workspaceName || !nodeName"
        class="create-btn"
      >
        <span v-if="isCreating">Creating...</span>
        <span v-else>Create & Connect</span>
      </button>

      <p v-if="store.error" class="error">{{ store.error }}</p>
    </div>

    <div class="features">
      <div class="feature">
        <span class="feature-icon">🔗</span>
        <h3>P2P Networking</h3>
        <p>Direct peer-to-peer connections using Iroh and QUIC</p>
      </div>
      <div class="feature">
        <span class="feature-icon">🧬</span>
        <h3>Quantum Optimization</h3>
        <p>Intelligent peer selection using quantum-inspired algorithms</p>
      </div>
      <div class="feature">
        <span class="feature-icon">📦</span>
        <h3>Content Addressing</h3>
        <p>Secure file sharing with BLAKE3 content-addressed storage</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.home {
  max-width: 800px;
  margin: 0 auto;
  padding: 2rem;
}

.hero {
  text-align: center;
  margin-bottom: 3rem;
}

.hero-icon {
  font-size: 4rem;
  margin-bottom: 1rem;
}

h1 {
  font-size: 2.5rem;
  font-weight: 700;
  margin-bottom: 0.5rem;
  background: var(--quantum-gradient);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.subtitle {
  color: var(--text-secondary);
  font-size: 1.1rem;
}

.create-form {
  max-width: 400px;
  margin: 0 auto 3rem;
}

.create-form h2 {
  margin-bottom: 1.5rem;
  font-size: 1.25rem;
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

.create-btn {
  width: 100%;
  margin-top: 1rem;
  padding: 1rem;
  font-size: 1rem;
  background: var(--quantum-gradient);
}

.error {
  color: var(--error-color);
  margin-top: 1rem;
  font-size: 0.9rem;
}

.features {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1.5rem;
}

.feature {
  text-align: center;
  padding: 1.5rem;
}

.feature-icon {
  font-size: 2rem;
  margin-bottom: 0.75rem;
  display: block;
}

.feature h3 {
  font-size: 1rem;
  margin-bottom: 0.5rem;
}

.feature p {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.mode-badge {
  display: inline-block;
  padding: 0.5rem 1rem;
  border-radius: 20px;
  font-size: 0.85rem;
  margin-top: 1rem;
}

.mode-badge.web {
  background: rgba(59, 130, 246, 0.2);
  color: #60a5fa;
  border: 1px solid rgba(59, 130, 246, 0.3);
}

.mode-badge.native {
  background: rgba(34, 197, 94, 0.2);
  color: #4ade80;
  border: 1px solid rgba(34, 197, 94, 0.3);
}

.web-notice {
  background: rgba(59, 130, 246, 0.1);
  border: 1px solid rgba(59, 130, 246, 0.2);
  border-radius: 8px;
  padding: 0.75rem 1rem;
  margin-bottom: 1rem;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.cross-device-notice {
  background: rgba(34, 197, 94, 0.1);
  border: 1px solid rgba(34, 197, 94, 0.3);
  border-radius: 8px;
  padding: 0.75rem 1rem;
  margin-bottom: 1rem;
  font-size: 0.85rem;
  color: #4ade80;
}

.advanced-toggle {
  cursor: pointer;
  padding: 0.5rem 0;
  color: var(--text-secondary);
  font-size: 0.9rem;
  user-select: none;
}

.advanced-toggle:hover {
  color: var(--text-primary);
}

.advanced-settings {
  background: var(--bg-tertiary);
  border-radius: 8px;
  padding: 1rem;
  margin-bottom: 1rem;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  cursor: pointer;
}

.checkbox-label input[type="checkbox"] {
  width: 18px;
  height: 18px;
  cursor: pointer;
}

.help-text {
  font-size: 0.8rem;
  color: var(--text-muted);
  margin-top: 0.25rem;
}

/* Mobile Responsiveness */
@media (max-width: 768px) {
  .home {
    padding: 1rem;
  }

  .hero {
    margin-bottom: 2rem;
  }

  .hero-icon {
    font-size: 3rem;
  }

  h1 {
    font-size: 2rem;
  }

  .subtitle {
    font-size: 1rem;
  }

  .create-form {
    margin-bottom: 2rem;
  }

  .features {
    grid-template-columns: 1fr;
    gap: 1rem;
  }

  .feature {
    padding: 1rem;
  }
}

@media (max-width: 480px) {
  .home {
    padding: 0.75rem;
  }

  .hero-icon {
    font-size: 2.5rem;
  }

  h1 {
    font-size: 1.75rem;
  }

  .subtitle {
    font-size: 0.95rem;
  }

  .create-form h2 {
    font-size: 1.1rem;
  }

  .create-btn {
    padding: 0.85rem;
    font-size: 0.95rem;
  }

  .feature-icon {
    font-size: 1.75rem;
  }

  .feature h3 {
    font-size: 0.95rem;
  }

  .feature p {
    font-size: 0.8rem;
  }
}
</style>
