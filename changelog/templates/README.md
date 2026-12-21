# Episode deck components

The nightly uses native deck recording by default. Author `deck.html` from
`deck.skeleton.html` and compile it with `changelog/pipeline/deck-structure.mix`.
See the [deck compiler instructions](../pipeline/deck-content.md) for generation
and audit commands. `deck.skeleton.mix` shows the native `deck.v1` format.
From the mixart checkout, run `mix changelog/templates/deck-coverage.mix RUN`
to check PR coverage.

`deck.css` + `deck.js` are copied into each run directory by `build.mix`.
Slides are 1600×900 CSS px rendered at 2.4× (3840×2160). One `<section
id="...">` per scene; the URL hash `#s=ID&b=N` shows build step N.

## Build steps

- `data-b="N"`: appears at step N and stays. Keeps its space while hidden, so
  later steps never reflow earlier ones.
- `data-b="N" data-until="M"`: shown only for steps N..M and takes no space
  outside them. Use it to replace a "before" with an "after" in place, or to
  swap whole columns.
- Intro chips with `data-f` get the amber "found by a tutorial take" ring from
  the section's `data-found-step` (default 2).
- `class="norail"` on a section hides the bottom rail (brand, topic cards).

## Components (all in deck.css)

| Class | Use |
|---|---|
| `.kicker` + `.pr` (`.pr.b` blue, `.pr.v` violet, `.pr.a` amber) | scene label with PR chips |
| `h1` (+ `small`) | headline: what changed for the user |
| `.row` / `.col` (style `flex:` to weight) | columns |
| `.card`, `.card.before`, `.card.after` + `h3` | panels; before is red-edged, after green |
| `.big`, `.list` (`.list.g` green, `.list.r` red bullets), `.caption` | text |
| `.flow` + `.node` (`.r` `.g` `.a` `.y` edges, `b` sublabel) + `.arrow` (`small` label) | flow and state diagrams |
| `pre` with `.k` keyword, `.f` function, `.s` string, `.c` comment, `.v` value, `.hl` highlighted line | real code excerpts; give the file path in a caption |
| `.term` + `.row`, `.hist` (struck history), `.blank`, `.cur` (cursor), `h4` | terminal grids |
| `.tree` + `.shield` / `.allow` | process or file trees with badges |
| `.shot` + `img`, `.callout` (box, positioned in %), `.note` (red label) | real screenshots with annotations |
| `.mock` + `.t` | small UI mock-ups (info lines, titles, list rows) |
| `.groups`, `.chips`, `.chip` (`em` caption, `.found`) | the changelog overview |
| `.stat` + `small` | big numbers |
| `.tag`, `.mono`, `.ok` `.bad` `.warn` `.acc` `.mut` | inline accents |
| `.brand-card`, `.wordmark`, `.tagline`, `.brand-bar`, `.brand-date` | brand intro |
| `.topic-card`, `.topic-no`, `.topic-title`, `.topic-sub` | part intros |

## Layout limits (from the first episode's frame checks)

- Keep content above the rail: nothing below y ≈ 800 CSS px.
- An absolutely positioned screenshot: `left/right` ≥ 440px, `top` ≥ 220px.
- Terminal lines in `.term`: at most ~24 monospace characters per column at
  this size; shorten the text rather than shrinking the font.
- Screenshots: crop to the app window first (`magick in.png -crop WxH+X+Y
  +repage`), never show the desktop around it.

## Animation (anim.css; episode.mix `animate: true`)

Each scene renders as 30 fps video; deck.js seeks every CSS animation to the
frame time, so frames are deterministic. Preview a frame with
`deck.html#s=ID&t=SEC&beats=T0,T1` (beat start seconds).

| Attribute / class | Effect |
|---|---|
| `data-b=N` + `data-delay=S` | start at beat N + S seconds |
| `data-anim` up, down, left, right, pop, zoom, fade, wipe, drop, flip, spin | entrance (default up) |
| `data-stagger=S` (+ `data-child-anim`) | children start S apart |
| `.count data-to=N` | number counts up from its beat |
| `.kb` (on a `.shot` or `img`) | slow Ken Burns zoom |
| `.float`, `.glow`, `.shine` | continuous motion; put `.glow` on an inner element, not the one with the entrance |
| `.underline-draw` | underline draws in |
| inline `<svg>` `path.draw style=--len:L`, `.blink` | line drawing, blinking |
| `body.animate` | background drifts for the whole scene |

Rendering cost: about 16 Chrome screenshots in parallel; a minute of video
is roughly 1,800 frames.
