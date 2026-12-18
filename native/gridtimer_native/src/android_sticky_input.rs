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

// The pre-IME hook observes digits without consuming them. Only an exact
// unmodified hardware digit at a non-composing tail can precede an overtaking
// physical Enter. No document text crosses JNI.
fn physical_tail_digit(
    key: i32,
    unicode: i32,
    flags: i32,
    plain: bool,
    composing: bool,
    selection: (i32, i32),
    length: i32,
) -> Option<i32> {
    const KEYCODE_0: i32 = 7;
    const KEYCODE_9: i32 = 16;
    if !(KEYCODE_0..=KEYCODE_9).contains(&key)
        || unicode != i32::from(b'0') + (key - KEYCODE_0)
        || flags & (FLAG_SOFT_KEYBOARD | FLAG_CANCELED) != 0
        || !plain
        || composing
        || length < 0
        || selection != (length, length)
    {
        return None;
    }
    Some(unicode)
}

#[no_mangle]
pub extern "system" fn Java_com_ofairyo_gridtimer_core_NativeOptimizerBridge_nativeStickyPhysicalDigit(
    _env: JNIEnv,
    _class: JClass,
    key: jint,
    unicode: jint,
    flags: jint,
    plain: jboolean,
    composing: jboolean,
    start: jint,
    end: jint,
    length: jint,
) -> jint {
    physical_tail_digit(
        key,
        unicode,
        flags,
        plain == JNI_TRUE,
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
    fn deferred_digit_needs_exact_physical_key_and_uncomposed_tail() {
        for digit in 0..10 {
            let key = 7 + digit;
            let code = 48 + digit;
            let test = |flags, plain, composing, caret| {
                physical_tail_digit(key, code, flags, plain, composing, caret, 206)
            };
            assert_eq!(test(0, true, false, (206, 206)), Some(code));
            for flags in [FLAG_SOFT_KEYBOARD, FLAG_CANCELED] {
                assert_eq!(test(flags, true, false, (206, 206)), None);
            }
            assert_eq!(test(0, false, false, (206, 206)), None);
            assert_eq!(test(0, true, true, (206, 206)), None);
            assert_eq!(test(0, true, false, (0, 206)), None);
            assert_eq!(test(0, true, false, (205, 205)), None);
            assert_eq!(
                physical_tail_digit(key, code + 1, 0, true, false, (206, 206), 206),
                None
            );
        }
        for key in [i32::MIN, 6, 17, 66, 67, i32::MAX] {
            assert_eq!(
                physical_tail_digit(key, 48, 0, true, false, (0, 0), 0),
                None
            );
        }
    }

    #[test]
    fn a_physical_press_inserts_only_on_down_and_key_repeats_are_kept() {
        const ACTION_UP: i32 = 1;
        const FLAG_LONG_PRESS: i32 = 0x80;
        let insert = |caret: i32, action, flags| {
            line_break_cursor(
                action,
                KEYCODE_ENTER,
                flags,
                true,
                false,
                (caret, caret),
                caret,
            )
        };
        let mut caret = 0;
        // Three individually injected physical Enter presses. The release
        // never inserts another LF, even when the body contains only breaks.
        for _ in 0..3 {
            caret = insert(caret, ACTION_DOWN, 0).unwrap();
            assert_eq!(insert(caret, ACTION_UP, 0), None);
        }
        assert_eq!(caret, 3);

        // An Android auto-repeat sends additional down events before one up.
        caret = insert(caret, ACTION_DOWN, 0).unwrap();
        for _ in 0..4 {
            caret = insert(caret, ACTION_DOWN, FLAG_LONG_PRESS).unwrap();
        }
        assert_eq!(insert(caret, ACTION_UP, 0), None);
        assert_eq!(caret, 8);
    }

    #[test]
    fn ime_composition_soft_keys_and_shortcuts_keep_their_original_handlers() {
        for (key, flags, plain, composing) in [
            (KEYCODE_ENTER, 0, true, true),
            (KEYCODE_ENTER, 0, false, false),
            (KEYCODE_ENTER, FLAG_SOFT_KEYBOARD, true, false),
            (KEYCODE_ENTER, FLAG_CANCELED, true, false),
            (
                KEYCODE_ENTER,
                FLAG_CANCELED | FLAG_SOFT_KEYBOARD,
                true,
                true,
            ),
            (67, 0, true, false),
        ] {
            assert_eq!(
                line_break_cursor(ACTION_DOWN, key, flags, plain, composing, (2, 2), 2),
                None
            );
        }
    }

    #[test]
    fn reversed_unicode_selection_returns_the_correct_utf16_cursor() {
        let original = "甲😃乙";
        let mut utf16: Vec<u16> = original.encode_utf16().collect();
        let selection = (3, 1);
        let cursor = line_break_cursor(
            ACTION_DOWN,
            KEYCODE_ENTER,
            0,
            true,
            false,
            selection,
            utf16.len() as i32,
        )
        .unwrap();
        utf16.splice(
            selection.1 as usize..selection.0 as usize,
            [u16::from(b'\n')],
        );
        assert_eq!(String::from_utf16(&utf16).unwrap(), "甲\n乙");
        assert_eq!(cursor, 2);
        assert_eq!(
            line_break_cursor(
                ACTION_DOWN,
                KEYCODE_ENTER,
                0,
                true,
                false,
                (0, 5),
                utf16.len() as i32
            ),
            None
        );
    }
}
