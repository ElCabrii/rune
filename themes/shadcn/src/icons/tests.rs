use super::{Ic, icon};

#[test]
fn all_icons_rasterize() {
    for library in 0..5 {
        for ic in Ic::ALL {
            let icon = icon(library, ic);
            assert!(icon.body.starts_with("<svg"), "{library} {ic:?}");
            assert!(icon.view_box().is_some(), "{library} {ic:?}");
            let (_, _, pixels) = rune::image::svg_rgba(icon.body.as_bytes(), 32)
                .unwrap_or_else(|error| panic!("{library} {ic:?}: {error}"));
            assert!(pixels.chunks_exact(4).any(|pixel| pixel[3] != 0), "{library} {ic:?}");
            let coverage = rune::text::icon::icon_coverage(icon, 32);
            assert!(coverage.iter().any(|&pixel| pixel != 0), "{library} {ic:?}");
        }
    }
    for ic in Ic::ALL {
        assert!(std::ptr::eq(icon(usize::MAX, ic), icon(0, ic)));
    }
}
