
// Compare the incremental create projection to the old full-tree implementation,
// including its exact version/revision and legacy-folder semantics.
#[test]
fn new_container_projection_matches_full_tree_across_ancestor_shapes() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "老文件夹", 1001).unwrap();
    let raw = action(&raw, "create_page", "legacy_child", "legacy", "旧目录子页", 1002);
    let raw = action(&raw, "create_folder", "legacy_nested", "legacy_child", "深层", 1003);
    let raw = action(&raw, "create_page", "plain_root", "", "根页面", 1004);
    let raw = action(&raw, "create_folder", "plain_nested", "plain_root", "普通子目录", 1005);

    for (index, parent_id) in [
        "",
        "legacy",
        "legacy_child",
        "legacy_nested",
        "plain_root",
        "plain_nested",
    ]
    .iter()
    .enumerate()
    {
        for kind in ["create_page", "create_folder"] {
            let id = format!("fresh_{index}_{kind}");
            let now = 1010 + index as i64;
            let mut base = parse_app_data_for_mutation(&raw, now).unwrap();
            let mut created = NoteEntry {
                id: id.clone(),
                title: "新建项".to_owned(),
                kind: NoteEntryKind::Document,
                ..Default::default()
            };
            let page = knowledge_ensure_page(&mut created);
            page.parent_id = (!parent_id.is_empty()).then(|| (*parent_id).to_owned());
            if kind == "create_folder" {
                page.properties.insert(
                    crate::knowledge::FOLDER_KIND_PROPERTY.to_owned(),
                    crate::knowledge::CellValue::Text("folder".into()),
                );
            }
            created = normalize_note_for_save(&base, created, None, now).unwrap();
            base.notes.push(created);
            let mut full = base.clone();
            knowledge_refresh_folder_projection(&mut full, &HashSet::from([id.clone()]), now)
                .unwrap();
            knowledge_refresh_new_container_projection(&mut base, &id, now).unwrap();
            assert_eq!(base, full, "create projection differs for {kind} under {parent_id}");
            let saved = action(&raw, kind, &id, parent_id, "新建项", now);
            let expected = serde_json::to_string(&full.sanitized(now).unwrap()).unwrap();
            assert_eq!(
                serde_json::from_str::<Value>(&saved).unwrap(),
                serde_json::from_str::<Value>(&expected).unwrap(),
                "persisted create differs for {kind} under {parent_id}"
            );
        }
    }
}

// v2.23.2.29 - Hierarchy specifications cover lossless content and rejected transitions.
use super::*;
use serde_json::{json, Value};

