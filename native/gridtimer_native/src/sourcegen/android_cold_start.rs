// v3.0.2.30 - Record Activity interaction without dispatching IO.
// v2.23.2.46 - Start restore before composition and move verifier setup off Main.
const REPOSITORY: &str = "com/ofairyo/gridtimer/data/TimerRepository.kt";
const ACTIVITY: &str = "com/ofairyo/gridtimer/MainActivity.kt";

// AppCompat 1.7's first migration can run during attachBaseContext, before
// onCreate registers an active delegate. Its delegate-based locale read then
// looks empty even when Settings has already selected an app language. Honor
// that explicit framework choice using the same one-time marker as AppCompat.
// Leave empty framework state to normal legacy migration and follow-system.
const LOCALE_HANDOFF: &str = r#"    override fun attachBaseContext(newBase: Context) {
        if (android.os.Build.VERSION.SDK_INT >= 33) {
            try {
                val marker = android.content.ComponentName(
                    newBase, androidx.appcompat.app.AppLocalesMetadataHolderService::class.java
                )
                val pm = newBase.packageManager
                if (pm.getComponentEnabledSetting(marker) == android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DEFAULT &&
                    !androidx.core.app.LocaleManagerCompat.getApplicationLocales(newBase).isEmpty
                ) {
                    pm.setComponentEnabledSetting(
                        marker,
                        android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                        android.content.pm.PackageManager.DONT_KILL_APP
                    )
                }
            } catch (failure: RuntimeException) {
                android.util.Log.w("GridTimer", "App locale migration check unavailable", failure)
            }
        }
        super.attachBaseContext(newBase)
    }

"#;

pub fn render(path: &str, source: &str) -> Result<String, String> {
    let (old, new) = match path {
        REPOSITORY => (
            "    private val stateDatabase = AppStateDatabase(appContext)",
            r#"    // Helper construction loads the native verifier and reads its key.
    // The IO initialization job must do this, not the Activity/ViewModel constructor.
    private val stateDatabase by lazy(LazyThreadSafetyMode.SYNCHRONIZED) {
        AppStateDatabase(appContext)
    }"#,
        ),
        ACTIVITY => (
            "        super.onCreate(savedInstanceState)\n        publishOpenSlotRequest(intent)",
            r#"        super.onCreate(savedInstanceState)
        // Overlap process-scoped IO restore with first composition. Recreated
        // Activities reuse the existing repository and initialization job.
        GridTimerApplication.timerRepository(this)
        publishOpenSlotRequest(intent)"#,
        ),
        _ => return Ok(source.to_owned()),
    };
    let mut source = source.to_owned();
    if path == ACTIVITY {
        let anchor = "    override fun onCreate(savedInstanceState: Bundle?)";
        if source.matches(anchor).count() != 1
            || source.contains("override fun onUserInteraction(")
            || source.contains("override fun attachBaseContext(")
        {
            return Err("activity maintenance interaction anchor changed".into());
        }
        source = source.replacen(
            anchor,
            &format!(
                r#"{LOCALE_HANDOFF}    override fun onUserInteraction() {{
        super.onUserInteraction()
        GridTimerApplication.timerRepository(this).recordNoteMaintenanceInteraction()
    }}

{anchor}"#
            ),
            1,
        );
    }
    if source.matches(old).count() != 1 {
        return Err(format!("cold startup anchor is not unique: {path}"));
    }
    Ok(source.replacen(old, new, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rendered(path: &str) -> String {
        let base = super::super::kotlin_sources::SOURCES
            .iter()
            .find(|source| source.path == path)
            .unwrap();
        render(path, base.contents).unwrap()
    }

    #[test]
    fn restore_starts_before_composition_and_reuses_the_application_repository() {
        let activity = rendered(ACTIVITY);
        let on_create = activity
            .split("override fun onCreate(savedInstanceState: Bundle?)")
            .nth(1)
            .unwrap();
        assert!(
            on_create
                .find("GridTimerApplication.timerRepository(this)")
                .unwrap()
                < on_create.find("setContent {").unwrap()
        );
        assert!(activity.contains(
            "val timerRepository: TimerRepository by lazy(LazyThreadSafetyMode.SYNCHRONIZED)"
        ));
        let repository = rendered(REPOSITORY);
        assert!(repository
            .contains("private val stateDatabase by lazy(LazyThreadSafetyMode.SYNCHRONIZED)"));
        assert!(repository.contains("CoroutineScope(SupervisorJob() + Dispatchers.IO)"));
        assert!(repository.contains("initializationJob.join()"));
    }

    #[test]
    fn explicit_platform_locale_wins_before_the_first_appcompat_delegate_exists() {
        let activity = rendered(ACTIVITY);
        let (guard, _) = activity
            .split_once("super.attachBaseContext(newBase)")
            .expect("guard must precede AppCompat attachment");
        assert_eq!(
            activity.matches("override fun attachBaseContext(").count(),
            1
        );
        assert_eq!(activity.matches("super.attachBaseContext(").count(), 1);
        let mut remaining = guard;
        for required in [
            "override fun attachBaseContext(newBase: Context)",
            "if (android.os.Build.VERSION.SDK_INT >= 33)",
            "androidx.appcompat.app.AppLocalesMetadataHolderService::class.java",
            "pm.getComponentEnabledSetting(marker) == android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_DEFAULT &&",
            "!androidx.core.app.LocaleManagerCompat.getApplicationLocales(newBase).isEmpty",
            "pm.setComponentEnabledSetting(",
            "android.content.pm.PackageManager.COMPONENT_ENABLED_STATE_ENABLED,",
            "android.content.pm.PackageManager.DONT_KILL_APP",
        ] {
            remaining = remaining.split_once(required).expect(required).1;
        }
        // Never write a locale list, infer one from system resources, or
        // preempt the migration of a saved language on a device upgrade.
        assert!(!guard.contains("setApplicationLocales("));
        assert!(!guard.contains("AppCompatDelegate.getApplicationLocales("));
        assert_eq!(guard.matches("setComponentEnabledSetting(").count(), 1);
        let manifest = super::super::android_sources::SOURCES
            .iter()
            .find(|source| source.path == "AndroidManifest.xml")
            .unwrap()
            .contents;
        let service = manifest
            .split_once("androidx.appcompat.app.AppLocalesMetadataHolderService")
            .unwrap()
            .1
            .split_once("</service>")
            .unwrap()
            .0;
        for attribute in [
            r#"android:enabled="false""#,
            r#"android:exported="false""#,
            r#"android:name="autoStoreLocales""#,
            r#"android:value="true""#,
        ] {
            assert!(service.contains(attribute));
        }
        assert!(render(ACTIVITY, &activity).is_err());
    }

    #[test]
    fn changed_anchors_fail_instead_of_silently_shipping_the_slow_path() {
        assert!(render(REPOSITORY, "changed repository").is_err());
        assert!(render(ACTIVITY, "changed activity").is_err());
        assert_eq!(render("unrelated.kt", "untouched").unwrap(), "untouched");
    }
}
