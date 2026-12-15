//! Thread-local caching for macOS Foundation scripts.

use std::cell::RefCell;
use std::collections::HashMap;
use std::time::{Duration, Instant};

use objc2::msg_send;
use objc2::rc::{Allocated, Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

const AUTOMATION_DENIED_ERR: i64 = -1743;
const DENIED_RETRY: Duration = Duration::from_secs(60);

#[derive(Default)]
struct ThreadScriptCache {
    compiled: HashMap<String, Retained<AnyObject>>,
    denied_until: HashMap<String, Instant>,
}

thread_local! {
    // Bound strictly to the single thread that compiled each `NSAppleScript`.
    static SCRIPT_CACHE: RefCell<ThreadScriptCache> = RefCell::new(ThreadScriptCache::default());
}

pub(super) fn execute_cached_applescript(
    cache_key: &str,
    source: &str,
) -> std::result::Result<String, (Option<i64>, String)> {
    autoreleasepool(|_| {
        SCRIPT_CACHE.with(|cell| {
            let mut cache = cell.borrow_mut();
            let now = Instant::now();
            if let Some(&until) = cache.denied_until.get(cache_key)
                && now < until
            {
                return Err((Some(AUTOMATION_DENIED_ERR), "automation denied".into()));
            }
            if !cache.compiled.contains_key(cache_key) {
                let compiled = compile_applescript(source)?;
                cache.compiled.insert(cache_key.to_owned(), compiled);
            }
            let result = {
                let script = cache.compiled.get(cache_key).expect("just inserted");
                run_compiled_applescript(script)
            };
            if let Err((code, _)) = &result {
                cache.compiled.remove(cache_key);
                if *code == Some(AUTOMATION_DENIED_ERR) {
                    cache
                        .denied_until
                        .insert(cache_key.to_owned(), now + DENIED_RETRY);
                }
            }
            result
        })
    })
}

fn compile_applescript(
    source: &str,
) -> std::result::Result<Retained<AnyObject>, (Option<i64>, String)> {
    let Some(cls) = AnyClass::get(c"NSAppleScript") else {
        return Err((None, "NSAppleScript unavailable".into()));
    };
    let ns_src = NSString::from_str(source);
    // SAFETY: `NSAppleScript` is in Foundation; `+alloc` followed by
    // `-initWithSource:` returns a +1 owned instance or nil.
    let script: Option<Retained<AnyObject>> = unsafe {
        let alloc: Allocated<AnyObject> = msg_send![cls, alloc];
        msg_send![alloc, initWithSource: &*ns_src]
    };
    let Some(script) = script else {
        return Err((None, "could not allocate NSAppleScript".into()));
    };
    let mut err_dict: *mut AnyObject = std::ptr::null_mut();
    // SAFETY: `script` is a valid `NSAppleScript` on this thread and `err_dict`
    // receives an autoreleased error dictionary pointer on failure.
    let ok: Bool = unsafe { msg_send![&*script, compileAndReturnError: &mut err_dict] };
    if !ok.as_bool() {
        return Err(extract_script_error(err_dict));
    }
    Ok(script)
}

fn run_compiled_applescript(
    script: &AnyObject,
) -> std::result::Result<String, (Option<i64>, String)> {
    let mut err_dict: *mut AnyObject = std::ptr::null_mut();
    // SAFETY: `script` was compiled on this exact thread and `err_dict`
    // receives an autoreleased error dictionary pointer on failure.
    let descriptor: Option<Retained<AnyObject>> =
        unsafe { msg_send![script, executeAndReturnError: &mut err_dict] };
    let Some(descriptor) = descriptor else {
        return Err(extract_script_error(err_dict));
    };
    // SAFETY: `descriptor` is a non-null `NSAppleEventDescriptor`.
    let val: Option<Retained<NSString>> = unsafe { msg_send![&*descriptor, stringValue] };
    Ok(val.map(|s| s.to_string()).unwrap_or_default())
}

fn extract_script_error(err_dict: *mut AnyObject) -> (Option<i64>, String) {
    if err_dict.is_null() {
        return (None, "AppleScript execution failed".into());
    }
    let num_key = NSString::from_str("NSAppleScriptErrorNumber");
    let msg_key = NSString::from_str("NSAppleScriptErrorBriefMessage");
    // SAFETY: `err_dict` is an autoreleased `NSDictionary` inside the active pool.
    unsafe {
        let num_obj: *mut AnyObject = msg_send![err_dict, objectForKey: &*num_key];
        let code = (!num_obj.is_null()).then(|| {
            let n: isize = msg_send![num_obj, integerValue];
            n as i64
        });
        let msg_obj: Option<Retained<NSString>> = msg_send![err_dict, objectForKey: &*msg_key];
        let msg = msg_obj
            .map(|s| s.to_string())
            .unwrap_or_else(|| "AppleScript failed".into());
        (code, msg)
    }
}
