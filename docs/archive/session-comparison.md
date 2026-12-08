> Historical report. Source files were removed during the docs cleanup; this report is the record.

# Four-session DeepSeek comparison (zh / en / hy / rust)

Date: 2026-12-07. Model: `opencode-go/deepseek-v4.1-flash`
(DeepSeek-V4.1-Flash-1017, `variant: high`). Agent: OpenCode `general`.
Each session wrote both `list_stats` and `order_merge` from the prompt only and
was told not to read `tasks/`, `bench/`, `research/`, compiler source or
fixtures. Each task had a two-attempt budget.

| surface | session id | first try | attempts | source |
|---|---|---|---|---|
| zh | `ses_dad27265effePyZgJGJ8dnoIWi` | 2/2 | 2 | agent scratch (removed) |
| en | `ses_dad26af43ffesfQ3vqjqRmzpww` | 2/2 | 2 | agent scratch (removed) |
| hy | `ses_dad1fa82fffeI01vTNzFH3i9FE` | 2/2 | 2 | agent scratch (removed) |
| rust | `ses_dad2632aaffemtL3JShh3ZoUO4` | 2/2 | 2 | agent scratch (removed) |

All eight programs printed the exact expected stdout on the first attempt:
`108` / `42` for `list_stats`, `1000` for `order_merge`. The `attempts` column is
the total across both tasks, so 2 means one attempt per task.

## Measured session usage

Read from `~/.local/share/opencode/opencode.db` (`session_v2`) after the
sessions went idle:

| surface | input raw | cache read | cache write | output raw | reasoning | duration |
|---|---|---|---|---|---|---|
| zh | 4,970 | 18,176 | 0 | 780 | 0 | 20,103 ms |
| en | 1,918 | 15,104 | 0 | 707 | 41 | 15,124 ms |
| hy | 2,272 | 20,864 | 0 | 725 | 144 | 14,937 ms |
| rust | 1,372 | 14,208 | 0 | 731 | 0 | 12,483 ms |

`input raw` is `tokens_input` (non-cached). Total input is
`tokens_input + tokens_cache_read`. Total output is
`tokens_output + tokens_reasoning`.

## Cost estimate

Off-peak DeepSeek `deepseek-flash` list prices were used:
$0.15/M cache-miss input, $0.003/M cache-hit input, $0.60/M output. The
sessions ran at 23:31-23:33 UTC, outside peak hours. Cache writes were zero.

```
cost = (raw_input * 0.15 + cache_read * 0.003 + total_output * 0.60) / 1e6
```

| surface | session cost | per successful task |
|---|---|---|
| zh | $0.001268 | $0.000634 |
| en | $0.000782 | $0.000391 |
| hy | $0.000925 | $0.000462 |
| rust | $0.000687 | $0.000344 |

These are estimates, not bills. `results.jsonl` is the dashboard input;
`make_results.py` records how the database columns were mapped.

## Caveats

One session per surface, two small tasks, one model, default sampling. The
Chinese and hybrid sessions made an extra model/tool step, so their higher
token counts are not evidence that those surfaces are intrinsically more
expensive. The agent harness (system prompt and tools) dominates these session
totals; the Dyan prompt is only about 0.6k tokens of a ~5.3k-token first step.
The tasks do not call `push`/`len`, so the new `推`/`长` aliases were not
exercised.

Do not rank the surfaces from this sample. See `../RESULTS.md` §10 for the full
comparison and the next experiment.
