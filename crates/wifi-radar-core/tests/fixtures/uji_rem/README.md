# UJI REM converted sample

Public, redacted conversion of two reference points from the UJI
radio-environment map (issue #75). The vendor zip and the raw
capture tree are not in this repository.

## What is here

Ten `NodeObservation` JSON files plus `truth.json`.

| Reference point | Emitter (x, y, z) m | Files | Shared clocks |
|-----------------|---------------------|-------|---------------|
| A1 | (0.85, 0.1, 0.0) | `a1_station_{1..5}.json` | wall `1700002000.0`, mono `30.0` |
| H6 | (7.85, 5.1, 0.0) | `h6_station_{1..5}.json` | wall `1700002100.0`, mono `40.0` |

Each file is one station and one RSSI sample. A1 and H6 are the
first data row of the combined CSV (`X,Y,RSSI_1..RSSI_5`), not a
mean over the ~50 rows in the cell.

H6 follows the dataset grid: letter H is index 7 so
`x = 0.85 + 7 = 7.85`, and row 6 is `y = 0.1 + 5 = 5.1`. Those
coordinates match the first CSV row. Emitter `z` is `0` because
the dataset labels are `(X, Y, 0, 0, 0)`.

## Station poses

`RSSI_i` is mapped to `station-i` (floorplan label S*i*). That
column order is an assumption: the dataset README names the
columns and the floorplan marks S1–S5, and it does not print a
table that joins them.

| Node | Floorplan | Pose (x, y, z) m | Heading |
|------|-----------|------------------|---------|
| station-1 | S1 | (3.85, 9.1, 1.0) | 0 |
| station-2 | S2 | (13.85, 9.1, 1.0) | 0 |
| station-3 | S3 | (8.85, 6.1, 1.0) | 0 |
| station-4 | S4 | (3.85, 3.1, 1.0) | 0 |
| station-5 | S5 | (13.85, 4.1, 1.0) | 0 |

Poses were read off the office floorplan onto the README grid
(about ±0.5 m). Height and heading are not in the CSV. `z = 1.0`
and `heading_deg = 0` are placeholders.

## Observation fields

The emitter MAC is the pseudonymous `aa:aa:aa:00:0e:01`. A spelling
such as `aa:aa:aa:00:re:01` is not a MAC: `re` is not a hex octet,
and `normalize_mac` would leave it unchanged. Kind is `client`.
Channel 6 and 2437 MHz are defaults; the CSV has no channel.
Bearing is omitted and `bearing_confidence` is 0. The label is
`uji-rem-emitter`. Vendor is empty.

`timestamp_wall` and `timestamp_mono` are synthetic. The CSV has
no capture clock. The five files of one reference point share one
pair so they fall inside the ±1 s fusion window. The two points
are 100 s apart so a concatenated load does not treat them as one
epoch.

## Not survey-grade

ESP32 probe RSSI is not laptop `iw` RSSI. The indoor log-distance
model (`n = 3`, client RSSI-at-1 m = −35 dBm) is the wifi-radar
default, not a fit to this office. A1 sits outside the sniffer
convex hull, so a weighted centroid of node positions cannot land
on the emitter. Expect metre-scale error. See `ATTRIBUTION.md`.
