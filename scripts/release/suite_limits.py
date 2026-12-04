"""Source-controlled wall budgets for the complete release inventory.

These bound scheduling, not assertions: per-journey deadlines remain in their
owners' tests. No runtime override or published-tag bypass is provided.
"""
TUI_LAUNCH_SECONDS = 90 * 60
SUITE_WALL_SECONDS = {"cli": 35 * 60, "tui": 120 * 60, "mcp-data": 35 * 60}
