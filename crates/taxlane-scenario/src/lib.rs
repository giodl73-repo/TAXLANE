//! Native and browser entry points for the TAXLANE scenario model.

pub use taxlane_scenario_model::{
    Baseline, Comparison, Lane, ResultLane, Scenario, TransitEquivalent, compare,
};

#[cfg(feature = "wasm")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn compare_json(baseline: &str, scenario: &str) -> Result<String, wasm_bindgen::JsValue> {
    let evaluate = || -> Result<String, String> {
        let baseline = serde_json::from_str(baseline).map_err(|e| e.to_string())?;
        let scenario = serde_json::from_str(scenario).map_err(|e| e.to_string())?;
        serde_json::to_string(&compare(&baseline, &scenario)?).map_err(|e| e.to_string())
    };
    evaluate().map_err(|e| wasm_bindgen::JsValue::from_str(&e))
}
