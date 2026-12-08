//! Bounded editable synthetic task; no new domain arithmetic.
use crate::{analysis_json, analyze, parse};
use std::fmt::Write;
pub const MAX_INPUT_BYTES: usize = 65_536;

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
        return Err("Use at most 64 KiB of synthetic aggregate rows".into());
    }
    if let Some(query) = input.strip_prefix("abr-source:") {
        return crate::official::source_selection(query);
    }
    let lines: Vec<_> = input
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    if lines.first().copied() != Some("stage\tentered\tcompleted\tmedian_days\trural_access_bps\tcontinuity_bps\tappeal_protected\tclinical_safety_pass") { return Err("Keep the synthetic example header unchanged".into()); }
    if lines.len() > 101 {
        return Err("Use at most 100 synthetic aggregate rows".into());
    }
    for line in lines.iter().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 8 {
            return Err("Unexpected column count".into());
        }
        if fields[0].is_empty()
            || fields[0].len() > 64
            || !fields[0]
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c))
        {
            return Err(
                "Use a short synthetic row identifier (letters, digits, hyphen or underscore)"
                    .into(),
            );
        }
        for value in fields.iter().skip(1) {
            if *value == "true" || *value == "false" {
                continue;
            }
            if value.parse::<u64>().map_or(true, |n| n > 1_000_000_000) {
                return Err("Numeric cells must be integers from 0 to 1 billion; missing observations are not zero".into());
            }
        }
    }
    let rows = parse(input)?;
    if rows[0].entered == 0 {
        return Err(
            "The comparison needs a nonzero denominator; no rate is inferred from missing activity"
                .into(),
        );
    }
    let analysis = analysis_json(&analyze(&rows));
    let points = rows.iter().map(|r| format!("{{\"name\":\"{}\",\"entered\":{},\"completed\":{},\"median_days\":{},\"rural_access_bps\":{},\"continuity_bps\":{},\"appeal\":{},\"clinical_safety\":{}}}",r.name,r.entered,r.completed,r.median_days,r.rural_access_bps,r.continuity_bps,r.appeal,r.clinical_safety)).collect::<Vec<_>>();
    Ok(format!("{{\"schema\":\"covenant.browser.v1\",\"evidence\":\"editable synthetic aggregate scenario\",\"analysis\":{},\"rows\":[{}],\"authority\":{{\"individual_decision\":false,\"official_outcome\":false,\"savings\":false,\"allocation\":false,\"rate_change\":false}}}}", analysis, points.join(",")))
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
    const FIXTURE: &str = include_str!("../fixtures/cedar-veteran-continuity.tsv");
    #[test]
    fn browser_uses_native_assessment_and_keeps_authority_closed() {
        let result = evaluate_tsv(FIXTURE).unwrap();
        assert!(result.contains(&analysis_json(&analyze(&parse(FIXTURE).unwrap()))));
        assert!(result.contains("\"individual_decision\":false"));
    }
    #[test]
    fn rejects_unbounded_missing_and_unsafe_inputs() {
        assert!(evaluate_tsv(&"x".repeat(65_537)).is_err());
        assert!(evaluate_tsv(&FIXTURE.replacen("10000", "18446744073709551615", 1)).is_err());
        assert!(evaluate_tsv(&FIXTURE.replace("stage\tentered\tcompleted\tmedian_days\trural_access_bps\tcontinuity_bps\tappeal_protected\tclinical_safety_pass", "person_name")).is_err());
        assert!(evaluate_tsv(&FIXTURE.replace("referral", "unsafe\"name")).is_err());
    }
}
