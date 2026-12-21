# Welcome to MixViu

A 4K wallpaper of Ailien, the MixViu mascot, with "Welcome to MixViu" and
"One desk, shared by people and AI agents." underneath. It comes as an AVIF
still and as a 30 s AV1 WebM in which the picture holds still except for one
blink of the eye, halfway through. CC0 1.0.

Stage: **alpha** (22 December 2026). Downloads are assets of the mixart
pre-release
[welcome-ailien-alpha-2026-12-22](https://github.com/mixviu/mixart/releases/tag/welcome-ailien-alpha-2026-12-22),
checked by its `SHA256SUMS`.

## Files

```text
(git keeps the scripts only: the SVGs, AVIF and WebM are rendered from them)
welcome-ailien.mix   draws the picture as SVG: background, starfield, Ailien,
                     the lettering, and the 11 blink frames
render.mix           desk side: SVG -> AVIF and WebM with MixViu's av
```

## Make it

```text
mix welcome-ailien.mix /tmp/welcome          # SVG still, blink/NNN.svg, blink.json
mix render.mix /tmp/welcome                  # on a desk with av (SVG input, mixviu#901)
```

The alpha was rendered with `render.mix --cpu 4` (AVIF quality 90; AV1 qp 80,
speed 6, 4x4 tiles) by av built from mixviu commit 7c1a6a83. Nothing else is
involved: no font, no browser, no ffmpeg.

## How it was made

- **Ailien** is the logo from mixviu.ai's top-left corner (its inline SVG:
  ring, eye, glow and pupil) at 3.2x, about half the screen high. The colours
  are the site's dark theme.
- **The lettering** is not set in any font. `welcome-ailien.mix` holds a
  small monoline alphabet, drawn for this piece as centre-line strokes with
  round caps (only the letters the two lines need), plus a few kerning pairs.
  mixart takes no third-party fonts, so there is no `<text>` anywhere.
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
