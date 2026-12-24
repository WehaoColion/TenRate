//! The same visible-directory proof is used by storage and motion probes.
//! Neither a breadcrumb nor a retained editor can prove successful navigation.
fn attr<'a>(node: &'a str, key: &str) -> &'a str {
    let marker = format!("{key}=\"");
    node.find(&marker).and_then(|start| {
        let tail = &node[start + marker.len()..];
        tail.find('"').map(|end| &tail[..end])
    }).unwrap_or("")
}

fn visible(node: &str) -> bool {
    let coords = attr(node, "bounds").split(|c: char| !c.is_ascii_digit() && c != '-')
        .filter(|part| !part.is_empty()).filter_map(|part| part.parse::<i32>().ok()).collect::<Vec<_>>();
    coords.len() == 4 && coords[2] > coords[0] && coords[3] > coords[1]
        && attr(node, "package") == "com.ofairyo.gridtimer"
}

// The dedicated directory identity SurfaceView exposes a single compound
// description ("title, count"), not a TextView for just the title. Only
// its passive, visible child inside the Compose AndroidView host is a
// candidate; do not match a title prefix in arbitrary descriptions.
pub(crate) fn native_directory_identity(xml: &str) -> impl Iterator<Item = &str> {
    let mut identity_host = false;
    xml.split("<node ").skip(1)
        .filter_map(|entry| entry.split_once('>'))
        .filter_map(move |(node, tail)| {
            let is_identity = identity_host && visible(node)
                // The same native child is exposed as View on API 35 and
                // SurfaceView on API 36; both must still have the exact host.
                && matches!(attr(node, "class"), "android.view.View" | "android.view.SurfaceView")
                && attr(node, "enabled") == "true"
                && attr(node, "clickable") == "false"
                && attr(node, "text").is_empty();
            identity_host = attr(node, "class") == "androidx.compose.ui.viewinterop.ViewFactoryHolder"
                && !node.trim_end().ends_with('/')
                && tail.trim().is_empty() && visible(node);
            is_identity.then(|| attr(node, "content-desc"))
        })
}

pub(crate) fn identity_title(description: &str) -> Option<&str> {
    let (title, count_label) = description.rsplit_once(", ")?;
    let (count, unit) = count_label.split_once(' ')?;
    if count.is_empty() || !count.bytes().all(|digit| digit.is_ascii_digit())
        || count.parse::<u32>().is_err() || !matches!(unit, "个子项" | "item" | "items")
    {
        return None;
    }
    Some(title)
}

pub fn prove_directory(xml: &str, expected_parent: Option<&str>) -> bool {
    let nodes: Vec<_> = xml.split("<node ").skip(1)
        .filter_map(|entry| entry.split('>').next()).filter(|node| visible(node)).collect();
    let has = |labels: &[&str]| nodes.iter().any(|node|
        labels.contains(&attr(node, "text")) || labels.contains(&attr(node, "content-desc")));
    let editor = nodes.iter().any(|node|
        attr(node, "class").ends_with("EditText") ||
        attr(node, "content-desc").contains("拖动调整块顺序"));
    let parent = match expected_parent {
        Some(name) => {
            let mut identities = native_directory_identity(xml);
            let exact_title = match identities.next() {
                Some(description) => identity_title(description) == Some(name) && identities.next().is_none(),
                // Keep the original visible title check for pre-SurfaceView builds.
                None => has(&[name]),
            };
            exact_title && has(&["文件夹设置", "Folder settings"])
        }
        None => has(&["知识设置", "文件夹设置", "Knowledge settings", "Folder settings"]),
    };
    parent && !editor
        && has(&["新建子页面", "New subpage"])
        && has(&["新建子文件夹", "New subfolder"])
}

#[cfg(test)]
mod tests {
    use super::prove_directory;

    #[test]
    fn directory_identity_follows_the_real_native_view_shape() {
        // Replays the hierarchy found in #144's root-folder and growth evidence.
        let host = r#"<node class="androidx.compose.ui.viewinterop.ViewFactoryHolder" package="com.ofairyo.gridtimer" bounds="[74,438][1006,559]">"#;
        let identity = r#"<node text="" class="android.view.View" package="com.ofairyo.gridtimer" content-desc="7391804025006004, 0 个子项" enabled="true" clickable="false" bounds="[74,438][1006,559]"/>"#;
        let controls = concat!(
            r#"<node text="新建子页面" package="com.ofairyo.gridtimer" bounds="[209,663][395,715]"/>"#,
            r#"<node text="新建子文件夹" package="com.ofairyo.gridtimer" bounds="[667,663][890,715]"/>"#,
            r#"<node content-desc="文件夹设置" package="com.ofairyo.gridtimer" bounds="[558,760][902,886]"/>"#,
        );
        let parent = "7391804025006004";
        let folder = format!("{host}{identity}</node>{controls}");
        assert!(prove_directory(&folder, Some(parent)));
        // Replay the class published by all three failed API 36 proofs in #145.
        let surface = folder.replace(r#"class="android.view.View""#, r#"class="android.view.SurfaceView""#);
        assert!(prove_directory(&surface, Some(parent)));
        assert!(prove_directory(&surface.replace("0 个子项", "0 items"), Some(parent)));
        assert!(!prove_directory(&surface.replace("ViewFactoryHolder", "View"), Some(parent)));
        assert!(!prove_directory(&surface.replace("clickable=\"false\"", "clickable=\"true\""), Some(parent)));
        assert!(!prove_directory(&surface, Some("739180402500600")));
        assert!(prove_directory(&folder.replace("0 个子项", "0 items"), Some(parent)));
        assert!(prove_directory(&folder.replace("0 个子项", "1 item"), Some(parent)));
        assert!(!prove_directory(&folder, Some("739180402500600")));
        assert!(!prove_directory(&folder.replace("0 个子项", "0 invalid"), Some(parent)));
        assert!(!prove_directory(&folder.replace("文件夹设置", "知识设置"), Some(parent)));
        assert!(!prove_directory(&folder.replace("新建子文件夹", "创建"), Some(parent)));
        assert!(!prove_directory(&folder.replace("[74,438][1006,559]", "[0,0][0,0]"), Some(parent)));
        assert!(!prove_directory(&folder.replace("ViewFactoryHolder", "View"), Some(parent)));
        assert!(!prove_directory(&folder.replace("clickable=\"false\"", "clickable=\"true\""), Some(parent)));
        let editor = r#"<node class="android.widget.EditText" package="com.ofairyo.gridtimer" bounds="[10,100][100,200]"/>"#;
        assert!(!prove_directory(&(folder.clone() + editor), Some(parent)));
        assert!(!prove_directory(&format!("{host}{identity}</node>{folder}"), Some(parent)));
        // A child carrying the expected title cannot substitute for an active
        // SurfaceView identity naming a different directory.
        let old_style_text = format!(r#"<node text="{parent}" package="com.ofairyo.gridtimer" bounds="[205,860][589,909]"/>"#);
        let another = folder.replace(parent, "7391804025006005") + &old_style_text;
        assert!(!prove_directory(&another, Some(parent)));
        let another_surface = surface.replace(parent, "7391804025006005") + &old_style_text;
        assert!(!prove_directory(&another_surface, Some(parent)));
    }
}
