//! Every game's icon can be shown while it runs.

use std::path::Path;

use retro2d::shared::icon;

#[test]
fn every_game_has_an_icon_that_a_window_can_show() {
    let packaging = Path::new(env!("CARGO_MANIFEST_DIR")).join("packaging");
    let mut games = 0;
    for entry in std::fs::read_dir(packaging).unwrap() {
        let folder = entry.unwrap().path();
        if !folder.join("title").is_file() {
            continue;
        }
        let name = folder.file_name().unwrap().to_str().unwrap().to_owned();
        let png = std::fs::read(folder.join(format!("{name}.png"))).unwrap();
        let icon = icon::from_png(&png).unwrap_or_else(|| panic!("{name}: no icon"));

        // The middle is solid, and holds more than one colour.
        let middle = (32 * 64 + 32) * 4;
        let dot = &icon.big[middle..middle + 4];
        assert_eq!(dot[3], 255, "{name}");
        assert!(
            icon.big.as_chunks::<4>().0.iter().any(|other| other != dot),
            "{name}"
        );
        games += 1;
    }
    assert_eq!(games, 18);
}

#[test]
fn something_that_is_not_a_picture_gives_no_icon() {
    assert!(icon::from_png(b"not a picture").is_none());
    assert!(icon::from_png(b"").is_none());
}
