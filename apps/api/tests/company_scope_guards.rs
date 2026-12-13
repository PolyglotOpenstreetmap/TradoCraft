//! Database guards that keep helpdesk, import, chatter, mailing and to-do rows inside one company
//! (QA 2026-12-09, migrations 20270316000001 to 20270316000005). The API checks the company on
//! every write path; these tests write SQL directly to show the database refuses the rest.

use sqlx::PgPool;
use uuid::Uuid;

async fn company(db: &PgPool, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.companies (id, name) VALUES ($1, $2)")
        .bind(id)
        .bind(name)
        .execute(db)
        .await
        .unwrap();
    id
}

async fn user(db: &PgPool) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO core.users (id, email, display_name) VALUES ($1, $2, 'U')")
        .bind(id)
        .bind(format!("{id}@example.com"))
        .execute(db)
        .await
        .unwrap();
    id
}

async fn team(db: &PgPool, company_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query("INSERT INTO helpdesk.teams (id, company_id, name) VALUES ($1, $2, $3)")
        .bind(id)
        .bind(company_id)
        .bind(id.to_string())
        .execute(db)
        .await
        .unwrap();
    id
}

async fn ticket(db: &PgPool, company_id: Uuid) -> Uuid {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO helpdesk.tickets (id, company_id, number, subject, language)
         VALUES ($1, $2, $3, 'Subject', 'en')",
    )
    .bind(id)
    .bind(company_id)
    .bind(id.to_string())
    .execute(db)
    .await
    .unwrap();
    id
}

