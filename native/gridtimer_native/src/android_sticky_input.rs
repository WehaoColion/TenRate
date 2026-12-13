//! Handle unmodified Enter delivered to the plain editor after the IME.
//! Offsets stay in Android UTF-16 units. No body or account data crosses JNI.
use jni::objects::JClass;
use jni::sys::{jboolean, jint, JNI_TRUE};
use jni::JNIEnv;

const ACTION_DOWN: i32 = 0;
const KEYCODE_ENTER: i32 = 66;
const FLAG_SOFT_KEYBOARD: i32 = 0x02;
const FLAG_CANCELED: i32 = 0x20;

fn line_break_cursor(
    action: i32,
    key: i32,
    flags: i32,
    unmodified: bool,
    composing: bool,
    selection: (i32, i32),
    length: i32,
) -> Option<i32> {
    if action != ACTION_DOWN
        || key != KEYCODE_ENTER
        || flags & (FLAG_SOFT_KEYBOARD | FLAG_CANCELED) != 0
        || !unmodified
        || composing
    {
        return None;
    }
    let (start, end) = selection;
    if !(0..=length).contains(&start) || !(0..=length).contains(&end) {
        return None;
    }
    start.min(end).checked_add(1)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeStickyEnterCursor(
    _env: JNIEnv,
    _class: JClass,
    action: jint,
    key: jint,
    flags: jint,
    unmodified: jboolean,
    composing: jboolean,
    start: jint,
    end: jint,
    length: jint,
) -> jint {
    line_break_cursor(
        action,
        key,
        flags,
        unmodified == JNI_TRUE,
        composing == JNI_TRUE,
        (start, end),
        length,
    )
    .unwrap_or(-1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_enter_advances_each_time_and_leaves_composition_and_shortcuts_alone() {
        // API 36 returned 125 units instead of 126 after three consecutive Enters.
        let mut caret = 123;
        for _ in 0..3 {
            for action in [ACTION_DOWN, 1] {
                if let Some(next) = line_break_cursor(action, 66, 0, true, false, (caret, caret), caret) {
                    caret = next;
                }
            }
        }
        assert_eq!(caret, 126);
        // A reversed selection following a surrogate pair starts at offset two.
        assert_eq!(line_break_cursor(0, 66, 0, true, false, (5, 2), 5), Some(3));
        for (key, flags, plain, composing) in [
            (66, 0, true, true), (66, 0, false, false), (66, 2, true, false),
            (66, 32, true, false), (67, 0, true, false),
        ] {
            assert_eq!(line_break_cursor(0, key, flags, plain, composing, (2, 2), 2), None);
        }
        assert_eq!(line_break_cursor(0, 66, 0, true, false, (2, 3), 2), None);
    }
}
