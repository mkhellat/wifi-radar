// SPDX-FileCopyrightText: 2026 wifi-radar contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! UJI REM sample: five A1 stations associate and fuse near the sidecar truth.
//!
//! The 8 m bound is loose. ESP32 RSSI through the indoor n=3 model is not a
//! survey of this office, station 3 is a poor range, and A1 lies outside the
//! sniffer convex hull. The check is a finite track within 8 m of the
//! published A1 coordinate, not a calibrated fix.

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
