use squad_tui::markdown::MarkdownRenderer;
#[test]
fn shared_markdown_layout_removes_syntax_wraps_wide_text_and_reuses_cache() {
    let source = "# Full result\n\n\n\n**Champion:** *alpha*\n\n### high / likely · One database can fail\n\n- 界界 durable jobs\n- `lease` fences writes\n\n[Evidence](https://example.invalid)\n\n```rust\nlet durable = true;\n```\n";
    for width in [20, 80, 82] {
        let mut renderer = MarkdownRenderer::new();
        renderer.update("fixture", source, true, width);
        let rows = renderer.visible_rows(0..renderer.row_count());
        for line in &rows.lines {
            let text = line.to_string();
            assert!(
                !text.trim_start().starts_with("# ") && !text.contains("**"),
                "{text}"
            );
            assert!(line.width() <= width, "{text}");
        }
        assert!(
            rows.lines
                .iter()
                .any(|line| line.to_string().contains("Champion: alpha"))
        );
        let before = renderer.stats();
        renderer.update("fixture", source, true, width);
        assert_eq!(before, renderer.stats());
    }
}
