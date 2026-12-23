use {
  criterion::{Criterion, criterion_group, criterion_main},
  nagi_markdown::Markup,
  std::hint::black_box,
};

const PASSAGE: &str = "# Heading

Some *emphasis*, some **strong** text, `code` and a [link](https://foo.bar)
that runs long enough to wrap.

- one
- two

```rust
fn main() {}
```

";

fn document() -> String {
  PASSAGE.repeat((1 << 20) / PASSAGE.len() + 1)
}

fn keystroke(criterion: &mut Criterion) {
  let text = document();

  let at = text[..text.len() / 2].rfind("that").unwrap();

  let mut edited = text.clone();

  edited.insert(at, 'x');

  let mut markup = Markup::new(&text);

  let mut typed = false;

  criterion.bench_function("keystroke in 1 MiB", |bencher| {
    bencher.iter(|| {
      typed = !typed;
      markup.update(black_box(if typed { &edited } else { &text }))
    });
  });
}

fn open(criterion: &mut Criterion) {
  let text = document();

  criterion.bench_function("open 1 MiB", |bencher| {
    bencher.iter(|| Markup::new(black_box(&text)));
  });
}

criterion_group!(benches, keystroke, open);
criterion_main!(benches);
