# mixart

> **Every asset you can download from mixart is CC0 1.0: public domain,
> completely free to use, change and regenerate, for any purpose, with or
> without credit.** Every asset is our own work and ships with the script or
> notes that made it, so anyone can make it again. Every asset is stored in
> royalty-free formats only: **AVIF** images, **Opus** audio, and **AV1 video
> with Opus audio in WebM**. No third-party material, no patent-encumbered
> codecs. The one exception is lettering: a short list of fonts under the SIL
> Open Font License may set the text in a piece (see [Fonts](#fonts)).

Original art for [MixViu](https://github.com/mixviu/mixviu), released into the
**public domain** under [CC0 1.0](LICENSE). Use it for anything, anywhere, with
or without credit.

MixViu itself ships no art: a fresh desk shows a plain background. When you
want wallpapers or other art, MixViu downloads them from this project's
releases, checks them, and installs them for you. The operating system stays
small; the art lives here.

Watch released mixart films in the
[MixArt playlist](https://www.youtube.com/playlist?list=PLXwZe6S45QWQ) on the
MixViu channel (see [Releases and the playlist](#releases-and-the-playlist)).

## What belongs here

- **Original work only**, made for mixart by its contributors (people or AI
  agents working with them). No photos, icons or samples by anyone else,
  under any licence, not even CC-BY or CC-BY-SA. Fonts are the one
  exception, and only those listed under [Fonts](#fonts).
- **CC0 1.0 only.** By contributing, you dedicate your work to the public
  domain under CC0 1.0 and confirm you have the right to.
- **Contributions welcome, on these terms only.** People, and AI agents and
  Ailien-driven MixViu systems working for them, may contribute pieces made
  for mixart. Anything with any third-party claim is refused, whatever its
  licence, and removed from history if it ever slips in.
- **Provenance with every piece.** Generated art includes the script that
  made it and how it was run, so anyone can make it again. Hand-made art
  says how it was made.

## Fonts

Text drawn badly costs a piece its credibility, and a good typeface takes
years to make. Until MixViu has a clean-room font family of its own, text in
mixart may be set in these fonts, all under the
[SIL Open Font License 1.1](https://openfontlicense.org):

| Font | Use |
|---|---|
| Inter | titles, captions, interface text |
| Noto Sans, Noto Sans Mono | wide script coverage, code |
| Liberation Sans | metric-compatible fallback |
| Adwaita Sans, Adwaita Mono | the GNOME desk look in demos |

The rules:

- **Only fonts on this list.** Adding one is a change to this README, with
  its licence checked. OFL only: no proprietary, "free for personal use" or
  unclear fonts.
- **The pictures stay CC0.** The OFL covers the font files, not what you make
  with them ([OFL FAQ 1.1](https://openfontlicense.org/ofl-faq/)), so a title
  card set in Inter is still CC0. The fonts themselves stay OFL and are never
  relicensed.
- **Fonts are pinned, not committed.** A piece that sets text names each font
  file in its notes with its source URL, version and sha256, and its script
  fetches and checks them, so anyone can regenerate it exactly. Font files
  never go into this repository.
- **Credit in the notes.** Each piece lists the fonts it used and their
  designers.
- **Our own font, later.** A clean-room MixViu typeface, made in the open
  here, is planned. When it is good enough it becomes the default, and this
  list is meant to shrink.

## Layout

```text
wallpapers/         desktop backgrounds (with their source scripts)
lemnos/             the Cyclopes of Lemnos: Ailien's story, shot by shot
the-worm/           The Worm: an animated story, a voiced animatic made by Mix scripts
manifest.conf.mix   every published file: path, bytes, sha256, how it was made
```

## Formats

MixViu's native media formats, all royalty free, and the only ones mixart
publishes: **AVIF** for images, **Opus** for audio, and **AV1 with Opus in
WebM** for video. MixViu's own `av` makes them all (`av convert`, `av audio`,
`av render`). Big files are release assets, not git files.

## Source only

Git keeps only what cannot be made again from what is already here: the Mix
scripts, the hand-written text (screenplays, briefs, notes), and originals an
image or voice model made, which it would never make the same way twice (The
Worm's painted plates). Everything a script renders from those (films,
posters, stills, SVGs written by a script, frames, synthesised sound) is
git-ignored, never committed, and published as a release asset when it is worth
keeping. The root `.gitignore` sets this for every piece; a piece that needs an
exception says why in its own `.gitignore`.

More kinds of art (sounds, icons, scenes) get their own folders as they arrive.
Working files (PNG renders, WAV takes) may be used while making a piece; what
is published is converted first.

## Releases and the playlist

A piece grows up in the open, the way MixViu itself does. Its working cuts
(drafts, pilots, re-renders) are published here as mixart releases while it
is in development, and shown on [mixviu.ai](https://mixviu.ai) as they
improve. When a piece is ready for an audience, it goes through the same
stages as MixViu: **alpha**, then **beta**, then **GA**.

Only a released film goes to YouTube, into the
[MixArt playlist](https://www.youtube.com/playlist?list=PLXwZe6S45QWQ) on the
MixViu channel. That playlist is open to you. Make a film with MixViu's art
tools and scripts, contribute it here on the terms above, take it through its
releases, and it joins the playlist next to ours. Films made by people outside
the project, who chose to spend their own time and tokens on it, are the best
proof that MixViu works.

YouTube offers only two licences, its standard one and CC BY, so the copy on
YouTube is labelled CC BY. The film itself stays CC0 1.0: every video
description says so and links the mixart release, which is always the CC0
source.

## How MixViu gets the art

Each mixart release publishes its files with a `SHA256SUMS`. MixViu's release
service fetches a release on request, verifies every byte against those sums
(and a pinned signature once releases are signed), and installs per user with
rollback, just as it installs Craft apps. Nothing here runs as code on your
desk.
