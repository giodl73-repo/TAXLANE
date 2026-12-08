//! SEM-011: definition-normalized international pension comparison.

use std::fmt::Write as _;

use crate::Document;

const KEYS: [&str; 17] = [
    "schema",
    "source_id",
    "source_url",
    "publication_date",
    "evidence_state",
    "model",
    "us.public.low-bps",
    "us.public.average-bps",
    "us.public.high-bps",
    "oecd.public.low-bps",
    "oecd.public.average-bps",
    "oecd.public.high-bps",
    "us.total-with-voluntary.average-bps",
    "oecd.total-with-voluntary.average-bps",
    "voluntary_coverage_assumption",
    "peer_use",
    "unit",
];

/// Produces a normalized diagnostic comparison without making a peer target.
///
/// # Errors
///
/// Rejects stale/non-OECD evidence, mismatched definitions, unknown fields,
/// or out-of-bound percentages.
pub fn run(input: &str) -> Result<String, String> {
    let doc = Document::parse(input)?;
    doc.exact(&KEYS)?;
    if doc.text("schema")? != "anchor.oecd-pension-peer-comparison.v1"
        || doc.text("evidence_state")? != "current"
        || !doc.text("source_url")?.starts_with("https://www.oecd.org/")
        || doc.text("model")? != "full-career-gross-replacement-men"
        || doc.text("peer_use")? != "diagnostic-not-target"
        || doc.text("unit")? != "basis-points"
    {
        return Err("incompatible peer evidence or definition".into());
    }
    let levels = ["low", "average", "high"];
    let mut output = String::new();
    write!(output, "{{\"schema\":\"anchor.normalized-peer-comparison.v1\",\"source_id\":\"{}\",\"source_url\":\"{}\",\"publication_date\":\"{}\",\"model\":\"full-career-gross-replacement-men\",\"mandatory_public\":[", doc.text("source_id")?, doc.text("source_url")?, doc.text("publication_date")?).unwrap();
    for (index, level) in levels.iter().enumerate() {
        if index > 0 {
            output.push(',');
        }
        let us = doc.u64(&format!("us.public.{level}-bps"))?;
        let oecd = doc.u64(&format!("oecd.public.{level}-bps"))?;
        if us > 10_000 || oecd > 10_000 {
            return Err("replacement value exceeds 10000 basis points".into());
        }
        let gap = i128::from(us) - i128::from(oecd);
        write!(output, "{{\"earnings_level\":\"{level}\",\"us_bps\":{us},\"oecd38_bps\":{oecd},\"diagnostic_gap_bps\":{gap}}}").unwrap();
    }
    let us_voluntary = doc.u64("us.total-with-voluntary.average-bps")?;
    let oecd_voluntary = doc.u64("oecd.total-with-voluntary.average-bps")?;
    if us_voluntary > 10_000 || oecd_voluntary > 10_000 {
        return Err("voluntary replacement value exceeds 10000 basis points".into());
    }
    writeln!(output, "],\"voluntary_context\":{{\"us_average_bps\":{us_voluntary},\"oecd38_average_bps\":{oecd_voluntary},\"assumption\":\"{}\",\"comparable_to_public_only\":false}},\"peer_use\":\"diagnostic-not-target\",\"authority\":{{\"target_rate\":false,\"policy_recommendation\":false,\"benefit_change\":false,\"release\":false}}}}", doc.text("voluntary_coverage_assumption")?).unwrap();
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: &str = include_str!("../../../fixtures/public/oecd-pensions-2025.fixture");

    #[test]
    fn compares_like_with_like_and_keeps_voluntary_context_separate() {
        let output = run(FIXTURE).unwrap();
        assert!(output.contains("\"earnings_level\":\"low\",\"us_bps\":5050,\"oecd38_bps\":5680,\"diagnostic_gap_bps\":-630"));
        assert!(output.contains("\"earnings_level\":\"average\",\"us_bps\":3970,\"oecd38_bps\":4300,\"diagnostic_gap_bps\":-330"));
        assert!(output.contains("\"comparable_to_public_only\":false"));
    }

    #[test]
    fn rejects_peer_target_conversion_and_wrong_domain() {
        assert!(
            run(&FIXTURE.replace("peer_use=diagnostic-not-target", "peer_use=target")).is_err()
        );
        assert!(run(&FIXTURE.replace("https://www.oecd.org/", "https://example.com/")).is_err());
    }
}
