// 3.0.3.150 - 历史原文、旧压缩帧、跨工作区隔离及中断恢复。
use super::*;
use rusqlite::{params, Connection};

#[path = "android_shared_history_sql.rs"]
mod sql;

fn hex(data: &[u8]) -> String {
    digest(&SHA256, data).as_ref().iter().map(|b| format!("{b:02x}")).collect()
}
fn identity(id: i64, owner: &str, raw: &[u8]) -> (String, String, String) {
    let prefix = ["gridtimer-snapshot-envelope-v1","snapshot_history",&id.to_string(),owner,
        "1","1","2","100",""].join("\0");
    let envelope = hex(&[prefix.as_bytes(),raw].concat());
    (prefix,hex(raw),envelope)
}
fn fixture(bytes: usize) -> Vec<u8> {
    let mut raw = br#"{"schemaVersion":1,"body":""#.to_vec();
    let mut seq = 11u64;
    while raw.len() < bytes {
        seq ^= seq << 13; seq ^= seq >> 7; seq ^= seq << 17;
        raw.extend_from_slice(format!("note_{:08x} content{}.", seq as u32, seq % 1000).as_bytes());
    }
    raw.extend_from_slice(br#""}"#);
    raw
}
fn install(db: &Connection) {
    db.execute_batch("PRAGMA recursive_triggers=OFF; PRAGMA secure_delete=ON;
        CREATE TABLE snapshot_history(id INTEGER PRIMARY KEY AUTOINCREMENT,workspace_key TEXT NOT NULL,
            app_data_json TEXT NOT NULL,storage_encoding INTEGER NOT NULL DEFAULT 0);
        CREATE TABLE receipt(owner TEXT PRIMARY KEY,at_id INTEGER);").unwrap();
    for ddl in sql::SCHEMA { db.execute_batch(ddl).unwrap(); }
}
fn stage(db: &Connection, id: i64, owner: &str, raw: &[u8]) {
    let layout = plan(raw).unwrap();
    let mut data = layout.as_slice();
    fn take<'a>(data: &mut &'a [u8], n: usize) -> &'a [u8] {
        let (head, tail) = data.split_at(n);
        *data = tail;
        head
    }
    let mut offset = 0;
    assert_eq!(u32::from_le_bytes(take(&mut data,4).try_into().unwrap()) as usize,raw.len());
    let n = u32::from_le_bytes(take(&mut data,4).try_into().unwrap());
    for index in 0..n {
        let key = take(&mut data,32);
        let parts = u16::from_le_bytes(take(&mut data,2).try_into().unwrap());
        let fresh = db.execute("INSERT OR IGNORE INTO history_span(workspace_key,digest) VALUES(?,?)",params![owner,key]).unwrap();
        let span: i64 = db.query_row("SELECT id FROM history_span WHERE workspace_key=? AND digest=?",params![owner,key],|r|r.get(0)).unwrap();
        for pos in 0..parts {
            let len = usize::from(u16::from_le_bytes(take(&mut data,2).try_into().unwrap()));
            let part = take(&mut data,32);
            if fresh == 1 {
                let body = encode_part(&raw[offset..offset+len]).unwrap();
                db.execute("INSERT OR IGNORE INTO history_part(workspace_key,digest,body) VALUES(?,?,?)",params![owner,part,body]).unwrap();
                let pid: i64 = db.query_row("SELECT id FROM history_part WHERE workspace_key=? AND digest=?",params![owner,part],|r|r.get(0)).unwrap();
                db.execute("INSERT INTO history_member(span,pos,part) VALUES(?,?,?)",params![span,pos,pid]).unwrap();
            }
            offset += len;
        }
        db.execute("INSERT INTO history_use(history_id,pos,span) VALUES(?,?,?)",params![id,index,span]).unwrap();
    }
    assert_eq!(offset,raw.len());
    assert!(data.is_empty());
    let bytes = restore(db,id,owner,raw).unwrap();
    assert_eq!(bytes,raw);
    assert_eq!(db.execute("UPDATE snapshot_history SET app_data_json='!gridtimer-history-blocks-v1',storage_encoding=3 WHERE id=? AND workspace_key=?",params![id,owner]).unwrap(),1);
    db.execute("INSERT OR REPLACE INTO receipt VALUES(?,?)",params![owner,id]).unwrap();
}
fn restore(db: &Connection,id: i64,owner: &str,raw: &[u8]) -> Option<Vec<u8>> {
    let (p,d,e) = identity(id,owner,raw);
    let frames = db.prepare(sql::READ_PARTS).unwrap().query_map(params![id,owner],|r|r.get::<_,Vec<u8>>(0))
        .unwrap().collect::<Result<Vec<_>,_>>().ok()?;
    let mut reader = Reader::new();
    for (i,frame) in frames.iter().enumerate() { reader.part(frame,i+1 == frames.len())?; }
    reader.finish(&p,&d,&e,1)
}
fn count(db: &Connection,t: &str) -> i64 {
    db.query_row(&format!("SELECT COUNT(*) FROM {t}"),[],|r|r.get(0)).unwrap()
}

