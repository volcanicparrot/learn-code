use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use tools::total_with_tax;

fn clone_vs_borrow(c: &mut Criterion) {
    c.bench_function("sum clone", |b| {
        b.iter_batched(
            || (0..100u64).collect::<Vec<_>>(),
            |v| v.iter().sum::<u64>(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("tax", |b| {
        b.iter(|| black_box(total_with_tax(black_box(10_000))))
    });
}

criterion_group!(benches, clone_vs_borrow);
criterion_main!(benches);
