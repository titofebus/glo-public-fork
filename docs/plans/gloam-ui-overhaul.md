# Glo UI overhaul

Glo is Gloam's desktop companion for meetings. The overhaul gives Glo the
same visual language as Gloam and puts recording, transcripts, and summaries
at the center of the desktop experience. Hex remains the maintained base for
recording, transcription, storage, settings, and platform behavior.

The rollout covers the shared macOS, Windows, and Linux interface, including
onboarding, overlays, and system icons. Audit the existing iOS and Android
surfaces separately and use the same design reference for their follow-up
work. Gloam uploads and links between meetings, events, and clients remain a
separate integration.

## Sources and ownership

| Area | Source and implementation |
| --- | --- |
| Color | Use only Gloam's palette from `styles/globals.css`. Map its light and dark semantic colors to a Glo-owned Rune theme. Pin the source revision and carry over Gloam's treatments for interactive and status states. |
| Icons | Use Gloam's `components/shared/icons.tsx` and its pinned Solar icon source. Use Bold for navigation and feature icons and Linear for compact controls. Bundle the glyphs Glo uses with their source revision and notices. |
| Brand mark | Use `GloamLogoMarkComponent` from Gloam's `components/shared/icons.tsx`, the standalone symbol also used in the website favicon. Use this as Glo's product mark. Keep the app name as text where a label is needed. |
| Mascot | Reuse Gloam's Glo AI character catalog from `lib/constants/glo-mascots.ts` and artwork from `public/mascots/`. The account preference is `gloMascotId`. Keep the same IDs, default, and artwork attribution. |
| Layout and components | Reuse `rune-kit`, `Paint` in [`controls.rs`](../../src/rune_ui/controls.rs), and existing list, dialog, and form primitives. Keep Glo's visual choices in a shared theme and icon module. Add a pane-specific component only when a shared component cannot serve the design. |
| Behavior | Keep existing UI actions and host interfaces. The Meetings UI continues to use the requests in [`meetings.rs`](../../src/rune_ui/meetings.rs) and the existing meeting engine. Preserve settings keys, bundle identity, local data paths, file formats, and deep links. |
| System assets | Derive Glo's app icon, menu bar, tray, and installer artwork from the standalone mark. Use provider labels or approved monochrome symbols where an integration needs identification. |

The new theme starts from the supported Rune kit and maps Gloam's colors at
the boundary where `Paint` receives that kit. Audit the places that read the
upstream palette directly, including window chrome and meeting and capture
overlays. Use named values for surfaces, text, borders, focus, actions, and
status. Preserve the kit's keyboard behavior and motion support. Keep the
Rune dependency pin and Git history usable with Hex's normal update path.

Gloam's primary button is charcoal `#151514` in light mode and olive
`#646e52` in dark mode. Light surfaces use cream `#f0eee6` and its related
fills. Dark surfaces use Gloam's near-black canvas and raised neutrals.
Terracotta `#d97757` carries destructive emphasis. Lavender `#cccadc` and
pastel teal `#bcd1ca` are surface accents. Use the theme's readable text and
icon colors for labels on those surfaces. Recording has a visible label,
timer, or glyph so its state stays clear without color.

Apply the Gloam palette to every Glo-drawn surface, overlay, illustration,
and product asset. Use Gloam's defined fills, focus colors, and state
treatments through named theme tokens. Audit inherited Rune colors and direct
color values, including in SVGs, gradients, and shader effects. Use Gloam's
existing mascot artwork as shipped. For provider graphics, use a monochrome
mark drawn with an appropriate Gloam token or show the provider name.

## Brand mark and mascot

