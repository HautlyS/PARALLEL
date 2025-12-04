<script setup lang="ts">
import { ref, onMounted, onUnmounted, computed } from 'vue'
import { useWorkspaceStore } from '../stores/workspace'

const store = useWorkspaceStore()
const isOptimizing = ref(false)
let refreshInterval: number | null = null

onMounted(() => {
  store.refreshQuantumStats()
  refreshInterval = window.setInterval(() => {
    store.refreshQuantumStats()
  }, 2000)
})

onUnmounted(() => {
  if (refreshInterval) {
    clearInterval(refreshInterval)
  }
})

async function runOptimization() {
  isOptimizing.value = true
  try {
    await store.optimizePeers()
  } finally {
    isOptimizing.value = false
  }
}

const temperaturePercent = computed(() => 
  (store.quantumStats?.temperature ?? 0) * 100
)

const avgScorePercent = computed(() => 
  (store.quantumStats?.avg_score ?? 0) * 100
)

const maxProbPercent = computed(() => 
  (store.quantumStats?.max_probability ?? 0) * 100
)
</script>

<template>
  <div class="quantum">
    <header class="page-header">
      <h1>Quantum Optimization</h1>
      <button @click="runOptimization" :disabled="isOptimizing">
        {{ isOptimizing ? 'Optimizing...' : 'Run Optimization' }}
      </button>
    </header>

    <div class="intro card">
      <h2>🧬 Quantum-Inspired Algorithms</h2>
      <p>
        This workspace uses quantum-inspired algorithms running on classical hardware
        to optimize peer selection and network performance. These algorithms simulate
        quantum mechanical concepts like superposition, interference, and amplitude
        amplification to find better solutions faster.
      </p>
    </div>

    <div class="grid grid-3">
      <div class="stat-card card">
        <div class="stat-icon">🌡️</div>
        <div class="stat-content">
          <span class="stat-label">Temperature</span>
          <span class="stat-value">{{ (store.quantumStats?.temperature ?? 0).toFixed(4) }}</span>
          <div class="progress-bar">
            <div class="progress-bar-fill" :style="{ width: `${temperaturePercent}%` }"></div>
          </div>
        </div>
        <p class="stat-desc">
          Simulated annealing temperature. Decreases over time to converge on optimal solutions.
        </p>
      </div>

      <div class="stat-card card">
        <div class="stat-icon">📊</div>
        <div class="stat-content">
          <span class="stat-label">Average Score</span>
          <span class="stat-value">{{ (avgScorePercent).toFixed(1) }}%</span>
          <div class="progress-bar">
            <div class="progress-bar-fill" :style="{ width: `${avgScorePercent}%` }"></div>
          </div>
        </div>
        <p class="stat-desc">
          Average quality score across all peers based on latency, reliability, and throughput.
        </p>
      </div>

      <div class="stat-card card">
        <div class="stat-icon">🎯</div>
        <div class="stat-content">
          <span class="stat-label">Max Probability</span>
          <span class="stat-value">{{ (maxProbPercent).toFixed(1) }}%</span>
          <div class="progress-bar">
            <div class="progress-bar-fill" :style="{ width: `${maxProbPercent}%` }"></div>
          </div>
        </div>
        <p class="stat-desc">
          Highest selection probability. Grover amplification increases this for best peers.
        </p>
      </div>
    </div>

    <div class="algorithms card">
      <h3>Active Algorithms</h3>
      
      <div class="algorithm">
        <div class="algo-header">
          <span class="algo-icon">🔮</span>
          <span class="algo-name">Grover Amplification</span>
          <span class="badge quantum">Active</span>
        </div>
        <p class="algo-desc">
          Amplifies the probability of selecting high-quality peers by applying
          quantum-inspired oracle and diffusion operators. Provides quadratic
          speedup in finding optimal peers.
        </p>
      </div>

      <div class="algorithm">
        <div class="algo-header">
          <span class="algo-icon">🌊</span>
          <span class="algo-name">Quantum Interference</span>
          <span class="badge quantum">Active</span>
        </div>
        <p class="algo-desc">
          Similar peers constructively interfere, reinforcing good patterns.
          Dissimilar peers destructively interfere, reducing noise in selection.
        </p>
      </div>

      <div class="algorithm">
        <div class="algo-header">
          <span class="algo-icon">❄️</span>
          <span class="algo-name">Quantum Annealing</span>
          <span class="badge quantum">Active</span>
        </div>
        <p class="algo-desc">
          Simulates quantum tunneling to escape local optima. Temperature
          gradually decreases, allowing the system to settle into global optimum.
        </p>
      </div>

      <div class="algorithm">
        <div class="algo-header">
          <span class="algo-icon">🚶</span>
          <span class="algo-name">Quantum Walk Discovery</span>
          <span class="badge success">Available</span>
        </div>
        <p class="algo-desc">
          Uses quantum walk on the network graph for efficient peer discovery.
          Spreads quadratically faster than classical random walks.
        </p>
      </div>
    </div>

    <div class="metrics card">
      <h3>Optimization Metrics</h3>
      <div class="metrics-grid">
        <div class="metric">
          <span class="metric-label">Iterations</span>
          <span class="metric-value">{{ store.quantumStats?.iteration ?? 0 }}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Managed Peers</span>
          <span class="metric-value">{{ store.quantumStats?.num_peers ?? 0 }}</span>
        </div>
        <div class="metric">
          <span class="metric-label">Avg Probability</span>
          <span class="metric-value">{{ (store.quantumStats?.avg_probability ?? 0).toFixed(4) }}</span>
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

