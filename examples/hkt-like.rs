use lazy_static::lazy_static;
use rust_effects::{
    example_helper::{
        employee_db::{
            Department, Employee, EmployeeDb, EmploymentGrade, build_mock_employee_db_data,
        },
        mockdb::MockDb,
        team_db::{Team, TeamDb, build_mock_team_db_data},
    },
    prelude::*,
};

lazy_static! {
    static ref team_db: MockDb = build_mock_team_db_data();
    static ref employee_db: MockDb = build_mock_employee_db_data();
}

// pub fn create_new_employee<In, Out>(input: In) -> Out
// where
//     In: Monad<T = Employee> + Monoid,
// {
//     Functor::fmap(
//         input,
//         |a| {
//             if a > 3 { a.to_string() } else { "".to_string() }
//         },
//     )
// }

#[tokio::main]
async fn main() {}
