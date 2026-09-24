# disaity-bot

The Emilia + Rem Discord bot, built on the [disaity](https://github.com/AhmedEhab-SG/disaity) framework.

## Setup

```bash
cp .env.example .env    # then fill in CLIENT_TOKEN and CLIENT_TOKEN_ALT
cargo run --release
```

| Variable | Required | Purpose |
|----------|----------|---------|
| `CLIENT_TOKEN` | yes | token for the Emilia persona |
| `CLIENT_TOKEN_ALT` | yes | token for the Rem persona |
| `GEMINI_API_KEY` | no | enables the `ask` chat command |
| `DB_PATH` | no | directory for the per-persona SQLite files |

## Framework dependency

`Cargo.toml` currently points at a local checkout:

```toml
disaity = { version = "0.4.0", path = "../disaity/crates/disaity" }
```

That expects the framework cloned next to this repo. Once `disaity` is on
crates.io, drop the `path` key and the version alone is enough.

## FFmpeg and yt-dlp

Resolved at startup, and the choice is printed:

```
✅ ffmpeg (system) → /usr/bin/ffmpeg
✅ yt-dlp (system) → /usr/bin/yt-dlp
```

`system` means a copy on your `PATH` was used. If none is found, pinned builds
are downloaded into `bin/` here. To force the pinned builds over your system
ones, drop them at `bin/engines/media/ffmpeg` and
`bin/providers/youtube/yt-dlp` — a bundled copy always wins over `PATH`.
