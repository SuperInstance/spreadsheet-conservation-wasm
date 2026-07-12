# spreadsheet-conservation-wasm

> WebAssembly conservation-law budget tracker for the SuperInstance spreadsheet engine.

[![Part of SuperInstance](https://img.shields.io/badge/Part%20of-SuperInstance-blue)](https://github.com/SuperInstance)

Part of the **SuperInstance** fleet.

## Overview

A pure-Rust implementation of the **γ + η = C** conservation monitor, compiled to WASM for use in browser-based spreadsheet and budget-tracking applications. No I/O, no threads, no system dependencies — just math that compiles cleanly to `wasm32-unknown-unknown`.

The conservation law enforces that all budget movements are reversible and auditable: every commit moves amount from γ (available) to η (spent), and the invariant γ + η = C is validated after every operation.

## Features

- **Two-phase spend:** `reserve → commit` with automatic rollback on conservation violations
- **Cell-level monitors:** wrap a `ConservationMonitor` per spreadsheet cell via `CellMonitor`
- **JSON serialization:** round-trip state through `toJson()` / `fromJson()` for KV or localStorage persistence
- **Floating-point safety:** conservation validated within ε = 0.001

## Installation

```bash
# Add to an existing Cargo project
cargo add spreadsheet-conservation-wasm

# Or build the WASM artifact directly
cargo build --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/spreadsheet_conservation_wasm.wasm --out-dir pkg
```

## Usage

```rust
use spreadsheet_conservation_wasm::ConservationMonitor;

let mut monitor = ConservationMonitor::new("budget".into(), 1000.0);

// Two-phase spend
monitor.reserve(200.0).unwrap();   // reserve
monitor.commit(200.0).unwrap();    // commit → γ=800, η=200

assert!(monitor.validate_conservation());  // γ + η == C
```

In JavaScript (after WASM build):

```javascript
import { ConservationMonitor } from './pkg/spreadsheet_conservation_wasm.js';

const m = new ConservationMonitor("budget", 1000);
m.spend(200);
console.log(m.gamma);  // 800
console.log(m.eta);    // 200
```

## API

| Method | Description |
|--------|-------------|
| `new(domain, C)` | Create monitor with conservation constant C |
| `reserve(amt)` | Reserve budget (returns `false` if insufficient) |
| `commit(amt)` | Commit reserved amount (γ → η) |
| `release(amt)` | Free a reservation without spending |
| `spend(amt)` | Convenience: reserve + commit in one call |
| `validate_conservation()` | Check γ + η = C within epsilon |
| `toJson()` / `fromJson()` | Serialize / deserialize state |

## License

MIT
