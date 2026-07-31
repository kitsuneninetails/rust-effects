use std::collections::HashSet;

use futures::future::ErrInto;

use crate::{example_helper::{DbError, employee_db::Department, mockdb::MockRow}, fx};

use super::mockdb::MockDb;

#[derive(Clone)]
pub struct Team {
    pub id: String,
    pub department: Department,
    pub manager_id: String,
    pub member_ids: HashSet<String>,
}
fx!{Team}

impl Team {
    pub fn new(id: &str, department: Department, manager_id: &str, member_ids: Vec<&str>) -> Self {
        Team {
            id: id.to_string(),
            department,
            manager_id: manager_id.to_string(),
            member_ids: member_ids
                .into_iter()
                .map(str::to_string)
                .collect::<HashSet<String>>(),
        }
    }
}

impl From<Team> for MockRow {
    fn from(value: Team) -> Self {
        MockRow::new("id")
            .add("id", value.id)
            .add("department", value.department.to_string())
            .add("manager_id", value.manager_id)
            .add(
                "member_ids",
                value
                    .member_ids
                    .into_iter()
                    .fold(String::new(), |acc, item| {
                        if acc.is_empty() {
                            item
                        } else {
                            acc + "," + &item
                        }
                    }),
            )
    }
}

impl TryFrom<MockRow> for Team {
    type Error = DbError;
    fn try_from(value: MockRow) -> Result<Self, Self::Error> {
        Ok(Team::new(
            &value.get("id").cloned().ok_or(DbError::CorruptedData)?,
            value
                .get("department")
                .cloned()
                .ok_or(DbError::CorruptedData)?
                .into(),
            &value
                .get("manager_id")
                .cloned()
                .ok_or(DbError::CorruptedData)?,
            value
                .get("member_ids")
                .cloned()
                .ok_or(DbError::CorruptedData)?
                .split(",")
                .into_iter()
                .collect(),
        ))
    }
}

pub trait TeamDb {
    fn add_team(&self, t: Team) -> Result<(), DbError>;
    fn remove_team(&self, t_id: &str) -> Result<Team, DbError>;
    fn change_manager(&self, t_id: &str, manager_id: &str) -> Result<Team, DbError>;
    fn add_member(&self, t_id: &str, m_id: &str) -> Result<Team, DbError>;
    fn remove_member(&self, t_id: &str, m_id: &str) -> Result<Team, DbError>;
}

impl TeamDb for MockDb {
    fn add_team(&self, t: Team) -> Result<(), DbError> {
        self.insert(MockRow::from(t))
    }

    fn remove_team(&self, t_id: &str) -> Result<Team, DbError> {
        self.remove(&t_id).and_then(Team::try_from)
    }

    fn change_manager(&self, t_id: &str, manager_id: &str) -> Result<Team, DbError> {
        self.get(t_id)
            .and_then(Team::try_from)
            .and_then(|item| {
                self.update(MockRow::from(Team {
                    manager_id: manager_id.to_string(),
                    ..item
                }))
            })
            .and_then(Team::try_from)
    }

    fn add_member(&self, t_id: &str, m_id: &str) -> Result<Team, DbError> {
        self.get(t_id)
            .and_then(Team::try_from)
            .and_then(|item| {
                let mut member_ids = item.member_ids;
                if !member_ids.insert(m_id.to_string()) {
                    Err(DbError::Conflict)
                } else {
                    self.update(MockRow::from(Team { member_ids, ..item }))
                }
            })
            .and_then(Team::try_from)
    }

    fn remove_member(&self, t_id: &str, m_id: &str) -> Result<Team, DbError> {
        self.get(t_id)
            .and_then(Team::try_from)
            .and_then(|item| {
                let mut member_ids = item.member_ids;
                if !member_ids.remove(m_id) {
                    Err(DbError::RecordNotFound)
                } else {
                    self.update(MockRow::from(Team { member_ids, ..item }))
                }
            })
            .and_then(Team::try_from)
    }
}

pub fn build_mock_team_db_data() -> MockDb {
    let eng_managers = Team::new(
        "eng_managers",
        Department::Engineering,
        "emp_103",
        vec!["emp_401", "emp_402", "emp_403"],
    );

    let dev_team_leads = Team::new(
        "dev_team_leads",
        Department::Engineering,
        "emp_401",
        vec!["emp_601", "emp_602"],
    );

    let dev_team1 = Team::new(
        "dev_team1",
        Department::Engineering,
        "emp_601",
        vec!["emp_701", "emp_702", "emp_703", "emp_704"],
    );

    let dev_team2 = Team::new(
        "dev_team2",
        Department::Engineering,
        "emp_602",
        vec!["emp_801", "emp_802", "emp_803"],
    );

    let infra_team_leads = Team::new("eng2", Department::Engineering, "emp_402", vec!["emp_901"]);

    let infra_team1 = Team::new(
        "infra",
        Department::Engineering,
        "emp_402",
        vec!["emp_1001", "emp_1002"],
    );

    let c_level_team = Team::new(
        "c_level",
        Department::Admin,
        "emp_101",
        vec!["emp_102", "emp_103", "emp_104"],
    );

    let hr_team = Team::new(
        "hr",
        Department::Admin,
        "emp_102",
        vec!["emp_201", "emp_202"],
    );

    let mock_db = MockDb::new();
    mock_db.clear();
    mock_db.add_team(c_level_team).unwrap();
    mock_db.add_team(hr_team).unwrap();
    mock_db.add_team(eng_managers).unwrap();
    mock_db.add_team(dev_team_leads).unwrap();
    mock_db.add_team(dev_team1).unwrap();
    mock_db.add_team(dev_team2).unwrap();
    mock_db.add_team(infra_team_leads).unwrap();
    mock_db.add_team(infra_team1).unwrap();
    mock_db
}
