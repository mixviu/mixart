# Welcome to MixViu

A 4K wallpaper of Ailien, the MixViu mascot, with "Welcome to MixViu" and
"One desk, shared by people and AI agents." underneath. It comes as an AVIF
still and as a 30 s AV1 WebM in which the picture holds still except for one
blink of the eye, halfway through. CC0 1.0.

Stage: **alpha 2** (22 December 2026): the lettering is now set in Inter.
Downloads are assets of the mixart pre-release
[welcome-ailien-alpha2-2026-12-22](https://github.com/mixviu/mixart/releases/tag/welcome-ailien-alpha2-2026-12-22),
checked by its `SHA256SUMS`. The first alpha, with hand-drawn lettering, stays
at
[welcome-ailien-alpha-2026-12-22](https://github.com/mixviu/mixart/releases/tag/welcome-ailien-alpha-2026-12-22).

Alpha 2 was rendered on a 4-core desk with `render.mix` (AVIF quality 90; AV1
qp 80, speed 6, 4x4 tiles) by av with `--font`, from mixviu roll 3168f0e5
(mixviu#905). The still took 1.9 s and the film 238 s.

## Files

```text
(git keeps the scripts only: the SVGs, AVIF and WebM are rendered from them)
welcome-ailien.mix   draws the picture as SVG: background, starfield, Ailien,
                     the two lines of text, and the 11 blink frames
render.mix           desk side: fetches and checks the fonts, then
                     SVG -> AVIF and WebM with MixViu's av
```

## Make it

```text
mix welcome-ailien.mix /tmp/welcome          # SVG still, blink/NNN.svg, blink.json
mix render.mix /tmp/welcome                  # on a desk with av (SVG text: mixviu#905)
```

`render.mix` uses `bsdtar` and `sha256sum` at the edge (Mix has no zip reader
or binary-file hash yet) and needs network access once, for the font zip. No
browser, no ffmpeg.

## Fonts

The lettering is set in **Inter 4.1** by Rasmus Andersson and contributors,
under the [SIL Open Font License 1.1](https://openfontlicense.org). The
picture stays CC0; the font files stay OFL and are never committed here.
`render.mix` fetches and checks these pins:

| File | sha256 |
|---|---|
| [Inter-4.1.zip](https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip) | `9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e` |
| `extras/ttf/Inter-SemiBold.ttf` (title) | `78a843fade9d4612a5567302fb595b56976eb5fcebf4fea5a5912d638bafcde3` |
| `extras/ttf/Inter-Regular.ttf` (subtitle) | `40d692fce188e4471e2b3cba937be967878f631ad3ebbbdcd587687c7ebe0c82` |

## How it was made

- **Ailien** is the logo from mixviu.ai's top-left corner (its inline SVG:
  ring, eye, glow and pupil) at 3.2x, about half the screen high. The colours
  are the site's dark theme.
- **The lettering** is SVG `<text>` in Inter: the title in SemiBold at
  213 px with -4 px tracking, the subtitle in Regular at 72 px. The sizes keep
  the proportions of the alpha's hand-drawn monoline lettering (a cap height
  of about 155 px and an x-height of about 39 px).
- **The background** is a dark vertical gradient, a soft red glow behind the
  eye and 150 faint stars from a seeded generator (seed 20261222), kept clear
  of Ailien and the words so nothing busy sits behind the text.
- **The blink** copies the site's logo animation exactly:
  `@keyframes blink{0%,94%,100%{scaleY(1)}96%{scaleY(.08)}}` on a 6 s cycle
  with CSS's default `ease`, scaled about the eye's centre. That is 0.12 s
  closing to 8 % height and 0.24 s opening. Only the eye group (eye, glow,
  pupil) scales; the ring never moves. Sampled at 30 fps the eye is fully
  closed at 15.000 s (frame 450); frames 447-457 differ from the still.
- **The film** is one `frames` segment of 900 PNG names (the still hard-linked,
  the 11 blink frames rendered), with a 30 s keyframe interval, so av codes it
  as a single chunk: one keyframe, then prediction. It has no audio track.
