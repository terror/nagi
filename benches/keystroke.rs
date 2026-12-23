use {
  criterion::{Criterion, criterion_group, criterion_main},
  nagi::Bench,
};

fn keystroke(criterion: &mut Criterion) {
  let line = "The *sea* goes **flat** and holds the `sky`.\n";

  let code = "```rust\nfn nagi(sea: &Sea) -> bool {\n    sea.wind() < 1.0 && \
              sea.holds(\"sky\")\n}\n```\n\nThe sea goes flat.\n\n";

  for (name, size, line) in [
    ("10 KiB", 10 << 10, line),
    ("100 KiB", 100 << 10, line),
    ("1 MiB", 1 << 20, line),
    ("100 KiB of code", 100 << 10, code),
  ] {
    let mut bench = Bench::new(&line.repeat(size / line.len())).unwrap();

    criterion.bench_function(&format!("keystroke to frame in {name}"), |b| {
      b.iter(|| bench.keystroke());
    });
  }
}

criterion_group!(benches, keystroke);

criterion_main!(benches);
