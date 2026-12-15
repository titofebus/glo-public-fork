// AppleScript compilation can dispatch to the OS main thread. Run there
// directly because libtest waits on that thread while a test runs on a worker.
#[cfg(target_os = "macos")]
#[path = "../src/meeting/watcher/browser_probe/applescript.rs"]
mod applescript;

#[cfg(not(target_os = "macos"))]
fn main() {}

#[cfg(target_os = "macos")]
fn main() {
    const CASE: &str = "compiled_in_process_applescript_executes_and_caches_without_osascript";
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--ignored") {
        return;
    }
    if args.iter().any(|arg| arg == "--list") {
        println!("{CASE}: test");
        return;
    }
    if let Some(filter) = args.iter().find(|arg| !arg.starts_with('-'))
        && !CASE.contains(filter.as_str())
    {
        return;
    }

    let script = "with timeout of 1 second\nreturn \"https://meet.google.com/abc-defg-hij\" & linefeed & \"Meet - Standup\"\nend timeout";
    let first = applescript::execute_cached_applescript(CASE, script).unwrap();
    let cached = applescript::execute_cached_applescript(CASE, "return \"uncached\"").unwrap();
    assert_eq!(
        first,
        "https://meet.google.com/abc-defg-hij\nMeet - Standup"
    );
    assert_eq!(cached, first);
}
