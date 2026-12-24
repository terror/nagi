use {
  std::{fs, process::Command},
  tempfile::TempDir,
};

fn nagi(arguments: &[&str]) -> (String, Option<i32>) {
  let output = Command::new(env!("CARGO_BIN_EXE_nagi"))
    .args(arguments)
    .output()
    .unwrap();

  (
    String::from_utf8(output.stdout).unwrap(),
    output.status.code(),
  )
}

#[test]
fn scenes() {
  assert_eq!(
    nagi(&["--list-scenes"]),
    (
      "code\ndiagram\nempty\nsettings\nswitcher\nupdate\nwriting\n".into(),
      Some(0)
    ),
  );
}

#[test]
fn snap() {
  let directory = TempDir::new().unwrap();

  let path = directory.path().join("foo.png");

  let output = nagi(&[
    "--scene",
    "switcher",
    "--size",
    "880x720",
    "--snap",
    path.to_str().unwrap(),
  ]);

  assert_eq!(output, (String::new(), Some(0)));

  assert_eq!(fs::read(path).unwrap()[..8], *b"\x89PNG\r\n\x1a\n");
}
