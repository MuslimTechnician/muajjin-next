# Golden cases

Test data for the engine. Each case states exact inputs and exact expected outputs, so the
engine can be checked against a fixed reference instead of against itself.

The directory is empty on purpose: no case exists until the behaviour it describes has been
specified. Inventing expected prayer times or Hijri dates now would lock in unverified numbers.

## Layout

```
testdata/
  prayer-times/<method>/<case>.json
  hijri/<calendar>/<case>.json
```

`<method>` is the calculation method identifier used by the engine, `<calendar>` the Hijri
system. Both naming schemes are decided together with the feature that needs them.

## Case format

A case is a JSON object with three parts: what goes in, what comes out, and where the expected
values came from.

```json
{
  "description": "One sentence: what this case pins down.",
  "source": "Where the expected values come from, with a reference a reviewer can check.",
  "input": {
    "date": "2026-03-20",
    "coordinates": { "latitude": 23.8103, "longitude": 90.4125 },
    "elevation_meters": 4,
    "time_zone": "Asia/Dhaka",
    "settings": {
      "method": "<method identifier>",
      "madhab": "<madhab identifier>",
      "high_latitude_rule": "<rule identifier or null>",
      "adjustments_minutes": { "fajr": 0, "dhuhr": 0, "asr": 0, "maghrib": 0, "isha": 0 }
    }
  },
  "expected": {
    "fajr": "2026-03-20T00:12:00Z",
    "sunrise": "2026-03-20T00:03:00Z",
    "dhuhr": "2026-03-20T06:05:00Z",
    "asr": "2026-03-20T09:21:00Z",
    "maghrib": "2026-03-20T12:11:00Z",
    "isha": "2026-03-20T13:31:00Z"
  },
  "tolerance_seconds": 0
}
```

Conventions:

- **Instants are UTC, ISO 8601, with a `Z` suffix.** Never a local wall-clock time and never
  an offset, because the engine returns instants and callers format them. Cases that need a
  local time exercise the formatter, not the engine.
- **Inputs are explicit.** No "today", no device time zone, no stored settings. A case must be
  reproducible by reading its own JSON.
- **Coordinates are decimal degrees**, north and east positive.
- **`tolerance_seconds`** is `0` unless the source itself is rounded; then it records the
  rounding, and the reason is stated in `source`.
- **`source`** is required. A value with no cited origin cannot be reviewed, and the case
  should be deleted rather than trusted.

## Adding a case

1. Decide the behaviour in `docs/decisions/` first; cases encode decisions.
2. Write the case as above, with a checkable source.
3. Add it under the matching method or calendar directory.
4. Run the suite. A failing case is either an engine bug or a wrong expectation; fix the
   right one and say which in the commit message.

Cases describe the engine, not a platform. One case set serves Android, iOS and web.
