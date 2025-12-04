/* tslint:disable */
/* eslint-disable */

export class LocalSignaling {
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Set message handler
   */
  on_message(callback: Function): void;
  /**
   * Create local signaling using BroadcastChannel
   */
  constructor(local_id: string, room: string);
  /**
   * Send message
   */
  send(message: string): void;
  /**
   * Close
   */
  close(): void;
  /**
   * Announce presence
   */
  announce(): void;
}

export class OpfsStorage {
  private constructor();
  free(): void;
  [Symbol.dispose](): void;
}

export class SignalingClient {
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Send offer to peer
   */
  send_offer(to_peer: string, sdp: string): void;
  /**
   * Send answer to peer
   */
  send_answer(to_peer: string, sdp: string): void;
  /**
   * Check if connected
   */
  is_connected(): boolean;
  /**
   * Set message callback
   */
  set_on_message(callback: Function): void;
  /**
   * Connect to a WebSocket signaling server
   */
  connect_websocket(url: string): Promise<void>;
  /**
   * Send ICE candidate
   */
  send_ice_candidate(to_peer: string, candidate: string, sdp_mid?: string | null, sdp_m_line_index?: number | null): void;
  /**
   * Set up BroadcastChannel for same-origin communication
   */
  setup_broadcast_channel(channel_name: string): void;
  /**
   * Create a new signaling client
   */
  constructor(local_id: string);
  /**
   * Send signaling message
   */
  send(message: any): void;
  /**
   * Close connections
   */
  close(): void;
}

export class WebP2PNode {
  free(): void;
  [Symbol.dispose](): void;
  /**
   * List all shared files
   */
  list_files(): Promise<any>;
  /**
   * Set callback for messages
   */
  on_message(callback: Function): void;
  /**
   * Share a file
   */
  share_file(name: string, data: Uint8Array): Promise<any>;
  /**
   * Share text content
   */
  share_text(name: string, content: string): Promise<any>;
  /**
   * Connect to a peer
   */
  connect_peer(peer_id: string): Promise<void>;
  /**
   * Request sync from all peers
   */
  request_sync(): void;
  /**
   * Send message to peer
   */
  send_message(peer_id: string, content: string): void;
  /**
   * Disconnect from all peers
   */
  disconnect_all(): void;
  /**
   * Run quantum optimization
   */
  optimize_peers(): any;
  /**
   * Handle incoming signaling message
   */
  handle_signaling(message: string): Promise<void>;
  /**
   * Set callback for file received
   */
  on_file_received(callback: Function): void;
  /**
   * Broadcast message to all peers
   */
  broadcast_message(content: string): void;
  /**
   * Connect to signaling server
   */
  connect_signaling(url: string): Promise<void>;
  /**
   * Get quantum stats
   */
  get_quantum_stats(): any;
  /**
   * Check if OPFS is supported
   */
  static is_opfs_supported(): boolean;
  /**
   * Set callback for peer connected
   */
  on_peer_connected(callback: Function): void;
  /**
   * Set callback for peer disconnected
   */
  on_peer_disconnected(callback: Function): void;
  /**
   * Create a new Web P2P node
   */
  constructor(config: any);
  /**
   * Get node info
   */
  info(): Promise<any>;
  /**
   * Get node ID
   */
  node_id(): string;
  /**
   * Get peers
   */
  get_peers(): any;
  /**
   * Join a room (local signaling via BroadcastChannel)
   */
  join_room(room: string): void;
  /**
   * Read a file
   */
  read_file(path: string): Promise<Uint8Array>;
}

export class WebRtcTransport {
  free(): void;
  [Symbol.dispose](): void;
  /**
   * Get connected peer count
   */
  peer_count(): number;
  /**
   * Check if connected to a peer
   */
  is_connected(peer_id: string): boolean;
  /**
   * Add custom ICE server
   */
  add_ice_server(url: string): void;
  /**
   * Get list of connected peers
   */
  connected_peers(): any;
  /**
   * Create a new WebRTC transport
   */
  constructor(local_id: string);
  /**
   * Get local ID
   */
  local_id(): string;
}

/**
 * Generate a random node ID
 */
export function generate_node_id(): string;

/**
 * Hash data using BLAKE3
 */
export function hash_data(data: Uint8Array): string;

/**
 * Initialize the P2P web module
 */
export function init(): void;

/**
 * Check if OPFS is supported in this browser
 */
