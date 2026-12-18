// v2.22.52 - Built-in templates create a usable page hierarchy in one transaction.

fn knowledge_template_pages(template: KnowledgeTemplate, folder: Option<&str>) -> Vec<Value> {
    let root = random_desktop_identifier("page");
    let database = random_desktop_identifier("database");
    let (title, icon, body, database_name) = match template {
        KnowledgeTemplate::Project => ("新项目", "◈", "## 目标\n\n## 范围\n\n## 交付标准\n- [ ] 完成交付检查\n\n## 里程碑\n| 阶段 | 日期 | 交付物 |\n| --- | --- | --- |\n| 第一阶段 | | |\n\n## 决策记录\n", Some("任务清单")),
        KnowledgeTemplate::Meeting => ("会议记录", "☷", "## 会议信息\n| 项目 | 内容 |\n| --- | --- |\n| 时间 | |\n| 参与人 | |\n\n## 议题\n\n## 讨论记录\n\n## 决议\n\n## 待确认\n- [ ] \n", Some("会议行动项")),
        KnowledgeTemplate::Reading => ("阅读笔记", "▤", "## 书目信息\n| 项目 | 内容 |\n| --- | --- |\n| 书名或文章 | |\n| 作者 | |\n| 来源 | |\n\n## 核心观点\n\n## 摘录\n> \n\n## 我的理解\n\n## 待研究的问题\n- [ ] \n", None),
        KnowledgeTemplate::Review => (
            "阶段复盘", "↻", include_str!("review_template.zh.md"), Some("改进行动"),
        ),
        KnowledgeTemplate::Tasks => ("任务管理", "▦", "", None),
        KnowledgeTemplate::Blank => ("未命名", "", "", None),
    };
    let mut page = knowledge::KnowledgePage {
        icon: icon.into(),
        ..Default::default()
    };
    if template == KnowledgeTemplate::Tasks {
        page.database = Some(knowledge::KnowledgeDatabase::task_database());
    }
    let mut blocks = knowledge::markdown_blocks(body, new_desktop_note_block_id);
    if let Some(name) = database_name {
        blocks.push(json!({"id":new_desktop_note_block_id(),"type":"TEXT","text":name,"knowledge":{"kind":"page_link","targetPageId":database}}));
    }
    let mut pages = vec![
        json!({"id":root,"kind":"DOCUMENT","title":title,"folderId":folder,"document":{"knowledge":page,"blocks":blocks}}),
    ];
    if let Some(name) = database_name {
        pages.push(json!({"id":database,"kind":"DOCUMENT","title":name,"folderId":folder,"document":{"knowledge":knowledge::KnowledgePage {parent_id:Some(root),icon:"▦".into(),database:Some(knowledge::KnowledgeDatabase::task_database()),..Default::default()},"blocks":[]}}));
    }
    pages
}

#[cfg(test)]
#[test]
fn review_template_keeps_its_action_page_and_all_six_steps() {
    let pages = knowledge_template_pages(KnowledgeTemplate::Review, Some("existing-folder"));
    assert_eq!(pages.len(), 2);
    let root = &pages[0];
    let actions = &pages[1];
    assert_eq!(root["title"], "阶段复盘");
    assert_eq!(root["folderId"], "existing-folder");
    assert_eq!(root["document"]["knowledge"]["icon"], "↻");
    assert_eq!(actions["title"], "改进行动");
    assert_eq!(actions["folderId"], "existing-folder");
    assert_eq!(actions["document"]["knowledge"]["parentId"], root["id"]);
    assert!(actions["document"]["knowledge"]["database"].is_object());
    let blocks = root["document"]["blocks"].as_array().unwrap();
    let headings: Vec<_> = blocks.iter().filter(|b|
        serde_json::from_value::<knowledge::KnowledgeBlock>(b["knowledge"].clone())
            .is_ok_and(|meta| meta.kind == knowledge::BlockKind::Heading2))
        .filter_map(|b| b["text"].as_str()).collect();
    assert_eq!(headings, ["① 还原事实", "② 澄清概念", "③ 分析条件", "④ 抓住主要矛盾", "⑤ 重新实践", "⑥ 沉淀规律"]);
    assert_eq!(blocks.last().unwrap()["knowledge"]["targetPageId"], actions["id"]);
    assert!(blocks.iter().any(|b| b["text"] == "到期把实测结果补回①。"));
    assert!(blocks.iter().any(|b| b["text"].as_str().is_some_and(|text| text.lines().any(|line| line == "状态：待验证／已验证／已推翻。"))));
    assert!(blocks.iter().any(|b| serde_json::from_value::<knowledge::KnowledgeBlock>(b["knowledge"].clone())
        .is_ok_and(|meta| meta.kind == knowledge::BlockKind::Todo && !meta.checked)));
}