.intro {
  margin-bottom: 1.5rem;
}

.intro h2 {
  font-size: 1.25rem;
  margin-bottom: 0.75rem;
}

.intro p {
  color: var(--text-secondary);
  line-height: 1.7;
}

.stat-card {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.stat-icon {
  font-size: 1.5rem;
}

.stat-content {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.stat-label {
  font-size: 0.85rem;
  color: var(--text-secondary);
}

.stat-value {
  font-size: 1.5rem;
  font-weight: 700;
  color: var(--accent-color);
}

.stat-desc {
  font-size: 0.8rem;
  color: var(--text-muted);
  line-height: 1.5;
}

.algorithms {
  margin-top: 1.5rem;
}

.algorithms h3 {
  margin-bottom: 1rem;
}

.algorithm {
  padding: 1rem;
  background: var(--bg-tertiary);
  border-radius: 8px;
  margin-bottom: 0.75rem;
}

.algo-header {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  margin-bottom: 0.5rem;
}

.algo-icon {
  font-size: 1.25rem;
}

.algo-name {
  font-weight: 500;
  flex: 1;
}

.algo-desc {
  font-size: 0.85rem;
  color: var(--text-secondary);
  line-height: 1.6;
}

.metrics {
  margin-top: 1.5rem;
}

.metrics h3 {
  margin-bottom: 1rem;
}

.metrics-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 1rem;
}

.metric {
  text-align: center;
  padding: 1rem;
  background: var(--bg-tertiary);
  border-radius: 8px;
}

.metric-label {
  display: block;
  font-size: 0.8rem;
  color: var(--text-secondary);
  margin-bottom: 0.5rem;
}

.metric-value {
  font-size: 1.25rem;
  font-weight: 600;
  font-family: monospace;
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

  .page-header button {
    width: 100%;
  }

  .intro h2 {
    font-size: 1.1rem;
  }

  .intro p {
    font-size: 0.95rem;
  }

  .stat-card {
    gap: 0.65rem;
  }

  .stat-icon {
    font-size: 1.35rem;
  }

  .stat-label {
    font-size: 0.8rem;
  }

  .stat-value {
    font-size: 1.35rem;
  }

  .stat-desc {
    font-size: 0.75rem;
  }

  .algo-header {
    flex-wrap: wrap;
    gap: 0.5rem;
  }

  .algo-icon {
    font-size: 1.1rem;
  }

  .algo-name {
    font-size: 0.95rem;
  }

  .algo-desc {
    font-size: 0.8rem;
  }

  .metrics-grid {
    grid-template-columns: 1fr;
    gap: 0.75rem;
  }

  .metric {
    padding: 0.85rem;
  }

  .metric-label {
    font-size: 0.75rem;
  }

  .metric-value {
    font-size: 1.1rem;
  }
}

@media (max-width: 480px) {
  .page-header h1 {
    font-size: 1.35rem;
  }

  .intro h2 {
    font-size: 1rem;
  }

  .intro p {
    font-size: 0.9rem;
  }

  .stat-value {
    font-size: 1.25rem;
  }

  .algorithm {
    padding: 0.85rem;
  }

  .algo-name {
    font-size: 0.9rem;
  }

  .algo-desc {
    font-size: 0.75rem;
  }
}
</style>
