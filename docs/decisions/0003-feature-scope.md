# 0003 — Feature scope

- Status: open
- Date: 2026-12-24

## Nothing is decided yet

This rebuild has an architecture and a foundation, not a feature list. No prayer-time
calculation, no Hijri conversion, no notifications, no widgets and no settings exist in the
code. `core/` exposes one version function so the Rust → UniFFI → Kotlin path can be proven.

The questions below are the decisions that must be made before implementation. They are
written down so that they are answered deliberately, in public, instead of being absorbed
silently into code. None of them has an answer yet.

## Calculation

- Which calculation methods must be supported, and under which names? Method choice changes
  the Fajr and Isha angles, and users notice.
- Which madhab (Asr shadow length) options?
- Which high-latitude rule is offered where the sun does not set or rise enough — and is it
  automatic, suggested, or user-selected?
- Which adjustments does the engine itself apply (per-prayer minute offsets, suhoor/iftar
  offsets), and which are the caller's responsibility?
- How are extreme coordinates and polar day/night reported? A "no time today" state is a real
  output, not an error.
- Is there a defined behaviour for seconds-level rounding, and what tolerance do golden cases
  allow?
- Is elevation above sea level an input at all?

## Hijri dates

- Arithmetic Hijri, Umm al-Qura, or a table? Each has different month lengths.
- Does the date roll over at maghrib, at midnight, or per user setting?
- How is a manual day adjustment expressed and bounded?
- Are Hijri dates computed or looked up? The answer decides whether `testdata/hijri/` holds
  arithmetic checks or a data table.

## Notifications and background work

- Which prayers notify, and are reminders at the exact instant or approximate?
- What happens after a reboot, a timezone change, a clock change, or an app update?
- Are notifications scheduled by the platform scheduler, an alarm manager, or recomputed
  periodically?
- What are the sound and vibration options, and does any of them require bundled media?
- How does the app behave when the user denies notification permission or battery
  optimisation is aggressive?
- Is there a foreground service, and if so, why is it justified?

## Widgets and system surfaces

- Which widgets exist (next prayer only, full day, countdown, Hijri date)?
- How often do they update, and what drives the update: alarms, the platform, or both?
- Do widgets compute anything, or do they read values the engine produced? (Architecture says
  they must not compute.)
- Are there quick-settings tiles, watch faces, or other surfaces?

## Location

- Which sources are acceptable: GPS, network, manual entry, or a stored city list?
- If a network lookup is used, that introduces a third-party service, an anti-feature on
  F-Droid, and a privacy statement. Is that acceptable, and is it opt-in?
- What happens with no location at all — blocking onboarding, or a default city?
- How are permission denials and stale locations handled?

## Presentation

- Which languages ship at 3.0.0? `en` and `bn` catalogues exist but are empty.
- Which time and date formats are supported, and does the system preference win?
- Which theme, palette and typography does the app use? The current Compose theme is Material 3
  defaults with no design decisions behind it.
- Is there a Qibla direction screen? It needs sensor input and its own accuracy discussion.
- Does the app show a monthly table, a yearly view, or only today?

## Data the user owns

- Can settings be exported and imported (file, clipboard, QR)?
- What is the backup policy?
- Is there any account, sync or cloud component at all? (Default assumption: no.)

## Platforms and releases

- When does iOS start, and when web?
- What is the minimum Android version? It is `24` today for continuity with the released app;
  raising it drops devices and needs a decision.
- Do F-Droid and Play builds differ in behaviour or only in packaging?
- What is the release cadence, and what does the changelog promise?

## How to close this record

Each answered question becomes either a new decision record or a section in an existing one,
with the reasoning and the consequences. The answer must also appear as a golden case in
`testdata/` if it affects computed output.