fn state() -> String {
    sanitize_app_data_json("{}", 1000).unwrap()
}
fn action(raw: &str, kind: &str, id: &str, parent: &str, title: &str, now: i64) -> String {
    knowledge_container_action_app_data_json(raw, kind, id, parent, title, now).unwrap()
}
fn note(raw: &str, id: &str) -> Value {
    serde_json::from_str::<Value>(raw).unwrap()["notes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|note| note["id"] == id)
        .unwrap()
        .clone()
}

#[test]
fn knowledge_hierarchy_page_folder_conversion_preserves_body_id_children_and_history() {
    let raw = upsert_note_app_data_json(
        &state(),
        &json!({"id":"page","kind":"DOCUMENT","title":"正文","content":"保留旧正文"}).to_string(),
        1001,
    )
    .unwrap();
    let raw = action(&raw, "create_page", "child", "page", "子页面", 1002);
    let converted = action(&raw, "to_folder", "page", "", "", 1003);
    let folder = note(&converted, "page");
    assert_eq!(folder["content"], "保留旧正文");
    assert_eq!(folder["document"]["blocks"][0]["text"], "保留旧正文");
    assert_eq!(
        folder["document"]["knowledge"]["properties"][crate::knowledge::FOLDER_KIND_PROPERTY],
        json!({"kind":"text","value":"folder"})
    );
    assert_eq!(
        note(&converted, "child")["document"]["knowledge"]["parentId"],
        "page"
    );
    let restored = action(&converted, "to_page", "page", "", "", 1004);
    let page = note(&restored, "page");
    assert!(
        page["document"]["knowledge"]["properties"][crate::knowledge::FOLDER_KIND_PROPERTY]
            .is_null()
    );
    assert_eq!(page["content"], "保留旧正文");
    assert_eq!(page["latestVersionId"], folder["latestVersionId"]);
    assert_eq!(
        page["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["id"].clone())
            .collect::<Vec<_>>(),
        folder["versions"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v["id"].clone())
            .collect::<Vec<_>>()
    );
    assert!(page["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|snapshot| snapshot["label"] == "转为页面前"
            && snapshot["document"]["knowledge"]["properties"]
                [crate::knowledge::FOLDER_KIND_PROPERTY]["value"]
                == "folder"));
    assert!(page["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|snapshot| snapshot["label"] == "转为文件夹前"));
}

#[test]
fn knowledge_hierarchy_nested_pages_folders_and_cycle_rejection_are_atomic() {
    let raw = action(&state(), "create_folder", "root", "", "资料", 1001);
    let raw = action(&raw, "create_page", "page", "root", "页面", 1002);
    let raw = action(&raw, "create_folder", "nested", "page", "子文件夹", 1003);
    let raw = action(&raw, "create_page", "leaf", "nested", "子页面", 1004);
    for (id, parent) in [("root", "leaf"), ("page", "page"), ("nested", "missing")] {
        assert!(
            knowledge_container_action_app_data_json(&raw, "move", id, parent, "", 1005).is_none()
        );
    }
    assert_eq!(
        note(&raw, "page")["document"]["knowledge"]["parentId"],
        "root"
    );
    let moved = action(&raw, "move", "nested", "root", "", 1006);
    assert_eq!(
        note(&moved, "nested")["document"]["knowledge"]["parentId"],
        "root"
    );
    assert_eq!(
        note(&moved, "leaf")["document"]["knowledge"]["parentId"],
        "nested"
    );
}

#[test]
fn knowledge_hierarchy_legacy_folders_remain_compatible_and_promotion_rejects_descendant_cycle() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "老资料", 1001).unwrap();
    let raw = action(&raw, "create_page", "child", "legacy", "原资料", 1002);
    let raw = action(&raw, "create_folder", "sub", "child", "嵌套文件夹", 1003);
    let raw = action(&raw, "create_page", "leaf", "sub", "正文", 1004);
    assert_eq!(note(&raw, "leaf")["folderId"], "legacy");
    assert!(
        knowledge_container_action_app_data_json(&raw, "move", "legacy", "leaf", "", 1005)
            .is_none()
    );
    let promoted = action(&raw, "promote_folder", "legacy", "", "", 1005);
    let old_roundtrip =
        crate::legacy_app_data_fixture::sanitize_app_data_json(&promoted, 1006).unwrap();
    assert_eq!(
        note(&old_roundtrip, "legacy")["document"]["knowledge"],
        note(&promoted, "legacy")["document"]["knowledge"]
    );
    assert_eq!(note(&old_roundtrip, "leaf")["folderId"], "legacy");
    assert_eq!(
        serde_json::from_str::<Value>(&old_roundtrip).unwrap()["noteFolders"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    let moved = action(&promoted, "move", "child", "", "", 1007);
    assert!(note(&moved, "child")["folderId"].is_null());
    assert!(note(&moved, "leaf")["folderId"].is_null());
}

#[test]
fn knowledge_hierarchy_stale_editor_cannot_undo_move_or_folder_conversion() {
    let raw = action(&state(), "create_page", "page", "", "页面", 1001);
    let stale = note(&raw, "page");
    let converted = action(&raw, "to_folder", "page", "", "", 1002);
    assert!(upsert_note_app_data_json(&converted, &stale.to_string(), 1003).is_none());
    let raw = action(&converted, "create_folder", "parent", "", "父级", 1004);
    let stale = note(&raw, "page");
    let moved = action(&raw, "move", "page", "parent", "", 1005);
    assert!(upsert_note_app_data_json(&moved, &stale.to_string(), 1006).is_none());
    let mut fresh = note(&moved, "page");
    fresh["title"] = json!("新标题");
    assert!(upsert_note_app_data_json(&moved, &fresh.to_string(), 1007).is_some());
}

#[test]
fn knowledge_hierarchy_locked_or_deleted_parent_blocks_child_creation_and_moves() {
    let raw = action(&state(), "create_page", "parent", "", "父级", 1001);
    let raw = action(&raw, "create_page", "child", "parent", "子页", 1002);
    let mut locked = note(&raw, "parent");
    locked["document"]["knowledge"]["locked"] = json!(true);
    let locked = upsert_note_app_data_json(&raw, &locked.to_string(), 1003).unwrap();
    assert!(knowledge_container_action_app_data_json(
        &locked,
        "create_page",
        "new",
        "child",
        "",
        1004
    )
    .is_none());
    assert!(
        knowledge_container_action_app_data_json(&locked, "to_folder", "parent", "", "", 1004)
            .is_none()
    );
    let deleted = delete_note_app_data_json(&raw, "parent", 1003).unwrap();
    assert!(knowledge_container_action_app_data_json(
        &deleted,
        "create_page",
        "new",
        "parent",
        "",
        1004
    )
    .is_none());
    assert!(knowledge_container_action_app_data_json(
        &deleted,
        "to_folder",
        "parent",
        "",
        "",
        1004
    )
    .is_none());
}

#[test]
fn knowledge_hierarchy_container_encryption_requires_relocating_live_children() {
    let raw = action(&state(), "create_page", "parent", "", "父级", 1001);
    let raw = action(&raw, "create_page", "child", "parent", "子页", 1002);
    let data: AppData = serde_json::from_str(&raw).unwrap();
    let previous = data.notes.iter().find(|note| note.id == "parent").unwrap();
    let mut protected = previous.clone();
    protected.encryption = Some(NoteEncryptionEnvelope::default());
    assert!(!knowledge_save_allowed(&data, Some(previous), &protected));
    let moved = action(&raw, "move", "child", "", "", 1003);
    let data: AppData = serde_json::from_str(&moved).unwrap();
    assert!(knowledge_save_allowed(&data, Some(previous), &protected));
}

#[test]
fn knowledge_hierarchy_delete_preserves_children_and_history_at_former_parent() {
    let raw = action(&state(), "create_page", "outer", "", "外层", 1001);
    let raw = action(&raw, "create_folder", "parent", "outer", "文件夹", 1002);
    let raw = action(&raw, "create_page", "child", "parent", "正文", 1003);
    let raw = action(
        &raw,
        "create_folder",
        "grandchild",
        "child",
        "子文件夹",
        1004,
    );
    let deleted = delete_note_app_data_json(&raw, "parent", 1005).unwrap();
    assert_eq!(
        note(&deleted, "child")["document"]["knowledge"]["parentId"],
        "outer"
    );
    assert_eq!(
        note(&deleted, "grandchild")["document"]["knowledge"]["parentId"],
        "child"
    );
    assert!(note(&deleted, "child")["revisions"]
        .as_array()
        .unwrap()
        .iter()
        .any(|snapshot| snapshot["label"] == "父级删除前"
            && snapshot["document"]["knowledge"]["parentId"] == "parent"));
    let restored = restore_note_app_data_json(&deleted, "parent", 1006).unwrap();
    assert_eq!(
        note(&restored, "child")["document"]["knowledge"]["parentId"],
        "outer"
    );
    let hard = delete_note_permanently_app_data_json(&deleted, "parent", 1006).unwrap();
    assert_eq!(note(&hard, "child")["title"], "正文");
}

#[test]
fn knowledge_hierarchy_legacy_delete_keeps_flat_notes_and_nested_content_reachable() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "旧文件夹", 1001).unwrap();
    let raw=upsert_note_app_data_json(&raw,&json!({"id":"old-child","kind":"DOCUMENT","title":"旧页面","content":"旧正文","folderId":"legacy"}).to_string(),1002).unwrap();
    let raw = action(
        &raw,
        "create_folder",
        "new-folder",
        "legacy",
        "新文件夹",
        1003,
    );
    let deleted = delete_note_folder_app_data_json(&raw, "legacy", 1004).unwrap();
    assert_eq!(note(&deleted, "old-child")["content"], "旧正文");
    assert!(note(&deleted, "old-child")["folderId"].is_null());
    assert!(note(&deleted, "new-folder")["document"]["knowledge"]["parentId"].is_null());
}

#[test]
fn knowledge_hierarchy_colliding_ids_database_conversion_and_unknown_actions_are_rejected() {
    let raw = action(&state(), "create_page", "same", "", "页面", 1001);
    assert!(knowledge_container_action_app_data_json(
        &raw,
        "create_folder",
        "same",
        "",
        "目录",
        1002
    )
    .is_none());
    let legacy = create_note_folder_app_data_json(&raw, "same", "原文件夹", 1002).unwrap();
    assert!(knowledge_container_action_app_data_json(
        &legacy,
        "promote_folder",
        "same",
        "",
        "",
        1003
    )
    .is_none());
    let mut page = note(&raw, "same");
    page["document"]["knowledge"]["database"] =
        serde_json::to_value(crate::knowledge::KnowledgeDatabase::task_database()).unwrap();
    let database = upsert_note_app_data_json(&raw, &page.to_string(), 1002).unwrap();
    assert!(
        knowledge_container_action_app_data_json(&database, "to_folder", "same", "", "", 1003)
            .is_none()
    );
    assert!(
        knowledge_container_action_app_data_json(&raw, "purge", "same", "", "", 1003).is_none()
    );
}

#[test]
fn knowledge_hierarchy_sync_concurrent_moves_keep_folder_metadata_and_all_content() {
    let raw = action(&state(), "create_folder", "a", "", "A", 1001);
    let raw = action(&raw, "create_folder", "b", "", "B", 1002);
    let left = action(&raw, "move", "a", "b", "", 1003);
    let right = action(&raw, "move", "b", "a", "", 1004);
    let merged = crate::sync_core::merge_sync_app_data_json(&left, &right, 1005).unwrap();
    let reverse = crate::sync_core::merge_sync_app_data_json(&right, &left, 1005).unwrap();
    assert_eq!(merged, reverse);
    for id in ["a", "b"] {
        assert_eq!(
            note(&merged, id)["document"]["knowledge"]["properties"]
                [crate::knowledge::FOLDER_KIND_PROPERTY]["value"],
            "folder"
        );
    }
    assert!(note(&merged, "a")["document"]["knowledge"]["parentId"].is_null());
    assert_eq!(note(&merged, "b")["document"]["knowledge"]["parentId"], "a");
    assert_eq!(sanitize_app_data_json(&merged, 1006).unwrap(), merged);
}

#[test]
fn knowledge_hierarchy_deleting_promoted_page_does_not_resurrect_legacy_folder() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "旧文件夹", 1001).unwrap();
    let raw = action(&raw, "promote_folder", "legacy", "", "", 1002);
    let raw = action(&raw, "create_page", "child", "legacy", "子页", 1003);
    let raw = action(&raw, "to_page", "legacy", "", "", 1004);
    let deleted = delete_note_app_data_json(&raw, "legacy", 1005).unwrap();
    assert!(
        serde_json::from_str::<Value>(&deleted).unwrap()["noteFolders"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert!(note(&deleted, "child")["document"]["knowledge"]["parentId"].is_null());
    assert!(note(&deleted, "child")["folderId"].is_null());
    assert_eq!(note(&deleted, "child")["title"], "子页");
}

#[test]
fn knowledge_hierarchy_unrelated_orphan_projection_is_preserved_and_promotion_is_idempotent() {
    let raw=upsert_note_app_data_json(&state(),&json!({"id":"orphan","kind":"DOCUMENT","content":"保留","folderId":"temporarily-missing-folder"}).to_string(),1001).unwrap();
    let raw = action(&raw, "create_page", "parent", "", "父页", 1002);
    assert_eq!(
        note(&raw, "orphan")["folderId"],
        "temporarily-missing-folder"
    );
    let deleted = delete_note_app_data_json(&raw, "parent", 1003).unwrap();
    assert_eq!(
        note(&deleted, "orphan")["folderId"],
        "temporarily-missing-folder"
    );
    let raw = create_note_folder_app_data_json(&raw, "legacy", "旧文件夹", 1003).unwrap();
    let promoted = action(&raw, "promote_folder", "legacy", "parent", "", 1004);
    let retry = action(&promoted, "promote_folder", "legacy", "", "", 1005);
    assert_eq!(
        note(&retry, "legacy")["document"]["knowledge"]["parentId"],
        "parent"
    );
    assert_eq!(retry, promoted);
}

#[test]
fn knowledge_hierarchy_parent_delete_reparents_locked_child_without_changing_content_or_lock() {
    let raw = action(&state(), "create_folder", "parent", "", "目录", 1001);
    let raw=upsert_note_app_data_json(&raw,&json!({"id":"child","kind":"DOCUMENT","title":"已锁定","content":"锁定正文","document":{"knowledge":{"parentId":"parent","locked":true},"blocks":[{"id":"body","type":"TEXT","text":"锁定正文"}]}}).to_string(),1002).unwrap();
    let before = note(&raw, "child");
    let deleted = delete_note_app_data_json(&raw, "parent", 1003).unwrap();
    let after = note(&deleted, "child");
    assert_eq!(after["title"], before["title"]);
    assert_eq!(after["content"], before["content"]);
    assert_eq!(after["document"]["blocks"], before["document"]["blocks"]);
    assert_eq!(after["document"]["knowledge"]["locked"], true);
    assert!(after["document"]["knowledge"]["parentId"].is_null());
    assert_eq!(after["attachments"], before["attachments"]);
}

#[test]
fn knowledge_hierarchy_stale_legacy_parent_cannot_undo_root_move() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "旧文件夹", 1001).unwrap();
    let raw=upsert_note_app_data_json(&raw,&json!({"id":"page","kind":"DOCUMENT","title":"页面","folderId":"legacy","document":{"knowledge":{},"blocks":[{"id":"body","type":"TEXT","text":"正文"}]}}).to_string(),1002).unwrap();
    let stale = note(&raw, "page");
    let moved = action(&raw, "move", "page", "", "", 1003);
    assert!(note(&moved, "page")["folderId"].is_null());
    assert!(note(&moved, "page")["document"]["knowledge"]["parentId"].is_null());
    assert!(upsert_note_app_data_json(&moved, &stale.to_string(), 1004).is_none());
    assert_eq!(note(&moved, "page")["content"], "正文");
}

