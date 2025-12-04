// Platform detection and adapter factory
import type { PlatformAdapter } from './types'
import { TauriAdapter } from './tauri-adapter'
import { WebAdapter } from './web-adapter'
import { WasmAdapter } from './wasm-adapter'
import { SignalingAdapter } from './signaling-adapter'

export * from './types'

// Detect if running in Tauri
function isTauriEnvironment(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window
}

// Get signaling server URL from query params or localStorage
function getSignalingUrl(): string | null {
  if (typeof window === 'undefined') return null
  
  // Check URL params first: ?signaling=ws://192.168.1.100:8080
  const params = new URLSearchParams(window.location.search)
  const urlParam = params.get('signaling')
  if (urlParam) {
    localStorage.setItem('signalingUrl', urlParam)
    return urlParam
  }
  
  // Check localStorage
  return localStorage.getItem('signalingUrl')
}

// Check if we should use cross-device mode
function shouldUseCrossDeviceMode(): boolean {
  if (typeof window === 'undefined') return false
  const params = new URLSearchParams(window.location.search)
  return params.has('signaling') || params.has('crossdevice') || localStorage.getItem('crossDeviceMode') === 'true'
}

// Singleton adapter instance
let adapter: PlatformAdapter | null = null
let adapterInitPromise: Promise<void> | null = null

export function getPlatformAdapter(): PlatformAdapter {
  if (adapter) return adapter

  // Auto-detect based on environment
  if (isTauriEnvironment()) {
    console.log('[Platform] Using Tauri adapter')
    adapter = new TauriAdapter()
  } else if (shouldUseCrossDeviceMode()) {
    // Use SignalingAdapter for cross-device P2P
    console.log('[Platform] Using Signaling adapter (cross-device P2P)')
    const signalingAdapter = new SignalingAdapter()
    const signalingUrl = getSignalingUrl()
    if (signalingUrl) {
      signalingAdapter.setSignalingUrl(signalingUrl)
    }
    adapter = signalingAdapter
  } else {
    // Use simple web adapter for local testing
    console.log('[Platform] Using Web adapter (local simulation)')
    adapter = new WebAdapter()
  }

  return adapter
}

// Set signaling server URL and enable cross-device mode
export function enableCrossDeviceMode(signalingUrl: string): void {
  localStorage.setItem('signalingUrl', signalingUrl)
  localStorage.setItem('crossDeviceMode', 'true')
  // Reset adapter to use new settings
  adapter = null
}

// Disable cross-device mode
export function disableCrossDeviceMode(): void {
  localStorage.removeItem('crossDeviceMode')
  adapter = null
}

// Get current signaling URL
export function getConfiguredSignalingUrl(): string | null {
  return getSignalingUrl()
}

// Wait for adapter initialization (useful for ensuring WASM is loaded)
export async function waitForAdapterInit(): Promise<void> {
  if (adapterInitPromise) {
    await adapterInitPromise
  }
}

// Re-export for convenience
export { TauriAdapter, WebAdapter, WasmAdapter, SignalingAdapter }
