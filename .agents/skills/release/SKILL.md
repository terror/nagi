---
name: release
description: Cut a nagi release, from the version bump and changelog to the plain-language notes on the site's changelog page, the published tag and the Homebrew cask. Use when asked to release, ship or publish a version, prepare a release, or write or edit the site's changelog.
---

# Release

A release has two sets of notes with different readers:

| File | Reader | Holds |
| --- | --- | --- |
| `CHANGELOG.md` | Developers; also the GitHub release notes | Every change, linked to its pull request |
| `www/src/lib/releases.ts` | Anyone who writes in the app, technical or not | Only what they will notice, in plain words |

Asked only for site notes, do step 3 alone.

## 1. Collect

- Start from an up-to-date `origin/master` with green CI.
- List the changes: `git log --reverse --pretty='- %s' LAST..origin/master`,
  where `LAST` is the newest `X.Y.Z` tag.
- Use the version you were given. Otherwise propose one: minor when writers get
  something new, patch when they only get fixes.

## 2. Changelog

- `just bump X.Y.Z`.
- Add `## [X.Y.Z](https://github.com/terror/nagi/releases/tag/X.Y.Z) -
  YYYY-MM-DD` under the title of `CHANGELOG.md`, with the changes under
  `### Added`, `### Fixed` and `### Misc`. Leave out empty sections.
- An entry is the subject of its commit, then its pull request and author:
  `- Find in the note ([#4](https://github.com/terror/nagi/pull/4) by
  [terror](https://github.com/terror))`.

## 3. Site notes

Add the release at the top of `RELEASES`: a one-sentence `summary`, and a
`title` and `detail` per change.

- **Include** new features, visible improvements, fixes to problems people
  could have hit in an earlier release, and speed or size wins.
- **Leave out** refactors, tests, CI, dependencies, docs, and fixes to
  anything that never shipped.
- **Read the change, not its subject line.** A commit that sounds like a fix
  may only touch a test.
- **Say what people can do now**, not what was built. No type, file, flag or
  crate names. Say "note" for a file, "your notes folder" for the library and
  "the switcher" for what ⌘P opens.
- **Numbers are measured.** "Typing in a long note is twice as fast" needs a
  before and after from `just bench` at the two releases, on the same machine,
  with the results in the pull request. Without them, leave the number out; if
  you cannot show it is faster at all, leave the change out.
- **Group and rank.** Several commits are often one change. Put what matters
  most first, and stop at about a dozen.
- Titles are a few words in sentence case; details are one or two short
  sentences, in the voice of the rest of the site: calm, plain, no
  exclamation.
- If nothing is noticeable, say so in the `summary` and leave `changes` empty.
  Never pad.

| Commit | Site |
| --- | --- |
| Follow changes made outside the app | **Edits from elsewhere.** Change a note in another editor and the page follows within a couple of seconds. |
| Style only the text near the viewport | **Long notes stay quick.** Typing in a very long note is as fast as typing in a short one. |
| Add a skill that records demos of the app | Left out |

Check with `bun run format-check`, `bun run lint` and `bun run build` in
`www/`, and look at `/changelog/` at desktop and phone widths.

## 4. Land

- Run `just ci`, then open one pull request titled `Release X.Y.Z`. Show the
  user the site notes before merging: the site deploys on merge.

## 5. Publish

A published version is what people install, and a tag others have fetched
cannot be taken back. Run this only when the user asked to publish, not just to
prepare.

- After the merge, run `just publish` straight away, since the site's Download
  link works only once the release exists. It tags `origin/master`, so check
  that nothing else landed after the release commit.
- Follow the Release workflow with `gh run watch`. If it fails, report the
  failing job; do not move or delete the tag.
- Done when `gh release view X.Y.Z` lists a `.dmg` and an `.app.zip` for each
  Mac target, a `.tar.gz` for every target, and `latest.json`.
- `latest.json` is what installed copies of the app read to update
  themselves. `bin/manifest` signs it with the `UPDATE_KEY` repository secret,
  whose public half is `Update::KEY`. A release without it reaches nobody who
  already has the app, and a manifest signed by another key is ignored, so
  never replace the secret without shipping the new public key first.
- nagi is not on crates.io: another crate has the name, and Rune is a git
  dependency.

`just test-release-workflow` runs the whole workflow on the current commit and
leaves a draft release named `test-release`. Delete the draft and its tag when
you have looked at it.

## 6. Homebrew

`brew install terror/tap/nagi` keeps installing the old version until
[terror/homebrew-tap](https://github.com/terror/homebrew-tap) is updated, so do
this for every release, once the tag exists.

- Work in a fresh clone in a temporary directory, on a branch named
  `nagi-X.Y.Z`.
- In `Casks/nagi.rb`, set `version`, and set the `arm` and `intel` `sha256`
  to what `shasum -a 256` prints for the release's
  `nagi-X.Y.Z-aarch64-apple-darwin.dmg` and
  `nagi-X.Y.Z-x86_64-apple-darwin.dmg`.
- Check that `app`, `binary`, `uninstall` and `zap` still name what the
  bundle holds and where the app keeps its settings, and that the cask says
  `auto_updates true` once a release that updates itself is out.
- Update the version in the `README.md` table, which `bin/table` prints.
- Open a pull request titled `` Update `nagi` to X.Y.Z `` with a one-sentence
  body. Its CI audits, installs and uninstalls the cask; fix what fails.
- Merge only when you were asked to. Report the link.