#[test]
fn knowledge_hierarchy_nested_page_or_folder_cannot_lose_position_on_first_encryption() {
    let raw = action(&state(), "create_folder", "parent", "", "目录", 1001);
    let raw = action(&raw, "create_page", "child", "parent", "子页面", 1002);
    let data: AppData = serde_json::from_str(&raw).unwrap();
    for id in ["parent", "child"] {
        let previous = data.notes.iter().find(|note| note.id == id).unwrap();
        let mut protected = previous.clone();
        protected.encryption = Some(NoteEncryptionEnvelope::default());
        assert!(!knowledge_save_allowed(&data, Some(previous), &protected));
    }
    let standalone = action(&state(), "create_folder", "folder", "", "空文件夹", 1001);
    let data: AppData = serde_json::from_str(&standalone).unwrap();
    let previous = data.notes.iter().find(|note| note.id == "folder").unwrap();
    let mut protected = previous.clone();
    protected.encryption = Some(NoteEncryptionEnvelope::default());
    assert!(!knowledge_save_allowed(&data, Some(previous), &protected));
    let moved = action(&raw, "move", "child", "", "", 1003);
    let data: AppData = serde_json::from_str(&moved).unwrap();
    let previous = data.notes.iter().find(|note| note.id == "child").unwrap();
    let mut protected = previous.clone();
    protected.encryption = Some(NoteEncryptionEnvelope::default());
    assert!(knowledge_save_allowed(&data, Some(previous), &protected));
    assert!(knowledge_save_allowed(&data, Some(&protected), &protected));
}

