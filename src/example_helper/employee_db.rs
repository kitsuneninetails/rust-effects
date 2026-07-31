use std::collections::HashSet;

use crate::{
    example_helper::{DbError, mockdb::MockRow},
    fx,
};

use super::mockdb::MockDb;

#[derive(Debug, Clone)]
pub enum Department {
    Engineering,
    Admin,
    Unknown,
}
fx! {Department}

impl ToString for Department {
    fn to_string(&self) -> String {
        format!("{self:?}")
    }
}

impl Into<Department> for String {
    fn into(self) -> Department {
        match self.to_ascii_lowercase().as_str() {
            "admin" => Department::Admin,
            "engineering" => Department::Engineering,
            _ => Department::Unknown,
        }
    }
}

#[derive(Clone, Debug)]
pub enum EmploymentGrade {
    SoftwareEngineer,
    TeamManager,
    DepartmentHead,
    Associate,
    CLevel,
    Unknown,
}
fx! {EmploymentGrade}

impl ToString for EmploymentGrade {
    fn to_string(&self) -> String {
        format!("{self:?}")
    }
}

impl Into<EmploymentGrade> for String {
    fn into(self) -> EmploymentGrade {
        match self.to_ascii_lowercase().as_str() {
            "softwareengineer" => EmploymentGrade::SoftwareEngineer,
            "teammanager" => EmploymentGrade::TeamManager,
            "departmenthead" => EmploymentGrade::DepartmentHead,
            "associate" => EmploymentGrade::Associate,
            "clevel" => EmploymentGrade::CLevel,
            _ => EmploymentGrade::Unknown,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Employee {
    pub id: String,
    pub name: String,
    pub department: Department,
    pub employment_grade: EmploymentGrade,
    pub team_id: Option<String>,
    pub manager_id: Option<String>,
    pub subordinate_ids: HashSet<String>,
}
fx! {Employee}

impl Employee {
    pub fn new(
        id: &str,
        name: &str,
        department: Department,
        employment_grade: EmploymentGrade,
        team_id: Option<&str>,
        manager_id: Option<&str>,
        subordinate_ids: Vec<&str>,
    ) -> Self {
        Employee {
            id: id.to_string(),
            name: name.to_string(),
            department,
            employment_grade,
            team_id: team_id.map(str::to_string),
            manager_id: manager_id.map(str::to_string),
            subordinate_ids: subordinate_ids
                .into_iter()
                .map(str::to_string)
                .collect::<HashSet<String>>(),
        }
    }
}

impl From<Employee> for MockRow {
    fn from(value: Employee) -> Self {
        let mut row = MockRow::new("id")
            .add("id", value.id)
            .add("name", value.name)
            .add("department", value.department.to_string())
            .add("employment_grade", value.department.to_string())
            .add(
                "subordinate_ids",
                value
                    .subordinate_ids
                    .into_iter()
                    .fold(String::new(), |acc, item| {
                        if acc.is_empty() {
                            item
                        } else {
                            acc + "," + &item
                        }
                    }),
            );
        if let Some(val) = value.team_id {
            row = row.add("team_id", val);
        }
        if let Some(val) = value.manager_id {
            row = row.add("manager_id", val);
        }
        row
    }
}

impl TryFrom<MockRow> for Employee {
    type Error = DbError;
    fn try_from(value: MockRow) -> Result<Self, Self::Error> {
        Ok(Employee::new(
            &value.get("id").cloned().ok_or(DbError::CorruptedData)?,
            &value.get("name").cloned().ok_or(DbError::CorruptedData)?,
            value
                .get("department")
                .cloned()
                .ok_or(DbError::CorruptedData)?
                .into(),
            value
                .get("employment_grade")
                .cloned()
                .ok_or(DbError::CorruptedData)?
                .into(),
            value.get("team_id").map(|i| i.as_str()),
            value.get("manager_id").map(|i| i.as_str()),
            value
                .get("subordinate_ids")
                .cloned()
                .ok_or(DbError::CorruptedData)?
                .split(",")
                .into_iter()
                .collect(),
        ))
    }
}

pub trait EmployeeDb {
    fn add_employee(&self, e: Employee) -> Result<(), DbError>;
    fn change_employee_grade<T1: ToString>(
        &self,
        id: T1,
        new_employee_grade: EmploymentGrade,
    ) -> Result<Employee, DbError>;
    fn remove_employee<T1: ToString>(&self, id: T1) -> Result<Employee, DbError>;
    fn move_department<T1: ToString, T2: ToString>(
        &self,
        id: T1,
        new_department: Department,
    ) -> Result<Employee, DbError>;
    fn change_team<T1: ToString, T2: ToString>(
        &self,
        id: T1,
        new_team: Option<T2>,
    ) -> Result<Employee, DbError>;
    fn add_subordinate(&self, id: String, sub_id: String) -> Result<Employee, DbError>;
    fn remove_subordinate(&self, id: String, sub_id: String) -> Result<Employee, DbError>;
}

impl EmployeeDb for MockDb {
    fn add_employee(&self, e: Employee) -> Result<(), DbError> {
        self.insert(MockRow::from(e))
    }

    fn change_employee_grade<T1: ToString>(
        &self,
        id: T1,
        new_employee_grade: EmploymentGrade,
    ) -> Result<Employee, DbError> {
        self.get(id)
            .and_then(Employee::try_from)
            .and_then(|emp| {
                let new_emp = Employee {
                    employment_grade: new_employee_grade,
                    ..emp
                };
                self.update(new_emp.into())
            })
            .and_then(Employee::try_from)
    }

    fn remove_employee<T1: ToString>(&self, id: T1) -> Result<Employee, DbError> {
        self.remove(id).and_then(Employee::try_from)
    }
    fn move_department<T1: ToString, T2: ToString>(
        &self,
        id: T1,
        department: Department,
    ) -> Result<Employee, DbError> {
        self.get(id)
            .and_then(Employee::try_from)
            .and_then(|emp| {
                let new_emp = Employee { department, ..emp };
                self.update(new_emp.into())
            })
            .and_then(Employee::try_from)
    }

    fn change_team<T1: ToString, T2: ToString>(
        &self,
        id: T1,
        team_id: Option<T2>,
    ) -> Result<Employee, DbError> {
        self.get(id)
            .and_then(Employee::try_from)
            .and_then(|emp| {
                let new_emp = Employee {
                    team_id: team_id.as_ref().map(T2::to_string),
                    ..emp
                };
                self.update(new_emp.into())
            })
            .and_then(Employee::try_from)
    }

    fn add_subordinate(&self, id: String, sub_id: String) -> Result<Employee, DbError> {
        self.get(id)
            .and_then(Employee::try_from)
            .and_then(|mut emp| {
                if emp.subordinate_ids.insert(sub_id) {
                    Err(DbError::Conflict)
                } else {
                    self.update(emp.into())
                }
            })
            .and_then(Employee::try_from)
    }

    fn remove_subordinate(&self, id: String, sub_id: String) -> Result<Employee, DbError> {
        self.get(id)
            .and_then(Employee::try_from)
            .and_then(|mut emp| {
                if emp.subordinate_ids.remove(&sub_id) {
                    Err(DbError::RecordNotFound)
                } else {
                    self.update(emp.into())
                }
            })
            .and_then(Employee::try_from)
    }
}

pub fn build_mock_employee_db_data() -> MockDb {
    let ceo = Employee::new(
        "emp_101",
        "CEO Tom",
        Department::Admin,
        EmploymentGrade::CLevel,
        None,
        None,
        Vec::new(),
    );
    let hr_manager = Employee::new(
        "emp_102",
        "HR Manager Beth",
        Department::Admin,
        EmploymentGrade::CLevel,
        None,
        None,
        Vec::new(),
    );
    let cto = Employee::new(
        "emp_103",
        "CTO Jack",
        Department::Admin,
        EmploymentGrade::CLevel,
        None,
        None,
        Vec::new(),
    );
    let exec_asst = Employee::new(
        "emp_104",
        "Exec Assistant Jane",
        Department::Admin,
        EmploymentGrade::Associate,
        None,
        None,
        Vec::new(),
    );
    let hr1 = Employee::new(
        "emp_201",
        "HR Bill",
        Department::Admin,
        EmploymentGrade::Associate,
        None,
        None,
        Vec::new(),
    );
    let hr2 = Employee::new(
        "emp_202",
        "HR Raya",
        Department::Admin,
        EmploymentGrade::Associate,
        None,
        None,
        Vec::new(),
    );
    let dev_manager = Employee::new(
        "emp_401",
        "Eng Manager Rick",
        Department::Engineering,
        EmploymentGrade::DepartmentHead,
        None,
        None,
        Vec::new(),
    );
    let infra_manager = Employee::new(
        "emp_402",
        "Eng Manager Gail",
        Department::Engineering,
        EmploymentGrade::DepartmentHead,
        None,
        None,
        Vec::new(),
    );
    let ciso = Employee::new(
        "emp_403",
        "CISO Stan",
        Department::Engineering,
        EmploymentGrade::DepartmentHead,
        None,
        None,
        Vec::new(),
    );
    let team1_lead = Employee::new(
        "emp_601",
        "Team1 Lead Kenny",
        Department::Engineering,
        EmploymentGrade::TeamManager,
        None,
        None,
        Vec::new(),
    );
    let team2_lead = Employee::new(
        "emp_602",
        "Team2 Lead Grant",
        Department::Engineering,
        EmploymentGrade::TeamManager,
        None,
        None,
        Vec::new(),
    );
    let team1_dev1 = Employee::new(
        "emp_701",
        "Dev Fred",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team1_dev2 = Employee::new(
        "emp_702",
        "Dev Seth",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team1_dev3 = Employee::new(
        "emp_703",
        "Dev Sally",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team1_dev4 = Employee::new(
        "emp_704",
        "Dev Alex",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team2_dev1 = Employee::new(
        "emp_801",
        "Dev Winston",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team2_dev2 = Employee::new(
        "emp_802",
        "Dev Ruby",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let team2_dev3 = Employee::new(
        "emp_803",
        "Dev James",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let infra1 = Employee::new(
        "emp_1001",
        "Infra Inez",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );
    let infra2 = Employee::new(
        "emp_1002",
        "Infra Kale",
        Department::Engineering,
        EmploymentGrade::SoftwareEngineer,
        None,
        None,
        Vec::new(),
    );

    let mock_db = MockDb::new();
    mock_db.clear();
    mock_db.add_employee(ceo).unwrap();
    mock_db.add_employee(exec_asst).unwrap();
    mock_db.add_employee(cto).unwrap();
    mock_db.add_employee(hr_manager).unwrap();
    mock_db.add_employee(hr1).unwrap();
    mock_db.add_employee(hr2).unwrap();
    mock_db.add_employee(dev_manager).unwrap();
    mock_db.add_employee(infra_manager).unwrap();
    mock_db.add_employee(ciso).unwrap();
    mock_db.add_employee(team1_lead).unwrap();
    mock_db.add_employee(team2_lead).unwrap();
    mock_db.add_employee(team1_dev1).unwrap();
    mock_db.add_employee(team1_dev2).unwrap();
    mock_db.add_employee(team1_dev3).unwrap();
    mock_db.add_employee(team1_dev4).unwrap();
    mock_db.add_employee(team2_dev1).unwrap();
    mock_db.add_employee(team2_dev2).unwrap();
    mock_db.add_employee(team2_dev3).unwrap();
    mock_db.add_employee(infra1).unwrap();
    mock_db.add_employee(infra2).unwrap();
    mock_db
}
