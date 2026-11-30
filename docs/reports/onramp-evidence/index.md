# On-ramp evidence

Product commit: `2b4009f07aa48b751dd1fd30106eb704d7f71e92`.

All answers and charges are synthetic. Each independent case starts in a fresh HOME/data; later-run cases first complete genuine setup in that same disposable home. No inherited credentials or settings. Keys are in index.json in exact order; paste placeholders name the two fixed synthetic values in the driver. PNGs are actual private X11 xterm window captures, not text rendered to images.

| Case | Viewport/theme | Result | Files | Observation |
|---|---|---|---|---|
| 01-no-key | 80x24 dark | REACHED | [txt](80x24-dark-01-no-key.txt) [png](80x24-dark-01-no-key.png) [ansi](80x24-dark-01-no-key.ansi) |  |
| 03-browser-unavailable | 80x24 dark | REACHED | [txt](80x24-dark-03-browser-unavailable.txt) [png](80x24-dark-03-browser-unavailable.png) [ansi](80x24-dark-03-browser-unavailable.ansi) |  |
| 02-rejected-key | 80x24 dark | REACHED | [txt](80x24-dark-02-rejected-key.txt) [png](80x24-dark-02-rejected-key.png) [ansi](80x24-dark-02-rejected-key.ansi) |  |
| 15-frame-01-key | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-01-key.txt) [png](80x24-dark-15-frame-01-key.png) [ansi](80x24-dark-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-01b-masked-key.txt) [png](80x24-dark-15-frame-01b-masked-key.png) [ansi](80x24-dark-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 80x24 dark | REACHED | [txt](80x24-dark-05-ping-progress.txt) [png](80x24-dark-05-ping-progress.png) [ansi](80x24-dark-05-ping-progress.ansi) |  |
| 04-catalog-updated | 80x24 dark | FAILED TO REACH | [txt](80x24-dark-04-catalog-updated.txt) [png](80x24-dark-04-catalog-updated.png) [ansi](80x24-dark-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-02-scan.txt) [png](80x24-dark-15-frame-02-scan.png) [ansi](80x24-dark-15-frame-02-scan.ansi) |  |
| 06-free-picker | 80x24 dark | REACHED | [txt](80x24-dark-06-free-picker.txt) [png](80x24-dark-06-free-picker.png) [ansi](80x24-dark-06-free-picker.ansi) |  |
| 15-frame-03-picker | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-03-picker.txt) [png](80x24-dark-15-frame-03-picker.png) [ansi](80x24-dark-15-frame-03-picker.ansi) |  |
| 13-free-room | 80x24 dark | REACHED | [txt](80x24-dark-13-free-room.txt) [png](80x24-dark-13-free-room.png) [ansi](80x24-dark-13-free-room.ansi) |  |
| 15-frame-04-room | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-04-room.txt) [png](80x24-dark-15-frame-04-room.png) [ansi](80x24-dark-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 80x24 dark | REACHED | [txt](80x24-dark-15-frame-05-debate-pick.txt) [png](80x24-dark-15-frame-05-debate-pick.png) [ansi](80x24-dark-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 80x24 dark | FAILED TO REACH | [txt](80x24-dark-15-frame-05-default-debate.txt) [png](80x24-dark-15-frame-05-default-debate.png) [ansi](80x24-dark-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
| 07-paid-scan-consent | 80x24 dark | REACHED | [txt](80x24-dark-07-paid-scan-consent.txt) [png](80x24-dark-07-paid-scan-consent.png) [ansi](80x24-dark-07-paid-scan-consent.ansi) |  |
| 07-paid-picker | 80x24 dark | REACHED | [txt](80x24-dark-07-paid-picker.txt) [png](80x24-dark-07-paid-picker.png) [ansi](80x24-dark-07-paid-picker.ansi) |  |
| 07-paid-picker-bottom | 80x24 dark | REACHED | [txt](80x24-dark-07-paid-picker-bottom.txt) [png](80x24-dark-07-paid-picker-bottom.png) [ansi](80x24-dark-07-paid-picker-bottom.ansi) |  |
| 08-dead-and-rate-limited | 80x24 dark | REACHED | [txt](80x24-dark-08-dead-and-rate-limited.txt) [png](80x24-dark-08-dead-and-rate-limited.png) [ansi](80x24-dark-08-dead-and-rate-limited.ansi) |  |
| 08-dead-and-rate-limited-bottom | 80x24 dark | REACHED | [txt](80x24-dark-08-dead-and-rate-limited-bottom.txt) [png](80x24-dark-08-dead-and-rate-limited-bottom.png) [ansi](80x24-dark-08-dead-and-rate-limited-bottom.ansi) |  |
| 10-all-models-fail | 80x24 dark | REACHED | [txt](80x24-dark-10-all-models-fail.txt) [png](80x24-dark-10-all-models-fail.png) [ansi](80x24-dark-10-all-models-fail.ansi) |  |
| 10-all-models-fail-bottom | 80x24 dark | REACHED | [txt](80x24-dark-10-all-models-fail-bottom.txt) [png](80x24-dark-10-all-models-fail-bottom.png) [ansi](80x24-dark-10-all-models-fail-bottom.ansi) |  |
| 09-too-few-ticked | 80x24 dark | REACHED | [txt](80x24-dark-09-too-few-ticked.txt) [png](80x24-dark-09-too-few-ticked.png) [ansi](80x24-dark-09-too-few-ticked.ansi) |  |
| 04-catalog-offline | 80x24 dark | FAILED TO REACH | [txt](80x24-dark-04-catalog-offline.txt) [png](80x24-dark-04-catalog-offline.png) [ansi](80x24-dark-04-catalog-offline.ansi) | Candidate disables catalog updates for loopback providers; injected catalog failure cannot reach a fetch/fallback result. |
| 11-later-cached | 80x24 dark | REACHED | [txt](80x24-dark-11-later-cached.txt) [png](80x24-dark-11-later-cached.png) [ansi](80x24-dark-11-later-cached.ansi) |  |
| 11-later-fresh | 80x24 dark | REACHED | [txt](80x24-dark-11-later-fresh.txt) [png](80x24-dark-11-later-fresh.png) [ansi](80x24-dark-11-later-fresh.ansi) |  |
| 12-failure-continue-offered | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-continue-offered.txt) [png](80x24-dark-12-failure-continue-offered.png) [ansi](80x24-dark-12-failure-continue-offered.ansi) |  |
| 12-failure-continue-result | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-continue-result.txt) [png](80x24-dark-12-failure-continue-result.png) [ansi](80x24-dark-12-failure-continue-result.ansi) |  |
| 12-failure-retry-offered | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-retry-offered.txt) [png](80x24-dark-12-failure-retry-offered.png) [ansi](80x24-dark-12-failure-retry-offered.ansi) |  |
| 12-failure-retry-result | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-retry-result.txt) [png](80x24-dark-12-failure-retry-result.png) [ansi](80x24-dark-12-failure-retry-result.ansi) |  |
| 12-failure-quit-offered | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-quit-offered.txt) [png](80x24-dark-12-failure-quit-offered.png) [ansi](80x24-dark-12-failure-quit-offered.ansi) |  |
| 12-failure-quit-result | 80x24 dark | REACHED | [txt](80x24-dark-12-failure-quit-result.txt) [png](80x24-dark-12-failure-quit-result.png) [ansi](80x24-dark-12-failure-quit-result.ansi) |  |
| 14-doctor-failed-model | 80x24 dark | REACHED | [txt](80x24-dark-14-doctor-failed-model.txt) [png](80x24-dark-14-doctor-failed-model.png) [ansi](80x24-dark-14-doctor-failed-model.ansi) |  |
| 01-no-key | 80x24 light | REACHED | [txt](80x24-light-01-no-key.txt) [png](80x24-light-01-no-key.png) [ansi](80x24-light-01-no-key.ansi) |  |
| 15-frame-01-key | 80x24 light | REACHED | [txt](80x24-light-15-frame-01-key.txt) [png](80x24-light-15-frame-01-key.png) [ansi](80x24-light-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 80x24 light | REACHED | [txt](80x24-light-15-frame-01b-masked-key.txt) [png](80x24-light-15-frame-01b-masked-key.png) [ansi](80x24-light-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 80x24 light | REACHED | [txt](80x24-light-05-ping-progress.txt) [png](80x24-light-05-ping-progress.png) [ansi](80x24-light-05-ping-progress.ansi) |  |
| 04-catalog-updated | 80x24 light | FAILED TO REACH | [txt](80x24-light-04-catalog-updated.txt) [png](80x24-light-04-catalog-updated.png) [ansi](80x24-light-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 80x24 light | REACHED | [txt](80x24-light-15-frame-02-scan.txt) [png](80x24-light-15-frame-02-scan.png) [ansi](80x24-light-15-frame-02-scan.ansi) |  |
| 06-free-picker | 80x24 light | REACHED | [txt](80x24-light-06-free-picker.txt) [png](80x24-light-06-free-picker.png) [ansi](80x24-light-06-free-picker.ansi) |  |
| 15-frame-03-picker | 80x24 light | REACHED | [txt](80x24-light-15-frame-03-picker.txt) [png](80x24-light-15-frame-03-picker.png) [ansi](80x24-light-15-frame-03-picker.ansi) |  |
| 13-free-room | 80x24 light | REACHED | [txt](80x24-light-13-free-room.txt) [png](80x24-light-13-free-room.png) [ansi](80x24-light-13-free-room.ansi) |  |
| 15-frame-04-room | 80x24 light | REACHED | [txt](80x24-light-15-frame-04-room.txt) [png](80x24-light-15-frame-04-room.png) [ansi](80x24-light-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 80x24 light | REACHED | [txt](80x24-light-15-frame-05-debate-pick.txt) [png](80x24-light-15-frame-05-debate-pick.png) [ansi](80x24-light-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 80x24 light | FAILED TO REACH | [txt](80x24-light-15-frame-05-default-debate.txt) [png](80x24-light-15-frame-05-default-debate.png) [ansi](80x24-light-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
| 01-no-key | 80x24 mono | REACHED | [txt](80x24-mono-01-no-key.txt) [png](80x24-mono-01-no-key.png) [ansi](80x24-mono-01-no-key.ansi) |  |
| 15-frame-01-key | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-01-key.txt) [png](80x24-mono-15-frame-01-key.png) [ansi](80x24-mono-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-01b-masked-key.txt) [png](80x24-mono-15-frame-01b-masked-key.png) [ansi](80x24-mono-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 80x24 mono | REACHED | [txt](80x24-mono-05-ping-progress.txt) [png](80x24-mono-05-ping-progress.png) [ansi](80x24-mono-05-ping-progress.ansi) |  |
| 04-catalog-updated | 80x24 mono | FAILED TO REACH | [txt](80x24-mono-04-catalog-updated.txt) [png](80x24-mono-04-catalog-updated.png) [ansi](80x24-mono-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-02-scan.txt) [png](80x24-mono-15-frame-02-scan.png) [ansi](80x24-mono-15-frame-02-scan.ansi) |  |
| 06-free-picker | 80x24 mono | REACHED | [txt](80x24-mono-06-free-picker.txt) [png](80x24-mono-06-free-picker.png) [ansi](80x24-mono-06-free-picker.ansi) |  |
| 15-frame-03-picker | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-03-picker.txt) [png](80x24-mono-15-frame-03-picker.png) [ansi](80x24-mono-15-frame-03-picker.ansi) |  |
| 13-free-room | 80x24 mono | REACHED | [txt](80x24-mono-13-free-room.txt) [png](80x24-mono-13-free-room.png) [ansi](80x24-mono-13-free-room.ansi) |  |
| 15-frame-04-room | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-04-room.txt) [png](80x24-mono-15-frame-04-room.png) [ansi](80x24-mono-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 80x24 mono | REACHED | [txt](80x24-mono-15-frame-05-debate-pick.txt) [png](80x24-mono-15-frame-05-debate-pick.png) [ansi](80x24-mono-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 80x24 mono | FAILED TO REACH | [txt](80x24-mono-15-frame-05-default-debate.txt) [png](80x24-mono-15-frame-05-default-debate.png) [ansi](80x24-mono-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
| 01-no-key | 140x42 dark | REACHED | [txt](140x42-dark-01-no-key.txt) [png](140x42-dark-01-no-key.png) [ansi](140x42-dark-01-no-key.ansi) |  |
| 03-browser-unavailable | 140x42 dark | REACHED | [txt](140x42-dark-03-browser-unavailable.txt) [png](140x42-dark-03-browser-unavailable.png) [ansi](140x42-dark-03-browser-unavailable.ansi) |  |
| 02-rejected-key | 140x42 dark | REACHED | [txt](140x42-dark-02-rejected-key.txt) [png](140x42-dark-02-rejected-key.png) [ansi](140x42-dark-02-rejected-key.ansi) |  |
| 15-frame-01-key | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-01-key.txt) [png](140x42-dark-15-frame-01-key.png) [ansi](140x42-dark-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-01b-masked-key.txt) [png](140x42-dark-15-frame-01b-masked-key.png) [ansi](140x42-dark-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 140x42 dark | REACHED | [txt](140x42-dark-05-ping-progress.txt) [png](140x42-dark-05-ping-progress.png) [ansi](140x42-dark-05-ping-progress.ansi) |  |
| 04-catalog-updated | 140x42 dark | FAILED TO REACH | [txt](140x42-dark-04-catalog-updated.txt) [png](140x42-dark-04-catalog-updated.png) [ansi](140x42-dark-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-02-scan.txt) [png](140x42-dark-15-frame-02-scan.png) [ansi](140x42-dark-15-frame-02-scan.ansi) |  |
| 06-free-picker | 140x42 dark | REACHED | [txt](140x42-dark-06-free-picker.txt) [png](140x42-dark-06-free-picker.png) [ansi](140x42-dark-06-free-picker.ansi) |  |
| 15-frame-03-picker | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-03-picker.txt) [png](140x42-dark-15-frame-03-picker.png) [ansi](140x42-dark-15-frame-03-picker.ansi) |  |
| 13-free-room | 140x42 dark | REACHED | [txt](140x42-dark-13-free-room.txt) [png](140x42-dark-13-free-room.png) [ansi](140x42-dark-13-free-room.ansi) |  |
| 15-frame-04-room | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-04-room.txt) [png](140x42-dark-15-frame-04-room.png) [ansi](140x42-dark-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 140x42 dark | REACHED | [txt](140x42-dark-15-frame-05-debate-pick.txt) [png](140x42-dark-15-frame-05-debate-pick.png) [ansi](140x42-dark-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 140x42 dark | FAILED TO REACH | [txt](140x42-dark-15-frame-05-default-debate.txt) [png](140x42-dark-15-frame-05-default-debate.png) [ansi](140x42-dark-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
| 07-paid-scan-consent | 140x42 dark | REACHED | [txt](140x42-dark-07-paid-scan-consent.txt) [png](140x42-dark-07-paid-scan-consent.png) [ansi](140x42-dark-07-paid-scan-consent.ansi) |  |
| 07-paid-picker | 140x42 dark | REACHED | [txt](140x42-dark-07-paid-picker.txt) [png](140x42-dark-07-paid-picker.png) [ansi](140x42-dark-07-paid-picker.ansi) |  |
| 07-paid-picker-bottom | 140x42 dark | REACHED | [txt](140x42-dark-07-paid-picker-bottom.txt) [png](140x42-dark-07-paid-picker-bottom.png) [ansi](140x42-dark-07-paid-picker-bottom.ansi) |  |
| 08-dead-and-rate-limited | 140x42 dark | REACHED | [txt](140x42-dark-08-dead-and-rate-limited.txt) [png](140x42-dark-08-dead-and-rate-limited.png) [ansi](140x42-dark-08-dead-and-rate-limited.ansi) |  |
| 08-dead-and-rate-limited-bottom | 140x42 dark | REACHED | [txt](140x42-dark-08-dead-and-rate-limited-bottom.txt) [png](140x42-dark-08-dead-and-rate-limited-bottom.png) [ansi](140x42-dark-08-dead-and-rate-limited-bottom.ansi) |  |
| 10-all-models-fail | 140x42 dark | REACHED | [txt](140x42-dark-10-all-models-fail.txt) [png](140x42-dark-10-all-models-fail.png) [ansi](140x42-dark-10-all-models-fail.ansi) |  |
| 10-all-models-fail-bottom | 140x42 dark | REACHED | [txt](140x42-dark-10-all-models-fail-bottom.txt) [png](140x42-dark-10-all-models-fail-bottom.png) [ansi](140x42-dark-10-all-models-fail-bottom.ansi) |  |
| 09-too-few-ticked | 140x42 dark | REACHED | [txt](140x42-dark-09-too-few-ticked.txt) [png](140x42-dark-09-too-few-ticked.png) [ansi](140x42-dark-09-too-few-ticked.ansi) |  |
| 04-catalog-offline | 140x42 dark | FAILED TO REACH | [txt](140x42-dark-04-catalog-offline.txt) [png](140x42-dark-04-catalog-offline.png) [ansi](140x42-dark-04-catalog-offline.ansi) | Candidate disables catalog updates for loopback providers; injected catalog failure cannot reach a fetch/fallback result. |
| 11-later-cached | 140x42 dark | REACHED | [txt](140x42-dark-11-later-cached.txt) [png](140x42-dark-11-later-cached.png) [ansi](140x42-dark-11-later-cached.ansi) |  |
| 11-later-fresh | 140x42 dark | REACHED | [txt](140x42-dark-11-later-fresh.txt) [png](140x42-dark-11-later-fresh.png) [ansi](140x42-dark-11-later-fresh.ansi) |  |
| 12-failure-continue-offered | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-continue-offered.txt) [png](140x42-dark-12-failure-continue-offered.png) [ansi](140x42-dark-12-failure-continue-offered.ansi) |  |
| 12-failure-continue-result | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-continue-result.txt) [png](140x42-dark-12-failure-continue-result.png) [ansi](140x42-dark-12-failure-continue-result.ansi) |  |
| 12-failure-retry-offered | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-retry-offered.txt) [png](140x42-dark-12-failure-retry-offered.png) [ansi](140x42-dark-12-failure-retry-offered.ansi) |  |
| 12-failure-retry-result | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-retry-result.txt) [png](140x42-dark-12-failure-retry-result.png) [ansi](140x42-dark-12-failure-retry-result.ansi) |  |
| 12-failure-quit-offered | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-quit-offered.txt) [png](140x42-dark-12-failure-quit-offered.png) [ansi](140x42-dark-12-failure-quit-offered.ansi) |  |
| 12-failure-quit-result | 140x42 dark | REACHED | [txt](140x42-dark-12-failure-quit-result.txt) [png](140x42-dark-12-failure-quit-result.png) [ansi](140x42-dark-12-failure-quit-result.ansi) |  |
| 14-doctor-failed-model | 140x42 dark | REACHED | [txt](140x42-dark-14-doctor-failed-model.txt) [png](140x42-dark-14-doctor-failed-model.png) [ansi](140x42-dark-14-doctor-failed-model.ansi) |  |
| 01-no-key | 140x42 light | REACHED | [txt](140x42-light-01-no-key.txt) [png](140x42-light-01-no-key.png) [ansi](140x42-light-01-no-key.ansi) |  |
| 15-frame-01-key | 140x42 light | REACHED | [txt](140x42-light-15-frame-01-key.txt) [png](140x42-light-15-frame-01-key.png) [ansi](140x42-light-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 140x42 light | REACHED | [txt](140x42-light-15-frame-01b-masked-key.txt) [png](140x42-light-15-frame-01b-masked-key.png) [ansi](140x42-light-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 140x42 light | REACHED | [txt](140x42-light-05-ping-progress.txt) [png](140x42-light-05-ping-progress.png) [ansi](140x42-light-05-ping-progress.ansi) |  |
| 04-catalog-updated | 140x42 light | FAILED TO REACH | [txt](140x42-light-04-catalog-updated.txt) [png](140x42-light-04-catalog-updated.png) [ansi](140x42-light-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 140x42 light | REACHED | [txt](140x42-light-15-frame-02-scan.txt) [png](140x42-light-15-frame-02-scan.png) [ansi](140x42-light-15-frame-02-scan.ansi) |  |
| 06-free-picker | 140x42 light | REACHED | [txt](140x42-light-06-free-picker.txt) [png](140x42-light-06-free-picker.png) [ansi](140x42-light-06-free-picker.ansi) |  |
| 15-frame-03-picker | 140x42 light | REACHED | [txt](140x42-light-15-frame-03-picker.txt) [png](140x42-light-15-frame-03-picker.png) [ansi](140x42-light-15-frame-03-picker.ansi) |  |
| 13-free-room | 140x42 light | REACHED | [txt](140x42-light-13-free-room.txt) [png](140x42-light-13-free-room.png) [ansi](140x42-light-13-free-room.ansi) |  |
| 15-frame-04-room | 140x42 light | REACHED | [txt](140x42-light-15-frame-04-room.txt) [png](140x42-light-15-frame-04-room.png) [ansi](140x42-light-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 140x42 light | REACHED | [txt](140x42-light-15-frame-05-debate-pick.txt) [png](140x42-light-15-frame-05-debate-pick.png) [ansi](140x42-light-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 140x42 light | FAILED TO REACH | [txt](140x42-light-15-frame-05-default-debate.txt) [png](140x42-light-15-frame-05-default-debate.png) [ansi](140x42-light-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
| 01-no-key | 140x42 mono | REACHED | [txt](140x42-mono-01-no-key.txt) [png](140x42-mono-01-no-key.png) [ansi](140x42-mono-01-no-key.ansi) |  |
| 15-frame-01-key | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-01-key.txt) [png](140x42-mono-15-frame-01-key.png) [ansi](140x42-mono-15-frame-01-key.ansi) |  |
| 15-frame-01b-masked-key | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-01b-masked-key.txt) [png](140x42-mono-15-frame-01b-masked-key.png) [ansi](140x42-mono-15-frame-01b-masked-key.ansi) |  |
| 05-ping-progress | 140x42 mono | REACHED | [txt](140x42-mono-05-ping-progress.txt) [png](140x42-mono-05-ping-progress.png) [ansi](140x42-mono-05-ping-progress.ansi) |  |
| 04-catalog-updated | 140x42 mono | FAILED TO REACH | [txt](140x42-mono-04-catalog-updated.txt) [png](140x42-mono-04-catalog-updated.png) [ansi](140x42-mono-04-catalog-updated.ansi) | Custom offline provider selects local catalog; no successful remote update shown. |
| 15-frame-02-scan | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-02-scan.txt) [png](140x42-mono-15-frame-02-scan.png) [ansi](140x42-mono-15-frame-02-scan.ansi) |  |
| 06-free-picker | 140x42 mono | REACHED | [txt](140x42-mono-06-free-picker.txt) [png](140x42-mono-06-free-picker.png) [ansi](140x42-mono-06-free-picker.ansi) |  |
| 15-frame-03-picker | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-03-picker.txt) [png](140x42-mono-15-frame-03-picker.png) [ansi](140x42-mono-15-frame-03-picker.ansi) |  |
| 13-free-room | 140x42 mono | REACHED | [txt](140x42-mono-13-free-room.txt) [png](140x42-mono-13-free-room.png) [ansi](140x42-mono-13-free-room.ansi) |  |
| 15-frame-04-room | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-04-room.txt) [png](140x42-mono-15-frame-04-room.png) [ansi](140x42-mono-15-frame-04-room.ansi) |  |
| 15-frame-05-debate-pick | 140x42 mono | REACHED | [txt](140x42-mono-15-frame-05-debate-pick.txt) [png](140x42-mono-15-frame-05-debate-pick.png) [ansi](140x42-mono-15-frame-05-debate-pick.ansi) |  |
| 15-frame-05-default-debate | 140x42 mono | FAILED TO REACH | [txt](140x42-mono-15-frame-05-default-debate.txt) [png](140x42-mono-15-frame-05-default-debate.png) [ansi](140x42-mono-15-frame-05-default-debate.ansi) | Default debate failed with MODEL UNAVAILABLE / no verdict; no setting changed or workaround applied. |
