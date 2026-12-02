# Theme capture report

Product source: `cae1d0a170890a8094fe1dee97ac343abad58d89`. **76/76 cases reached**, nineteen built-ins at 80×24. The capture pass completed in **84.0 seconds**, excluding the already completed binary build. All 76 final PNGs were visually reviewed.

[Complete screenshot grid](grid.md) · [visual review](visual-review.md) · [input and launch manifest](index.json) · [binary provenance](binary.json) · [cleanup](cleanup.json) · [implementation handoff](implementation-report.md).

Each theme has start, streamed Markdown/code, Now what, and picker captures. These are actual private xterm windows. Source PNGs, terminal text and ANSI cells remain unchanged. Provider answers and charges are synthetic loopback fixtures; no inherited credentials or paid calls were used.

The CLI binary came from the frozen workspace gate. This capture command reused that binary and the existing mock fixture, with their SHA-256 values recorded in binary.json:

```sh
CARGO_BUILD_JOBS=8 python3 scripts/onramp-evidence.py --themes --skip-build --output docs/reports/theme-evidence
```

To reproduce from a clean checkout, first run:

```sh
CARGO_BUILD_JOBS=8 cargo build -p squad-cli --bin squad --example mock_openrouter
```

The driver requires tmux, X11, xterm, xdotool, ImageMagick and Tesseract. It verifies synthetic-key masking, capture reachability and process ownership. Cleanup confirms the private tmux server is gone, xterm is reaped, and the fixture was terminated deliberately (exit -15).

Default-parallel workspace gate: **2,736 reported passes, 0 failures, 15 ignored**; formatting and Clippy with warnings denied passed. [Gate log](full-gate.log) · [validation metadata](validation.json).

Next: open the grid to inspect a theme, use `/theme` in Squad, or follow the custom-theme instructions in the implementation handoff.

verified