export function is_opfs_supported(): boolean;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
  readonly memory: WebAssembly.Memory;
  readonly __wbg_webrtctransport_free: (a: number, b: number) => void;
  readonly webrtctransport_add_ice_server: (a: number, b: number, c: number) => void;
  readonly webrtctransport_connected_peers: (a: number) => any;
  readonly webrtctransport_is_connected: (a: number, b: number, c: number) => number;
  readonly webrtctransport_local_id: (a: number) => [number, number];
  readonly webrtctransport_new: (a: number, b: number) => number;
  readonly webrtctransport_peer_count: (a: number) => number;
  readonly __wbg_opfsstorage_free: (a: number, b: number) => void;
  readonly __wbg_webp2pnode_free: (a: number, b: number) => void;
  readonly webp2pnode_broadcast_message: (a: number, b: number, c: number) => [number, number];
  readonly webp2pnode_connect_peer: (a: number, b: number, c: number) => any;
  readonly webp2pnode_connect_signaling: (a: number, b: number, c: number) => any;
  readonly webp2pnode_disconnect_all: (a: number) => void;
  readonly webp2pnode_get_peers: (a: number) => any;
  readonly webp2pnode_get_quantum_stats: (a: number) => any;
  readonly webp2pnode_handle_signaling: (a: number, b: number, c: number) => any;
  readonly webp2pnode_info: (a: number) => any;
  readonly webp2pnode_is_opfs_supported: () => number;
  readonly webp2pnode_join_room: (a: number, b: number, c: number) => [number, number];
  readonly webp2pnode_list_files: (a: number) => any;
  readonly webp2pnode_new: (a: any) => any;
  readonly webp2pnode_node_id: (a: number) => [number, number];
  readonly webp2pnode_on_file_received: (a: number, b: any) => void;
  readonly webp2pnode_on_message: (a: number, b: any) => void;
  readonly webp2pnode_on_peer_connected: (a: number, b: any) => void;
  readonly webp2pnode_on_peer_disconnected: (a: number, b: any) => void;
  readonly webp2pnode_optimize_peers: (a: number) => any;
  readonly webp2pnode_read_file: (a: number, b: number, c: number) => any;
  readonly webp2pnode_request_sync: (a: number) => [number, number];
  readonly webp2pnode_send_message: (a: number, b: number, c: number, d: number, e: number) => [number, number];
  readonly webp2pnode_share_file: (a: number, b: number, c: number, d: number, e: number) => any;
  readonly webp2pnode_share_text: (a: number, b: number, c: number, d: number, e: number) => any;
  readonly generate_node_id: () => [number, number];
  readonly hash_data: (a: number, b: number) => [number, number];
  readonly is_opfs_supported: () => number;
  readonly init: () => void;
  readonly __wbg_localsignaling_free: (a: number, b: number) => void;
  readonly __wbg_signalingclient_free: (a: number, b: number) => void;
  readonly localsignaling_announce: (a: number) => [number, number];
  readonly localsignaling_close: (a: number) => void;
  readonly localsignaling_new: (a: number, b: number, c: number, d: number) => [number, number, number];
  readonly localsignaling_on_message: (a: number, b: any) => void;
  readonly localsignaling_send: (a: number, b: number, c: number) => [number, number];
  readonly signalingclient_close: (a: number) => void;
  readonly signalingclient_connect_websocket: (a: number, b: number, c: number) => any;
  readonly signalingclient_is_connected: (a: number) => number;
  readonly signalingclient_new: (a: number, b: number) => number;
  readonly signalingclient_send: (a: number, b: any) => [number, number];
  readonly signalingclient_send_answer: (a: number, b: number, c: number, d: number, e: number) => [number, number];
  readonly signalingclient_send_ice_candidate: (a: number, b: number, c: number, d: number, e: number, f: number, g: number, h: number) => [number, number];
  readonly signalingclient_send_offer: (a: number, b: number, c: number, d: number, e: number) => [number, number];
  readonly signalingclient_set_on_message: (a: number, b: any) => void;
  readonly signalingclient_setup_broadcast_channel: (a: number, b: number, c: number) => [number, number];
  readonly wasm_bindgen__convert__closures_____invoke__hfc963eba699e336a: (a: number, b: number, c: any) => void;
  readonly wasm_bindgen__closure__destroy__hf498732c3b0aafdc: (a: number, b: number) => void;
  readonly wasm_bindgen__convert__closures_____invoke__h484f0c1f522cd632: (a: number, b: number, c: any) => void;
  readonly wasm_bindgen__closure__destroy__h29dabe79e2d2d19c: (a: number, b: number) => void;
  readonly wasm_bindgen__convert__closures_____invoke__h2c73533b62c72fc4: (a: number, b: number, c: any, d: any) => void;
  readonly __wbindgen_malloc: (a: number, b: number) => number;
  readonly __wbindgen_realloc: (a: number, b: number, c: number, d: number) => number;
  readonly __wbindgen_exn_store: (a: number) => void;
  readonly __externref_table_alloc: () => number;
  readonly __wbindgen_externrefs: WebAssembly.Table;
  readonly __wbindgen_free: (a: number, b: number, c: number) => void;
  readonly __externref_table_dealloc: (a: number) => void;
  readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
* Instantiates the given `module`, which can either be bytes or
* a precompiled `WebAssembly.Module`.
*
* @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
*
* @returns {InitOutput}
*/
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
* If `module_or_path` is {RequestInfo} or {URL}, makes a request and
* for everything else, calls `WebAssembly.instantiate` directly.
*
* @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
*
* @returns {Promise<InitOutput>}
*/
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
