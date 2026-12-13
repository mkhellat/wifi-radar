// SPDX-FileCopyrightText: 2026 wifi-radar contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! UJI REM sample.
//!
//! A1: five stations associate and fuse within 8 m of the sidecar truth.
//! That bound is loose. ESP32 RSSI through the indoor n=3 model is not a
//! survey of this office, station 3 is a poor range, and A1 lies outside the
//! sniffer convex hull. The check is a finite track within 8 m of the
//! published A1 coordinate, not a calibrated fix.
//!
//! J7 is an interior cell and uses a 4 m gate. The other added points must
//! parse; this file does not fuse every cell.

use std::fs;
use std::path::PathBuf;

use wifi_radar_core::{
    associate_observations, fuse_multilateration_2d, fuse_weighted_centroids, FuseStatus,
    NodeObservation, DEFAULT_FUSION_WINDOW_SEC,
};

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn load_rp(prefix: &str) -> Vec<NodeObservation> {
    (1..=5)
        .map(|i| {
            let name = format!("uji_rem/{prefix}_station_{i}.json");
            NodeObservation::from_json(&fs::read_to_string(fixture(&name)).unwrap())
                .unwrap_or_else(|e| panic!("{name}: {e}"))
        })
        .collect()
}

fn truth_xy(id: &str) -> (f64, f64) {
    let text = fs::read_to_string(fixture("uji_rem/truth.json")).unwrap();
    let value: serde_json::Value = serde_json::from_str(&text).expect("truth.json");
    let point = value["points"]
        .as_array()
        .expect("points")
        .iter()
        .find(|p| p["id"] == id)
        .unwrap_or_else(|| panic!("missing {id}"));
    (
        point["x"].as_f64().expect("x"),
        point["y"].as_f64().expect("y"),
    )
}

fn hypot(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

#[test]
fn uji_rem_a1_fuses_near_truth() {
    let h6 = load_rp("h6");
    assert_eq!(
        h6.len(),
        5,
        "H6 sample should parse even though fusion uses A1"
    );
    assert!(h6.iter().all(|b| {
        b.device_observations.len() == 1 && b.device_observations[0].mac == "aa:aa:aa:00:0e:01"
    }));

    let batches = load_rp("a1");
    let associated = associate_observations(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(associated.len(), 1);
    assert_eq!(associated[0].mac, "aa:aa:aa:00:0e:01");
    assert_eq!(associated[0].sightings.len(), 5);

    let (tx, ty) = truth_xy("A1");
    assert!((tx - 0.85).abs() < 1e-9 && (ty - 0.1).abs() < 1e-9);

    let mlat = fuse_multilateration_2d(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(mlat.len(), 1);
    let p = &mlat[0];
    assert_eq!(p.status, FuseStatus::Ok);
    assert_eq!(p.contributing_nodes, 5);
    assert!(p.x.is_finite() && p.y.is_finite());
    let mlat_err = hypot(p.x - tx, p.y - ty);
    assert!(
        mlat_err < 8.0,
        "mlat ({}, {}) is {mlat_err} m from A1 truth ({tx}, {ty})",
        p.x,
        p.y
    );

    let centroids = fuse_weighted_centroids(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(centroids.len(), 1);
    let c = &centroids[0];
    assert_eq!(c.status, FuseStatus::Ok);
    assert_eq!(c.contributing_nodes, 5);
    assert!(c.x.is_finite() && c.y.is_finite());
    let centroid_err = hypot(c.x - tx, c.y - ty);
    assert!(
        centroid_err < 8.0,
        "centroid ({}, {}) is {centroid_err} m from A1 truth ({tx}, {ty})",
        c.x,
        c.y
    );
}

/// Added cells must parse. Fusion of the interior point is a separate test.
#[test]
fn uji_rem_added_points_parse() {
    for prefix in ["e8", "f5", "j7", "l8", "m5", "x8.85y4.1"] {
        let batches = load_rp(prefix);
        assert_eq!(batches.len(), 5, "{prefix}");
        assert!(
            batches.iter().all(|b| {
                b.device_observations.len() == 1
                    && b.device_observations[0].mac == "aa:aa:aa:00:0e:01"
            }),
            "{prefix}"
        );
        let walls: Vec<f64> = batches.iter().map(|b| b.timestamp_wall).collect();
        assert!(
            walls.windows(2).all(|w| w[0] == w[1]),
            "{prefix} stations must share one synthetic wall clock"
        );
    }
}

#[test]
fn uji_rem_j7_fuses_near_truth() {
    let batches = load_rp("j7");
    let associated = associate_observations(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(associated.len(), 1);
    assert_eq!(associated[0].mac, "aa:aa:aa:00:0e:01");
    assert_eq!(associated[0].sightings.len(), 5);

    let (tx, ty) = truth_xy("J7");
    assert!((tx - 9.85).abs() < 1e-9 && (ty - 6.1).abs() < 1e-9);

    // 4 m is tighter than A1's 8 m. J7 is inside the sniffer hull, 1 m
    // east of station-3, where the client RSSI-at-1 m model is less wrong.
    // A local dry-run put multilateration near 2.7 m and the centroid near
    // 1.1 m; 4 m leaves headroom without relaxing back to the A1 gate.
    const GATE_M: f64 = 4.0;

    let mlat = fuse_multilateration_2d(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(mlat.len(), 1);
    let p = &mlat[0];
    assert_eq!(p.status, FuseStatus::Ok);
    assert_eq!(p.contributing_nodes, 5);
    assert!(p.x.is_finite() && p.y.is_finite());
    let mlat_err = hypot(p.x - tx, p.y - ty);
    assert!(
        mlat_err < GATE_M,
        "mlat ({}, {}) is {mlat_err} m from J7 truth ({tx}, {ty})",
        p.x,
        p.y
    );

    let centroids = fuse_weighted_centroids(&batches, DEFAULT_FUSION_WINDOW_SEC);
    assert_eq!(centroids.len(), 1);
    let c = &centroids[0];
    assert_eq!(c.status, FuseStatus::Ok);
    assert_eq!(c.contributing_nodes, 5);
    assert!(c.x.is_finite() && c.y.is_finite());
    let centroid_err = hypot(c.x - tx, c.y - ty);
    assert!(
        centroid_err < GATE_M,
        "centroid ({}, {}) is {centroid_err} m from J7 truth ({tx}, {ty})",
        c.x,
        c.y
    );
}
