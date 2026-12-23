---
name: pull-request
description: Open or update a nagi pull request the way this repository likes them, with one focused change, a minimal description, and a before and after or a video for anything visible. Use when asked to open, write, describe or update a pull request.
---

# Pull request

A reviewer should know what changed from the title and see it from the video.

## Scope

- One change per pull request, in one commit. If the description needs "also",
  split it.
- Branch from `origin/master`, never from another open pull request.
- Run the checks AGENTS.md lists for the change, under Changes.

## Title

Say what the change does, as an instruction in sentence case, with no prefix or
full stop. It becomes the commit on master.

| Good | Bad |
| --- | --- |
| Keep the writing line in view | fix: scroll bug |
| Style only the text near the viewport | Refactor decorations.rs and update call sites |

## Description

One or two short sentences: what is different now, and why if the title leaves
it unclear. For a fix, say what went wrong before. For a refactor, say what it
makes simpler. For anything on the keystroke path, give the `just bench`
numbers before and after.

No headings, bullet lists, file names to tour, test plans or check results. The
diff and CI show those.

> Returning to a long note left the caret below the window. Now the page opens
> where the caret is.

## Show it

Anything a user can see needs a visual, and nothing else does.

| Change | Attach |
| --- | --- |
| Something behaves, moves or flows differently | Before and after videos |
| Something only looks different | Before and after screenshots |
| Something new, with no before | One video of it being used |

- Before is `origin/master` and after is the branch, with the same steps, size,
  theme and scene.
- For a still, run `target/debug/nagi --scene NAME --size 880x720 --scale 2
  --theme dark --snap after.png`. `nagi --list-scenes` names the scenes.
- For a video, write the steps as a Rune script and run `target/debug/nagi
  --scene NAME --script steps.json --video after.mp4`. The script format is in
  Rune's README, under `--script`.
- Any Rune flag starts the app on its demo library, so recordings never show
  real notes. Never commit the recordings.
- Keep videos to 5 to 10 seconds of one change, as mp4. Look at the frames
  before attaching them.

## Open it

Write the description to a file beside the recordings:

```md
Returning to a long note left the caret below the window. Now the page opens
where the caret is.

| Before | After |
| --- | --- |
| [before](before.mp4) | [after](after.mp4) |
```

```sh
gh pr create --base master --title TITLE --body-file body.md \
  --attach before.mp4 --attach after.mp4
```

GitHub plays only bare video URLs, so replace each `[name](URL)` with `URL`
through `gh pr edit --body-file`. `gh` can print hints beside the body it reads
back; keep them out of the description.

## Finish

- Read the pull request once as a reviewer: the title, the description, the
  video, then the diff.
- Follow CI with `gh pr checks N --watch` and fix what fails.
- When the change grows, update the title, description and recordings to match.
- Merge only when you were asked to or told you may, with a squash.
