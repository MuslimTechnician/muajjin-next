# 0002 — User data and migration from the released app

- Status: proposed; nothing is implemented yet
- Date: 2026-12-24

## The constraint that decides everything

Android identifies an app's private storage by its **application id** and protects it with the
**signing key**. Two apps with different ids cannot read each other's data, no matter what code
they contain.

This repository builds with the temporary application id:

```
org.muslimtechnician.muajjin.next      (debug builds: org.muslimtechnician.muajjin.next.debug)
```

The released app uses:

```
org.muslimtechnician.muajjin
```

**Therefore: a build from this repository cannot read the data of the released app.** Not with
permissions, not with a content provider, not with a shared file. Migration is only possible
after the merge back, when the application id returns to `org.muslimtechnician.muajjin` and the
new version is installed as an **upgrade** over an existing installation.

## What a migration must therefore satisfy

1. The application id is `org.muslimtechnician.muajjin`.
2. The APK is signed with the same key as the released app. F-Droid records that key as
   `AllowedAPKSigningKeys: 972e978397dc4dbb4b5432d9d016702cde09d129e1d819130360942ab1f169af`
   (SHA-256 of the signing certificate). A different key means the install is refused, or the
   user has to uninstall — and uninstalling deletes the data migration is meant to keep.
3. `versionCode` is greater than `275` (the current release is `2.7.5` / `275`). The first
   release after the merge back is planned as `3.0.0` / `300`.
4. Migration code runs once, on first launch after the upgrade, before any screen reads
   settings. It must be idempotent: a crash mid-migration must not corrupt or duplicate data.

## What the released app stores

Recorded here as the migration format to target. It is a fact about existing installations,
not a design for the new app.

**WebView `localStorage`** (inside the app's private data directory):

| Key | Content |
| --- | --- |
| `muajjin-settings` | JSON object of user settings, described below. |
| `muajjin-onboarding-completed` | The string `"true"` once onboarding finished. |
| `muajjin-translations` | Stored translation overrides. |
| `muajjin-active-translation` | Identifier of the selected translation. |
| `muajjin-custom-font` | Stored custom font payload. |

The settings object carries: calculation method and madhab identifiers, jamaah times for the
five prayers as `"HH:MM"` strings, suhoor and iftar adjustments in minutes, a Hijri adjustment
in days, a flag for rolling the Hijri date over at maghrib, latitude and longitude, city and
country names, a manual-location flag, a time-format preference (`system` / `12h` / `24h`), an
onboarding flag, and the visibility/order of home sections.

**SharedPreferences** for the home-screen widget: file `MuajjinWidgetPrefs`, written by the
widget and its bridge plugin.

**Not covered**: anything stored outside these locations, and anything the user removed before
upgrading. Whether the released app ever offered export/import is unconfirmed.

## Decision

- Migration is designed, implemented and tested **after** the merge back, against a real
  installation of the released app. Any migration code written earlier could not be exercised
  against real data and would be guesswork.
- Debug builds keep `.debug` in the id. They never touch real user data, and they cannot be
  installed over the released app. This isolation is intentional.
- The new engine's settings model is its own. Migration reads the old format and writes the
  new one; the old shape does not leak into `core/`.

## Open questions

1. **How to read old `localStorage`.** It lives in a LevelDB directory of the WebView. Reading
   it from native code is fragile and version-dependent. Alternatives: keep a read-only WebView
   that exports the values once, or accept the loss of data that a user cannot re-enter. This
   must be decided before the merge back, not after.
2. **What to do with translation overrides and custom fonts.** They are user content tied to
   the old rendering model; the new app may not support them at all.
3. **Widget data.** The widget preferences are a cache of prayer times, not user intent. They
   can probably be dropped and regenerated.
4. **Unknown or invalid values.** Old data may contain a method identifier that no longer
   exists, coordinates outside valid ranges, or malformed jamaah times. The policy (reject,
   clamp, or fall back to defaults) is undecided and must be explicit.
5. **Backup policy for the new app.** Android auto-backup is currently not configured. Whether
   settings should be backed up, and whether they should be exportable, is undecided.
6. **Play Store and F-Droid builds** may diverge in id or signing; migration must be verified
   per distribution channel.
