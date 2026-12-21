#![cfg(feature = "provider-omarchy")]

use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chromista::{OmarchyProvider, ThemeEvent};

#[test]
fn watcher_emits_initial_palette_and_detects_replaced_contents() {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let directory = std::env::temp_dir().join(format!("chromista-test-{nonce}"));
    fs::create_dir_all(&directory).unwrap();

    let palette = directory.join("colors.toml");
    fs::write(
        &palette,
        r##"mode = "dark"
accent = "#112233"
"##,
    )
    .unwrap();

    let provider = OmarchyProvider::at(&palette);
    let watcher = provider.watch(Duration::from_millis(100)).unwrap();

    let initial = watcher.recv_timeout(Duration::from_secs(2)).unwrap();
    match initial {
        ThemeEvent::Changed(theme) => {
            assert_eq!(theme.value("accent"), Some("#112233"));
        }
        event => panic!("unexpected initial event: {event:?}"),
    }

    // A directory swap in Omarchy can replace the active file. Replacing the
    // contents here exercises the polling path without depending on inotify.
    fs::write(
        &palette,
        r##"mode = "light"
accent = "#aabbcc"
"##,
    )
    .unwrap();

    let updated = watcher.recv_timeout(Duration::from_secs(2)).unwrap();
    match updated {
        ThemeEvent::Changed(theme) => {
            assert_eq!(theme.value("accent"), Some("#aabbcc"));
        }
        event => panic!("unexpected update event: {event:?}"),
    }

    drop(watcher);
    fs::remove_dir_all(directory).unwrap();
}