#[test]
fn knowledge_hierarchy_ambiguous_legacy_identity_is_read_only_and_preserves_both_records() {
    let raw = action(&state(), "create_page", "conflict", "", "独立页面", 1001);
    let raw = create_note_folder_app_data_json(&raw, "conflict", "独立旧文件夹", 1002).unwrap();
    for kind in ["move", "rename", "to_folder", "to_page", "promote_folder"] {
        assert!(
            knowledge_container_action_app_data_json(&raw, kind, "conflict", "", "新名", 1003)
                .is_none()
        );
    }
    assert!(knowledge_container_action_app_data_json(
        &raw,
        "create_page",
        "new",
        "conflict",
        "子页",
        1003
    )
    .is_none());
    let mut changed = note(&raw, "conflict");
    changed["title"] = json!("不能覆盖");
    assert!(upsert_note_app_data_json(&raw, &changed.to_string(), 1003).is_none());
    assert!(delete_note_app_data_json(&raw, "conflict", 1003).is_none());
    assert!(delete_note_folder_app_data_json(&raw, "conflict", 1003).is_none());
    assert!(delete_note_permanently_app_data_json(&raw, "conflict", 1003).is_none());
    assert_eq!(note(&raw, "conflict")["title"], "独立页面");
    assert_eq!(
        serde_json::from_str::<Value>(&raw).unwrap()["noteFolders"][0]["name"],
        "独立旧文件夹"
    );
    assert_eq!(sanitize_app_data_json(&raw, 1004).unwrap(), raw);
}

#[test]
fn knowledge_hierarchy_promoted_origin_cannot_be_removed_or_hidden_by_encryption() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "旧文件夹", 1001).unwrap();
    let raw = action(&raw, "to_page", "legacy", "", "", 1002);
    let data: AppData = serde_json::from_str(&raw).unwrap();
    let previous = data.notes.iter().find(|note| note.id == "legacy").unwrap();
    let mut protected = previous.clone();
    protected.encryption = Some(NoteEncryptionEnvelope::default());
    assert!(!knowledge_save_allowed(&data, Some(previous), &protected));
    let mut changed = note(&raw, "legacy");
    changed["document"]["knowledge"]["properties"]
        .as_object_mut()
        .unwrap()
        .remove(crate::knowledge::LEGACY_FOLDER_PROPERTY);
    assert!(upsert_note_app_data_json(&raw, &changed.to_string(), 1003).is_none());
    let renamed = action(&raw, "rename", "legacy", "", "新页面名", 1003);
    assert_eq!(note(&renamed, "legacy")["title"], "新页面名");
    // A copied page has no same-ID legacy projection. Its inherited provenance
    // must not invent an encryption restriction after moving to the root.
    let mut clone = previous.clone();
    clone.id = "new-copy".to_string();
    clone.encryption = Some(NoteEncryptionEnvelope::default());
    let mut plain_clone = previous.clone();
    plain_clone.id = clone.id.clone();
    assert!(knowledge_save_allowed(&data, Some(&plain_clone), &clone));
}

