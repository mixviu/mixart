# Lemnos

The Cyclopes of Lemnos: one scripted world on a forge island, starring
Ailien, the MixViu mascot. It will become its own short animated story.
Until then, this folder is its public notebook of **spikes**: small tests,
each answering one yes/no question, each with the Mix scripts that made it and
an `ai.txt` telling an AI agent how to make it again.

Every shot is a Mix script driving EffectCraft (a Craft app that MixViu
installs and verifies for you) over MCP. The script is the screenplay: every
light, keyframe and expression is readable text. Start with
[ai.txt](ai.txt) for the method, setup and pitfalls.

| Spike | Question | Video |
|---|---|---|
| [005](spikes/005-changelog-topics/ai.txt) | Can animated topic cards be spliced into a real changelog episode? | [webm](https://github.com/mixviu/mixart/releases/download/lemnos-spikes-2026-12-17/005-changelog-topics.webm) |
| [004](spikes/004-changelog-card/ai.txt) | Can a changelog title card be made from data, encoded by MixViu's own av? | [webm](https://github.com/mixviu/mixart/releases/download/lemnos-spikes-2026-12-17/004-changelog-card.webm) |
| [003](spikes/003-first-strike/ai.txt) | Can synthesised sound drive the picture, in one WebM? | [webm](https://github.com/mixviu/mixart/releases/download/lemnos-spikes-2026-12-17/003-first-strike.webm) |
| [002](spikes/002-forge-wakes/ai.txt) | Does the forge wake: Ailien in 3D, fire, embers, fog, depth of field? | [webm](https://github.com/mixviu/mixart/releases/download/lemnos-spikes-2026-12-17/002-forge-wakes.webm) |
| [001](spikes/001-effectcraft-fox/ai.txt) | A skinned character, a camera move and a caption at 4K | not here (third-party model) |

[feed.json](feed.json) has every spike in full: question, how-to, log,
measurements and files. [report/](report/index.html) is the plan behind them.

## Formats

MixViu's native media formats, all royalty free: **AVIF** for images, **Opus**
for audio and **AV1 with Opus in WebM** for video. Posters here are AVIF,
sounds Opus, and the videos (too big for git) are assets of the mixart release
[lemnos-spikes-2026-12-17](https://github.com/mixviu/mixart/releases/tag/lemnos-spikes-2026-12-17),
checked by its `SHA256SUMS`.

## Licence

CC0 1.0, like everything in mixart. Spike 001 used the Khronos glTF sample
Fox, which is partly CC BY 4.0, so its model, poster and video are not
included; its ai.txt says where to fetch the model to rebuild it.
