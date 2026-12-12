use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use num_bigint::BigUint as NumBigUint;
use rug::Integer as RugInt;
use sigmamp::{
    SigmaUInt,
    raw_uint::mul::{multiply_karatsuba_into, multiply_naive_into},
};

fn fact_tree_sigma(lo: usize, hi: usize, fast: bool) -> SigmaUInt {
    if lo > hi {
        return SigmaUInt::from_usize(1);
    }
    if lo == hi {
        return SigmaUInt::from_usize(lo);
    }
    let mid = lo + (hi - lo) / 2;

    let l1 = &fact_tree_sigma(lo, mid, fast).to_limbs();
    let l2 = &fact_tree_sigma(mid + 1, hi, fast).to_limbs();

    let mut out = vec![];

    if fast {
        multiply_karatsuba_into(l1, l2, &mut out);
    } else {
        multiply_naive_into(l1, l2, &mut out);
    }

    SigmaUInt::from_limbs(out)
}

fn fact_tree_num(lo: u32, hi: u32) -> NumBigUint {
    if lo > hi {
        return NumBigUint::from(1u32);
    }
    if lo == hi {
        return NumBigUint::from(lo);
    }
    let mid = lo + (hi - lo) / 2;
    fact_tree_num(lo, mid) * fact_tree_num(mid + 1, hi)
}

fn fact_tree_rug(lo: u32, hi: u32) -> RugInt {
    if lo > hi {
        return RugInt::from(1);
    }
    if lo == hi {
        return RugInt::from(lo);
    }
    let mid = lo + (hi - lo) / 2;
    fact_tree_rug(lo, mid) * fact_tree_rug(mid + 1, hi)
}

fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("factorial_50k");
    group.sample_size(50);

    group.bench_function("sigmamp(naive)", |b| {
        b.iter(|| fact_tree_sigma(1, black_box(50_000), false))
    });
    group.bench_function("sigmamp(karatsuba)", |b| {
        b.iter(|| fact_tree_sigma(1, black_box(50_000), true))
    });
    group.bench_function("num-bigint", |b| {
        b.iter(|| fact_tree_num(1, black_box(50_000)))
    });
    group.bench_function("rug", |b| b.iter(|| fact_tree_rug(1, black_box(50_000))));

    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
