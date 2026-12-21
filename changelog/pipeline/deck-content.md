`build.mix` and `native-deck.mix prepare` generate `deck.json` with
`deck-structure.mix`, using the episode HTML and narration plan. Preparation
then audits the saved structure and card content before checking the recording
cache. HTML and all compiler modules join the take signature.

From the mixart checkout, generate a deck and audit it with:

```text
mix changelog/pipeline/deck-structure.mix --conf /home/user/private/changelog.conf.mix RUN
mix changelog/pipeline/deck-structure.mix --conf /home/user/private/changelog.conf.mix RUN MIXVIU_SOURCE audit
mix changelog/pipeline/deck-content.mix --conf /home/user/private/changelog.conf.mix RUN MIXVIU_SOURCE audit
```

The structure stage needs `episode.mix`, `deck.html` and its relative assets;
no older native envelope is needed. The content-only utility still accepts an
existing envelope. The source checkout supplies the merged #240 Mix
constructors in `apps/gallery/deck.mix`. The source argument defaults to the
`MIXVIU_SOURCE` environment variable, then `source_root` from the private
config. Both audit commands read the generated `deck.json`.

Sections associate with native slides by id; content conversion never branches
on an id. Cards pair in document/tree order. Their paragraphs, lists, code lines
and syntax spans, highlight bands, flows, tables, statistics and captions come
from HTML classes and structure. Table headings/rules use `compact_table`;
comparison captions use muted colour and baseline placement. Explicitly authored
top rows opt into `cross_align:start`.

The compiler recognises the nightly class patterns: `tight` column/card grids,
`groups5` overview grids with found chips, weighted `row`/`card col` layouts,
kickers/PR pills, topic cards and centred closing cards. Header text, pill
colours, card content, column weights and build visibility come from HTML;
rail labels/brand come from its declarative `window.DECK` data. Episode data
supplies scene order, beat counts and the opening sting. No scene id selects a
layout. Unknown patterns fail closed; this is not an arbitrary CSS engine.

Frame constants follow #240's measured round-2/round-12 composition: root
70/64, body inset 26 and height 792, tight card 23/17, full card 33/29,
overview card 18/14. Structural audit independently checks the frame contract,
card count, class-derived grid shape and header/rail/footer presence, then
compares saved topology, ports and text/spans to a fresh HTML compilation.
It rejects an old envelope even when its text is complete.

`content-audit.json` records source/native text for every card. Audit mode reads
the saved scene through its child references, including rendered span text.
It rejects condensation, missing/reordered text and case changes in code/body
text; CSS heading/stat-label capitalisation and whitespace are normalised.
Missing/duplicate card-bearing sections, card-count drift, unsupported content
or unknown entities fail closed. Conversion publishes `deck.json` only after
its audit passes. A separate audit permits checking a downstream mutation.

For future nights, keep `deck-evidence/`: native `deck.json`, episode/source
snapshots, relative assets, audit receipts and Chrome samples with timestamps,
frame indices and SHA256 hashes. `build.mix` retains the last frame before
each next beat and the final frame for animated scenes; still decks keep each
build PNG. `prune.mix` leaves this directory intact. Native-only runs cannot
invent Chrome references: run the existing comparison path when those are
needed. No historical 22 November frames can be recovered by this change.

Regression checks (use a fresh output directory):

```text
MIXART_CHANGELOG_CONF=/home/user/private/changelog.conf.mix mix changelog/pipeline/tests/check-deck.mix EPISODE MIXVIU_SOURCE OUT
```

They reject old envelopes and changed frames, grids, headers, rails, footers
and body text, check idempotence, and rename all section ids without changing
scene geometry.
