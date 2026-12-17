//! Shared checked federal-year reconciliation arithmetic.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FederalYearInput {
    pub receipts: i64,
    pub primary_outlays: i64,
    pub net_interest: i64,
    pub opening_debt_held_by_public: i64,
    pub other_financing_and_timing: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct FederalYearOutput {
    pub total_outlays: i64,
    pub primary_deficit: i64,
    pub total_deficit: i64,
    pub closing_debt_held_by_public: i64,
}

pub fn reconcile_federal_year(input: FederalYearInput) -> Result<FederalYearOutput, String> {
    let total_outlays = input
        .primary_outlays
        .checked_add(input.net_interest)
        .ok_or("federal total-outlay arithmetic overflow")?;
    let primary_deficit = input
        .primary_outlays
        .checked_sub(input.receipts)
        .ok_or("federal primary-deficit arithmetic overflow")?;
    let total_deficit = primary_deficit
        .checked_add(input.net_interest)
        .ok_or("federal total-deficit arithmetic overflow")?;
    let closing_debt_held_by_public = input
        .opening_debt_held_by_public
        .checked_add(total_deficit)
        .and_then(|value| value.checked_add(input.other_financing_and_timing))
        .ok_or("federal debt-rollforward arithmetic overflow")?;

    Ok(FederalYearOutput {
        total_outlays,
        primary_deficit,
        total_deficit,
        closing_debt_held_by_public,
    })
}
