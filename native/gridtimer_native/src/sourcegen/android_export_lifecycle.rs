//! Android callbacks forward private scratch lifetimes to android_temp_cache.
//! Do not instrument the general FileProvider helper: it shares user attachments
//! and pre-restore snapshots too.
const BRIDGE: &str = "com/ofairyo/gridtimer/core/NativeOptimizerBridge.kt";
const TRANSCRIBER: &str = "com/ofairyo/gridtimer/data/NoteMediaTranscription.kt";
const HTML_UI: &str = "com/ofairyo/gridtimer/ui/NoteHtmlUi.kt";
const NOTE_UI: &str = "com/ofairyo/gridtimer/ui/NoteMediaUi.kt";
const SCREEN: &str = "com/ofairyo/gridtimer/ui/GridTimerScreen.kt";

fn unique(source: &str, old: &str, new: &str) -> Result<String, String> {
    if source.matches(old).count() != 1 {
        return Err(format!("export lifetime anchor changed: {old:?}"));
    }
    Ok(source.replacen(old, new, 1))
}

pub fn render(path: &str, source: &str) -> Result<String, String> {
    match path {
        BRIDGE => unique(
            source,
            "internal object NativeOptimizerBridge {",
            CACHE_BRIDGE,
        ),
        TRANSCRIBER => transcription(source),
        SCREEN => finance(source),
        NOTE_UI => note_png(source),
        HTML_UI => note_html(source),
        _ => Ok(source.to_owned()),
    }
}

