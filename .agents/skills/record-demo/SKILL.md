---
name: record-demo
description: Record a polished demo video of the nagi app for a pull request description, with a visible cursor and clicks, captions, keycaps, zooms and fades. Use when a PR changes what the app shows and needs a demo or a before and after. Only for PR descriptions, not for the site, the README, docs or release posts.
---

# Record a demo

`record.py` plays a JSON timeline through the headless app, then adds the
window frame, cursor, clicks, keycaps, captions and camera with ffmpeg. Nothing
appears on screen. It needs macOS, `ffmpeg` and ImageMagick.

```sh
cargo build
.agents/skills/record-demo/record.py demo.json after.mp4
```

Keep timelines and videos in a temporary directory; never commit them.

## Timeline

```json
{
  "steps": [
    {"t": 0.4, "type": "caption", "text": "Every note, one shortcut away", "until": 3.8},
    {"t": 1, "type": "key", "name": "p", "cmd": true},
    {"t": 1.4, "type": "zoom", "key": "switcher-card", "until": 3.6},
    {"t": 2.2, "type": "type", "text": "mara", "every": 0.09},
    {"t": 3.2, "type": "key", "name": "Enter"},
    {"t": 5, "type": "type", "text": "\nThe wind dropped at noon.", "every": 0.06}
  ]
}
```

- `caption` shows `text` under the window until `until`. Captions cannot
  overlap.
- `zoom` moves the camera to `key` over 0.7 s and back out at `until`. `scale`
  overrides the fit. A zoom that starts within 0.7 s of the last one's `until`
  pans straight to it.
- Every other step is a Rune script event (Rune's README, under Headless input
  scripts): `tap`, `double-click`, `secondary-click`, `move`, `drag` (`dx`,
  `dy`, `dur`), `type`, `key`. The cursor glides to each target, clicks
  ripple, and keys show as keycaps.
- `type` goes to whatever has focus: the note when the app starts, the
  switcher's field while it is open.
- `key` is an element key or a glob: `editor`, `title`, `switcher-card`,
  `switcher-field`, `switcher-entry-0`. A key that matches nothing lists the
  ones on screen.

| Field | Default | |
| --- | --- | --- |
| `scene` | the demo library, on its latest note | a `--scene` name; `nagi --list-scenes` names them |
| `duration` | 1.2 s after the last step | seconds |
| `fade` | `[0, 0.4]` | seconds in and out; GitHub's thumbnail is the first frame, so keep the first at 0 |
| `size`, `theme` | `[880, 720]`, `light` | |

Any Rune flag starts the app on its demo library, in a temporary directory, so
a recording never shows real notes. To show a state the demo cannot reach, add
a scene to `src/scene.rs`.

## Make it good

- Show one change in 5 to 10 seconds, starting just before it.
- Write captions of two to six words that say what the viewer gets.
- Zoom once or twice, only where the change is small. Leave 0.5 s between a
  result appearing and the next step.
- Type at a writer's pace: nagi is calm, and so is its demo.
- For a before and after, copy `target/debug/nagi` aside before changing the
  code, then play the same timeline through both with `--app`.
- Look at the contact sheet written beside the video (`after.png`) and fix what
  is wrong before attaching it.

## Attach it

Put `[before](before.mp4)` and `[after](after.mp4)` in a `| Before | After |`
table, or a lone `[demo](demo.mp4)`, and pass each file with `--attach` to
`gh pr create --body-file`. `gh` uploads them and rewrites the links. GitHub only
plays bare URLs, so then use `gh pr edit --body-file` to replace each
`[name](URL)` with `URL`.
