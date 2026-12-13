# UJI REM converted sample

Public, redacted conversion of reference points from the UJI
radio-environment map (issue #75). The vendor zip and the raw
capture tree are not in this repository. A larger slice is still
not a substitute for a private multi-node RF capture.

## What is here

Forty `NodeObservation` JSON files plus `truth.json`.

| Reference point | Emitter (x, y, z) m | Files | Shared clocks | Source |
|-----------------|---------------------|-------|---------------|--------|
| A1 | (0.85, 0.1, 0.0) | `a1_station_{1..5}.json` | wall `1700002000.0`, mono `30.0` | Combined |
| H6 | (7.85, 5.1, 0.0) | `h6_station_{1..5}.json` | wall `1700002100.0`, mono `40.0` | Combined |
| E8 | (4.85, 7.1, 0.0) | `e8_station_{1..5}.json` | wall `1700002200.0`, mono `50.0` | Combined |
| F5 | (5.85, 4.1, 0.0) | `f5_station_{1..5}.json` | wall `1700002300.0`, mono `60.0` | Combined |
| J7 | (9.85, 6.1, 0.0) | `j7_station_{1..5}.json` | wall `1700002400.0`, mono `70.0` | Combined |
| L8 | (11.85, 7.1, 0.0) | `l8_station_{1..5}.json` | wall `1700002500.0`, mono `80.0` | Combined |
| M5 | (12.85, 4.1, 0.0) | `m5_station_{1..5}.json` | wall `1700002600.0`, mono `90.0` | Combined |
| x8.85y4.1 | (8.85, 4.1, 0.0) | `x8.85y4.1_station_{1..5}.json` | wall `1700002700.0`, mono `100.0` | Combined_Eval |

Each file is one station and one RSSI sample: the first data row of
that cell's CSV (`X,Y,RSSI_1..RSSI_5`), not a mean over the remaining
rows.

Grid names follow the dataset README. Letter A is index 0, so
`x = 0.85 + index`, and row *n* is `y = 0.1 + (n - 1)`. H6 is
letter H (index 7) and row 6. The same rule fixes E8, F5, J7, L8,
and M5, and those coordinates match the first CSV row. Emitter `z`
is `0` because the dataset labels are `(X, Y, 0, 0, 0)`.

A1 sits outside the sniffer quadrilateral. The five added Combined
cells sit inside it and span the office: E8 toward station-1
(northwest), F5 toward station-4 (southwest), J7 one metre east of
station-3 (center), L8 toward station-2 (northeast), and M5 toward
station-5 (southeast). `x8.85y4.1` is the first row of
`Processed_Data/Combined_Eval/x8.85y4.1.csv`. The measured Combined
map has no I5 cell at (8.85, 4.1), so this point is an evaluation
location, not another reference-grid name.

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
pair so they fall inside the ±1 s fusion window. Successive points
are 100 s apart so a concatenated load does not treat them as one
epoch. The same placeholders are recorded in `ATTRIBUTION.md`.

## Not survey-grade

ESP32 probe RSSI is not laptop `iw` RSSI. The indoor log-distance
model (`n = 3`, client RSSI-at-1 m = −35 dBm) is the wifi-radar
default, not a fit to this office. A1 sits outside the sniffer
convex hull, so a weighted centroid of node positions cannot land
on the emitter. Extra cells make the sample less of a single
corner case. They do not turn this office into a private
multi-node survey. Expect metre-scale error. See `ATTRIBUTION.md`.
