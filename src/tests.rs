use crate::{schedule::Clock, settings::Settings};
use std::time::{Duration, Instant};

#[test]
fn default_schedule_and_tip() {
    let s = Settings::parse("{}").unwrap();
    assert_eq!((s.work_minutes, s.break_seconds), (20., 20.));
    assert_eq!(s.tips, "看看 20 英尺（约 6 米）外，放松眼睛。");
    assert!(s.background_media_path.is_none());
    assert_eq!(s.screen_scope, 0);
}

#[test]
fn settings_round_trip() {
    let json = r#"{"WorkMinutes":12.5,"BreakSeconds":45,"Tips":"\u770b窗外\r\n休息",
                   "BackgroundMediaPath":"D:\\壁纸\\eye.GIF","ScreenScope":1}"#;
    let s = Settings::parse(json).unwrap();
    assert_eq!(s.work_minutes, 12.5);
    assert_eq!(s.break_seconds, 45.);
    assert_eq!(s.tips, "看窗外\r\n休息");
    assert_eq!(s.background_media_path.as_deref(), Some(r"D:\壁纸\eye.GIF"));
    assert_eq!(s.screen_scope, 1);
    let saved = serde_json::to_string(&s).unwrap();
    assert!(saved.contains(r#""ScreenScope":1"#));
    assert_eq!(Settings::parse(&saved).unwrap(), s);
}

#[test]
fn malformed_settings_cannot_start_a_timer() {
    for bad in [
        "{",
        r#"{"Tips":null}"#,
        r#"{"ScreenScope":2}"#,
        r#"{"BreakSeconds":-1}"#,
        r#"{"WorkMinutes":0}"#,
        r#"{"WorkMinutes":1e280}"#,
        r#"{"Tips":"a\u0000b"}"#,
    ] {
        assert!(Settings::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn image_types_are_case_insensitive() {
    for path in ["a.JPG", "a.jpeg", "a.PNG", "foo.bmp", "a.Gif"] {
        assert!(Settings::supports(path));
    }
    for path in ["", "movie.mp4", "a.gif.exe", "a.webm", "a.txt"] {
        assert!(!Settings::supports(path));
    }
}

fn sec(n: u64) -> Duration {
    Duration::from_secs(n)
}

#[test]
fn work_and_rest_deadlines_are_exact() {
    let s = Settings::default();
    let start = Instant::now();
    let mut clock = Clock::new(start);
    assert_eq!(clock.remaining(start + sec(1199), &s), sec(1));
    let due = start + sec(1200);
    assert_eq!(clock.remaining(due, &s), Duration::ZERO);
    assert!(clock.begin(due, true));
    assert!(!clock.begin(due + sec(1), false));
    assert_eq!(clock.remaining(due + sec(7), &s), sec(13));
    assert_eq!(clock.remaining(due + sec(20), &s), Duration::ZERO);
    assert_eq!(clock.remaining(due + sec(30), &s), Duration::ZERO);
    clock.finish(due + sec(30), &s);
    assert_eq!(clock.remaining(due + sec(30), &s), sec(1200));
    assert_eq!(clock.skips, 0);
}

#[test]
fn only_scheduled_breaks_change_history() {
    let s = Settings::default();
    let mut clock = Clock::new(Instant::now());
    let mut now = Instant::now();
    for (auto, elapsed, expected) in [
        (false, 1, 0),
        (true, 19, 1),
        (false, 1, 1),
        (false, 20, 1),
        (true, 1, 2),
        (true, 20, 0),
    ] {
        assert!(clock.begin(now, auto));
        now += sec(elapsed);
        clock.finish(now, &s);
        assert_eq!(clock.skips, expected);
    }
}

#[test]
fn lock_cancels_an_active_break_and_unlock_restarts_work() {
    let start = Instant::now();
    let mut clock = Clock::new(start);
    let s = Settings::default();
    clock.lock();
    assert!(!clock.begin(start + sec(7200), true));
    let unlocked = start + sec(7200);
    clock.reset(unlocked);
    assert_eq!(clock.remaining(unlocked + sec(1199), &s), sec(1));
    assert_eq!(clock.remaining(unlocked + sec(1200), &s), sec(0));
    clock.begin(unlocked + sec(1200), true);
    clock.lock();
    assert!(!clock.on_break());
    assert_eq!(clock.skips, 0);
    assert!(!clock.begin(unlocked + sec(1201), false));
}
