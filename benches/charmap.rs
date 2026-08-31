use criterion::{black_box, criterion_group, criterion_main, Criterion};
use token_align::get_charmap;

fn charmap(c: &mut Criterion) {
    let accented = "Crème brûlée à Zürich. ".repeat(2_000);
    let plain = "Creme brulee a Zurich. ".repeat(2_000);
    c.bench_function("charmap-accented", |b| {
        b.iter(|| get_charmap(black_box(&accented), black_box(&plain)));
    });
}

criterion_group!(benches, charmap);
criterion_main!(benches);
