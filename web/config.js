export default {
  "fixture": "cedar-caseflow.tsv",
  "title": "More resolution. Rights stay in view.",
  "lede": "Compare fictional aggregate caseflow with counsel, victim notice, liberty and disparity. A faster docket cannot stand in for rights-compliant justice.",
  "lane": "justice-general-government",
  "entity": "Segment",
  "fields": [
    "name",
    "filed",
    "terminated",
    "pending_start",
    "pending_end",
    "median_days",
    "counsel_bps",
    "victim_notice_bps",
    "detention_days",
    "disparity_milli"
  ],
  "chart": [
    "filed",
    "terminated"
  ],
  "chartLabels": [
    "Filed (cases)",
    "Terminated (cases)"
  ],
  "adverse": [
    "9000\t8600",
    "7000\t8600"
  ],
  "denominator": "rows.iter().map(|r| r.filed).sum::<u64>() == 0",
  "metrics": [
    [
      "filed",
      "Filed matters",
      "cases",
      "Aggregate fictional workload; not individual people."
    ],
    [
      "terminated",
      "Terminated matters",
      "cases",
      "Termination is not necessarily a favorable or just outcome."
    ],
    [
      "resolution_bps",
      "Termination / filing ratio",
      "percent",
      "Period flow ratio; not a matched individual success rate."
    ],
    [
      "pending_change",
      "Change in pending matters",
      "cases",
      "End minus start."
    ],
    [
      "accounting_reconciles",
      "Aggregate accounting reconciles",
      "boolean",
      "Start + filed - terminated = end; separate from rights."
    ],
    [
      "longest_median_days",
      "Longest segment median",
      "days",
      "Not the median of all matters."
    ],
    [
      "counsel_floor_bps",
      "Lowest counsel access",
      "percent",
      "Illustrative floor: at least 90%."
    ],
    [
      "victim_notice_floor_bps",
      "Lowest victim notice",
      "percent",
      "Illustrative floor: at least 90%."
    ],
    [
      "longest_detention_days",
      "Longest detention observation",
      "days",
      "Illustrative ceiling: 30 days, not a legal standard."
    ],
    [
      "worst_disparity_milli",
      "Largest disparity ratio",
      "ratio",
      "Illustrative ceiling: 1.100, not a validated fairness test."
    ],
    [
      "rights_floor_pass",
      "All illustrative rights floors met",
      "boolean",
      "Counsel, notice, liberty and disparity remain independent of throughput."
    ]
  ],
  "boundary": "No legal advice, risk score, sentencing, detention, prosecution, adjudication or individual justice decision.",
  "brand": "TRIBUNAL",
  "name": "tribunal"
};
