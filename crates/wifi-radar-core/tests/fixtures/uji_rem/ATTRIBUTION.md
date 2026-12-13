# UJI REM sample attribution

The JSON files in this directory are a tiny derived sample of the
supplementary radio-environment map published by Tomáš Bravenec,
Michael Gould, Tomáš Frýza, and Joaquín Torres-Sospedra.

Dataset: *Supplementary Materials for "Influence of Measured Radio
Environment Map Interpolation on Indoor Positioning Algorithms"*.
Zenodo, 2022. DOI: [10.5281/zenodo.7193602](https://doi.org/10.5281/zenodo.7193602).
Licence: CC-BY-4.0. The data files here stay under that licence.
They are not relicensed as GPL-3.0-or-later. The canonical text is
`LICENSES/CC-BY-4.0.txt`. `REUSE.toml` records the split.

Paper: Tomáš Bravenec, Michael D. Gould, Tomáš Frýza, and Joaquín
Torres-Sospedra, "Influence of Measured Radio Map Interpolation on
Indoor Positioning Algorithms," *IEEE Sensors Journal*, 2023.
DOI: [10.1109/JSEN.2023.3296752](https://doi.org/10.1109/JSEN.2023.3296752).

The Zenodo record title says "Radio Environment Map". The published
article title says "Radio Map". Both refer to this capture.

Cite the dataset DOI and the paper when you reuse these files.

The JSON here is a derived slice, not a raw dump. Each file is the
first data row of one CSV, split across the five sniffers. Combined
reference cells in this directory are A1, H6, E8, F5, J7, L8, and
M5. The point `x8.85y4.1` is the first row of
`Processed_Data/Combined_Eval/x8.85y4.1.csv` from the same Zenodo
archive. That coordinate is an evaluation location (the measured
Combined map has no I5 cell there).

The CSV has no capture clock, channel, heading, or emitter MAC.
`timestamp_wall` and `timestamp_mono` are synthetic. The five
stations of one point share one pair, and successive points are
100 s apart (see `README.md`). Heading is 0. Emitter z is 0.
Sniffer z is the 1.0 m placeholder. Channel 6 and 2437 MHz are
defaults. The emitter MAC `aa:aa:aa:00:0e:01` is pseudonymous.

