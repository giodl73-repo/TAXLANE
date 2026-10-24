//! Bounded synthetic aggregate browser task; no individual program rules.
use crate::{analysis_json, analyze, parse};
use std::fmt::Write;

pub const MAX_INPUT_BYTES: usize = 65_536;
pub const MAX_STEPS: usize = 100;

fn quote(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if c < ' ' => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn evaluate_tsv(input: &str) -> Result<String, String> {
    if input.len() > MAX_INPUT_BYTES {
        return Err("Use at most 64 KiB of aggregate example rows".into());
    }
    if let Some(query) = input.strip_prefix("snap-source:") {
        return crate::official::source_comparison(query);
    }
    let lines: Vec<_> = input
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    if lines.first().copied() != Some("earnings_dollars\tbenefits_dollars\tadmin_hours\teligible_households\tserved_households\tnotice_protected\tappeal_protected") {
        return Err("Keep the seven-column example header unchanged".into());
    }
    if lines.len() > MAX_STEPS + 1 {
        return Err("Use at most 100 aggregate earnings steps".into());
    }
    // Browser inputs are explicitly hypothetical. Never promote uploaded labels
    // into a source-backed or eligibility claim.
    let rows = parse(input)?;
    if rows.iter().any(|r| {
        r.earnings > 1_000_000_000
            || r.benefits > 1_000_000_000
            || r.admin_hours > 8760
            || r.eligible > 1_000_000_000
    }) {
        return Err("Example limits: $1B per amount, 8760 annual administration hours, 1B aggregate households".into());
    }
    let result = analyze(&rows);
    let mut points = Vec::new();
    for (i, r) in rows.iter().enumerate() {
        let resources = r.earnings + r.benefits;
        let delta = if i == 0 {
            "null".into()
        } else {
            (resources - rows[i - 1].earnings - rows[i - 1].benefits).to_string()
        };
        points.push(format!("{{\"earnings\":{},\"benefits\":{},\"resources\":{},\"resource_change\":{},\"admin_hours\":{},\"eligible\":{},\"served\":{},\"notice\":{},\"appeal\":{}}}",r.earnings,r.benefits,resources,delta,r.admin_hours,r.eligible,r.served,r.notice,r.appeal));
    }
    Ok(format!("{{\"schema\":\"lifeline.browser-path.v1\",\"evidence\":\"user-editable synthetic aggregate scenario\",\"savings_allowed\":false,\"allocation_allowed\":false,\"rate_change_allowed\":false,\"takeup_assessed\":{},\"analysis\":{},\"rows\":[{}]}}",rows.iter().any(|r| r.eligible > 0),analysis_json(&result),points.join(",")))
}

pub fn response(input: &str) -> String {
    match evaluate_tsv(input) {
        Ok(result) => format!(
            "{{\"ok\":true,\"canonical\":{},\"result\":{result}}}",
            quote(&result)
        ),
        Err(error) => format!("{{\"ok\":false,\"error\":{}}}", quote(&error)),
    }
}

// One worker owns one module instance. Rust owns both buffers; no raw-pointer
// reconstruction or unsafe code is needed. JS writes only into the allocated
// input window and copies output before another request.
#[cfg(target_arch = "wasm32")]
mod abi {
    use super::{response, MAX_INPUT_BYTES};
    use std::sync::Mutex;
    static INPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    static OUTPUT: Mutex<Vec<u8>> = Mutex::new(Vec::new());
    #[no_mangle]
    pub extern "C" fn input_buffer(length: usize) -> *mut u8 {
        if length > MAX_INPUT_BYTES {
            return std::ptr::null_mut();
        }
        let mut input = INPUT.lock().unwrap();
        input.resize(length, 0);
        input.as_mut_ptr()
    }
    #[no_mangle]
    pub extern "C" fn evaluate() -> *const u8 {
        let input = INPUT.lock().unwrap();
        let result = match std::str::from_utf8(&input) {
            Ok(text) => response(text),
            Err(_) => "{\"ok\":false,\"error\":\"Input must be UTF-8\"}".into(),
        };
        let mut output = OUTPUT.lock().unwrap();
        *output = result.into_bytes();
        output.as_ptr()
    }
    #[no_mangle]
    pub extern "C" fn output_length() -> usize {
        OUTPUT.lock().unwrap().len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const CEDAR: &str = include_str!("../fixtures/cedar-benefit-path.tsv");
    #[test]
    fn shared_native_result_and_browser_rows_agree() {
        let result = evaluate_tsv(CEDAR).unwrap();
        assert!(result.contains(&analysis_json(&analyze(&parse(CEDAR).unwrap()))));
        assert!(result.contains("\"resources\":36000,\"resource_change\":-2000"));
        assert!(result.contains("\"savings_allowed\":false"));
    }
    #[test]
    fn rejects_overflow_and_impossible_households() {
        assert!(evaluate_tsv(&CEDAR.replace("30000\t6000", "18446744073709551615\t6000")).is_err());
        assert!(evaluate_tsv(&CEDAR.replace("1000\t820", "800\t820")).is_err());
        assert!(evaluate_tsv(&"x".repeat(MAX_INPUT_BYTES + 1)).is_err());
    }
    #[test]
    fn preserves_rights_and_unknown_takeup() {
        let changed = CEDAR.replace("true\ttrue", "false\ttrue");
        assert!(evaluate_tsv(&changed)
            .unwrap()
            .contains("\"rights_floor_pass\":false"));
        let empty_cohort = "earnings_dollars\tbenefits_dollars\tadmin_hours\teligible_households\tserved_households\tnotice_protected\tappeal_protected\n0\t100\t1\t0\t0\ttrue\ttrue\n10\t90\t1\t0\t0\ttrue\ttrue";
        assert!(evaluate_tsv(empty_cohort)
            .unwrap()
            .contains("\"takeup_assessed\":false"));
        assert_eq!(quote("\"\n\\"), "\"\\\"\\u000a\\\\\"");
    }
}
