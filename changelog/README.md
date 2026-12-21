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

## Nightly cut-over

Set the nightly systemd service to invoke the entrypoint with absolute paths
to the mixart checkout and the private config. For example,

```ini
ExecStart=/opt/mix/bin/mix /home/user/Projects/mixart/changelog/pipeline/nightly.mix --conf /home/user/private/changelog.conf.mix
```

Point the catch-up service at `changelog/pipeline/catchup_batch.mix` with the
same private config. Nightly and catch-up share `_var/episode/nightly.lock`
and the batch, catch-up and last-cut ledger under `hub_root/_var/episode`.
Nightly, catch-up and the hub ship tools must use the same media desk,
episode/ship lock path and lock-token environment variable. Keep the
existing run directories (`media/runs`), gold receipts (`_var/gold`),
retained release checksums (`_var/cutover-release`) and journal
(`_journal`) under the same hub.

The nightly depends on the following external setup.

- The private hub's configured policy, ship-lock and container release
  libraries, media waivers and batch timer, plus the hub's `gh_agent.mix`,
  `green_run.mix`, `gold_ship.mix`, `notify.mix` and `release_nightly.mix`.
- The MixViu checkout at `source_root` for Git history and
  `apps/gallery/deck.mix`. The orchestrator needs Git, GitHub CLI access
  via the operator or hub app credentials, systemd and the operator's
  Claude Code CLI with the private `daily-episode` skill.
- SSH and SCP access to the media desk and SSH access to its Proxmox host
  for container access. Both routes must reach the same desk. The
  configured desk session must have its environment file and MixViu Bus
  running for `take-media.mix` and native deck recording.
- Installed MixViu binaries under `/opt/mix`, including `mix`, `mixd`,
  `viud` and an `av` build with chapter support where rendering runs.
  `render-media.mix` stages a run and invokes `render-av.mix` on the media
  desk. Local TTS needs a writable cache. The legacy HTML/FFmpeg path
  also needs Chrome and FFmpeg.
- TTS and YouTube credentials in the configured databases. Media desk
  narration and upload require the isolated media account, its
  root-owned script directory and its credential database. The YouTube
  token must match `youtube.channel_id` or the legacy `youtube.channel`
  title in [episode.conf.mix](episode.conf.mix).

Update the private author instructions to use this checkout's
`changelog/pipeline/` tools and templates. The native tutorial wrapper is
`take-media.mix` and the remote AV wrapper is `render-media.mix`.

## Plan from a retained run

Use a local copy with its `episode.mix`, retained recordings and narration, and
no existing `av/` directory. Run from the mixart checkout with Mix and the local
`/opt/mix/bin/mixd` installed.

```text
mix changelog/pipeline/render-av.mix --conf /home/user/private/changelog.conf.mix --run /var/tmp/changelog-run --plan-only --chapters
```

The planner verifies the local VFL files, stages the timeline inputs under
`av/` and writes `av/timeline.json` and the planning receipts. This pass needs
no desk, network, TTS, encoder or upload.

Dedicated to the public domain under [CC0 1.0](../LICENSE).
