# Glo

Glo records meetings, saves transcripts and summaries locally, and provides voice
dictation and screen capture.

After setup, Glo opens to **Meetings**. Start a recording from that page or open
**Meetings…** from the Mac menu bar. On macOS, grant System Audio Recording to
include the other participants in the transcript.

On a fresh profile, Glo records detected Google Meet calls automatically and
asks before recording other detected calls. It keeps recordings and transcripts
on this device until you delete them. On supported Macs, Apple Intelligence
creates summaries locally when it is available.

## How it works

- on macOS, tap Right Command to start dictation and tap it again to finish
- Glo transcribes on your device and pastes into whatever app you're in
- setup downloads a speech model for local transcription
- experimental features live in Labs, at the bottom of the sidebar

## What it does

- use the dictation shortcut to start and stop, or choose Hold in Settings
- the text lands at the cursor in whatever app you're in
- Option-Shift-V pastes the last dictation again (Ctrl-Alt-V on Windows and Linux)
- History keeps your dictations, searchable, for 7 days by default
- Output runs every dictation through steps you choose (word replacements,
  built-in cleanups, your own scripts, an optional OpenCode rewrite), with
  different steps per app or website
- Vocabulary is one list of names Glo should know; Whisper and Qwen3-ASR read
  it while transcribing, Parakeet models read it with Labs › Vocabulary help
  on, and the OpenCode rewrite uses it
- Annotate records the screen while you draw and talk, on macOS, Linux and
  Windows (GNOME Wayland needs Labs › Annotate on GNOME)
- an authenticated local API and the [TypeScript SDK](sdk/typescript/README.md)
  transcribe with the same model, for your own tools

Output and History:

<img src="docs/images/output.png" width="600" alt="Glo output: the steps every dictation runs, a Try box, and different steps per app">

<img src="docs/images/history.png" width="600" alt="Glo history: past dictations, a search field, and one entry's raw transcript, app, processing and model">

## Speech models

Glo starts with Whisper Large V3 Turbo in English. It uses the same local model
for meetings and dictation.

Settings' picker offers more, among others:

- Parakeet v3: 25 European languages, and it hears which one you speak
- Cohere Transcribe 2: the fewest wrong words, in 14 languages, with auto-detect and word timing
- Whisper large-v3-turbo: almost any language, and it reads your vocabulary
- Qwen3-ASR 0.6B: Chinese and 29 more, and it reads your vocabulary
- Nemotron 3.5 ASR: writes while you talk, in 27 languages
- Granite Speech 5.0: IBM's model, seven languages, with punctuation
- one-language models: ivrit.ai Whisper for Hebrew, GigaAM v3 for Russian,
  NB-Whisper for Norwegian, KB-Whisper for Swedish, QwenCleo-ASR for Egyptian
  Arabic
- more English models: Parakeet v2 and Underdog Bark 3.0

Add a GGUF model of your own with "Add model file…" in the picker.

## Build Glo on macOS

Use Xcode and the current stable Rust toolchain. From this checkout, run:

```sh
scripts/build-glo-app.sh
```

The local build is `target/app/Glo.app`. Its executable is `Contents/MacOS/glo`.
Glo uses its own macOS bundle ID, `glo://` links, and
`~/Library/Application Support/glo` profile. Signing is local to this build,
and updates come from rebuilding the fork.

Glo is a Gloam companion and a fork of [Hex](https://github.com/anomalyco/hex).
The `upstream` remote tracks Hex. To bring in upstream changes, start from a
clean Glo working tree, run `git fetch upstream`, then merge `upstream/dev`
into the Glo branch. Rebuild Glo after the merge.

## Command line

`glo transcribe meeting.m4a` prints a recording's transcript, whether or not
the app is running. It reads WAV, AIFF, CAF, FLAC, MP3, AAC, Ogg, WebM, MKV, and
MP4/M4A/MOV, including a video's soundtrack. The same `glo` controls the
running app (`glo status`, `glo dictation`, `glo settings`); see
[`docs/cli.md`](docs/cli.md).

The CLI is inside Glo.app. Run it directly or put it on your `PATH` after placing
the app in Applications:

```sh
ln -s /Applications/Glo.app/Contents/MacOS/glo ~/.local/bin/glo
```

## MCP server

Glo includes a built-in local Model Context Protocol (MCP) server. `glo mcp`
speaks MCP over stdio and serves the meetings Glo recorded on this machine,
read-only. It runs against Glo's local data without launching the app, needs no
API key, and sends no audio or text anywhere. Its tools are:

- `list_meetings`: recorded meetings, newest first
- `search_transcripts`: stemmed, fuzzy, BM25-ranked search over transcripts and notes
- `get_transcript`: a meeting as You/Them turns, optionally one time range or speaker
- `get_meeting_notes`: the stored title and summary, when there is one
- `get_chapters`: the topics a meeting moved through, when it has chapters

Each meeting is also a `hex-meeting://<meeting_id>` resource holding its
metadata, notes, and transcript as Markdown. Point an MCP client at it:

```json
{
  "mcpServers": {
    "glo": { "command": "glo", "args": ["mcp"] }
  }
}
```

The tools share their queries with `glo meetings`; see
[`docs/transcript-cli.md`](docs/transcript-cli.md) and
[anoma.ly/hex/mcp](https://anoma.ly/hex/mcp).

The [upstream reference](docs/README.md) covers shared behavior and compatibility formats.

MIT licensed.
