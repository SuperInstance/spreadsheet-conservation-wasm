//! wasm-bindgen tests for the conservation monitor.
//!
//! Run with:
//!   wasm-pack test --headless --firefox
//! or
//!   wasm-pack test --node

use wasm_bindgen_test::*;
use spreadsheet_conservation_wasm::{CellMonitor, ConservationMonitor};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn test_new_monitor() {
    let m = ConservationMonitor::new("test-domain".into(), 100.0);
    assert_eq!(m.gamma(), 100.0);
    assert_eq!(m.eta(), 0.0);
    assert_eq!(m.c(), 100.0);
    assert_eq!(m.available(), 100.0);
    assert!(m.validate_conservation());
}

#[wasm_bindgen_test]
fn test_reserve_and_commit() {
    let mut m = ConservationMonitor::new("test-domain".into(), 100.0);

    // Reserve 30
    assert_eq!(m.reserve(30.0).unwrap(), true);
    assert_eq!(m.reserved(), 30.0);
    assert_eq!(m.available(), 70.0);
    assert_eq!(m.gamma(), 100.0); // unchanged until commit

    // Commit 30
    assert_eq!(m.commit(30.0).unwrap(), true);
    assert_eq!(m.gamma(), 70.0);
    assert_eq!(m.eta(), 30.0);
    assert_eq!(m.reserved(), 0.0);
    assert!(m.validate_conservation());
}

#[wasm_bindgen_test]
fn test_reserve_exceeds_budget() {
    let mut m = ConservationMonitor::new("test-domain".into(), 50.0);
    assert_eq!(m.reserve(100.0).unwrap(), false); // insufficient
}

#[wasm_bindgen_test]
fn test_release() {
    let mut m = ConservationMonitor::new("test-domain".into(), 100.0);
    m.reserve(40.0).unwrap();
    assert_eq!(m.release(40.0).unwrap(), true);
    assert_eq!(m.reserved(), 0.0);
    assert_eq!(m.available(), 100.0);
}

#[wasm_bindgen_test]
fn test_spend() {
    let mut m = ConservationMonitor::new("test-domain".into(), 100.0);
    assert_eq!(m.spend(25.0).unwrap(), true);
    assert_eq!(m.gamma(), 75.0);
    assert_eq!(m.eta(), 25.0);
    assert_eq!(m.available(), 75.0);
}

#[wasm_bindgen_test]
fn test_json_roundtrip() {
    let mut m = ConservationMonitor::new("grid-7".into(), 200.0);
    m.spend(50.0).unwrap();

    let json = m.to_json().unwrap();
    let restored = ConservationMonitor::from_json(&json).unwrap();

    assert_eq!(restored.domain(), "grid-7");
    assert_eq!(restored.gamma(), 150.0);
    assert_eq!(restored.eta(), 50.0);
    assert_eq!(restored.c(), 200.0);
}

#[wasm_bindgen_test]
fn test_cell_monitor() {
    let mut cell = CellMonitor::new("B3".into(), 100.0);
    assert_eq!(cell.cell_id(), "B3");
    assert!(cell.reserve(12.5).unwrap());
    assert!(cell.commit(12.5).unwrap());
    assert_eq!(cell.gamma(), 87.5);
    assert_eq!(cell.eta(), 12.5);
    assert!(cell.validate());
}
