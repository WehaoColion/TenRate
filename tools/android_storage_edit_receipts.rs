//! Round-local receipts for the signed-APK fixed-length edit workload.
//! Missing or late evidence never earns credit. Timings are observations,
//! not the instant Android committed a transaction or rendered a frame.
use super::{append_caret_proven, has_save_state};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    time::Duration,
};

pub(super) const HEADER: &str =
    "round,elapsed_ms,authored_body_bytes,exact_ui_observed_ms,exact_sqlite_observed_ms,status";

#[derive(Default)]
pub(super) struct Round {
    first_ui: Option<Duration>,
    first_db: Option<Duration>,
    last_xml: Option<String>,
    last_xml_at: Option<Duration>,
}

// UI and DB are checked independently in each cycle. Success still requires
// the exact focused caret + saved marker in the same UI snapshot followed by
// an exact current/history receipt in THAT cycle, before the one deadline.
// Thus an old matching observation cannot combine with a later stale one.
impl Round {
    pub(super) fn wait(
        &mut self,
        expected: &str,
        budget: Duration,
        elapsed: impl Fn() -> Duration,
        mut pause: impl FnMut(Duration),
        mut ui: impl FnMut() -> Result<String, String>,
        mut db: impl FnMut() -> Result<Option<String>, String>,
    ) -> Result<(Duration, String), String> {
        while elapsed() < budget {
            let xml = ui();
            let ui_at = elapsed();
            let mut exact_ui = false;
            if let Ok(xml) = xml.as_ref() {
                exact_ui = append_caret_proven(xml, expected)
                    && has_save_state(xml, "document_save_local_saved");
                if exact_ui && ui_at <= budget {
                    self.first_ui.get_or_insert(ui_at);
                }
            }
            self.last_xml_at = Some(ui_at);
            let ui_error = match xml {
                Ok(xml) => {
                    self.last_xml = Some(xml);
                    None
                }
                Err(error) => {
                    self.last_xml = None;
                    Some(error)
                }
            };
            // Do not start another scored read after the deadline. A final
            // observation for diagnostics is explicitly collected out-of-band.
            if ui_at <= budget {
                let row = db();
                let db_at = elapsed();
                if let Ok(Some(_)) = row.as_ref() {
                    if db_at <= budget {
                        self.first_db.get_or_insert(db_at);
                    }
                }
                if let Some(e) = ui_error {
                    return Err(format!("UI observer failed: {e}"));
                }
                let row = row.map_err(|e| format!("SQLite observer failed: {e}"))?;
                if db_at <= budget && exact_ui {
                    if let Some(row) = row {
                        return Ok((db_at, row));
                    }
                }
            } else if let Some(e) = ui_error {
                return Err(format!("UI observer failed: {e}"));
            }
            let remaining = budget.saturating_sub(elapsed());
            if remaining.is_zero() {
                break;
            }
            pause(remaining.min(Duration::from_millis(120)));
        }
        Err(format!(
            "Fixed-length edit did not achieve exact UI and SQLite receipt within {}ms",
            budget.as_millis()
        ))
    }

    pub(super) fn record(
        &self,
        file: &mut File,
        round: usize,
        elapsed: Duration,
        bytes: usize,
        status: &str,
    ) -> Result<(), String> {
        let ms = |v: Option<Duration>| v.map(|d| d.as_millis().to_string()).unwrap_or_default();
        writeln!(
            file,
            "{round},{},{bytes},{},{},{status}",
            elapsed.as_millis(),
            ms(self.first_ui),
            ms(self.first_db)
        )
        .and_then(|_| file.flush())
        .map_err(|e| format!("Write round {round} evidence: {e}"))
    }

