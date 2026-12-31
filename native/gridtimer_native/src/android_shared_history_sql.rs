// 3.0.3.150 - 同一工作区共用压缩片段及有序目录，最后一个引用消失时回收。
// This exact DDL and SELECT are shared by production and the SQLite tests.
// History ids are global AUTOINCREMENT keys. Payload and span identities are
// always workspace-scoped. Reverse indexes keep reference release bounded.
pub const SCHEMA: &[&str] = &[
    "CREATE TABLE IF NOT EXISTS history_part(id INTEGER PRIMARY KEY,workspace_key TEXT NOT NULL,digest BLOB NOT NULL CHECK(length(digest)=32),body BLOB NOT NULL CHECK(length(body) BETWEEN 4 AND 32771),UNIQUE(workspace_key,digest))",
    "CREATE TABLE IF NOT EXISTS history_span(id INTEGER PRIMARY KEY,workspace_key TEXT NOT NULL,digest BLOB NOT NULL CHECK(length(digest)=32),UNIQUE(workspace_key,digest))",
    "CREATE TABLE IF NOT EXISTS history_member(span INTEGER NOT NULL,pos INTEGER NOT NULL CHECK(pos BETWEEN 0 AND 47),part INTEGER NOT NULL,PRIMARY KEY(span,pos)) WITHOUT ROWID",
    "CREATE INDEX IF NOT EXISTS history_member_by_part ON history_member(part)",
    "CREATE TABLE IF NOT EXISTS history_use(history_id INTEGER NOT NULL,pos INTEGER NOT NULL CHECK(pos BETWEEN 0 AND 682),span INTEGER NOT NULL,PRIMARY KEY(history_id,pos)) WITHOUT ROWID",
    "CREATE INDEX IF NOT EXISTS history_use_by_span ON history_use(span)",
    "CREATE TRIGGER IF NOT EXISTS history_member_removed AFTER DELETE ON history_member BEGIN
        DELETE FROM history_part WHERE id=OLD.part AND NOT EXISTS(SELECT 1 FROM history_member WHERE part=OLD.part);
    END",
    "CREATE TRIGGER IF NOT EXISTS history_span_removed AFTER DELETE ON history_span BEGIN
        DELETE FROM history_member WHERE span=OLD.id;
    END",
    "CREATE TRIGGER IF NOT EXISTS history_use_removed AFTER DELETE ON history_use BEGIN
        DELETE FROM history_span WHERE id=OLD.span AND NOT EXISTS(SELECT 1 FROM history_use WHERE span=OLD.span);
    END",
    "CREATE TRIGGER IF NOT EXISTS history_blocks_deleted AFTER DELETE ON snapshot_history BEGIN
        DELETE FROM history_use WHERE history_id=OLD.id;
    END",
    "CREATE TRIGGER IF NOT EXISTS history_blocks_replaced AFTER UPDATE OF app_data_json,id,workspace_key,storage_encoding ON snapshot_history
        WHEN NEW.storage_encoding IS NOT 3 OR NEW.app_data_json IS NOT '!gridtimer-history-blocks-v1' OR NEW.id IS NOT OLD.id OR NEW.workspace_key IS NOT OLD.workspace_key BEGIN
        DELETE FROM history_use WHERE history_id=OLD.id;
    END",
];

pub const READ_PARTS: &str = "SELECT CASE WHEN length(p.body) BETWEEN 4 AND 32771 THEN p.body END
    FROM history_use u CROSS JOIN history_span s CROSS JOIN history_member m CROSS JOIN history_part p
    WHERE u.history_id=?1 AND s.id=u.span AND s.workspace_key=?2
    AND m.span=s.id AND p.id=m.part AND p.workspace_key=?2
    ORDER BY u.pos,m.pos LIMIT 8193";
