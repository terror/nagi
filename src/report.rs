use super::*;

pub(crate) struct Report<'a>(pub(crate) &'a (dyn std::error::Error + 'static));

impl Display for Report<'_> {
  fn fmt(&self, f: &mut Formatter) -> fmt::Result {
    for (i, error) in
      iter::successors(Some(self.0), |error| error.source()).enumerate()
    {
      if i > 0 {
        write!(f, ": ")?;
      }

      write!(f, "{error}")?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn display() {
    assert_eq!(
      Report(&Library::read(Utf8Path::new("/foo/bar")).unwrap_err())
        .to_string(),
      "failed to read note `/foo/bar`: No such file or directory (os error 2)",
    );
  }
}
