use criterion::{black_box, criterion_group, criterion_main, Criterion};
use tower_of_hanoi::{iterative_hanoi_sys, recursive_hanoi_sys};

fn bench_hanoi(c: &mut Criterion) {
    let mut group = c.benchmark_group("Tower of Hanoi");

    for &n in &[10, 15, 17] {
        let total_moves = (1usize << n) - 1;

        group.bench_with_input(
            format!("recursive_n{}", n),
            &n,
            |b, &n| {
                let mut raw_buffer = vec![0u8; total_moves * 4];
                b.iter(|| {
                    recursive_hanoi_sys(black_box(n), black_box(&mut raw_buffer));
                });
            },
        );

        group.bench_with_input(
            format!("iterative_n{}", n),
            &n,
            |b, &n| {
                let mut raw_buffer = vec![0u8; total_moves * 4];
                b.iter(|| {
                    iterative_hanoi_sys(black_box(n), black_box(&mut raw_buffer));
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_hanoi);
criterion_main!(benches);
