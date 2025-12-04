//! Benchmarks for quantum peer selection

use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId};
use quantum_peer::{QuantumPeerManager, QAOAOptimizer};
use rand::SeedableRng;

fn benchmark_peer_selection(c: &mut Criterion) {
    let mut group = c.benchmark_group("peer_selection");

    for num_peers in [10, 50, 100, 500].iter() {
        group.bench_with_input(
            BenchmarkId::new("quantum_select", num_peers),
            num_peers,
            |b, &n| {
                let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();
                let mut rng = rand::rngs::StdRng::seed_from_u64(42);

                for i in 0..n {
                    manager.add_peer(i);
                }

                // Simulate some observations
                for i in 0..n {
                    manager.observe(&i, true, 100.0, 1000);
                }

                b.iter(|| {
                    black_box(manager.select(&mut rng))
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("grover_amplify", num_peers),
            num_peers,
            |b, &n| {
                let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();

                for i in 0..n {
                    manager.add_peer(i);
                }

                for i in 0..n {
                    let success = i % 3 != 0;
                    let latency = if success { 50.0 + (i as f64) } else { 500.0 };
                    manager.observe(&i, success, latency, 1000);
                }

                b.iter(|| {
                    manager.grover_amplify();
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("optimize_cycle", num_peers),
            num_peers,
            |b, &n| {
                let mut manager: QuantumPeerManager<u32> = QuantumPeerManager::new();
                let mut rng = rand::rngs::StdRng::seed_from_u64(42);

                for i in 0..n {
                    manager.add_peer(i);
                    manager.observe(&i, i % 2 == 0, 100.0 + (i as f64), 1000);
                }

                b.iter(|| {
                    manager.optimize_cycle(&mut rng);
                });
            },
        );
    }

    group.finish();
}

fn benchmark_qaoa_optimizer(c: &mut Criterion) {
    let mut group = c.benchmark_group("qaoa_optimizer");

    for num_providers in [4, 8, 12].iter() {
        group.bench_with_input(
            BenchmarkId::new("optimize", num_providers),
            num_providers,
            |b, &n| {
                let mut optimizer = QAOAOptimizer::new(n, 2);
                let mut rng = rand::rngs::StdRng::seed_from_u64(42);

                for i in 0..n {
                    optimizer.update_provider(
                        i,
                        1_000_000.0 * (1.0 + i as f64 * 0.1),
                        0.1 * i as f64,
                        0.9 - 0.05 * i as f64,
                    );
                }

                let chunks: Vec<u64> = (0..100).collect();

                b.iter(|| {
                    black_box(optimizer.optimize(&chunks, &mut rng))
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, benchmark_peer_selection, benchmark_qaoa_optimizer);
criterion_main!(benches);
