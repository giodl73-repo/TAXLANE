export default {
  "fixture": "cedar-veteran-continuity.tsv",
  "title": "Follow the handoff. Keep continuity in view.",
  "lede": "Find where a fictional veteran cohort loses continuity between referral, intake, decision and handoff. Faster flow still has to preserve rural access, appeal and clinical safety.",
  "lane": "veterans",
  "entity": "Stage",
  "fields": [
    "name",
    "entered",
    "completed",
    "median_days",
    "rural_access_bps",
    "continuity_bps",
    "appeal",
    "clinical_safety"
  ],
  "chart": [
    "entered",
    "completed"
  ],
  "chartLabels": [
    "Entered",
    "Completed"
  ],
  "adverse": [
    "true\ttrue",
    "true\tfalse"
  ],
  "denominator": "rows[0].entered == 0",
  "metrics": [
    [
      "end_to_end_realization_bps",
      "End-to-end realization",
      "percent",
      "Last completed outcomes / first referrals; a matched synthetic chain."
    ],
    [
      "largest_loss_stage",
      "Largest loss at",
      "text",
      "Stage with the largest entered minus completed count."
    ],
    [
      "largest_loss_people",
      "Largest stage loss",
      "people",
      "This loss is not a fiscal saving."
    ],
    [
      "longest_median_wait_days",
      "Longest stage median wait",
      "days",
      "Largest stage median; not the median or total of the full journey."
    ],
    [
      "rural_access_floor_bps",
      "Lowest rural access",
      "percent",
      "Minimum across stages; never averaged away."
    ],
    [
      "continuity_floor_bps",
      "Lowest continuity",
      "percent",
      "Minimum across stages."
    ],
    [
      "rights_and_safety_pass",
      "Appeal and clinical safety",
      "boolean",
      "Both protections must remain true in every stage."
    ]
  ],
  "boundary": "No VA performance claim, clinical advice, claims adjudication or eligibility decision.",
  "brand": "COVENANT",
  "name": "covenant"
};
