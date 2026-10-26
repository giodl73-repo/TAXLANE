//! Bounded delivery adapters; all assessment meaning stays in the native cores.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

fn bounded(input: &str) -> Result<(), String> {
    if input.len() > 65_536 {
        return Err("Synthetic input exceeds 64 KiB".to_owned());
    }
    Ok(())
}

/// Returns the unchanged native service assessment JSON.
///
/// # Errors
/// Returns the size or native closed-parser error without partial output.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn assess_service(input: &str) -> Result<String, String> {
    bounded(input)?;
    let scenario =
        anchor_service_slice::parse_scenario(input).map_err(|error| error.to_string())?;
    Ok(anchor_service_slice::assess(&scenario).to_canonical_json())
}

/// Returns the unchanged native adequacy assessment JSON.
///
/// # Errors
/// Returns the size, parsing or service-only invariance error.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn assess_adequacy(input: &str) -> Result<String, String> {
    bounded(input)?;
    anchor_adequacy_slice::run(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SERVICE: &str = include_str!("../../../fixtures/synthetic/cohort-service-path.fixture");
    const ADEQUACY: &str =
        include_str!("../../../fixtures/synthetic/cohort-adequacy-distribution.fixture");

    #[test]
    fn adapters_preserve_native_canonical_bytes() {
        let parsed = anchor_service_slice::parse_scenario(SERVICE).unwrap();
        assert_eq!(
            assess_service(SERVICE).unwrap(),
            anchor_service_slice::assess(&parsed).to_canonical_json()
        );
        assert_eq!(
            assess_adequacy(ADEQUACY).unwrap(),
            anchor_adequacy_slice::run(ADEQUACY).unwrap()
        );
    }

    #[test]
    fn bounds_and_person_fields_fail_closed() {
        let oversized = " ".repeat(65_537);
        assert!(assess_service(&oversized).is_err());
        assert!(assess_adequacy(&oversized).is_err());
        assert!(assess_service(&format!("{SERVICE}\nperson_name=example")).is_err());
        assert!(assess_adequacy(&format!("{ADEQUACY}\nperson_name=example")).is_err());
    }
}

/// Returns the frozen SSA explorer's unchanged native canonical JSON.
///
/// # Errors
/// Rejects unrecognized or oversized closed source queries.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn explore_source(input: &str) -> Result<String, String> {
    anchor_program::sem003::explore(input)
}

#[cfg(test)]
mod source_adapter_tests {
    use super::*;
    #[test]
    fn source_adapter_is_native_and_rejects_unknown_or_oversized_queries() {
        for query in [
            "ssa-source:beneficiaries",
            "ssa-source:payments",
            "ssa-source:monthly-benefits",
        ] {
            assert_eq!(
                explore_source(query),
                anchor_program::sem003::explore(query)
            );
        }
        assert!(explore_source("person_name=example").is_err());
        assert!(explore_source(&"x".repeat(65_537)).is_err());
    }
}
