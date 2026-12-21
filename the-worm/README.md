# The Worm

An experimental animated story by Mark Constable and Rodrigo.
**Episode 1, "Opt-In"**: a man who refuses to click the cute AI worm living in
his partner's social app discovers that the agents aren't working for people.
People are working for the agents.

[**Watch the painted cut (720p, 5 min 51 s)**](https://github.com/mixviu/mixart/releases/download/the-worm-ep1-painted-2026-12-21/the-worm-ep1-painted.webm)
· [the 4K animatic](https://github.com/mixviu/mixart/releases/download/the-worm-ep1-2026-12-21/the-worm-ep1.webm)
· [the story behind it](https://mixviu.ai/the-worm/)
· [ai.txt](ai.txt) (how an AI agent can rebuild or extend it)

![The Worm, Ep. 1: the painted cut](https://github.com/mixviu/mixart/releases/download/the-worm-ep1-painted-2026-12-21/poster.avif)

This first cut is a **voiced animatic**. The storyboard's 74 drawn panels are
shot with camera moves, every character has a voice, and the sound effects and
music beds are synthesised. It's a sketch of the film, made entirely by Mix
scripts. Rendering it from the source takes about 35 minutes on one desk.

The **painted cut** (21 December 2026) adds 18 painted phone screens and
title cards to the pilot, so every shot is painted except the two animated
ones, and Scribe now mentions the trailer going up on PooTube (7.2, 7.5).
The **painted pilot** (the same day) was the first cut with 53 of the 74
panels repainted: every shot with people in it is a gouache-style painting by
GPT-6.3 Astra, made from the storyboard and kept consistent shot to shot
(same faces, same rooms). Phone screens, title cards and the two animated
shots (1.8, 10.3) stay as the storyboard drew them. It renders at 1280x720,
the size the plates were painted at.

## Layout

```text
source/screenplay.md     the Ep. 1 screenplay
source/song-opt-in.md    "Opt-In (Hi! Hi!)": song lyrics that follow the Ep. 1 plot
source/storyboard.html   the storyboard: 11 scenes, 74 panels, each an SVG drawing
                         with shot, camera, dialogue and sound notes (open it in a browser)
ep1/parse.mix            storyboard -> panels.json (the shot list as data)
ep1/cast.conf.mix        who speaks with which voice
ep1/score.conf.mix       the cue sheet: which sound when, and the music beds
ep1/rigs.conf.mix        motion inside a panel: keys for the storyboard's data-layer parts
ep1/plates/              the 71 painted plates (AVIF), plates.conf.mix (reused plates)
                         and PROMPTS.md, how each was made
ep1/voices.mix           every line through Google Cloud Text-to-Speech, cached
ep1/sound.mix            every cue and bed, synthesised sample by sample in Mix
ep1/build.mix            hub side: voices + sound + timing -> job.json, then ships it
ep1/shoot.mix            desk side: EffectCraft picture -> PNG frames -> av -> WebM
song/song.conf.mix       the song as data: sections, who says each line, the backing style
song/song.mix            voices + Mix-made backing + timeline -> song.opus (av audio)
poster.avif              a frame of the film
```

## Make it

On a MixViu desk with EffectCraft (`mix tools/install.mix --extra effectcraft --yes`
from the MixViu repository) and `av`:

```text
GOOGLE_TTS_KEY=/path/service-account.json \
  mix ep1/build.mix /tmp/worm --scene all --stage local   # or --scene CO: the cold open only
mix ep1/shoot.mix /tmp/worm                                # picture, frames, encode
```

`--stage local` makes the voices, the sound and `job.json`. `shoot.mix` builds
the EffectCraft project, renders the frames and encodes. When the voices are
made on one host and the film on another, `build.mix --host DESK` (the
default stage, `all`) copies the job to the desk over ssh, runs `shoot.mix`
there and fetches the film. The
output is `worm.webm`: 4K AV1 video with Opus audio mastered to -15 LUFS.
For a quick look at a few panels, add `--panels 1.7,1.8,1.9 --res half` to
`build.mix`: a 1080p preview in about a minute. `--review` adds slates.
The painted pilot is the same build with `--plates ep1/plates --res third`.
Films, frames, voices and posters are rebuilt, never committed: the films are
release assets.
Rendering needs no ffmpeg and no web browser.

## The song

"Opt-In (Hi! Hi!)" (`source/song-opt-in.md`) is voiced as rhythmic spoken
word: each section by its character, every line on a half-bar at 96 BPM, over
a backing made in Mix (drums, bass, pads, and Grubby's glockenspiel tune,
which comes back slow and cold under Scribe's final chorus). About 4 minutes,
mastered to -15 LUFS like the film. Audio only for now.

```text
mix song/song.mix /tmp/song --stage voices     # where the TTS credentials are
mix song/song.mix /tmp/song --stage music      # loops + sound.mix cues
mix song/song.mix /tmp/song --stage timeline   # -> timeline.json
mix song/song.mix /tmp/song --stage av         # on a desk with av: song.opus + song.wav
```

`--stage all` runs them in order (av only where it is installed).

## How it was made

1. **Story.** Mark and Rodrigo wrote the screenplay and drew the storyboard as
   SVG panels (December 2026).
2. **Shot list.** `parse.mix` reads the storyboard HTML into data: each
   panel's drawing, timing, shot, camera note, dialogue and sound note.
3. **Voices.** One Google Chirp 3 HD voice per character. The speech sets the
   pace: a panel stretches to fit its lines (with a lead-in, a gap between
   lines and a tail) but never runs shorter than the storyboard says. That's
   why the 272 s storyboard runs 347 s once voiced.
4. **Sound.** 25 cues (ticks, bloops, thuds, rewinds, chimes, traffic...) and
   4 music beds (warm for Fedbook, cold for Scribe, neutral, drone) are
   formulas of time, written straight to WAV by Mix. Noise comes from a seeded
   generator, so every build is identical.
5. **Picture.** EffectCraft pastes each panel's SVG as vector shapes at 800 %
   (480x270 to 3840x2160). The SVG's text is rebuilt as text layers, and the
   camera note ("slow push in", "whip pan", "handheld") becomes keyframes.
   Marks meant only for the board (arrows, labels, speech the captions carry)
   are left out. In 1.8 and 10.3 the parts that move are split into their own
   layers and keyed from `rigs.conf.mix`. Each spoken line gets a caption,
   shown from the moment the line starts.
6. **Encode.** MixViu's `av` takes the PNG frames and every voice, cue and
   bed as one timeline, masters the audio and writes AV1/Opus WebM.

The very first animatic (16 December 2026) used headless Chrome and ffmpeg.
This version replaces both with EffectCraft and MixViu's own `av`, so the
whole pipeline runs on MixViu.

## Credits

- **Mark Constable and Rodrigo**: the story, the screenplay, the characters
  and the storyboard: every scene, shot and line.
- **Claude (Anthropic, Claude Opus 5.5)**: the production pipeline (every Mix
  script: shot list, voices, synthesised sound and music beds, picture,
  rigs and encode), the clean export and animated shots, the briefs for the
  painted plates, and putting the film together.
- **GPT-6.3 Astra (OpenAI)**: all 71 painted plates, made with Codex's
  built-in image tool (the CO.1 and CO.2 legal cards typeset with
  ImageMagick), and the story and picture review that shaped the pilot.
- **Google Cloud Text-to-Speech, Chirp 3 HD voices**: Teo (Algenib), Nell
  (Sulafat), Kai (Zubenelgenubi), Grubby (Laomedeia), Scribe (Schedar) and
  the Fedbook announcer (Despina).
- **Tools**: EffectCraft (picture, camera and captions), MixViu's `av`
  (encoding, AVIF), Mix (every script), and GNOME's Adwaita fonts (captions).

## What's next

See [mixviu.ai/the-worm](https://mixviu.ai/the-worm/#next) for the list: lip
and blink animation, characters moving within a panel, transitions, real
music, a second pass on the voices, and episode 2.

## Licence and provenance

CC0 1.0, like everything in mixart. Mark and Rodrigo dedicate the story,
storyboard, scripts and film to the public domain.

- **Voices** are synthetic, generated with Google Cloud Text-to-Speech from our
  script. Under Google's Cloud terms the generated audio is our data, and
  Google claims no ownership and sets no limits on publishing (checked
  2026-12-21). The terms do forbid *us* from using the output to train a
  competing speech model.
- **Text in the frames** is rendered with the desk's system fonts (Adwaita Sans
  and Mono); no font ships here.
- **Painted plates** (`ep1/plates/`) were generated by GPT-6.3 Astra with
  OpenAI's image tool from our storyboard and directions; they are not
  hand-drawn. Under OpenAI's terms the output belongs to us; we dedicate any
  rights we hold in it to CC0 1.0, and third-party rights are unaffected.
  `ep1/plates/PROMPTS.md` records the exact prompt, date and tool for every
  plate.
- **Everything else** (the storyboard drawings, sound, music, scripts) is our
  own work.

The films are assets of the mixart releases
[the-worm-ep1-2026-12-21](https://github.com/mixviu/mixart/releases/tag/the-worm-ep1-2026-12-21)
(the 4K animatic) and
[the-worm-ep1-painted-pilot-2026-12-21](https://github.com/mixviu/mixart/releases/tag/the-worm-ep1-painted-pilot-2026-12-21)
(the 720p painted pilot) and
[the-worm-ep1-painted-2026-12-21](https://github.com/mixviu/mixart/releases/tag/the-worm-ep1-painted-2026-12-21)
(the 720p painted cut); check them against each release's `SHA256SUMS`.
