# Nightly MixViu changelog

The pipeline gathers merged changes and the gold used for demos, builds the
episode deck, records tutorial takes, synthesises narration, and plans and
renders the episode with MixViu’s `av`. The episode driver verifies the render
and uploads it to the channel and playlist in `episode.conf.mix`. Published
outputs use AVIF for stills, Opus for audio and AV1/Opus WebM for video.

## Configuration

Copy [conf.example.mix](conf.example.mix) to a private file outside the checkout
and fill in the settings for your installation. It is a plain Mix data map.
It holds host roles, operational paths, database paths and credential record
names. Credential values live in the configured databases. `hub_root` points
to the private hub checkout for operational state and tools. Episode settings,
templates, tutorials and the lexicon are resolved from this checkout.

Pass `--conf FILE` or set `MIXART_CHANGELOG_CONF` to the file’s path. The command
line takes precedence and local child processes inherit the selected path. The
media service stages only the database path and record names its isolated
account needs.

## Plan from a retained run

Use a local copy with its `episode.mix`, retained recordings and narration, and
no existing `av/` directory. Run from the mixart checkout with Mix and the local
`/opt/mix/bin/mixd` installed.

```text
mix changelog/pipeline/render-av.mix --conf /home/user/private/changelog.conf.mix --run /var/tmp/changelog-run --plan-only
```

The planner verifies the local VFL files, stages the timeline inputs under
`av/` and writes `av/timeline.json` and the planning receipts. This pass needs
no desk, network, TTS, encoder or upload.

Dedicated to the public domain under [CC0 1.0](../LICENSE).
