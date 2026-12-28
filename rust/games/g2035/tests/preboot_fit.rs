//! M11a (28 Dec 2026): nothing on this game's pre-boot menu is cut with an ellipsis at 1080p or 720p: the title, the
//! controller labels and the keyboard lines all fit by shrinking or wrapping.

#[test]
fn preboot_fits_without_an_ellipsis() {
    let spec = g2035::spec();
    for (w, h) in [(1920, 1080), (1280, 720)] {
        let cut =
            native_engine::frontdoor::preboot::cut_items(&spec.info.title, &spec.info.sheet, w, h)
                .unwrap();
        assert!(cut.is_empty(), "cut at {w}x{h}: {cut:?}");
    }
}
