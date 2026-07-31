pub mod team_db;
pub mod employee_db;
pub mod mockdb;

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
