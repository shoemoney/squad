# Scheduled catalog refresh

Base commit `bad0fc581` on `origin/main`. The pre-refresh comparison reproduced
the three findings from [workflow run 47504148738](https://github.com/shoemoney/squad/actions/runs/47504148738).
The [capture manifest](raw/capture.json) records the UTC capture time and maps
each tracked model ID to its verbatim endpoint response. The
[model list](raw/models.json) and all 38 endpoint responses came from the public
OpenRouter catalog API. No generation requests were made.

| Model | Verified change | Catalog update |
|---|---|---|
| `google/lyria-3-pro-preview` | One operational audio endpoint, up from zero in the baseline | Cleared the availability warning. Lyria remains excluded from chat selection. |
| `meta/muse-wonder` | Web search now lists $0.0025 per request. The top provider is marked moderated, and both listed endpoints are operational. | Updated the baseline and numeric snapshot. Prompt and completion remain $4 and $20 per million tokens. |
| `deepseek/deepseek-v4.1-flash` | Prompt pricing decreased from $0.0505 to $0.0503 per million tokens. The model list dropped `top_a`, and all 32 listed endpoints are operational. | Updated pricing and supported parameters in the baseline and numeric snapshot. |

[Pre-refresh comparison](report.md)

Endpoint filenames percent-encode the exact ID. The manifest records the original
ID so readers can locate every file. Historical captures still replay in their
original layout. The post-refresh audit of the captured responses printed
`No metadata drift.`
