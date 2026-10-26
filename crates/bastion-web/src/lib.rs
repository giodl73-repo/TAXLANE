//! Browser delivery of the unchanged synthetic SEM-002 comparison.
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

/// Returns native canonical JSON for the fixed fictional support package.
///
/// # Errors
/// Rejects oversized inputs, changed fixture identity or native closed-parser errors.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn compare_remedies(input: &str) -> Result<String, String> {
    if input.len() > 65_536 {
        return Err("Synthetic input exceeds 64 KiB".to_owned());
    }
    for required in [
        "source_label=safe-synthetic-bastion-v2",
        "package_id=cedar-support-package",
        "mission_label=disaster-relief-support",
    ] {
        if !input.lines().any(|line| line.trim() == required) {
            return Err("Keep the fixed fictional Cedar support-package identity".to_owned());
        }
    }
    bastion_remedy_slice::run(input)
}

/// Returns canonical native context for one frozen public expenditure entry.
///
/// # Errors
/// Rejects queries outside the closed 64 KiB selector contract.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn explore_nato(input: &str) -> Result<String, String> {
    bastion_program::sem011::explore(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/synthetic/readiness-remedies.fixture");
    #[test]
    fn adapter_preserves_native_bytes_including_holds() {
        for input in [
            FIXTURE.to_owned(),
            FIXTURE.replace(
                "remedy.inventory-expansion.supplier-resilience=current:6000",
                "remedy.inventory-expansion.supplier-resilience=missing",
            ),
            FIXTURE.replace(
                "remedy.inventory-expansion.safety-compliance=current:9700",
                "remedy.inventory-expansion.safety-compliance=current:9000",
            ),
        ] {
            assert_eq!(
                compare_remedies(&input).unwrap(),
                bastion_remedy_slice::run(&input).unwrap()
            );
        }
    }
    #[test]
    fn changed_identity_person_fields_and_oversize_fail_closed() {
        assert!(
            compare_remedies(&FIXTURE.replace("disaster-relief-support", "another-mission"))
                .is_err()
        );
        assert!(compare_remedies(&format!("{FIXTURE}\nperson_name=example")).is_err());
        assert!(compare_remedies(&" ".repeat(65_537)).is_err());
    }
}