fn note_html(source: &str) -> Result<String, String> {
    unique(source, r#"    val outputDir = NoteMediaStore.shareDirectory(context)
    val outputFile = outputDir.resolve("note_share_${System.currentTimeMillis()}.html")
    outputFile.writeText(html)
    outputFile"#, r#"    val outputFile = com.ofairyo.gridtimer.core.NativeOptimizerBridge.reserveNoteShare(context, "html")
    try {
        outputFile.writeText(html)
        outputFile
    } catch (failure: Throwable) {
        // This invocation never returned the freshly reserved file.
        outputFile.delete()
        throw failure
    }"#)
}

fn note_png(source: &str) -> Result<String, String> {
    unique(source, r#"                val shareDir = NoteMediaStore.shareDirectory(context)
                val suffix = java.util.UUID.randomUUID().leastSignificantBits and Long.MAX_VALUE
                val outputFile = shareDir.resolve("note_share_${System.currentTimeMillis()}${suffix}.png")
                check(outputFile.createNewFile())"#,
        r#"                val outputFile = com.ofairyo.gridtimer.core.NativeOptimizerBridge.reserveNoteShare(context, "png")"#)
}

const CACHE_BRIDGE: &str = r#"internal object NativeOptimizerBridge {
    fun reserveNoteShare(context: android.content.Context, extension: String): java.io.File {
        require(extension == "png" || extension == "html")
        // Android may alias the app data parent (e.g. owner-user paths). Resolve
        // that trusted parent, but never follow a redirected cache/root child.
        val supplied = context.cacheDir
        val cache = java.io.File(checkNotNull(supplied.parentFile).canonicalFile, "cache")
        check(supplied.name == "cache" && supplied.canonicalFile == cache)
        if (nativeAvailable) {
            val boot = runCatching {
                android.provider.Settings.Global.getInt(context.contentResolver, android.provider.Settings.Global.BOOT_COUNT, -1)
            }.getOrDefault(-1)
            val path = nativeReserveNoteShare(cache.absolutePath, boot, java.util.UUID.randomUUID().toString(), extension)
            return java.io.File(checkNotNull(path) { "Could not reserve the note share." })
        }
        // Legacy native-less builds: unique never-swept path, no grant expiry inferred.
        val root = java.io.File(cache, "note_shares")
        check((root.isDirectory || root.mkdirs()) && root.canonicalFile == root.absoluteFile)
        return java.io.File.createTempFile("note_share_", ".$extension", root)
    }

    @JvmStatic
    private external fun nativeReserveNoteShare(cache: String, boot: Int, nonce: String, extension: String): String?

    // Called on Dispatchers.IO. A missing boot count never authorizes expiry.
    fun maintainExportCache(
        context: android.content.Context,
        released: java.io.File? = null,
        possibleGrant: Boolean = true
    ) {
        if (!nativeAvailable) return
        runCatching {
            val boot = runCatching {
                android.provider.Settings.Global.getInt(
                    context.contentResolver, android.provider.Settings.Global.BOOT_COUNT, -1
                )
            }.getOrDefault(-1)
            nativeMaintainExportCache(context.cacheDir.absolutePath, released?.absolutePath.orEmpty(), boot, possibleGrant)
        }
    }

    @JvmStatic
    private external fun nativeMaintainExportCache(
        cachePath: String, releasedPath: String, boot: Int, possibleGrant: Boolean
    )
"#;

fn transcription(source: &str) -> Result<String, String> {
    let out = unique(source, "import kotlinx.coroutines.suspendCancellableCoroutine",
        "import kotlinx.coroutines.suspendCancellableCoroutine\nimport kotlinx.coroutines.ensureActive\nimport com.ofairyo.gridtimer.core.NativeOptimizerBridge")?;
    // Never hand an owned file back across a cancellable dispatcher return.
    // Recognition's SpeechRecognizer calls still explicitly switch to Main.
    let out = unique(
        &out,
        r#"        val decoded = withContext(Dispatchers.IO) {
            decodeMediaToPcm16Mono(appContext, sourceUri)
        }
        return try {"#,
        r#"        return withContext(Dispatchers.IO) {
            NativeOptimizerBridge.maintainExportCache(appContext)
            val decoded = decodeMediaToPcm16Mono(appContext, sourceUri)
            try {"#,
    )?;
    let (head, rest) = out
        .split_once("            try {\n            if (decoded.durationMillis")
        .ok_or("missing PCM body")?;
    let (body, tail) = rest
        .split_once("\n        } finally {\n            decoded.file.delete()\n        }")
        .ok_or("missing PCM release")?;
    let indented = body.replace('\n', "\n    ");
    let out = format!("{head}            try {{\n                if (decoded.durationMillis{indented}\n            }} finally {{\n                decoded.file.delete()\n            }}\n        }}{tail}");
    let out = unique(
        &out,
        "    private fun decodeMediaToPcm16Mono(",
        "    private suspend fun decodeMediaToPcm16Mono(",
    )?;
    let out = unique(&out, "        val outputFile = newTranscriptionTempFile(context, \".pcm\")\n        val extractor = MediaExtractor()",
        r#"        val outputFile = newTranscriptionTempFile(context, ".pcm")
        val extractor = try {
            MediaExtractor()
        } catch (failure: Throwable) {
            outputFile.delete()
            throw failure
        }"#)?;
    let out = unique(&out, "                while (!outputDone) {",
        "                while (!outputDone) {\n                    kotlin.coroutines.coroutineContext.ensureActive()")?;
    unique(&out, "            if (throwable is NoteMediaTranscriptionException) {",
        "            if (throwable is kotlinx.coroutines.CancellationException) throw throwable\n            if (throwable is NoteMediaTranscriptionException) {")
}

fn finance(source: &str) -> Result<String, String> {
    let (head, old) = source
        .split_once("    fun exportFinanceBackup() {")
        .ok_or("missing finance export")?;
    let (old, tail) = old
        .split_once("    pendingRestoreProfile?.let")
        .ok_or("missing finance export boundary")?;
    let (first, body) = old
        .split_once("        scope.launch {\n")
        .ok_or("missing finance coroutine")?;
    let (body, _) = body
        .split_once("            financeDataAction = null\n        }\n    }")
        .ok_or("finance completion changed")?;
    let body = unique(
        body,
        r#"                    val exportDir = File(appContext.cacheDir, "shared_exports").apply { mkdirs() }"#,
        r#"                    val exportDir = File(appContext.cacheDir, "shared_exports").apply {
                        check((isDirectory || mkdirs()) && canonicalFile == absoluteFile)
                    }"#,
    )?;
    let body = unique(
        &body,
        "                    val outputFile = exportDir.resolve(",
        "                    val baseName = (",
    )?;
    let body = unique(
        &body,
        r#"                    )
                    outputFile.writeText(
                        encodeFinanceBackup(profile = workingProfile, appVersionName = BuildConfig.VERSION_NAME),
                        Charsets.UTF_8
                    )"#,
        r#"                    ).removeSuffix(".json")
                    val outputFile = File(exportDir, "${baseName}_${java.util.UUID.randomUUID()}.json")
                    check(outputFile.parentFile == exportDir && outputFile.createNewFile())
                    reserved = outputFile
                    com.ofairyo.gridtimer.data.AtomicFileStore.writeText(
                        outputFile,
                        encodeFinanceBackup(profile = workingProfile, appVersionName = BuildConfig.VERSION_NAME)
                    )"#,
    )?;
    let body = unique(&body, "                }.onSuccess {\n                    financeDataStatus =",
        "                    opened = true\n                }.onSuccess {\n                    financeDataStatus =")?;
    let body = body
        .lines()
        .map(|line| format!("    {line}\n"))
        .collect::<String>();
    Ok(format!(
        r#"{head}    fun exportFinanceBackup() {{{first}        scope.launch {{
            var reserved: File? = null
            var opened = false
            try {{
{body}            }} finally {{
                financeDataAction = null
                reserved?.let {{ file ->
                    withContext(Dispatchers.IO + kotlinx.coroutines.NonCancellable) {{
                        NativeOptimizerBridge.maintainExportCache(appContext, file, opened)
                    }}
                }}
            }}
        }}
    }}

    pendingRestoreProfile?.let{tail}"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn actual(path: &str) -> &'static str {
        crate::kotlin_sources::SOURCES
            .iter()
            .find(|v| v.path == path)
            .unwrap()
            .contents
    }

    #[test]
    fn finance_only_releases_the_reserved_attempt_and_never_general_shares() {
        let out = render(SCREEN, actual(SCREEN)).unwrap();
        let (head, export) = out.split_once("    fun exportFinanceBackup() {").unwrap();
        let (export, tail) = export.split_once("    pendingRestoreProfile?.let").unwrap();
        assert_eq!(
            actual(SCREEN)
                .split_once("    fun exportFinanceBackup() {")
                .unwrap()
                .0,
            head
        );
        assert_eq!(
            actual(SCREEN)
                .split_once("    pendingRestoreProfile?.let")
                .unwrap()
                .1,
            tail
        );
        let mut cursor = export;
        for guard in [
            "try {",
            "UUID.randomUUID()",
            "outputFile.createNewFile()",
            "reserved = outputFile",
            "AtomicFileStore.writeText(",
            "shareFileWithChooser(",
            "opened = true",
            "} finally {",
            "kotlinx.coroutines.NonCancellable",
            "maintainExportCache(appContext, file, opened)",
        ] {
            cursor = cursor
                .split_once(guard)
                .unwrap_or_else(|| panic!("missing {guard}"))
                .1;
        }
        assert!(render(SCREEN, &out).is_err());
    }


    #[test]
    fn gallery_png_is_streamed_without_a_share_file_and_rolls_back_only_its_pending_row() {
        let ui = actual("com/ofairyo/gridtimer/ui/NoteMediaUi.kt");
        let (_, export) = ui.split_once("internal suspend fun exportNoteAsImage(").unwrap();
        let (export, _) = export.split_once("internal fun toggleChecklistCompletion(").unwrap();
        let (share, save) = export.split_once("        } else {\n            renderNoteImage(").unwrap();
        assert!(share.contains("check(outputFile.createNewFile())"));
        assert!(share.contains("shareFileWithChooser(context, renderFile,"));
        assert!(share.contains("note_share_${System.currentTimeMillis()}${suffix}.png"));
        assert!(save.contains("writeGalleryImage(context, note.displayTitle(), \"image/png\")"));
        assert!(save.contains("check(bitmap.compress(Bitmap.CompressFormat.PNG, 100, output))"));
        assert!(!save.contains("shareDirectory") && !save.contains("renderFile"));
        let (_, put) = ui.split_once("private fun writeGalleryImage(").unwrap();
        let (put, _) = put.split_once("private fun buildGalleryDisplayName(").unwrap();
        let mut cursor = put;
        for needle in ["IS_PENDING, 1", "val uri = resolver.insert(", "openOutputStream(uri)?.use(writeBytes)",
                       "IS_PENDING, 0", "resolver.update(uri, values, null, null) == 1",
                       "catch (failure: Throwable)", "resolver.delete(uri, \"${MediaStore.Images.Media.IS_PENDING} = ?\", arrayOf(\"1\"))",
                       "throw failure"] {
            cursor = cursor.split_once(needle).unwrap_or_else(|| panic!("missing {needle}")).1;
        }
        let (render, _) = ui.split_once("private fun decodeBitmap(").unwrap();
        assert!(render.contains("writeImage(bitmap)\n    } finally {\n        bitmap.recycle()"));
    }

    #[test]
    fn note_png_and_html_use_exclusive_scratch_only_for_chooser_exports() {
        let ui = render(NOTE_UI, actual(NOTE_UI)).unwrap();
        assert_eq!(ui.matches("NativeOptimizerBridge.reserveNoteShare(context, ").count(), 1);
        assert!(!ui.contains("note_share_${System.currentTimeMillis()}"));
        let (_, branch) = ui.split_once("internal suspend fun exportNoteAsImage(").unwrap();
        let (shared, gallery) = branch.split_once("        } else {\n            renderNoteImage(").unwrap();
        assert!(shared.contains("reserveNoteShare(context, \"png\")"));
        assert!(shared.contains("shareFileWithChooser(context, renderFile, \"image/png\""));
        assert!(!gallery.split_once("internal fun toggleChecklistCompletion(").unwrap().0.contains("reserveNoteShare"));
        let html = render(HTML_UI, actual(HTML_UI)).unwrap();
        assert!(html.contains("reserveNoteShare(context, \"html\")"));
        assert!(render(HTML_UI, &html).is_err());
        let (_, html) = html.split_once("internal suspend fun exportNoteAsHtml(").unwrap();
        assert!(html.split_once("@Composable").unwrap().0.contains("outputFile.delete()"));
        assert!(render(NOTE_UI, &ui).is_err());
    }

    #[test]
    fn pcm_releases_before_dispatcher_switch_and_preserves_cancellation() {
        let out = render(TRANSCRIBER, actual(TRANSCRIBER)).unwrap();
        let mut cursor = out.as_str();
        for guard in [
            "return withContext(Dispatchers.IO)",
            "maintainExportCache(appContext)",
            "val decoded = decodeMediaToPcm16Mono",
            "try {",
            "recognizePcmInChunks(",
            "finally {",
            "decoded.file.delete()\n            }\n        }",
            "coroutineContext.ensureActive()",
            "outputFile.delete()",
            "is kotlinx.coroutines.CancellationException) throw throwable",
            "chunkFile.delete()",
        ] {
            cursor = cursor
                .split_once(guard)
                .unwrap_or_else(|| panic!("missing {guard}"))
                .1;
        }
        assert!(render(TRANSCRIBER, &out).is_err());
        let bridge = render(BRIDGE, actual(BRIDGE)).unwrap();
        assert!(bridge.contains("android.provider.Settings.Global.BOOT_COUNT, -1"));
        assert!(bridge.contains("nativeMaintainExportCache("));
    }
}
