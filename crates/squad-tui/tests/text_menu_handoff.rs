use ratatui::{buffer::Buffer, layout::Rect};
use squad_tui::{
    fx::ColorTier,
    theme::Theme,
    widgets::menu::{Menu, OptionRow},
};

#[test]
fn contextual_ligatures_must_not_silently_clip_a_menu_price() {
    let mut menu = Menu::new(
        vec!["Ligature fixture".into()],
        vec![OptionRow {
            key: 'a',
            label: "لا".repeat(32),
            compact_label: None,
            description: String::new(),
            price: Some("$1.00".into()),
            action: (),
        }],
        0,
    );
    menu.icons = vec![('a', "•".into())];
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    menu.render(
        buffer.area,
        &mut buffer,
        &Theme::new(ColorTier::NoColor),
        false,
    );
    let screen = buffer
        .content
        .chunks(80)
        .map(|row| row.iter().map(|c| c.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n");
    if let Ok(path) = std::env::var("TEXT_SAFETY_MENU_CAPTURE") {
        std::fs::write(path, &screen).unwrap();
    }
    assert!(
        screen.contains("$1.00") || screen.contains('…'),
        "menu price was clipped without an omission marker:\n{screen}"
    );
}
