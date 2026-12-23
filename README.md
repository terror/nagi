## nagi

**nagi** is a native note taking application.

![The nagi desktop app: a note of lightly styled Markdown on a quiet page, and behind it the note switcher open over the same note in the dark theme](www/public/media/readme.png)

## Installation

`nagi` should run on Linux and MacOS.

On MacOS, the easiest way to install it is by using [Homebrew](https://brew.sh):

```bash
brew install terror/tap/nagi
```

This installs `Nagi.app`, and the `nagi` command, which opens it.

On MacOS the app keeps itself up to date. It asks GitHub for a newer release a
few seconds after it starts and every six hours after that, downloads it in the
background, and switches to it when you quit, or at once if you press the
button it offers. To turn that off:

```bash
defaults write io.github.terror.nagi DisableUpdates -bool true
```

Otherwise, see below for the complete package list:

#### Cross-platform

<table>
  <thead>
    <tr>
      <th>Package Manager</th>
      <th>Package</th>
      <th>Command</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><a href=https://www.rust-lang.org>Cargo</a></td>
      <td><a href=https://github.com/terror/nagi>nagi</a></td>
      <td><code>cargo install --locked --git https://github.com/terror/nagi</code></td>
    </tr>
  </tbody>
</table>

#### MacOS

<table>
  <thead>
    <tr>
      <th>Package Manager</th>
      <th>Package</th>
      <th>Command</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><a href=https://brew.sh>Homebrew</a></td>
      <td><a href=https://github.com/terror/homebrew-tap>terror/tap/nagi</a></td>
      <td><code>brew install terror/tap/nagi</code></td>
    </tr>
  </tbody>
</table>

### Pre-built binaries

Pre-built binaries for Linux and MacOS, including the desktop app, can be found
on [the releases page](https://github.com/terror/nagi/releases).

The desktop app is not notarized yet, so MacOS asks you to confirm it the first
time it opens, under Privacy & Security in System Settings.
