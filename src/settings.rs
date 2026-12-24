use super::*;

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub(crate) struct Settings {
  pub(crate) appearance: Appearance,
  pub(crate) count: bool,
  pub(crate) focus: bool,
  pub(crate) font: Font,
  pub(crate) library: Option<Utf8PathBuf>,
  pub(crate) size: Size,
  pub(crate) vim: bool,
  pub(crate) width: Width,
}

impl Settings {
  pub(crate) fn body(&self) -> TextStyle {
    let size = self.size.points();

    TextStyle::new(size, 400.0)
      .lh((size * 1.7).round())
      .family(self.font.family())
  }

  pub(crate) fn chosen(&self, setting: Setting) -> usize {
    fn position<T: PartialEq>(all: &[T], chosen: &T) -> usize {
      all
        .iter()
        .position(|option| option == chosen)
        .unwrap_or_default()
    }

    match setting {
      Setting::Appearance => position(&Appearance::ALL, &self.appearance),
      Setting::Count => usize::from(self.count),
      Setting::Focus => usize::from(self.focus),
      Setting::Folder => 0,
      Setting::Font => position(&Font::ALL, &self.font),
      Setting::Size => usize::from(u8::from(self.size) - Size::MIN),
      Setting::Vim => usize::from(self.vim),
      Setting::Width => position(&Width::ALL, &self.width),
    }
  }

  pub(crate) fn load(path: &Utf8Path) -> Result<Self> {
    match fs::read_to_string(path) {
      Err(error) if error.kind() == io::ErrorKind::NotFound => {
        Ok(Self::default())
      }
      Err(source) => Err(source).context(error::SettingsRead { path }),
      Ok(text) => toml::from_str(&text).context(error::SettingsParse { path }),
    }
  }

  pub(crate) fn save(&self, path: &Utf8Path) -> Result {
    let text = toml::to_string(self).context(error::SettingsSerialize)?;

    if let Some(parent) = path.parent() {
      fs::create_dir_all(parent).context(error::SettingsWrite { path })?;
    }

    fs::write(path, text).context(error::SettingsWrite { path })
  }

  pub(crate) fn select(&mut self, setting: Setting, index: usize) {
    match setting {
      Setting::Appearance => {
        if let Some(appearance) = Appearance::ALL.get(index) {
          self.appearance = *appearance;
        }
      }
      Setting::Count => self.count = index > 0,
      Setting::Focus => self.focus = index > 0,
      Setting::Folder => {}
      Setting::Font => {
        if let Some(font) = Font::ALL.get(index) {
          self.font = *font;
        }
      }
      Setting::Size => {
        if let Some(size) = u8::try_from(index)
          .ok()
          .and_then(|index| Size::MIN.checked_add(index))
          .and_then(|size| Size::try_from(size).ok())
        {
          self.size = size;
        }
      }
      Setting::Vim => self.vim = index > 0,
      Setting::Width => {
        if let Some(width) = Width::ALL.get(index) {
          self.width = *width;
        }
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn load() {
    let directory = TempDir::new().unwrap();

    let path = Utf8Path::from_path(directory.path()).unwrap().join("foo");

    assert_eq!(Settings::load(&path).unwrap(), Settings::default());

    fs::write(&path, "size = 99\n").unwrap();

    assert_eq!(
      Report(&Settings::load(&path).unwrap_err()).to_string(),
      format!(
        "failed to parse settings `{path}`: TOML parse error at line 1, \
         column 8\n  |\n1 | size = 99\n  |        ^^\ntext size 99 is not \
         between 14 and 22\n",
      ),
    );
  }
}
