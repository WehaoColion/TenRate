//! Runtime-only paced text entry for the save acceptance probe.
#[path = "android_ime_digits.rs"]
mod digits;
use digits::is_ime_stable_marker;

/// Runtime-checked numeric text for paced Android IME automation.
/// Every digit is emitted as its own synchronous physical key command. This
/// preserves ordering without trusting a multi-key command that can acknowledge
/// completion before a busy editor has consumed every event.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ImeStableText<'a>(&'a str);

impl<'a> ImeStableText<'a> {
    pub fn new(value: &'a str) -> Result<Self, &'static str> {
        if is_ime_stable_marker(value) {
            Ok(Self(value))
        } else {
            Err("Paced IME text must be non-empty ASCII digits")
        }
    }

    /// Produce one synchronous Android input command per physical digit.
    /// Separate invocations prevent repeated or adjacent keys from sharing an
    /// event batch while keeping the payload on the non-autocorrectable path.
    pub fn physical_keyevent_commands(&self) -> impl Iterator<Item = String> + '_ {
        self.0.bytes().map(|digit| {
            let mut command = String::from("input keyevent --duration 1 KEYCODE_");
            command.push(char::from(digit));
            command
        })
    }

    /// Require an exact authored prefix in the uniquely focused field.
    /// Missing focus, dropped digits and duplicated digits all fail closed.
    pub fn exact_prefix(&self, expected: &str, observed: Option<&str>) -> bool {
        !expected.is_empty() && self.0.starts_with(expected) && observed == Some(expected)
    }

    pub fn chunks(&self, chunk_size: usize) -> Result<impl Iterator<Item = &'a str>, &'static str> {
        if chunk_size == 0 {
            return Err("IME text chunk size must be greater than zero");
        }
        Ok(self.0.as_bytes().chunks(chunk_size).map(|chunk| {
            std::str::from_utf8(chunk).expect("validated ASCII digit chunks remain UTF-8")
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::ImeStableText;

    #[test]
    fn paced_chunks_preserve_every_digit_and_order() {
        let chunks = ImeStableText::new("01234567890123456789").unwrap()
            .chunks(10).unwrap().collect::<Vec<_>>();
        assert_eq!(chunks, ["0123456789", "0123456789"]);
    }

    #[test]
    fn physical_digit_commands_preserve_repeated_keys_and_order() {
        let commands = ImeStableText::new("00987").unwrap()
            .physical_keyevent_commands().collect::<Vec<_>>();
        assert_eq!(commands, [
            "input keyevent --duration 1 KEYCODE_0",
            "input keyevent --duration 1 KEYCODE_0",
            "input keyevent --duration 1 KEYCODE_9",
            "input keyevent --duration 1 KEYCODE_8",
            "input keyevent --duration 1 KEYCODE_7",
        ]);
        assert!(ImeStableText::new("1; input keyevent 4").is_err());
    }

    #[test]
    fn title_prefix_rejects_dropped_duplicated_or_unfocused_input() {
        let title = ImeStableText::new("7391804025006006").unwrap();
        assert!(title.exact_prefix("73918040", Some("73918040")));
        assert!(!title.exact_prefix("73918040", Some("7391804")));
        assert!(!title.exact_prefix("73918040", Some("739180400")));
        assert!(!title.exact_prefix("73918040", None));
        assert!(!title.exact_prefix("73918041", Some("73918041")));
    }

    #[test]
    fn paced_text_rejects_non_digits_and_zero_chunk_size() {
        assert!(ImeStableText::new("12a4").is_err());
        assert!(ImeStableText::new("1234").unwrap().chunks(0).is_err());
    }
}