#[test]
fn creating_a_previously_missing_parent_keeps_dangling_children_compatible() {
    let raw = create_note_folder_app_data_json(&state(), "legacy", "旧目录", 1001).unwrap();
    let raw = action(&raw, "create_page", "orphan", "", "孤立子页", 1002);
    let mut value = serde_json::from_str::<Value>(&raw).unwrap();
    let orphan = value["notes"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|note| note["id"] == "orphan")
        .unwrap();
    orphan["document"]["knowledge"]["parentId"] = json!("future");
    let raw = sanitize_app_data_json(&value.to_string(), 1003).unwrap();
    let mut expected = parse_app_data_for_mutation(&raw, 1004).unwrap();
    let mut parent = NoteEntry {
        id: "future".to_owned(),
        title: "补建父页面".to_owned(),
        kind: NoteEntryKind::Document,
        ..Default::default()
    };
    knowledge_ensure_page(&mut parent).parent_id = Some("legacy".to_owned());
    parent = normalize_note_for_save(&expected, parent, None, 1004).unwrap();
    expected.notes.push(parent);
    knowledge_refresh_folder_projection(&mut expected, &HashSet::from(["future".into()]), 1004)
        .unwrap();
    // Compare the same JSON wire representation on both sides. Direct
    // serde_json::to_value(AppData) retains f32 -> f64 precision noise in
    // finance category shares (e.g. 0.180000007 vs serialized 0.18).
    let expected = serde_json::from_str::<Value>(
        &serde_json::to_string(&expected.sanitized(1004).unwrap()).unwrap(),
    )
    .unwrap();
    let actual = action(&raw, "create_page", "future", "legacy", "补建父页面", 1004);
    assert_eq!(serde_json::from_str::<Value>(&actual).unwrap(), expected);
    assert_eq!(note(&actual, "orphan")["folderId"], "legacy");
}

#[test]
fn duplicate_page_creates_sibling_and_independent_nested_tree() {
    let raw = action(&state(), "create_folder", "folder", "", "资料", 1001);
    let raw = upsert_note_app_data_json(
        &raw,
        &json!({"id":"original","kind":"DOCUMENT","title":"原文","content":"正文与图片引用"}).to_string(),
        1002,
    ).unwrap();
    let raw = action(&raw, "move", "original", "folder", "", 1003);
    let raw = action(&raw, "create_page", "child", "original", "原子页", 1004);
    let raw = action(&raw, "create_page", "grandchild", "child", "孙页", 1005);
    let original_before = note(&raw, "original");
    let child_before = note(&raw, "child");

    let copied = action(&raw, "duplicate_page", "copy", "original", "", 1006);
    assert_eq!(note(&copied, "original"), original_before);
    assert_eq!(note(&copied, "child"), child_before);
    let root = note(&copied, "copy");
    assert_eq!(root["title"], "原文（副本）");
    assert_eq!(root["content"], "正文与图片引用");
    assert_eq!(root["document"]["knowledge"]["parentId"], "folder");
    // Modern knowledge folders are typed pages, not legacy NoteFolder rows.
    // The authoritative parentId already proves the sibling relationship.
    assert_eq!(root["folderId"], Value::Null);
    assert!(root["revisions"].as_array().unwrap().is_empty());

    let result: Value = serde_json::from_str(&copied).unwrap();
    let cloned_children = result["notes"].as_array().unwrap().iter()
        .filter(|n| n["document"]["knowledge"]["parentId"] == "copy")
        .collect::<Vec<_>>();
    assert_eq!(cloned_children.len(), 1);
    let cloned_child = cloned_children[0];
    assert_eq!(cloned_child["title"], "原子页");
    assert_ne!(cloned_child["id"], "child");
    let cloned_grandchildren = result["notes"].as_array().unwrap().iter()
        .filter(|n| n["document"]["knowledge"]["parentId"] == cloned_child["id"])
        .collect::<Vec<_>>();
    assert_eq!(cloned_grandchildren.len(), 1);
    assert_eq!(cloned_grandchildren[0]["title"], "孙页");
    assert_ne!(cloned_grandchildren[0]["id"], "grandchild");

    let again = action(&copied, "duplicate_page", "copy2", "original", "", 1007);
    assert_eq!(note(&again, "copy2")["title"], "原文（副本 2）");
    assert_eq!(note(&again, "original"), original_before);
}

#[test]
fn duplicate_page_fails_closed_for_protected_or_invalid_sources() {
    let raw = action(&state(), "create_page", "root", "", "页面", 1001);
    let raw = action(&raw, "create_page", "child", "root", "孩子", 1002);
    assert!(knowledge_container_action_app_data_json(
        &raw, "duplicate_page", "root", "root", "", 1003
    ).is_none());
    assert!(knowledge_container_action_app_data_json(
        &raw, "duplicate_page", "copy", "missing", "", 1003
    ).is_none());
    let mut locked = note(&raw, "child");
    locked["document"]["knowledge"]["locked"] = json!(true);
    let locked_raw = upsert_note_app_data_json(&raw, &locked.to_string(), 1003).unwrap();
    assert!(knowledge_container_action_app_data_json(
        &locked_raw, "duplicate_page", "copy", "root", "", 1004
    ).is_none());
    assert!(note(&locked_raw, "root")["id"] == "root");
}

