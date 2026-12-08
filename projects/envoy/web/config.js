export default {
  "fixture": "cedar-assistance-realization.tsv",
  "title": "Money moved. Outcome still to prove.",
  "lede": "Compare a fictional assistance portfolio from obligation through disbursement, verified output and durable outcome. Keep local ownership, diversion and do-no-harm constraints separate.",
  "lane": "international-affairs",
  "entity": "Portfolio",
  "fields": [
    "name",
    "obligated",
    "disbursed",
    "verified_output_bps",
    "durable_outcome_bps",
    "local_partner_bps",
    "diversion_risk_bps",
    "do_no_harm"
  ],
  "chart": [
    "obligated",
    "disbursed"
  ],
  "chartLabels": [
    "Obligated ($M)",
    "Disbursed ($M)"
  ],
  "adverse": [
    "600\ttrue",
    "600\tfalse"
  ],
  "denominator": "rows.iter().map(|r| r.obligated).sum::<u64>() == 0 || rows.iter().map(|r| r.disbursed).sum::<u64>() == 0",
  "metrics": [
    [
      "obligated_millions",
      "Obligated",
      "millions",
      "Synthetic commitments; not delivered output."
    ],
    [
      "disbursed_millions",
      "Disbursed",
      "millions",
      "Payments; not durable outcomes."
    ],
    [
      "disbursement_bps",
      "Disbursement share",
      "percent",
      "Disbursements / obligations in these matched fictional portfolios."
    ],
    [
      "verified_output_bps",
      "Weighted verified output",
      "percent",
      "Disbursement-weighted illustrative observation."
    ],
    [
      "durable_outcome_bps",
      "Weighted durable outcome",
      "percent",
      "Distinct from payment and verified output; not causal attribution."
    ],
    [
      "largest_delivery_gap_portfolio",
      "Largest payment gap at",
      "text",
      "Obligated minus disbursed within this synthetic matched cohort only."
    ],
    [
      "largest_delivery_gap_millions",
      "Largest payment gap",
      "millions",
      "Not an admitted saving or unspent official balance."
    ],
    [
      "local_partner_floor_bps",
      "Lowest local-partner share",
      "percent",
      "Independent floor: at least 50% in this illustrative screen."
    ],
    [
      "diversion_risk_ceiling_bps",
      "Highest diversion-risk observation",
      "percent",
      "Independent ceiling: at most 10%, not an operational risk estimate."
    ],
    [
      "do_no_harm_pass",
      "Do-no-harm constraint",
      "boolean",
      "Every portfolio must preserve this declared constraint."
    ],
    [
      "promotion_floor_pass",
      "All illustrative floors met",
      "boolean",
      "Local ownership, diversion and harm remain simultaneous; no actual promotion authority."
    ]
  ],
  "boundary": "No country ranking, award decision, diplomatic instruction, operational plan or official outcome claim.",
  "brand": "ENVOY",
  "name": "envoy"
};
