use crate::database::DbPool;

#[derive(Clone)]
pub(crate) struct AppState {
    pub(crate) db_pool: DbPool,
}