#[test]
fn duplicate_root_page_remains_at_root_without_mutating_source() {
    let raw = action(&state(), "create_page", "root", "", "无父页面", 1001);
    let copied = action(&raw, "duplicate_page", "other", "root", "", 1002);
    assert_eq!(note(&copied, "other")["document"]["knowledge"]["parentId"], Value::Null);
    assert_eq!(note(&copied, "root"), note(&raw, "root"));
}


#[test]
fn rust_create_node_delta_matches_the_full_durable_workspace_mutation() {
    let root = state();
    let root = action(&root, "create_folder", "folder", "", "资料柜", 1001);
    let root = action(&root, "create_page", "parent", "folder", "容器", 1002);
    for (index, parent_id) in ["", "folder", "parent"].into_iter().enumerate() {
        for action_kind in ["create_page", "create_folder"] {
            let id = format!("delta_{index}_{action_kind}");
            let now = 1100 + index as i64;
            let single = knowledge_container_create_note_json(
                &root, action_kind, &id, parent_id, "服务", now,
            )
            .expect("ordinary new pages and folders must take the fast path");
            let mut reconstructed: Value = serde_json::from_str(&root).unwrap();
            let patch = serde_json::from_str::<Value>(&single).unwrap();
            let position = patch["position"].as_u64().unwrap() as usize;
            reconstructed["notes"].as_array_mut().unwrap().insert(
                position,
                patch["note"].clone(),
            );
            let full = action(&root, action_kind, &id, parent_id, "服务", now);
            assert_eq!(
                reconstructed,
                serde_json::from_str::<Value>(&full).unwrap(),
                "delta must preserve the entire original document, history and folder collection",
            );
        }
    }
}

#[test]
fn rust_create_delta_rejects_invalid_or_dangling_parent_without_partial_projection() {
    let base = action(&state(), "create_page", "root", "", "根", 1001);
    for (action_kind, id, parent_id, title) in [
        ("create_page", "root", "", "重复"),
        ("create_page", "new", "missing", "无效父级"),
        ("create_folder", "folder", "", ""),
        ("move", "new", "root", ""),
    ] {
        assert!(
            knowledge_container_create_note_json(
                &base, action_kind, id, parent_id, title, 1002
            ).is_none(),
            "{action_kind}/{id} must not create a partial result"
        );
    }
    let mut with_orphan: Value = serde_json::from_str(&base).unwrap();
    let root = with_orphan["notes"].as_array_mut().unwrap().first_mut().unwrap();
    root["document"]["knowledge"]["parentId"] = json!("future");
    // A previously dangling child needs a full-tree compatibility refresh.
    // Fast-path rejection is intentional; the existing full mutation can repair it.
    let dangling = sanitize_app_data_json(&with_orphan.to_string(), 1002).unwrap();
    assert!(knowledge_container_create_note_json(
        &dangling, "create_page", "future", "", "补建", 1003
    ).is_none());
    assert!(knowledge_container_action_app_data_json(
        &dangling, "create_page", "future", "", "补建", 1003
    ).is_some());
}

fn set_typed_cycle_edge(raw: &mut Value, source: &str, parent: &str) {
    raw["notes"].as_array_mut().unwrap().iter_mut()
        .find(|n| n["id"] == source).unwrap()["document"]["knowledge"]["parentId"] = json!(parent);
}

fn cyclic_root_fixture() -> Value {
    let raw = create_note_folder_app_data_json(&state(), "legacy-home", "旧目录", 1001).unwrap();
    let raw = action(&raw, "create_page", "a", "legacy-home", "甲", 1002);
    let raw = action(&raw, "create_page", "b", "a", "乙", 1003);
    let raw = action(&raw, "create_page", "leaf", "b", "子页", 1004);
    let raw = action(&raw, "create_page", "unrelated", "", "不动", 1005);
    let mut source = note(&raw, "a");
    source["content"] = json!("第一版 👀");
    source["document"]["knowledge"]["order"] = json!(23);
    source["document"]["blocks"] = json!([{"id":"text","type":"TEXT","text":"第一版 👀"}]);
    source["attachments"] = json!([{
        "id":"fixture-image", "kind":"IMAGE", "mimeType":"image/png", "displayName":"fixture.png",
        "sha256":"12457e793b313b4283017da4e1fc5965abffd4e0eb9190219635174d4a3aa810",
        "width":32, "height":16
    }]);
    let raw = upsert_note_app_data_json(&raw, &source.to_string(), 1006).unwrap();
    let mut source = note(&raw, "a");
    let latest = source["latestVersionId"].as_str().unwrap().to_owned();
    source["content"] = json!("第二版 🍃");
    source["document"]["blocks"][0]["text"] = json!("第二版 🍃");
    let raw = create_note_version_app_data_json(
        &raw, &source.to_string(), "", &latest, "cycle-test-current", 1007).unwrap();
    let mut raw: Value = serde_json::from_str(&raw).unwrap();
    set_typed_cycle_edge(&mut raw, "a", "b");
    raw
}

