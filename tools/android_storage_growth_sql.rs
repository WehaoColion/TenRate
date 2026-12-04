//! Logical body bytes in the measured document and its retained versions.
pub fn authored_bytes(title: &str) -> String {
    let title = title.replace('\'', "''");
    format!("WITH target(note) AS (
        SELECT n.value FROM current_snapshot s, json_each(s.app_data_json,'$.notes') n
        WHERE s.workspace_key='guest' AND json_extract(n.value,'$.title')='{title}'
    ), copies(kind,note) AS (
        SELECT 'live',note FROM target
        UNION ALL SELECT 'version',v.value FROM target t,json_each(t.note,'$.versions') v
        UNION ALL SELECT 'revision',r.value FROM target t,json_each(t.note,'$.revisions') r
    ), bodies(kind,body) AS (
        SELECT kind,CAST(json_extract(b.value,'$.text') AS BLOB)
        FROM copies c,json_each(c.note,'$.document.blocks') b
        WHERE json_type(b.value,'$.text')='text'
        UNION ALL SELECT kind,CAST(coalesce(json_extract(note,'$.content'),'') AS BLOB)
        FROM copies WHERE coalesce(json_array_length(note,'$.document.blocks'),0)=0
    ), totals AS (
        SELECT coalesce(sum(length(body)),0) AS all_bytes,
            coalesce(sum(CASE WHEN kind='live' THEN length(body) ELSE 0 END),0) AS live_bytes FROM bodies
    ), unique_bodies AS (
        SELECT coalesce(sum(length(body)),0) AS unique_bytes FROM (SELECT DISTINCT body FROM bodies)
    )
    SELECT (SELECT count(*) FROM target),live_bytes,
        (SELECT count(*) FROM copies WHERE kind='version'),
        (SELECT count(*) FROM copies WHERE kind='revision'),all_bytes,unique_bytes,all_bytes-unique_bytes
        FROM totals,unique_bodies;")
}