async fn link(db: &PgPool, company_id: Uuid, kind: &str, source: Uuid, target: Uuid) -> bool {
    sqlx::query(
        "INSERT INTO helpdesk.ticket_links (id, company_id, kind, source_id, target_id)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(Uuid::now_v7())
    .bind(company_id)
    .bind(kind)
    .bind(source)
    .bind(target)
    .execute(db)
    .await
    .is_ok()
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_ticket_or_mailbox_cannot_use_a_team_of_another_company(db: PgPool) {
    let (a, b) = (company(&db, "A").await, company(&db, "B").await);
    let (team_a, team_b) = (team(&db, a).await, team(&db, b).await);
    let t = ticket(&db, a).await;

    let set = |sql: &'static str, team: Uuid| {
        let db = db.clone();
        async move {
            sqlx::query(sql)
                .bind(team)
                .bind(a)
                .execute(&db)
                .await
                .is_ok()
        }
    };
    assert!(
        !set(
            "UPDATE helpdesk.tickets SET team_id = $1 WHERE company_id = $2",
            team_b
        )
        .await
    );
    assert!(
        set(
            "UPDATE helpdesk.tickets SET team_id = $1 WHERE company_id = $2",
            team_a
        )
        .await
    );
    assert!(!sqlx::query(
        "INSERT INTO helpdesk.settings (company_id, default_team_id) VALUES ($1, $2)"
    )
    .bind(a)
    .bind(team_b)
    .execute(&db)
    .await
    .is_ok());
    let _ = t;
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn ticket_links_stay_in_one_company_and_one_level(db: PgPool) {
    let (a, b) = (company(&db, "A").await, company(&db, "B").await);
    let (t1, t2, t3, t4) = (
        ticket(&db, a).await,
        ticket(&db, a).await,
        ticket(&db, a).await,
        ticket(&db, a).await,
    );
    let other = ticket(&db, b).await;

    assert!(
        !link(&db, a, "related", t1.min(other), t1.max(other)).await,
        "across companies"
    );
    assert!(
        !link(&db, b, "bundle", t1, t2).await,
        "filed under a third company"
    );

    // Bundles: t1 is the parent of t2; t2 cannot parent t3 and t1 cannot become a child.
    assert!(link(&db, a, "bundle", t1, t2).await);
    assert!(
        !link(&db, a, "bundle", t2, t3).await,
        "a child cannot be a parent"
    );
    assert!(
        !link(&db, a, "bundle", t3, t1).await,
        "a parent cannot be a child"
    );
    assert!(
        link(&db, a, "bundle", t1, t3).await,
        "a second child is fine"
    );

    // Duplicates: t4 duplicates t3; t3 is then an original and cannot itself be a duplicate.
    assert!(link(&db, a, "duplicate", t4, t3).await);
    assert!(
        !link(&db, a, "duplicate", t3, t1).await,
        "an original cannot be a duplicate"
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_article_keeps_the_company_of_its_ticket(db: PgPool) {
    let (a, b) = (company(&db, "A").await, company(&db, "B").await);
    let (t1, t2) = (ticket(&db, a).await, ticket(&db, b).await);
    let article = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO helpdesk.articles (id, ticket_id, kind, body, message_id)
         VALUES ($1, $2, 'note', 'x', 'm@x')",
    )
    .bind(article)
    .bind(t1)
    .execute(&db)
    .await
    .unwrap();

    // Writing the company directly, or moving the article, re-derives it from the ticket.
    sqlx::query("UPDATE helpdesk.articles SET company_id = $2 WHERE id = $1")
        .bind(article)
        .bind(b)
        .execute(&db)
        .await
        .unwrap();
    let company_id: Uuid =
        sqlx::query_scalar("SELECT company_id FROM helpdesk.articles WHERE id = $1")
            .bind(article)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(company_id, a);
    sqlx::query("UPDATE helpdesk.articles SET ticket_id = $2 WHERE id = $1")
        .bind(article)
        .bind(t2)
        .execute(&db)
        .await
        .unwrap();
    let company_id: Uuid =
        sqlx::query_scalar("SELECT company_id FROM helpdesk.articles WHERE id = $1")
            .bind(article)
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(company_id, b);

    // A ticket with articles cannot move to another company.
    assert!(
        sqlx::query("UPDATE helpdesk.tickets SET company_id = $2 WHERE id = $1")
            .bind(t2)
            .bind(a)
            .execute(&db)
            .await
            .is_err()
    );
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn an_import_job_cannot_use_a_file_of_another_company(db: PgPool) {
    let (a, b) = (company(&db, "A").await, company(&db, "B").await);
    let file = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.import_files (id, company_id, filename, format, size_bytes, storage_key)
         VALUES ($1, $2, 'f.csv', 'csv', 1, 'k')",
    )
    .bind(file)
    .bind(b)
    .execute(&db)
    .await
    .unwrap();
    let job = |company_id: Uuid| {
        let db = db.clone();
        async move {
            sqlx::query(
                "INSERT INTO core.import_jobs (id, company_id, entity, file_id, filename, format, dry_run)
                 VALUES ($1, $2, 'customers', $3, 'f.csv', 'csv', false)",
            )
            .bind(Uuid::now_v7())
            .bind(company_id)
            .bind(file)
            .execute(&db)
            .await
            .is_ok()
        }
    };
    assert!(!job(a).await);
    assert!(job(b).await);
    // Removing the file keeps the job (its history) and clears only the file.
    sqlx::query("DELETE FROM core.import_files WHERE id = $1")
        .bind(file)
        .execute(&db)
        .await
        .unwrap();
    let kept: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM core.import_jobs WHERE company_id = $1 AND file_id IS NULL",
    )
    .bind(b)
    .fetch_one(&db)
    .await
    .unwrap();
    assert_eq!(kept, 1);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_chatter_file_links_only_to_a_note_of_its_own_record(db: PgPool) {
    let a = company(&db, "A").await;
    let u = user(&db).await;
    let (record, other_record) = (Uuid::now_v7(), Uuid::now_v7());
    let note = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO chatter.messages (id, company_id, record_kind, record_id, kind, author_user_id, body)
         VALUES ($1, $2, 'customer', $3, 'note', $4, 'hello')",
    )
    .bind(note)
    .bind(a)
    .bind(other_record)
    .bind(u)
    .execute(&db)
    .await
    .unwrap();
    let file = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO core.files (id, company_id, filename, content_type, size_bytes, storage_key)
         VALUES ($1, $2, 'a.png', 'image/png', 1, 'k')",
    )
    .bind(file)
    .bind(a)
    .execute(&db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO chatter.message_files (file_id, company_id, record_kind, record_id, uploaded_by)
         VALUES ($1, $2, 'customer', $3, $4)",
    )
    .bind(file)
    .bind(a)
    .bind(record)
    .bind(u)
    .execute(&db)
    .await
    .unwrap();
    let link = |record_id_note: Uuid| {
        let db = db.clone();
        async move {
            sqlx::query("UPDATE chatter.message_files SET message_id = $1 WHERE file_id = $2")
                .bind(record_id_note)
                .bind(file)
                .execute(&db)
                .await
                .is_ok()
        }
    };
    assert!(!link(note).await, "a note of another record");
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_staff_opt_out_names_its_author(db: PgPool) {
    let a = company(&db, "A").await;
    let u = user(&db).await;
    let insert = |source: &'static str, by: Option<Uuid>| {
        let db = db.clone();
        async move {
            sqlx::query(
                "INSERT INTO crm.mailing_opt_outs (company_id, email, source, recorded_by)
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(a)
            .bind(format!("{}@example.com", Uuid::now_v7()))
            .bind(source)
            .bind(by)
            .execute(&db)
            .await
            .is_ok()
        }
    };
    assert!(!insert("staff", None).await);
    assert!(insert("staff", Some(u)).await);
    assert!(insert("unsubscribe_link", None).await);
}

#[sqlx::test(migrator = "tradocraft_api::MIGRATOR")]
async fn a_todo_root_with_sub_items_cannot_change_company(db: PgPool) {
    let (a, b) = (company(&db, "A").await, company(&db, "B").await);
    let u = user(&db).await;
    let (root, child) = (Uuid::now_v7(), Uuid::now_v7());
    for (id, parent) in [(root, None), (child, Some(root))] {
        sqlx::query(
            "INSERT INTO todo.items (id, company_id, parent_id, title, owner_id, created_by)
             VALUES ($1, $2, $3, 'x', $4, $4)",
        )
        .bind(id)
        .bind(a)
        .bind(parent)
        .bind(u)
        .execute(&db)
        .await
        .unwrap();
    }
    let moved = sqlx::query("UPDATE todo.items SET company_id = $2 WHERE id = $1")
        .bind(root)
        .bind(b)
        .execute(&db)
        .await;
    assert!(moved.is_err());
}