#[test]
fn knowledge_hierarchy_explicit_root_repair_detaches_only_the_selected_cycle_edge() {
    let broken = cyclic_root_fixture();
    let raw = broken.to_string();
    assert!(sanitize_app_data_json(&raw, 1010).is_none());
    let before = note(&raw, "a");
    let repaired = action(&raw, "move", "a", "", "", 1010);
    assert_eq!(sanitize_app_data_json(&repaired, 1011).as_deref(), Some(repaired.as_str()));
    let after = note(&repaired, "a");
    assert!(after["document"]["knowledge"]["parentId"].is_null());
    assert!(after["folderId"].is_null());
    assert_eq!(after["document"]["knowledge"]["order"], before["document"]["knowledge"]["order"]);
    assert_eq!(after["document"]["blocks"], before["document"]["blocks"]);
    assert_eq!(after["content"], before["content"]);
    assert_eq!(after["attachments"], before["attachments"]);
    assert_eq!(after["latestVersionId"], before["latestVersionId"]);
    let versions = before["versions"].as_array().unwrap();
    assert_eq!(versions.len(), 2);
    assert_eq!(versions[0], after["versions"][0]);
    assert_eq!(versions[1]["id"], after["versions"][1]["id"]);
    assert_eq!(versions[1]["content"], after["versions"][1]["content"]);
    let history = after["revisions"].as_array().unwrap().iter()
        .find(|snapshot| snapshot["label"] == "层级移动前").unwrap();
    assert_eq!(history["document"]["knowledge"]["parentId"], "b");
    assert_eq!(history["folderId"], "legacy-home");
    assert_eq!(history["document"]["blocks"], before["document"]["blocks"]);
    assert_eq!(history["attachments"], before["attachments"]);
    assert_eq!(note(&repaired, "b")["document"]["knowledge"]["parentId"], "a");
    assert_eq!(note(&repaired, "leaf")["document"]["knowledge"]["parentId"], "b");
    assert!(note(&repaired, "b")["folderId"].is_null());
    assert!(note(&repaired, "leaf")["folderId"].is_null());
    assert_eq!(note(&raw, "unrelated"), note(&repaired, "unrelated"));
    assert_eq!(
        broken["noteFolders"], serde_json::from_str::<Value>(&repaired).unwrap()["noteFolders"]
    );
}

#[test]
fn knowledge_hierarchy_explicit_root_repair_never_bypasses_other_integrity_or_permissions() {
    let broken = cyclic_root_fixture();
    let raw = broken.to_string();
    let move_to = |payload: &Value, source: &str, target: &str| {
        knowledge_container_action_app_data_json(&payload.to_string(), "move", source, target, "", 1010)
    };
    // Following the path into a cycle does not make the leaf a member.
    for (source, destination) in [
        ("leaf", ""), ("unrelated", ""), ("unknown", ""), ("a", "unrelated"), ("a", "b"), ("a", "a")
    ] {
        assert!(move_to(&broken, source, destination).is_none(), "unexpected repair for {source} -> {destination}");
    }
    assert!(knowledge_container_action_app_data_json(&raw, "rename", "a", "", "不得改名", 1010).is_none());
    let mut foreign_cycle = broken.clone();
    set_typed_cycle_edge(&mut foreign_cycle, "unrelated", "unrelated");
    assert!(move_to(&foreign_cycle, "a", "").is_none());
    let mut unknown_field = broken.clone();
    unknown_field["newVersionData"] = json!({"mustRemainRecoverable": true});
    assert!(move_to(&unknown_field, "a", "").is_none());
    let mut future = broken.clone();
    future["schemaVersion"] = json!(APP_DATA_SCHEMA_VERSION + 1);
    assert!(move_to(&future, "a", "").is_none());
    for id in ["a", "b"] {
        let mut locked = broken.clone();
        locked["notes"].as_array_mut().unwrap().iter_mut().find(|n| n["id"] == id).unwrap()
            ["document"]["knowledge"]["locked"] = json!(true);
        assert!(move_to(&locked, "a", "").is_none());
    }
    let mut ambiguous = broken.clone();
    ambiguous["notes"].as_array_mut().unwrap().push(note(&raw, "a"));
    // Ordinary sanitization may resolve an identical duplicate before seeing
    // the cycle. The special repair path must never choose one raw identity.
    assert!(knowledge_repair_selected_cycle_root(&ambiguous.to_string(), "a", 1010).is_none());
    let mut colliding = broken.clone();
    colliding["noteFolders"].as_array_mut().unwrap().push(json!({"id":"a","name":"旧冲突项"}));
    assert!(move_to(&colliding, "a", "").is_none());
    let mut corrupt_history = broken.clone();
    corrupt_history["notes"].as_array_mut().unwrap().iter_mut().find(|n| n["id"] == "unrelated").unwrap()
        ["versions"][0]["document"]["knowledge"] = json!({"version": 999});
    assert!(move_to(&corrupt_history, "a", "").is_none());
}

#[test]
fn knowledge_hierarchy_trash_with_zero_whole_finance_reparents_and_keeps_receipts() {
    let raw = action(&state(), "create_page", "outer", "", "外层", 1001);
    let raw = action(&raw, "create_page", "parent", "outer", "父页", 1002);
    let raw = action(&raw, "create_page", "child", "parent", "子页", 1003);
    let raw = action(&raw, "create_page", "leaf", "child", "末页", 1004);
    let mut data: Value = serde_json::from_str(&raw).unwrap();
    data["financeProfile"] = json!({
        "cashReserve": 0, "legacyAmountMinor": {"cashReserve": 5},
        "dailyLedgers": {"2026-12-14": {
            "incomes": [{"id":"row", "name":"收入", "amount":0, "amountMinor":34}]
        }}
    });
    let before = sanitize_app_data_json(&data.to_string(), 1005).unwrap();
    let saved = delete_note_app_data_json(&before, "parent", 1006).unwrap();
    let reopened = sanitize_app_data_json(&saved, 1007).unwrap();
    assert_eq!(saved, reopened);
    assert_eq!(note(&reopened, "parent")["deletedAtEpochMillis"], 1006);
    assert_eq!(note(&reopened, "child")["document"]["knowledge"]["parentId"], "outer");
    assert_eq!(note(&reopened, "leaf"), note(&before, "leaf"));
    assert!(note(&reopened, "child")["revisions"].as_array().unwrap().iter().any(|r|
        r["label"] == "父级删除前" && r["document"]["knowledge"]["parentId"] == "parent"));
    assert_eq!(
        serde_json::from_str::<Value>(&reopened).unwrap()["financeProfile"],
        serde_json::from_str::<Value>(&before).unwrap()["financeProfile"]
    );
    let row = &mut data["financeProfile"]["dailyLedgers"]["2026-12-14"]["incomes"][0];
    row.as_object_mut().unwrap().remove("amount");
    assert!(delete_note_app_data_json(&data.to_string(), "parent", 1006).is_none());
    data["financeProfile"]["dailyLedgers"]["2026-12-14"]["incomes"][0]["amount"] = json!(1);
    assert!(delete_note_app_data_json(&data.to_string(), "parent", 1006).is_none());
}

