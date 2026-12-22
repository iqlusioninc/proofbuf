//! Compare common single-byte fields, mixed widths, and full words.
use criterion::{Criterion, criterion_group, criterion_main};
use proofbuf::vint64;
use std::hint::black_box;

fn bench(c: &mut Criterion) {
    for (name, values) in [
        ("small", [0, 1, 2, 3, 8, 16, 42, 63, 127]),
        (
            "mixed",
            [
                1,
                128,
                1 << 14,
                1 << 21,
                1 << 28,
                1 << 35,
                1 << 42,
                1 << 49,
                u64::MAX,
            ],
        ),
        ("wide", [u64::MAX; 9]),
    ] {
        let mut group = c.benchmark_group(name);
        let encoded = values.map(vint64::encode);
        let stream: Vec<_> = encoded.iter().flat_map(|v| v.as_ref()).copied().collect();
        group.bench_function("encoded_len", |b| {
            b.iter(|| black_box(values).map(vint64::encoded_len))
        });
        group.bench_function("encode", |b| {
            b.iter(|| black_box(values).map(vint64::encode))
        });
        group.bench_function("decode", |b| {
            b.iter(|| {
                let mut input = black_box(stream.as_slice());
                while !input.is_empty() {
                    black_box(vint64::decode(&mut input).unwrap());
                }
            })
        });
        group.bench_function("decode_exact", |b| {
            b.iter(|| {
                for value in black_box(&encoded) {
                    black_box(vint64::decode(&mut value.as_ref()).unwrap());
                }
            })
        });
        group.finish();
    }
}

criterion_group!(benches, bench);
criterion_main!(benches);
