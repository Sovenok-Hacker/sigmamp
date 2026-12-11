use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

use num_bigint::BigUint;
use rug::Integer;
use sigmamp::SigmaUInt;

fn fib_sigma(n: usize) -> SigmaUInt {
    if n == 0 {
        return SigmaUInt::zero();
    }

    let mut a = SigmaUInt::zero();
    let mut b = SigmaUInt::from_usize(1);

    for _ in 0..(n - 1) {
        a += &b;
        std::mem::swap(&mut a, &mut b);
    }
    b
}

fn fib_num(n: usize) -> BigUint {
    if n == 0 {
        return BigUint::ZERO;
    }
    let mut a = BigUint::ZERO;
    let mut b = BigUint::from(1u32);
    for _ in 0..(n - 1) {
        a += &b;
        std::mem::swap(&mut a, &mut b);
    }
    b
}

fn fib_rug(n: usize) -> Integer {
    if n == 0 {
        return Integer::new();
    }
    let mut a = Integer::new();
    let mut b = Integer::from(1);
    for _ in 0..(n - 1) {
        a += &b;
        std::mem::swap(&mut a, &mut b);
    }
    b
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("fib_100k");
    group.sample_size(50);
    group.bench_function("sigmamp", |b| b.iter(|| fib_sigma(black_box(100_000))));
    group.bench_function("num-bigint", |b| b.iter(|| fib_num(black_box(100_000))));
    group.bench_function("rug / GMP", |b| b.iter(|| fib_rug(black_box(100_000))));
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
