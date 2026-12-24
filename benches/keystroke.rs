use {
  criterion::{Criterion, criterion_group, criterion_main},
  nagi::Bench,
};

fn keystroke(criterion: &mut Criterion) {
  for (name, size) in [
    ("10 KiB", 10 << 10),
    ("100 KiB", 100 << 10),
    ("1 MiB", 1 << 20),
  ] {
    let line = "The *sea* goes **flat** and holds the `sky`.\n";

    let mut bench = Bench::new(&line.repeat(size / line.len())).unwrap();

    criterion.bench_function(&format!("keystroke to frame in {name}"), |b| {
      b.iter(|| bench.keystroke());
    });
  }
}

criterion_group!(benches, keystroke);

criterion_main!(benches);
