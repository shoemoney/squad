use squad_core::banner::{BannerMode, render, render_default};

#[test]
fn unsupported_glyphs_and_empty_labels_are_not_lost() {
    assert_eq!(render_default("PLAN 界"), "PLAN 界");
    let narrow = render("PLAN 界", 7, BannerMode::On);
    assert_eq!(narrow.label, "PLAN 界");
    assert!(narrow.width() <= 7);
    assert_eq!(render_default("\x1b\nOPENING\t"), render_default("OPENING"));
    assert!(render("  ", 80, BannerMode::On).lines.is_empty());
    assert_eq!(render_default(""), "");
}
