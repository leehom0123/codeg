use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared("DROP TABLE IF EXISTS conversation_collaborator").await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        let db = manager.get_connection();
        db.execute_unprepared(
            "CREATE TABLE conversation_collaborator (
                source_id INTEGER NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
                target_id INTEGER NOT NULL REFERENCES conversation(id) ON DELETE CASCADE,
                PRIMARY KEY (source_id, target_id),
                CHECK (source_id <> target_id)
            )",
        )
        .await?;
        db.execute_unprepared(
            "CREATE INDEX idx_conversation_collaborator_target ON conversation_collaborator(target_id)",
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sea_orm::{ConnectionTrait, Database, DbBackend, Statement};
    use sea_orm_migration::MigratorTrait;

    async fn names(conn: &sea_orm::DatabaseConnection, sql: &str) -> Vec<String> {
        conn.query_all_raw(Statement::from_string(DbBackend::Sqlite, sql.to_owned()))
            .await
            .expect("query")
            .iter()
            .map(|r| r.try_get_by_index::<String>(0).expect("name"))
            .collect()
    }

    #[tokio::test]
    async fn down_restores_the_table_the_drop_removed() {
        let conn = Database::connect("sqlite::memory:").await.expect("db");
        crate::db::migration::Migrator::up(&conn, None).await.expect("migrate");
        assert!(
            names(
                &conn,
                "SELECT name FROM sqlite_master WHERE name LIKE '%conversation_collaborator%'"
            )
            .await
            .is_empty()
        );
        let after = <crate::db::migration::Migrator as MigratorTrait>::migrations()
            .iter()
            .rev()
            .position(|m| m.name().contains("m20261224_000001_drop_conversation_collaborator"))
            .expect("migration is registered");
        crate::db::migration::Migrator::down(&conn, Some(after as u32 + 1))
            .await
            .expect("down");
        let restored = names(
            &conn,
            "SELECT name FROM sqlite_master WHERE name LIKE '%conversation_collaborator%'",
        )
        .await;
        assert!(
            restored.contains(&"conversation_collaborator".to_string())
                && restored.contains(&"idx_conversation_collaborator_target".to_string()),
            "restored: {restored:?}"
        );
        crate::db::migration::Migrator::up(&conn, None).await.expect("up again");
        assert!(names(
            &conn,
            "SELECT name FROM sqlite_master WHERE name LIKE '%conversation_collaborator%'"
        )
        .await
        .is_empty());
    }
}
