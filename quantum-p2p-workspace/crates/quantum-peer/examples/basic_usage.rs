//! Basic usage example for quantum-peer crate

use quantum_peer::{QuantumPeerManager, QAOAOptimizer, QuantumWalkDiscovery};
use rand::SeedableRng;

fn main() {
    println!("=== Quantum Peer Manager Demo ===\n");

    // Create a peer manager
    let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();
    let mut rng = rand::rngs::StdRng::seed_from_u64(42);

    // Add some peers
    println!("Adding 8 peers...");
    for i in 0..8 {
        manager.add_peer(i);
    }

    // Simulate interactions with different quality levels
    println!("Simulating peer interactions...\n");
    
    // Peer 0: Excellent (low latency, high success)
    for _ in 0..50 {
        manager.observe(&0, true, 30.0, 10000);
    }
    
    // Peer 1: Good
    for _ in 0..50 {
        manager.observe(&1, true, 80.0, 5000);
    }
    
    // Peer 2: Average
    for _ in 0..50 {
        manager.observe(&2, true, 150.0, 2000);
        manager.observe(&2, false, 500.0, 0);
    }
    
    // Peer 3: Poor
    for _ in 0..50 {
        manager.observe(&3, false, 800.0, 0);
        manager.observe(&3, true, 300.0, 500);
    }
    
    // Peers 4-7: Mixed
    for i in 4..8 {
        for _ in 0..30 {
            let success = rand::random::<bool>();
            let latency = if success { 100.0 + (i as f64 * 20.0) } else { 500.0 };
            manager.observe(&i, success, latency, if success { 1000 } else { 0 });
        }
    }

    // Show initial stats
    println!("Initial stats:");
    let stats = manager.stats();
    println!("  Peers: {}", stats.num_peers);
    println!("  Avg Score: {:.3}", stats.avg_score);
    println!("  Temperature: {:.4}", stats.temperature);
    println!();

    // Run optimization cycles
    println!("Running 10 optimization cycles...\n");
    for i in 0..10 {
        manager.optimize_cycle(&mut rng);
        if i % 3 == 0 {
            let stats = manager.stats();
            println!("  Cycle {}: temp={:.4}, avg_score={:.3}", 
                     i, stats.temperature, stats.avg_score);
        }
    }
    println!();

    // Show top peers
    println!("Top 3 peers after optimization:");
    let top = manager.select_top_k(3);
    for (rank, peer_id) in top.iter().enumerate() {
        if let Some(state) = manager.get(peer_id) {
            println!("  {}. Peer {}: prob={:.4}, score={:.3}, latency={:.0}ms",
                     rank + 1, peer_id, 
                     state.probability(),
                     state.metrics.composite_score(),
                     state.metrics.avg_latency());
        }
    }
    println!();

    // Demonstrate selection
    println!("Sampling 10 peer selections:");
    let mut selection_counts = std::collections::HashMap::new();
    for _ in 0..100 {
        if let Some(peer) = manager.select(&mut rng) {
            *selection_counts.entry(peer).or_insert(0) += 1;
        }
    }
    let mut counts: Vec<_> = selection_counts.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1));
    for (peer, count) in counts.iter().take(5) {
        println!("  Peer {}: selected {}% of the time", peer, count);
    }
    println!();

    // QAOA Optimizer Demo
    println!("=== QAOA Download Optimizer Demo ===\n");
    
    let mut optimizer = QAOAOptimizer::new(4, 2);
    
    // Configure providers
    optimizer.update_provider(0, 2_000_000.0, 0.1, 0.95); // Fast, low load
    optimizer.update_provider(1, 500_000.0, 0.8, 0.90);   // Slow, high load
    optimizer.update_provider(2, 1_500_000.0, 0.3, 0.85); // Medium
    optimizer.update_provider(3, 1_000_000.0, 0.5, 0.70); // Medium, less reliable
    
    let chunks: Vec<u64> = (0..100).collect();
    let plan = optimizer.optimize(&chunks, &mut rng);
    
    println!("Download plan:");
    println!("  Score: {:.3}", plan.score);
    println!("  Estimated time: {:.2}s", plan.estimated_time);
    println!("  Assignments:");
    for (provider_id, provider_chunks) in &plan.assignments {
        println!("    Provider {}: {} chunks", provider_id, provider_chunks.len());
    }
    println!();

    // Quantum Walk Demo
    println!("=== Quantum Walk Discovery Demo ===\n");
    
    let mut walk: QuantumWalkDiscovery<u32> = QuantumWalkDiscovery::new();
    
    // Create a network graph (star topology with center 0)
    for i in 1..=6 {
        walk.add_edge(0, i);
    }
    // Add some cross-connections
    walk.add_edge(1, 2);
    walk.add_edge(3, 4);
    walk.add_edge(5, 6);
    
    // Start walk from node 0
    walk.init(0);
    
    println!("Initial state: node 0");
    println!("Walking 5 steps...\n");
    
    walk.walk(5);
    
    let stats = walk.stats();
    println!("Walk stats:");
    println!("  Nodes with amplitude: {}", stats.nodes_with_amplitude);
    println!("  Total visited: {}", stats.total_visited);
    println!("  Max probability: {:.4}", stats.max_probability);
    println!("  Entropy: {:.4}", stats.entropy);
    println!();
    
    println!("Top nodes by probability:");
    for (node, prob) in walk.top_k(5) {
        println!("  Node {}: {:.4}", node, prob);
    }
    
    println!("\n=== Demo Complete ===");
}
