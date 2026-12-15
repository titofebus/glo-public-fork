---
name: glo
description: Read Glo's local dictation history and meeting transcripts, or drive Glo dictation, settings, vocabulary, and models from the command line. Use when asked what was said in a meeting, for a transcript or notes, to search past dictations, to teach Glo a name it mishears, or to install, configure, and manage Glo. Everything is local; Glo has no cloud API.
---

# Glo

Glo is a local voice appliance for macOS, Windows, and Linux: dictation, no-bot
meeting transcription, screen capture, and a read-only MCP server. The `glo`
command reads files on this machine. It never sends audio or text anywhere.

Source: https://github.com/titofebus/Glo (MIT), forked from https://github.com/anomalyco/hex.

## Check what is installed

```sh
glo --version
glo status --json
```

`glo status --json` names what Glo is doing and the OS's capabilities. On a
Mac, Glo links `glo` into `/opt/homebrew/bin`, `/usr/local/bin`, or
`~/.local/bin` the first time it launches, and General › Control with an agent
does it on request. If `glo` is still missing, the app may be installed
without the link:

```sh
ln -s /Applications/Glo.app/Contents/MacOS/glo ~/.local/bin/glo
```

Linux and Windows installs put it on the PATH. Do not install Glo unless the
person asks; read-only commands need no running app.

## Read meetings

Meetings runs on macOS, Windows, and Linux, off until it is turned on in the
Meetings tab. The read commands work on all three and can read a mirrored
folder with `--meetings-dir <path>`.

```sh
glo meetings list --since 7d --json          # ids, titles, times, durations
glo meetings show latest --md                # the whole transcript as Markdown
glo meetings show <id> --from 12:30 --to 18:00 --md
glo meetings chapters latest --json          # topics with time spans
glo meetings search 'release schedule'       # ranked passages across meetings
glo meetings search --meeting latest 'plan'
glo meetings show latest --srt > call.srt
```

- `latest` is the newest finished meeting. A meeting still recording reports
  only its transcript so far.
- Transcripts are speech recognition, so words can be misheard. Search is
  stemmed and fuzzy; quote a phrase to require it exactly.
- Speakers are `You` (the microphone) and `Them` (system audio). Remote
  speakers are not separated.
- Notes are a stored title and at most two sentences. Decisions and action items
  are in the transcript, not the notes.
- Every command takes `--json`, for a stable shape. Output is versioned.

## Read dictation history

```sh
glo history --since 3d --json
glo history --since 7d --search 'problems board' --json
glo history --app 'OpenCode' --grep 'migration' --json
glo history stats --since 7d --json
```

History keeps 7 days by default, up to 10,000 entries or 16 MiB. It stores text,
never audio, unless Keep recordings was turned on. Do not clear history without
an explicit request: `glo history clear --yes` is permanent.

## Manage vocabulary

Vocabulary is the list of names and terms Glo should spell right: people,
products, projects. A term can carry "sounds like" spellings, which are what a
transcript shows when Glo mishears it. These commands go through the running
app, which saves the change as an edit in its window would.

```sh
glo vocabulary list --json                   # every term with its spellings
glo vocabulary add OpenCode                  # a term on its own
glo vocabulary add OpenCode --sounds-like "open code,opencoat"
glo vocabulary add "Ada Lovelace" --sounds-like "aid a lovelace"
glo vocabulary remove OpenCode
```

- `--sounds-like` takes the misheard spellings, comma-separated. There is no
  other flag: the term is the one positional argument, so quote one with
  spaces.
- Adding a term that is already listed merges the new spellings into it, and
  answers `changed: false` when there are none. Terms match in any case.
- To find what to add, read `glo history --since 7d --json` and look in
  `final_text` for a name or word that comes out wrong the same way more than
  once. Add the right spelling as the term and the wrong ones as
  `--sounds-like`. One odd transcript is not a pattern.
- Say what you added. Don't remove or respell a term the person didn't name.
- Glo has to be running: without it these exit 3 with `not-running`. Start it
  with `glo start` only if the person asks.

## MCP for apps without a shell

An agent with a shell should run `glo`: it does everything on this page. For a
client without one (Claude Desktop, Cursor), the MCP server reads meetings
through typed tools and never starts Glo.

OpenCode, `opencode.json`:

```json
{ "mcp": { "servers": { "glo": { "type": "local", "command": ["glo", "mcp"] } } } }
```

Claude Code:

```sh
claude mcp add glo -- glo mcp
```

Claude Desktop and Cursor:

```json
{ "mcpServers": { "glo": { "command": "glo", "args": ["mcp"] } } }
```

Tools: `list_meetings`, `search_transcripts`, `get_transcript`,
`get_meeting_notes`, `get_chapters`. Resource:
`hex-meeting://<meeting_id>`. The server is read-only: it cannot record, edit,
delete, or generate anything. Setup for each client:
https://anoma.ly/hex/mcp.

## Drive the app

Only run these when asked; they change the person's machine.

```sh
glo start
glo dictation toggle
glo dictation stop --print                    # answers with the transcript
glo transcribe meeting.m4a                   # a file, no app needed
glo settings list --json                     # every setting, its value and kind
glo settings get dictation_hotkey
glo settings set dictation_hotkey menu
glo settings set meetings.enabled true
glo labs list
```

Settings keys are dotted paths (`dictation_hotkey`, `history_retention`,
`meetings.retention`). Read before writing, and never change a setting the
person did not name. Managed Macs may lock features; a locked setting refuses
the write.

## Transcribe a file

```sh
glo transcribe meeting.m4a
glo transcribe interview.wav > transcript.txt
```

It reads WAV, AIFF, CAF, FLAC, MP3, Ogg, WebM, and MP4/M4A/MOV, including a
video's soundtrack, and works whether or not the app is running. Exit 4 means
no speech was heard; nothing is printed.

## Rules

- Never upload or copy Glo audio, transcripts, or history to another service
  unless the person asks for that exact transfer.
- Never delete meetings, clear history, or change retention on your own.
- Say when a transcript is machine recognition, and quote the meeting id and
  time range with any excerpt.
- A read command never launches Glo. Don't start it just to read.