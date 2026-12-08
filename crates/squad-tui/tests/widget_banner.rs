use ratatui::{buffer::Buffer, layout::Rect};
use squad_core::banner::{Banner, BannerMode};
use squad_tui::{
    fx::{ColorTier, Palette},
    widgets::banner::*,
};
#[test]
fn cached_and_uncached_draws_match_and_clip() {
    let view = BannerView::new(Banner::Round(3), BannerMode::On);
    for width in 0..125 {
        let mut a = Buffer::empty(Rect::new(0, 0, 130, 10));
        let mut b = a.clone();
        let area = Rect::new(2, 1, width, 8);
        let palette = Palette::new(ColorTier::Ansi16);
        let r = render(&view, area, &mut a, &palette);
        let mut cache = BannerCache::default();
        let art = cache.get("ROUND 3", BannerMode::On, width);
        assert_eq!(r, render_art(&art, area, &mut b, &palette));
        assert_eq!(a, b);
        assert_eq!(a[(0, 0)].symbol(), " ");
    }
}
