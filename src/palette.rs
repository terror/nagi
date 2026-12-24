use super::*;

pub(crate) struct Palette {
  pub(crate) accent: Color,
  pub(crate) code: Color,
  pub(crate) danger: Color,
  pub(crate) dim: Color,
  pub(crate) faint: Color,
  pub(crate) found: Color,
  pub(crate) ground: Color,
  pub(crate) hover: Color,
  pub(crate) ink: Color,
  pub(crate) marker: Color,
  pub(crate) muted: Color,
  pub(crate) scrim: Color,
  pub(crate) selection: Color,
  pub(crate) shadow: Color,
  pub(crate) surface: Color,
}

impl Palette {
  pub(crate) fn diagram(&self, width: f32) -> DiagramStyle {
    let mut style = DiagramStyle::neutral(false);

    style.cluster_fill = self.hover;
    style.line = self.marker;
    style.max_width = width;
    style.muted = self.muted;
    style.node_border = self.accent;
    style.node_fill = self.surface;
    style.note_border = self.faint;
    style.note_fill = self.code;
    style.surface = self.ground;
    style.surface_border = Color::TRANSPARENT;
    style.text = self.ink;

    style
  }

  pub(crate) fn new(dark: bool) -> Self {
    if dark {
      Self {
        accent: Color::srgb(0x006f_bac1),
        code: Color::srgb(0x0017_1c1f),
        danger: Color::srgb(0x00e0_857b),
        dim: Color::srgb(0x0055_5f65),
        faint: Color::srgb(0x0026_2c30),
        found: Color::srgba(0x6fba_c180),
        ground: Color::srgb(0x0010_1416),
        hover: Color::srgba(0xffff_ff0d),
        ink: Color::srgb(0x00d5_dbde),
        marker: Color::srgb(0x007f_898f),
        muted: Color::srgb(0x0098_a3a9),
        scrim: Color::srgba(0x0000_0066),
        selection: Color::srgba(0x6fba_c133),
        shadow: Color::srgba(0x0000_0080),
        surface: Color::srgb(0x0018_1d20),
      }
    } else {
      Self {
        accent: Color::srgb(0x002a_747b),
        code: Color::srgb(0x00ec_eeef),
        danger: Color::srgb(0x00a8_443a),
        dim: Color::srgb(0x00a3_acb1),
        faint: Color::srgb(0x00d9_dddf),
        found: Color::srgba(0x2a74_7b70),
        ground: Color::srgb(0x00f5_f6f6),
        hover: Color::srgba(0x1d23_270a),
        ink: Color::srgb(0x001d_2327),
        marker: Color::srgb(0x0062_6c73),
        muted: Color::srgb(0x0051_5b62),
        scrim: Color::srgba(0x1d23_2714),
        selection: Color::srgba(0x2a74_7b2e),
        shadow: Color::srgba(0x0000_0029),
        surface: Color::srgb(0x00ff_ffff),
      }
    }
  }
}