    pub(super) fn failure(
        &self,
        root: &Path,
        round: usize,
        expected: &str,
        error: &str,
    ) -> Result<(), String> {
        let diagnostics =
            super::nested_exit_body_diagnostic(expected, super::nested_body_has(expected));
        let save = |path, bytes: &[u8]| fs::write(path, bytes).map_err(|e| e.to_string());
        if let Some(xml) = &self.last_xml {
            save(
                root.join(format!("storage_failed_round_{round}_last_ui.xml")),
                xml.as_bytes(),
            )?;
        }
        save(root.join(format!("storage_failed_round_{round}.txt")), format!(
            "round={round}\nerror={error}\nexpected={expected}\nfirst_exact_ui_observed={:?}\nfirst_exact_sqlite_observed={:?}\nlast_ui_read_finished={:?}\npost_failure_read_only_diagnostic_not_scored:\n{diagnostics}",
            self.first_ui, self.first_db, self.last_xml_at).as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    const WANT: &str = "7391804025006011";
    fn view(body: &str, saved: bool) -> String {
        let n = body.len();
        format!(
            r#"<hierarchy><node package="com.ofairyo.gridtimer" class="android.widget.EditText" focused="true" resource-id="document_body_cursor_{n}_{n}_{n}_committed" text="{body}" /><node resource-id="{}" /></hierarchy>"#,
            if saved {
                "document_save_local_saved"
            } else {
                "document_save_pending"
            }
        )
    }
    fn run(
        round: &mut Round,
        frames: &[(&str, bool, bool, u64, u64)],
    ) -> Result<(Duration, String), String> {
        // Entries are (body, saved, exact DB, UI increments ms, DB increments ms).
        let clock = Cell::new(0u64);
        let i = Cell::new(0usize);
        round.wait(
            WANT,
            Duration::from_millis(8000),
            || Duration::from_millis(clock.get()),
            |len| clock.set(clock.get() + len.as_millis() as u64),
            || {
                let f = frames[i.get()];
                clock.set(clock.get() + f.3);
                Ok(view(f.0, f.1))
            },
            || {
                let f = frames[i.get()];
                i.set(i.get() + 1);
                clock.set(clock.get() + f.4);
                Ok(f.2.then(|| "exact".to_string()))
            },
        )
    }
    #[test]
    fn signed_api35_round_1919_saved_the_wrong_length() {
        let mut trace = Round::default();
        // Actual 08_final.xml from .134's API35 job 158575744721.
        let wrong = "73918040250060101";
        assert!(run(&mut trace, &[(wrong, true, false, 7000, 1000)]).is_err());
        assert_eq!((trace.first_ui, trace.first_db), (None, None));
        assert!(trace
            .last_xml
            .unwrap()
            .contains("document_body_cursor_17_17_17_committed"));
    }
    #[test]
    fn prior_ui_cannot_combine_with_new_db_receipt() {
        let mut trace = Round::default();
        assert!(run(
            &mut trace,
            &[
                (WANT, true, false, 1000, 100),
                ("000", true, true, 6000, 780)
            ]
        )
        .is_err());
        assert_eq!(trace.first_ui, Some(Duration::from_millis(1000)));
        assert_eq!(trace.first_db, Some(Duration::from_millis(8000)));
    }
    #[test]
    fn late_receipt_and_saved_label_alone_do_not_pass() {
        let mut trace = Round::default();
        assert!(run(&mut trace, &[(WANT, true, true, 7900, 101)]).is_err());
        assert_eq!(trace.first_db, None);
        let mut trace = Round::default();
        assert!(run(&mut trace, &[(WANT, false, true, 7000, 1000)]).is_err());
        assert_eq!(
            (trace.first_ui, trace.first_db),
            (None, Some(Duration::from_millis(8000)))
        );
        let mut trace = Round::default();
        assert!(run(&mut trace, &[(WANT, true, true, 7900, 100)]).is_ok());
    }
    #[test]
    fn sql_is_checked_even_if_ui_observer_fails() {
        let mut trace = Round::default();
        let result = trace.wait(
            WANT,
            Duration::from_secs(8),
            || Duration::from_millis(50),
            |_| panic!(),
            || Err("transport".into()),
            || Ok(Some("exact".into())),
        );
        assert_eq!(result.unwrap_err(), "UI observer failed: transport");
        assert_eq!(trace.first_db, Some(Duration::from_millis(50)));
        assert!(trace.last_xml.is_none());
    }
}
