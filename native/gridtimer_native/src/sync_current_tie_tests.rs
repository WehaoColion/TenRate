use super::*;

fn previous_projection(note: &Value) -> Value {
    let mut value = note.clone();
    if let Some(map) = value.as_object_mut() {
        for field in ["attachments", "revisions", "versions", "latestVersionId"] {
            map.remove(field);
        }
    }
    value
}

fn previous_choice<'a>(account: &'a Value, local: &'a Value) -> (&'a Value, &'a Value) {
    let a = previous_projection(account);
    let b = previous_projection(local);
    let chosen = choose_deterministic_value(&a, &b);
    let winner = if chosen == b && chosen != a {
        local
    } else {
        account
    };
    let loser = if previous_projection(winner) == b {
        account
    } else {
        local
    };
    (winner, loser)
}

#[test]
fn sync_current_tie_matches_original_selection_and_projection_bytes() {
    let order1: Value = serde_json::from_str(r#"{"z":1,"versions":{},"x":3,"revisions":null,"attachments":[],"latestVersionId":"old","a":0}"#).unwrap();
    let order2: Value = serde_json::from_str(r#"{"a":0,"x":3,"z":1}"#).unwrap();
    let fixtures = [
        Value::Null,
        json!(5),
        json!(["legacy", {"other":12}]),
        json!({}),
        order1,
        order2,
        json!({"content":"旧","title":"x","revisions":[{"id":"a"}],"unknown":{"kept":true}}),
        json!({"content":"旧","title":"x","versions":[],"attachments":{},"unknown":{"kept":true}}),
        json!({"content":"新","title":"x","unknown":{"kept":true}}),
        json!({"content":"more","deletedAtEpochMillis":123,"protectionStateRevision":7}),
    ];
    for left in &fixtures {
        assert_eq!(
            serde_json::to_vec(&note_without_child_collections(left)).unwrap(),
            serde_json::to_vec(&previous_projection(left)).unwrap()
        );
        for right in &fixtures {
            let (old_winner, old_loser) = previous_choice(left, right);
            let (winner, loser) = note_current_tie_inputs(left, right);
            assert!(std::ptr::eq(winner, old_winner));
            assert!(std::ptr::eq(loser, old_loser));
        }
    }
}

#[test]
fn sync_current_tie_keeps_both_histories_and_attachments_on_repeat() {
    let mut a = json!({"id":"n","kind":"STICKY","title":"t","content":"abc",
        "updatedAtEpochMillis":800,"deletedAtEpochMillis":800,"future":{"k":"kept"},
        "attachments":[{"id":"att-a","uri":"local-a"}]});
    let mut b = a.clone();
    b["attachments"] = json!([{"id":"att-b","uri":"local-b"}]);
    a["revisions"] = Value::Array((0..1024).map(|i| json!({"id":format!("old-{i}"),"content":format!("text-{i}"),"updatedAtEpochMillis":i})).collect());
    b["revisions"] = json!([{"id":"other","content":"b","updatedAtEpochMillis":70}]);
    let merged = merge_note_value(&a, &b);
    assert_eq!(merged["content"], "abc");
    assert_eq!(merged["future"], a["future"]);
    assert_eq!(merged["deletedAtEpochMillis"], 800);
    let history = merged["revisions"].as_array().unwrap();
    assert_eq!(&history[..1024], a["revisions"].as_array().unwrap());
    assert_eq!(history[1024..], b["revisions"].as_array().unwrap()[..]);
    assert_eq!(
        merged["attachments"],
        json!([a["attachments"][0], b["attachments"][0]])
    );
    assert_eq!(merged, merge_note_value(&merged, &b));
}
