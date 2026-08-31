use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use token_align::get_alignments;

fn growth(c: &mut Criterion) {
    let mut group = c.benchmark_group("alignment-growth");
    for count in [10_000, 100_000] {
        let plain: Vec<String> = (0..count)
            .map(|index| format!("café{}", index % 10))
            .collect();
        let wordpiece: Vec<String> = (0..count)
            .flat_map(|index| ["ca".to_owned(), format!("##fe{}", index % 10)])
            .collect();
        let sentencepiece: Vec<String> = (0..count)
            .map(|index| format!("▁cafe{}", index % 10))
            .collect();
        group.bench_with_input(BenchmarkId::new("identical", count), &count, |b, _| {
            b.iter(|| get_alignments(black_box(&plain), black_box(&plain)));
        });
        group.bench_with_input(BenchmarkId::new("wordpiece", count), &count, |b, _| {
            b.iter(|| get_alignments(black_box(&plain), black_box(&wordpiece)));
        });
        group.bench_with_input(
            BenchmarkId::new("sentencepiece-accent", count),
            &count,
            |b, _| {
                b.iter(|| get_alignments(black_box(&plain), black_box(&sentencepiece)));
            },
        );
    }
    group.finish();
}

criterion_group!(benches, growth);
criterion_main!(benches);
