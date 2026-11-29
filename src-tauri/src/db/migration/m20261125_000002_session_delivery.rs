use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Superseded: the custom 0.49.x release ran the session_delivery schema
/// under this version, but the branch line ships the identical schema as
/// m20261124_000003_session_delivery (which skips its own work when it
/// finds this version in `seaql_migrations`). The struct stays registered
/// as a no-op so SeaORM's validation still recognizes the version on
/// 0.49.x databases — deleting the file panics those databases at startup
/// with "applied but its file is missing".
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
