// Reference captured from the pre-theme-data implementation. This includes cell
// foreground/background/modifiers, member identities, panels and selection.
macro_rules! legacy_theme_contract {
    ($theme:expr) => {{
        use ratatui::{buffer::Buffer,layout::Rect,text::Line,widgets::{Paragraph,Widget}};
        let theme=$theme;
        let mut buf=Buffer::empty(Rect::new(0,0,80,24));
        theme.panel("Panel").render(Rect::new(0,0,40,12),&mut buf);
        theme.panel_focused("Focused").render(Rect::new(40,0,40,12),&mut buf);
        theme.overlay("Overlay").render(Rect::new(0,12,80,12),&mut buf);
        let styles=[theme.body(),theme.quiet_chrome(),theme.rule(),theme.accent(),theme.focus_label(),theme.event_accent(),theme.chrome(),theme.success(),theme.warning(),theme.error(),theme.selected()];
        for (i,style) in styles.into_iter().enumerate() {
            Line::styled(format!("Style {i}: Aa 123 !?"),style).render(Rect::new(2,i as u16,36,1),&mut buf);
        }
        for slot in 0..12 {
            let nick=if slot<7 {squad_tui::fx::palette::MEMBERS[slot]} else {"extra"};
            Paragraph::new(format!("Member {slot}: @{nick}" )).style(theme.author(nick,slot)).render(Rect::new(42,slot as u16,36,1),&mut buf);
        }
        theme.dim_outside(&mut buf,Rect::new(0,0,80,24),Rect::new(0,12,80,12));
        theme.palette.finish_buffer(&mut buf);
        format!("{buf:?}")
    }};
}