- Replace Hex's brand marks across the app, including the app icon, splash
  and setup screens, onboarding progress and completion, menu bar and tray,
  and installer assets. Hex's current completion screen draws a
  [three-hexagon logo](../../src/rune_ui/onboarding_kit/landing.rs#L238).
  Keep the progress indicator's accessible value and preserve clear idle
  and recording variants when replacing its artwork.
- Use the chosen Glo AI character in onboarding and the desktop surfaces
  that benefit from a mascot. Gloam already offers Panda, Fox, Otter, Owl,
  and Bunny under **Profile → Glo AI character**. Panda is the default.
  Show the same character wherever Glo displays the mascot. Keep mascot
  selection optional during setup and accessible from Settings afterward.
- For a local desktop profile, save the catalog choice through the existing
  settings path. When Glo has a linked Gloam account, read that account's
  existing choice through the supported profile integration. Keep the local
  flow usable offline. Resolve a missing or unknown choice to Panda, and
  show the standalone mark if the artwork is unavailable. Use a static pose
  where motion is reduced. Keep preference sync separate from meeting uploads.
- Verify the mark at native icon sizes and the mascot in both themes. Test
  an existing choice, the default, a changed choice after relaunch, and
  unavailable artwork. When account sync ships, also test sign-out and
  account switching so a signed-in preference applies to the right profile.

## Delivery order

### 1. Inventory and baseline

- Capture the current desktop UI in light and dark, including the main
  panes, onboarding, search, permission states, and the recording controls.
- Make a surface inventory with a source location, current icon and color
  owner, Gloam replacement, applicable platforms, and verification method.
  Include direct kit references, raw colors, brand marks, bespoke SVGs, and
  OS assets.
- Record the Glo and Hex revisions, the baseline checks, and any existing
  failures. Capture test and screenshot evidence without using personal
  meetings or settings.

**Exit:** Every Glo-owned desktop surface has an owner and a verification
path. Existing failures have a baseline result.

### 2. Theme and icon foundation

- Map Gloam's semantic colors to the Rune palette for the main window and
  overlays. Cover hover, selected, focus, disabled, loading, and destructive
  states. Keep Gloam's light and dark primary button treatments.
- Create shared icon names by role, such as Meetings, Search, Record, and
  Stop. Match the same role to the same icon across surfaces. Audit icon
  shapes at small sizes and use theme-aware fills for every part of a glyph.
- Exercise the mapping on Meetings and navigation. Map the remaining
  consumers in the subsequent stages so each change can be reviewed against
  its own screenshots and behavior checks.

**Exit:** The theme and glyphs render in both appearances through the normal
desktop UI, using the existing component and action interfaces.

### 3. Meetings from setup to saved transcript

- Keep Meetings first after setup and accessible from the main navigation
  and Mac menu bar. Design the page around starting a recording and finding
  previous meetings. Keep recording controls visible while a call runs.
- Make each saved meeting easy to scan. Show its title, time, and processing
  status in the list. Make the summary and transcript easy to reach from the
  selected meeting. Keep the existing search, copy, export, rename, tags,
  and deletion actions where supported.
- Cover fresh install, permissions missing, no meetings, detected call,
  recording, paused or muted where supported, processing, completed, summary
  unavailable, failure, and retry where available. Keep the MacBook defaults
  for a fresh install and preserve a returning user's saved choices.
- Confirm that manual recording, Google Meet automatic recording, and the
  prompt for other supported calls reach the same existing workflow from the
  redesigned UI. Use a controlled call with test participants for live
  verification.

**Exit:** A new user can finish onboarding, reach Meetings, record a test
call, and reopen the saved transcript after relaunch. Capture permission,
transcription, local retention, and summary availability all show accurate
states. Verify automatic Google Meet detection on a real test call in
addition to fixtures.

### 4. Roll out across the desktop

| Surface | What to cover |
| --- | --- |
| App shell | Sidebar, headers, active selections, settings search, dialogs, popovers, menu actions, and keyboard navigation. |
| Feature panes | General, Output, Modes, History, Annotate, Voice Filter, Labs, What's New, and conditional panes where available. |
| Onboarding and setup | Model download and errors, microphone and accessibility setup, permission recovery, progress, optional mascot choice, completion, and the handoff into Meetings. |
| Overlays and pickers | Meeting offer and recording pill, dictation HUD and live text, paste and model pickers, Annotate and capture controls, and notification states. Check overlays over light and dark content. |
| App and system icons | Standalone Gloam mark for the macOS app icon and idle/recording menu bar templates, Windows and Linux tray assets, app switchers, and icons used by supported packaging. Test normal and small sizes and preserve native menu conventions. |

**Exit:** Every item from the desktop inventory is verified in the new
theme or documented as drawing a system-owned visual. Glo's own branding
uses only the standalone Gloam mark, and its colors come from Gloam.
Backfill shared primitives when repeated updates expose a missing token or
icon role.

### 5. Validate the rollout and the next Hex update

- Run the applicable project checks and compare Linux goldens under
  [`tests/golden/`](../../tests/golden). Start with the existing
  [`scripts/snap-set.sh`](../../scripts/snap-set.sh), named fixture scenes,
  and `scripts/check rune_ui`. For intended visual changes, inspect and
  update the affected goldens in the same change. Use the existing focused
  meeting, settings, accessibility, translation, and platform tests for
  behavior. Record any check blocked by the baseline.
- Verify light and dark themes, narrow windows, supported display scaling,
  long translated labels, keyboard focus, screen reader labels, and reduced
  motion. Target at least 4.5:1 for normal text and 3:1 for meaningful
  control edges, icons, and focus outlines against adjacent colors. Compare
  screenshot evidence for each changed surface.
- Compare the app's theme values with the pinned Gloam palette. Audit
  direct colors and inherited defaults in overlays, controls, and assets.
  Treat any Glo-drawn color outside Gloam's tokens or existing artwork as a
  defect before sign-off.
- Use a fresh profile and an older Glo profile. Check onboarding, menu or
  tray launch, manual Start and Stop, transcript and summary access, model
  and shortcut settings, search, and reopening saved work. On macOS, check
  the signed local bundle and the Google Meet test call. On Windows and
  Linux, verify the platform's actual window, overlay, and tray behavior.
  Report platform and live checks separately from fixture passes.
- On a clean integration branch, run `git fetch upstream` and
  `git merge upstream/dev`. Build with the visual changes present and rerun
  the representative screens and workflow. For a useful rehearsal, record
  the upstream range exercised and any conflicts. A merge at the same
  upstream revision confirms the remote setup only.

**Exit:** All desktop surfaces in scope have screenshot and behavior
evidence. The fresh and existing profile workflows pass. A rehearsal with
actual upstream changes proves the sync path, or the report calls out the
missing evidence if there is no newer upstream change to exercise.

### Release handoff

Build the local Mac preview with
[`scripts/build-glo-app.sh`](../../scripts/build-glo-app.sh). Use the existing
platform build paths to check Windows and Linux. Record each build revision,
the platform results, screenshot links, and the sync rehearsal result in the
pull request. The existing release and signing process governs any separate
distribution of the finished app.

## Ongoing upstream maintenance

Use separate reviewable changes for the foundation, Meetings, shared panes and
overlays, and platform artwork. Keep PNG baseline updates with the visual
change that caused them. Maintain the Glo-specific work on the fork and sync
from `upstream/dev` using the process in [`AGENTS.md`](../../AGENTS.md).

When a Hex update changes a shared UI interface, retain the upstream fix and
adapt the corresponding theme or view connection. Build the Glo app and
rerun the affected behavior and screenshot checks before merging the sync.
Review Gloam palette and icon changes separately so the source revision for
any visual change stays clear. If a phase has to be withdrawn, revert that
phase as a focused change and keep the user's profile and saved meetings
readable.
