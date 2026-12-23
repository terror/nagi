use std::process::Command;

#[test]
fn scenes() {
  let output = Command::new(env!("CARGO_BIN_EXE_nagi"))
    .arg("--list-scenes")
    .output()
    .unwrap();

  assert_eq!(
    (
      String::from_utf8(output.stdout).unwrap().as_str(),
      String::from_utf8(output.stderr).unwrap().as_str(),
      output.status.code(),
    ),
    ("empty\nswitcher\nwriting\n", "", Some(0)),
  );
}