#[test]
fn original_metadata_and_bytes_must_survive_every_read() {
    let data = fixture(256*1024);
    let (p,d,e) = identity(7,"owner",&data);
    let old = codec::seal(&data,&p,&d,&e,1,&[9;32]).unwrap();
    let unpack = |prefix:&str, cap| codec::decode_for_sharing(old.as_bytes(),prefix,&d,&e,1,cap);
    assert_eq!(unpack(&p,MAX_FRAME).unwrap(),data);
    assert!(unpack(&p,data.len()-1).is_none());
    assert!(unpack(&p.replace("owner","other"),MAX_FRAME).is_none());
    assert!(plan(&data[..MIN_FRAME-1]).is_none());
    let mut bad = encode_part(&data[..PART_MAX]).unwrap();
    bad.push(0);
    assert!(Reader::new().part(&bad,false).is_none());
    assert!(Reader::new().part(&[0,1,0,2],false).is_none());
    let mut reader = Reader::new();
    reader.output = data.clone();
    reader.output[128] ^= 1;
    assert!(reader.finish(&p,&d,&e,1).is_none(), "changed source must not publish");
    let mut reader = Reader::new();
    reader.output = data;
    assert!(reader.finish(&p.replace("owner","other"),&d,&e,1).is_none(), "wrong owner must not publish");
}

#[test]
fn rollback_pruning_reuse_and_workspace_boundaries() {
    let mut db = Connection::open_in_memory().unwrap();
    install(&db);
    let raw = fixture(768*1024);
    let mut changed = raw.clone();
    changed.splice(205000..205000,"原文 空格  保留".bytes());
    db.execute_batch("INSERT INTO snapshot_history VALUES(1,'a','first',0),(2,'a','second',1),(3,'b','third',2)").unwrap();
    let tx = db.transaction().unwrap();
    stage(&tx,1,"a",&raw);
    tx.rollback().unwrap();
    for name in ["history_span","history_member","history_use","history_part","receipt"] {assert_eq!(count(&db,name),0);}
    assert_eq!(db.query_row("SELECT app_data_json FROM snapshot_history WHERE id=1",[],|r|r.get::<_,String>(0)).unwrap(),"first");
    let tx = db.transaction().unwrap();
    stage(&tx,1,"a",&raw);
    let added = count(&tx,"history_part");
    stage(&tx,2,"a",&changed);
    assert!(count(&tx,"history_part") < added + 8);
    stage(&tx,3,"b",&raw);
    assert!(count(&tx,"history_part") >= added * 2);
    assert!(restore(&tx,1,"b",&raw).is_none());
    tx.commit().unwrap();
    db.execute_batch("DELETE FROM snapshot_history WHERE id=1").unwrap();
    assert_eq!(restore(&db,2,"a",&changed).unwrap(),changed);
    db.execute_batch("UPDATE snapshot_history SET app_data_json='redacted',storage_encoding=1 WHERE id=2").unwrap();
    assert_eq!(count(&db,"history_part"),added,"redacted workspace must release every unreferenced byte");
    assert_eq!(restore(&db,3,"b",&raw).unwrap(),raw);
    db.execute_batch("UPDATE history_part SET body=x'000100FF' WHERE id=(SELECT min(id) FROM history_part)").unwrap();
    assert!(restore(&db,3,"b",&raw).is_none());
    db.execute_batch("DELETE FROM snapshot_history").unwrap();
    for name in ["history_part","history_span","history_member","history_use"] {assert_eq!(count(&db,name),0);}
}

#[test]
fn large_insertions_reopen_and_shrink_physical_storage() {
    let path = std::env::temp_dir().join(format!("tenrate-block-history-{}-{}.db",std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    let mut db = Connection::open(&path).unwrap();
    db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA auto_vacuum=NONE;").unwrap();
    install(&db);
    let mut raw = fixture(9_134_726);
    let edit = "新的记录".as_bytes();
    let rounds = 5i64;
    for id in 1..=rounds {
        raw.splice(110000..110000,edit.iter().copied());
        db.execute("INSERT INTO snapshot_history VALUES(?,'a',?,0)",params![id,std::str::from_utf8(&raw).unwrap()]).unwrap();
    }
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    let before = std::fs::metadata(&path).unwrap().len();
    for id in (1..=rounds).rev() {
        let tx = db.transaction().unwrap();
        stage(&tx,id,"a",&raw);
        tx.commit().unwrap();
        raw.drain(110000..110000+edit.len());
    }
    db.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); VACUUM; PRAGMA wal_checkpoint(TRUNCATE)").unwrap();
    drop(db);
    let db = Connection::open(&path).unwrap();
    for id in 1..=rounds {
        raw.splice(110000..110000,edit.iter().copied());
        assert_eq!(restore(&db,id,"a",&raw).unwrap(),raw);
    }
    let after = std::fs::metadata(&path).unwrap().len();
    println!("large history roundtrip rows={rounds} before={before} after={after} parts={}",count(&db,"history_part"));
    assert!(after < before/4);
    assert_eq!(count(&db,"snapshot_history"),rounds);
    assert_eq!(db.query_row("PRAGMA quick_check",[],|r|r.get::<_,String>(0)).unwrap(),"ok");
    drop(db);
    std::fs::remove_file(path).unwrap();
}
