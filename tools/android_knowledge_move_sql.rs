//! Exact SQL shared by the signed move probe and native mutation regression.
pub(super) const SYSTEM: &str = "7391804025006101";
pub(super) const AI: &str = "7391804025006102";
pub(super) const MOVED: &str = "7391804025006103";
pub(super) const CHILD: &str = "7391804025006104";
pub(super) const CHILD_BODY: &str = "7391804025006105";
pub(super) const CENT_ENTRY: &str = "7391804025006106";

pub(super) fn cent_entry_receipt() -> String {
    format!(
        "WITH matched AS (
        SELECT day.key AS day_key, e.value AS expense
        FROM current_snapshot s,
        json_each(s.app_data_json,'$.financeProfile.dailyLedgers') day,
        json_each(day.value,'$.expenses') e
        WHERE s.workspace_key='guest' AND json_extract(e.value,'$.name')='{CENT_ENTRY}'
    )
    SELECT hex(CAST(day_key AS BLOB)) || '|' || hex(CAST(expense AS BLOB))
    FROM matched WHERE (SELECT count(*) FROM matched)=1
    AND length(json_extract(expense,'$.id'))>0
    AND coalesce(json_extract(expense,'$.deletedAtEpochMillis'),0)=0
    AND json_type(expense,'$.amount')='integer' AND json_extract(expense,'$.amount')=0
    AND json_type(expense,'$.amountMinor')='integer' AND json_extract(expense,'$.amountMinor')=1;"
    )
}

pub(super) fn receipt(after: bool) -> String {
    let target = if after { AI } else { SYSTEM };
    // A first structural save can also capture an ordinary, unlabelled
    // revision at the very same instant. Its position is not an identity.
    // The untouched synthetic folder has no previous moves or attachments.
    // Bind all historical checks to the SAME uniquely labelled snapshot.
    let history = if after {
        "AND (SELECT count(*) FROM json_each(m.note,'$.revisions') h
              WHERE json_extract(h.value,'$.label')='层级移动前')=1
         AND EXISTS (
            SELECT 1 FROM json_each(m.note,'$.revisions') r
            WHERE json_extract(r.value,'$.label')='层级移动前'
            AND json_type(r.value,'$.capturedAtEpochMillis')='integer'
            AND json_extract(r.value,'$.capturedAtEpochMillis')>0
            AND json_extract(r.value,'$.id')='hierarchy-' || m.id || '-' ||
                json_extract(r.value,'$.capturedAtEpochMillis')
            AND (SELECT count(*) FROM json_each(m.note,'$.revisions') h
                 WHERE json_extract(h.value,'$.id')=json_extract(r.value,'$.id'))=1
            AND json_extract(r.value,'$.title')=m.title
            AND json_extract(r.value,'$.kind')='DOCUMENT'
            AND json_extract(r.value,'$.document.knowledge.parentId')=p.id
            AND json_extract(r.value,'$.document.knowledge.properties.__tenrate_container_kind.value')='folder'
            AND json_type(r.value,'$.document.blocks')='array'
            AND hex(CAST(json_extract(r.value,'$.document.blocks') AS BLOB))=m.body
            AND json_extract(r.value,'$.content')=json_extract(m.note,'$.content')
            AND json_type(r.value,'$.attachments')='array' AND json_array_length(r.value,'$.attachments')=0
            AND json_type(r.value,'$.attachmentIds')='array' AND json_array_length(r.value,'$.attachmentIds')=0)"
    } else {
        "AND json_array_length(m.note,'$.revisions')=0"
    };
    format!("WITH n AS (
      SELECT json_extract(j.value,'$.title') AS title, json_extract(j.value,'$.id') AS id,
      json_extract(j.value,'$.document.knowledge.parentId') AS parent,
      hex(CAST(COALESCE(json_extract(j.value,'$.document.blocks'),'[]') AS BLOB)) AS body,
      coalesce(json_extract(j.value,'$.document.knowledge.properties.__tenrate_container_kind.value'),'') AS kind,
      json_extract(j.value,'$.document.blocks[0].text') AS first_text,
      j.value AS note
      FROM current_snapshot s, json_each(s.app_data_json, '$.notes') j WHERE s.workspace_key='guest'
      AND json_extract(j.value,'$.deletedAtEpochMillis') IS NULL
      AND json_extract(j.value,'$.title') IN ('{SYSTEM}','{AI}','{MOVED}','{CHILD}')
    )
    SELECT p.id || '|' || a.id || '|' || m.id || '|' || c.id || '|' || m.body || '|' || c.body
    FROM n m, n c, n a, n p
    WHERE (SELECT count(*) FROM n)=4 AND m.title='{MOVED}' AND c.title='{CHILD}'
      AND a.title='{AI}' AND p.title='{SYSTEM}' AND a.parent=p.id AND p.parent IS NULL
      AND a.kind<>'folder' AND p.kind='folder' AND m.kind='folder'
      AND json_extract(a.note,'$.document.knowledge.database') IS NULL
      AND c.kind<>'folder' AND c.first_text='{CHILD_BODY}'
      AND json_array_length(c.note,'$.document.blocks')=1
      AND c.parent=m.id AND m.parent=CASE WHEN a.title='{target}' THEN a.id ELSE p.id END
      AND json_type(m.note,'$.revisions')='array'
      AND json_type(m.note,'$.document.blocks')='array'
      AND json_type(m.note,'$.attachments')='array' AND json_array_length(m.note,'$.attachments')=0
      {history}
      AND p.id<>a.id AND m.id NOT IN (p.id,a.id,c.id) AND c.id NOT IN (p.id,a.id);")
}
