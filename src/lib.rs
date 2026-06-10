use wasm_bindgen::prelude::*;

// ─── Conservation Monitor ──────────────────────────────────────────
//
// Pure-Rust implementation of the γ+η=C budget tracker from the
// SuperInstance architecture.  Compiles cleanly to wasm32-unknown-unknown
// because it has no I/O, no threads, and no system dependencies.

/// Budget state exactly as defined in forge-pi worker.ts.
#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct ConservationMonitor {
    domain: String,
    gamma: f64,
    eta: f64,
    c: f64,
    reserved: f64,
}

#[wasm_bindgen]
impl ConservationMonitor {
    /// Create a fresh monitor for `domain` with conservation constant `C`.
    /// Initial state: γ = C, η = 0 (all budget available, nothing spent).
    #[wasm_bindgen(constructor)]
    pub fn new(domain: String, c: f64) -> ConservationMonitor {
        ConservationMonitor {
            domain,
            gamma: c,
            eta: 0.0,
            c,
            reserved: 0.0,
        }
    }

    /// Rehydrate from a JSON blob (useful when loading from KV or localStorage).
    #[wasm_bindgen(js_name = fromJson)]
    pub fn from_json(json: &str) -> Result<ConservationMonitor, JsValue> {
        let state: BudgetState = serde_json::from_str(json)
            .map_err(|e| JsValue::from_str(&format!("JSON parse error: {}", e)))?;
        Ok(ConservationMonitor {
            domain: state.domain,
            gamma: state.gamma,
            eta: state.eta,
            c: state.c,
            reserved: state.reserved,
        })
    }

    /// Serialize current state to JSON.
    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> Result<String, JsValue> {
        let state = self.to_state();
        serde_json::to_string(&state)
            .map_err(|e| JsValue::from_str(&format!("JSON serialize error: {}", e)))
    }

    // ── Getters ────────────────────────────────────────────────────

    #[wasm_bindgen(getter)]
    pub fn domain(&self) -> String {
        self.domain.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn gamma(&self) -> f64 {
        self.gamma
    }

    #[wasm_bindgen(getter)]
    pub fn eta(&self) -> f64 {
        self.eta
    }

    #[wasm_bindgen(getter)]
    pub fn c(&self) -> f64 {
        self.c
    }

    #[wasm_bindgen(getter)]
    pub fn reserved(&self) -> f64 {
        self.reserved
    }

    #[wasm_bindgen(getter)]
    pub fn available(&self) -> f64 {
        self.gamma - self.reserved
    }

    #[wasm_bindgen(getter, js_name = conservedConstant)]
    pub fn conserved_constant(&self) -> f64 {
        self.gamma + self.eta
    }

    // ── Core Operations ────────────────────────────────────────────

    /// Reserve `amount` from available budget.
    /// Returns `true` on success, `false` if insufficient budget.
    /// Errors if amount is negative.
    pub fn reserve(&mut self, amount: f64) -> Result<bool, JsValue> {
        if amount < 0.0 {
            return Err(JsValue::from_str("Amount must be non-negative"));
        }
        if self.available() < amount {
            return Ok(false);
        }
        self.reserved += amount;
        Ok(true)
    }

    /// Commit a previously reserved amount.
    /// Moves `amount` from γ → η and frees the reservation.
    /// Performs conservation validation; rolls back on violation.
    pub fn commit(&mut self, amount: f64) -> Result<bool, JsValue> {
        if amount < 0.0 {
            return Err(JsValue::from_str("Amount must be non-negative"));
        }
        if self.reserved < amount {
            return Err(JsValue::from_str(
                "Cannot commit more than reserved amount",
            ));
        }

        // Apply
        self.gamma -= amount;
        self.eta += amount;
        self.reserved -= amount;

        // Validate γ + η = C
        if !self.validate_conservation() {
            // Rollback
            self.gamma += amount;
            self.eta -= amount;
            self.reserved += amount;
            return Err(JsValue::from_str(
                "Conservation violation: γ + η ≠ C after commit",
            ));
        }

        Ok(true)
    }

    /// Release a reservation without spending it.
    pub fn release(&mut self, amount: f64) -> Result<bool, JsValue> {
        if amount < 0.0 {
            return Err(JsValue::from_str("Amount must be non-negative"));
        }
        if self.reserved < amount {
            return Err(JsValue::from_str(
                "Cannot release more than reserved amount",
            ));
        }
        self.reserved -= amount;
        Ok(true)
    }

    /// Check whether γ + η == C (within floating-point epsilon).
    pub fn validate_conservation(&self) -> bool {
        (self.gamma + self.eta - self.c).abs() < 0.001
    }

    /// Convenience: reserve → commit in one call.
    /// Use this when you don’t need a two-phase reservation.
    pub fn spend(&mut self, amount: f64) -> Result<bool, JsValue> {
        if !self.reserve(amount)? {
            return Ok(false);
        }
        self.commit(amount)
    }
}

impl ConservationMonitor {
    fn to_state(&self) -> BudgetState {
        BudgetState {
            domain: self.domain.clone(),
            gamma: self.gamma,
            eta: self.eta,
            c: self.c,
            reserved: self.reserved,
            available: self.available(),
        }
    }
}

// ─── Plain Data Transport Struct ───────────────────────────────────
//
// serde-only (not wasm-bindgen) so we can round-trip through JSON
// without exposing every field twice.

#[derive(serde::Serialize, serde::Deserialize)]
struct BudgetState {
    domain: String,
    gamma: f64,
    eta: f64,
    c: f64,
    reserved: f64,
    available: f64,
}

// ─── Cell-Level Monitor (spreadsheet-engine integration) ───────────
//
// Each cell in the spreadsheet-engine can own one of these.

#[wasm_bindgen]
#[derive(Clone, Debug)]
pub struct CellMonitor {
    cell_id: String,
    monitor: ConservationMonitor,
}

#[wasm_bindgen]
impl CellMonitor {
    #[wasm_bindgen(constructor)]
    pub fn new(cell_id: String, c: f64) -> CellMonitor {
        CellMonitor {
            cell_id: cell_id.clone(),
            monitor: ConservationMonitor::new(format!("cell:{}", cell_id), c),
        }
    }

    #[wasm_bindgen(getter)]
    pub fn cell_id(&self) -> String {
        self.cell_id.clone()
    }

    #[wasm_bindgen(getter)]
    pub fn gamma(&self) -> f64 {
        self.monitor.gamma()
    }

    #[wasm_bindgen(getter)]
    pub fn eta(&self) -> f64 {
        self.monitor.eta()
    }

    #[wasm_bindgen(getter)]
    pub fn available(&self) -> f64 {
        self.monitor.available()
    }

    pub fn reserve(&mut self, amount: f64) -> Result<bool, JsValue> {
        self.monitor.reserve(amount)
    }

    pub fn commit(&mut self, amount: f64) -> Result<bool, JsValue> {
        self.monitor.commit(amount)
    }

    pub fn release(&mut self, amount: f64) -> Result<bool, JsValue> {
        self.monitor.release(amount)
    }

    pub fn validate(&self) -> bool {
        self.monitor.validate_conservation()
    }

    #[wasm_bindgen(js_name = toJson)]
    pub fn to_json(&self) -> Result<String, JsValue> {
        self.monitor.to_json()
    }
}
