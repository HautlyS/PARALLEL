import { createRouter, createWebHistory, createWebHashHistory } from 'vue-router'

// Use hash history for web builds (better for static hosting)
const isWebBuild = import.meta.env.VITE_BUILD_TARGET === 'web'

const router = createRouter({
  history: isWebBuild ? createWebHashHistory() : createWebHistory(),
  routes: [
    {
      path: '/',
      name: 'home',
      component: () => import('../views/HomeView.vue'),
    },
    {
      path: '/workspace',
      name: 'workspace',
      component: () => import('../views/WorkspaceView.vue'),
    },
    {
      path: '/peers',
      name: 'peers',
      component: () => import('../views/PeersView.vue'),
    },
    {
      path: '/files',
      name: 'files',
      component: () => import('../views/FilesView.vue'),
    },
    {
      path: '/quantum',
      name: 'quantum',
      component: () => import('../views/QuantumView.vue'),
    },
  ],
})

export default router
