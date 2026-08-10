pub mod employee_db;
pub mod mockdb;
pub mod team_db;

#[derive(Clone, Debug)]
pub enum DbError {
    RecordNotFound,
    DbAccess,
    Unauthorized,
    Conflict,
    CorruptedData,
}

unsafe impl Send for DbError {}
unsafe impl Sync for DbError {}
