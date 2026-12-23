# i18n catalogues

`en.json` and `bn.json` are the single source of truth for every user-facing string. Nothing
else holds user-visible text: no Kotlin string literals, no layout text, no `strings.xml` in
source control. Android resources are generated from these files at build time.

The catalogues are intentionally empty. Strings are added screen by screen, together with the
screen that uses them, so that no key exists without a place it is shown.

## File shape

A flat JSON object. One key per string, one string per key. No nesting.

```json
{
  "home.next_prayer.label": "Next prayer",
  "home.next_prayer.remaining": "{minutes} min at {time}"
}
```

Flat keys keep the file diff-readable, make the key set trivially comparable between locales,
and avoid the ambiguity of "is this branch a namespace or a value".

## Key naming

```
<area>.<component>.<element>[.<variant>]
```

- **area** — the part of the product: `home`, `settings`, `onboarding`, `widget`, `common`.
- **component** — the thing inside that area: `next_prayer`, `location`, `sound`, `tabs`.
- **element** — what the string is: `label`, `title`, `hint`, `action`, `empty`, `error`.
- **variant** — optional disambiguation: `short`, `long`, `confirm`.

Rules the tooling enforces (`cargo xtask i18n check`):

- At least two segments, separated by single dots.
- Every segment is `lower_snake_case` and starts with a lowercase letter.
- No empty segment, no `__`, no trailing `_`.
- Two keys may not map to the same Android resource name (dots become underscores, so
  `a.b_c` and `a_b.c` would collide).

Rules that are convention, not enforced:

- Name the string for its role, not its content: `settings.location.title`, never
  `settings.city_name_text`.
- One concept, one key. Do not reuse a key across unrelated screens; duplication is cheaper
  than a wrongly shared string that later has to split.
- Actions read as verbs (`common.action_cancel`), labels as nouns (`common.label_language`).
- Never encode the locale, the layout or the font size in a key.

## Placeholders

Curly braces with a name: `{minutes}`, `{prayer_name}`. Names are letters, digits and
underscores, starting with a letter.

- A placeholder name must mean the same thing in every locale.
- Each locale must use exactly the same placeholder names as `en.json` — no more, no fewer.
  The tooling rejects mismatches, because a missing argument is a crash on Android.
- Order of appearance in the English string defines the argument order for callers.
- Positional conversion is automatic: `{minutes} min` becomes `"%1$s min"` in the generated
  resource, and other locales reuse the same indices by placeholder name.

## What the generator produces

`cargo xtask i18n generate` writes, per locale:

```
apps/android/app/build/generated/i18n/res/values/strings.xml     (en)
apps/android/app/build/generated/i18n/res/values-bn/strings.xml  (bn)
```

Handling it applies:

- Android string escaping (`\`, `"`, `'`, newlines, tabs).
- XML escaping (`&`, `<`, `>`).
- Quoting, so leading and trailing spaces survive.
- Placeholder conversion to positional `%N$s`.
- `formatted="false"` when a literal `%` is present and the string takes no arguments.

Generated files are build outputs: never edit them, never commit them.

## Not supported yet

These are deliberately absent until a screen needs them, and each will need a decision record:

- plurals (`<plurals>`), because they change the key model;
- string arrays;
- rich text (spans, bold segments);
- per-locale font selection.

## Adding a locale

1. Add the locale to `LOCALES` in `xtask/src/i18n.rs` with its Android resource directory.
2. Create `i18n/<code>.json` with the same keys and placeholders as `en.json`.
3. Run `cargo xtask i18n check`.

Android resource qualifiers (for example `values-bn`) must match the locale tag used for
fallback, otherwise the platform will pick the wrong catalogue on device.