#[cfg(not(target_os = "android"))]
#[path = "../../../tools/android_knowledge_move_sql.rs"]
mod move_sql;

#[cfg(not(target_os = "android"))]
#[test]
fn knowledge_hierarchy_move_replays_exact_android_receipts_with_tied_revisions() {
    use move_sql::*;
    use rusqlite::{Connection, OptionalExtension};

    let db = Connection::open_in_memory().unwrap();
    db.execute_batch("CREATE TABLE current_snapshot(workspace_key TEXT PRIMARY KEY, app_data_json TEXT)").unwrap();
    let query = |raw: &str, sql: String| -> Option<String> {
        db.execute("REPLACE INTO current_snapshot VALUES ('guest', ?1)", [raw]).unwrap();
        db.query_row(&sql, [], |row| row.get(0)).optional().unwrap()
    };
    let raw = action(&state(), "create_folder", "root", "", SYSTEM, 1001);
    let raw = action(&raw, "create_page", "target", "root", AI, 1002);
    let raw = action(&raw, "create_folder", "folder", "root", MOVED, 1003);
    let raw = action(&raw, "create_page", "child", "folder", CHILD, 1004);
    let mut child = note(&raw, "child");
    child["content"] = json!(CHILD_BODY);
    child["document"]["blocks"] = json!([{"id":"text","type":"TEXT","text":CHILD_BODY}]);
    let raw = upsert_note_app_data_json(&raw, &child.to_string(), 1005).unwrap();
    let mut data: Value = serde_json::from_str(&raw).unwrap();
    data["financeProfile"] = json!({"dailyLedgers":{"2026-12-15":{"expenses":[
        {"id":"cent","name":CENT_ENTRY,"amount":0,"amountMinor":1,"updatedAtEpochMillis":1006}
    ]}}});
    let before = sanitize_app_data_json(&data.to_string(), 1006).unwrap();
    let tree = query(&before, receipt(false)).unwrap();
    let cent = query(&before, cent_entry_receipt()).unwrap();
    assert_eq!(query(&before, receipt(true)), None);
    let moved = action(&before, "move", "folder", "target", "", 1007);
    for saved in [&moved, &sanitize_app_data_json(&moved, 1008).unwrap()] {
        assert_eq!(query(saved, receipt(true)).as_ref(), Some(&tree));
        assert_eq!(query(saved, cent_entry_receipt()).as_ref(), Some(&cent));
        assert_eq!(query(saved, receipt(false)), None);
    }

    // Keep the concrete serializer for the order-only replay: Value would
    // also sort block object keys and change the byte-exact body receipt.
    let mut reordered: AppData = serde_json::from_str(&moved).unwrap();
    let folder = reordered.notes.iter().position(|n| n.id == "folder").unwrap();
    let revisions = &mut reordered.notes[folder].revisions;
    assert_eq!(revisions.len(), 2);
    revisions.sort_by_key(|revision| revision.label.is_empty());
    assert_eq!(revisions[0].label, "层级移动前");
    assert!(revisions[1].label.is_empty());
    assert_eq!(revisions[0].captured_at_epoch_millis, revisions[1].captured_at_epoch_millis);
    let ordered = serde_json::to_string(&reordered).unwrap();
    assert_eq!(query(&ordered, receipt(true)).as_ref(), Some(&tree));
    reordered.notes[folder].revisions.reverse();
    assert_eq!(query(&serde_json::to_string(&reordered).unwrap(), receipt(true)).as_ref(), Some(&tree));

    let mut data: Value = serde_json::from_str(&ordered).unwrap();
    assert!(query(&data.to_string(), receipt(true)).is_some());
    let reject = |change: fn(&mut Vec<Value>)| {
        let mut bad = data.clone();
        change(bad["notes"][folder]["revisions"].as_array_mut().unwrap());
        assert_eq!(query(&bad.to_string(), receipt(true)), None);
    };
    reject(|r| { r.remove(0); });
    reject(|r| r.push(r[0].clone()));
    reject(|r| r[1]["label"] = json!("层级移动前"));
    reject(|r| r[1]["id"] = r[0]["id"].clone());
    reject(|r| r[0]["id"] = json!("hierarchy-someone-else-1007"));
    reject(|r| r[0]["document"]["knowledge"]["parentId"] = json!("target"));
    reject(|r| r[0]["document"]["knowledge"]["properties"] = json!({}));
    reject(|r| r[0]["title"] = json!("wrong"));
    reject(|r| r[0]["document"]["blocks"] = json!([{"text":"changed"}]));
    reject(|r| r[0]["attachments"] = json!([{"id":"new"}]));
    reject(|r| r[0]["attachmentIds"] = json!(["new"]));
    reject(|r| r[0]["attachmentIds"] = json!("[]"));
    reject(|r| r[0]["attachments"] = json!("[]"));
    assert!(query(&data.to_string(), cent_entry_receipt()).is_some());
    data["financeProfile"]["dailyLedgers"]["2026-12-15"]["expenses"][0]["amountMinor"] = json!(2);
    assert_eq!(query(&data.to_string(), cent_entry_receipt()), None);
}
