# Question-first whole-job quote

Branch `fix/v1.0.0-question-first-quote`, based on release `d3577a5e9`.
Source: ranked item 3 of the release mode-consistency readthrough.

Before implementation, both paid-roster regressions fail because QuestionFirst
returns Accepted and allocates ordinary reply work before presenting a price.
The free-only zero-limit control passes. Tests use only the offline provider.
The first fixture attempt accidentally retained the earlier paid catalog mock;
resetting that mock makes the free control valid. Both logs are preserved.

Implementation and final qualification are in progress.
