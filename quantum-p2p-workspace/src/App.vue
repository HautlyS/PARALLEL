<script setup lang="ts">
import { RouterView, RouterLink } from 'vue-router'
import { useWorkspaceStore } from './stores/workspace'

const store = useWorkspaceStore()
</script>

<template>
  <div class="app">
    <nav class="sidebar" v-if="store.isConnected">
      <div class="logo">
        <span class="logo-icon">⚛</span>
        <span class="logo-text">Quantum P2P</span>
      </div>
      
      <div class="nav-links">
        <RouterLink to="/workspace" class="nav-link">
          <span class="icon">🏠</span>
          <span>Workspace</span>
        </RouterLink>
        <RouterLink to="/files" class="nav-link">
          <span class="icon">📁</span>
          <span>Files</span>
        </RouterLink>
        <RouterLink to="/peers" class="nav-link">
          <span class="icon">👥</span>
          <span>Peers</span>
        </RouterLink>
        <RouterLink to="/quantum" class="nav-link">
          <span class="icon">🔬</span>
          <span>Quantum</span>
        </RouterLink>
      </div>

      <div class="status">
        <div class="status-item">
          <span class="status-dot connected"></span>
          <span>{{ store.info?.peer_count ?? 0 }} peers</span>
        </div>
        <div class="status-item">
          <span class="status-dot"></span>
          <span>{{ store.info?.file_count ?? 0 }} files</span>
        </div>
      </div>
    </nav>

    <main class="content">
      <RouterView />
    </main>
  </div>
</template>

<style scoped>
.app {
  display: flex;
  min-height: 100vh;
  background: var(--bg-primary);
}

.sidebar {
  width: 240px;
  background: var(--bg-secondary);
  border-right: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  padding: 1rem;
}

.logo {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 1rem;
  margin-bottom: 1rem;
}

.logo-icon {
  font-size: 1.5rem;
}

.logo-text {
  font-weight: 600;
  font-size: 1.1rem;
  color: var(--text-primary);
}

.nav-links {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.nav-link {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.75rem 1rem;
  border-radius: 8px;
  color: var(--text-secondary);
  text-decoration: none;
  transition: all 0.2s;
}

.nav-link:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.nav-link.router-link-active {
  background: var(--accent-bg);
  color: var(--accent-color);
}

.icon {
  font-size: 1.1rem;
}

.status {
  padding: 1rem;
  border-top: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.status-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.status-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--text-muted);
}

.status-dot.connected {
  background: var(--success-color);
}

.content {
  flex: 1;
  padding: 2rem;
  overflow-y: auto;
}

/* Mobile Responsiveness */
@media (max-width: 768px) {
  .app {
    flex-direction: column;
  }

  .sidebar {
    width: 100%;
    border-right: none;
    border-bottom: 1px solid var(--border-color);
    padding: 0.75rem;
  }

  .logo {
    padding: 0.5rem;
    margin-bottom: 0.5rem;
  }

  .logo-text {
    font-size: 1rem;
  }

  .nav-links {
    flex-direction: row;
    overflow-x: auto;
    gap: 0.5rem;
    padding-bottom: 0.5rem;
  }

  .nav-link {
    flex-direction: column;
    padding: 0.5rem 0.75rem;
    gap: 0.25rem;
    min-width: 70px;
    text-align: center;
    font-size: 0.75rem;
  }

  .icon {
    font-size: 1.25rem;
  }

  .status {
    flex-direction: row;
    justify-content: space-around;
    padding: 0.75rem;
    border-top: 1px solid var(--border-color);
  }

  .status-item {
    font-size: 0.75rem;
  }

  .content {
    padding: 1rem;
  }
}

@media (max-width: 480px) {
  .content {
    padding: 0.75rem;
  }

  .logo-icon {
    font-size: 1.25rem;
  }

  .logo-text {
    font-size: 0.9rem;
  }
}
</style>
