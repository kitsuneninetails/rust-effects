use std::collections::HashMap;
use std::ops::Index;
use std::sync::{Arc, RwLock};

use crate::example_helper::DbError;
use crate::fx;

#[derive(Clone)]
pub struct MockRow {
    inner: HashMap<String, String>,
    key: String,
}

impl MockRow {
    pub fn new<S: ToString>(key: S) -> Self {
        MockRow {
            inner: HashMap::new(),
            key: key.to_string(),
        }
    }
    pub fn key(&self) -> &String {
        &self.key
    }

    pub fn add<S: ToString, V: ToString>(mut self, key: S, value: V) -> Self {
        self.inner.insert(key.to_string(), value.to_string());
        self
    }
    pub fn remove<S: ToString>(mut self, key: S) -> Self {
        self.inner.remove(&key.to_string());
        self
    }
    pub fn get<S: ToString>(&self, key: S) -> Option<&String> {
        self.inner.get(&key.to_string())
    }
}

impl Index<String> for MockRow {
    type Output = String;
    fn index(&self, index: String) -> &Self::Output {
        self.get(index).unwrap()
    }
}

#[derive(Clone)]
pub struct MockDb {
    store: Arc<RwLock<HashMap<String, MockRow>>>,
}
fx! {MockDb}

impl MockDb {
    pub fn new() -> Self {
        MockDb {
            store: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn clear(&self) {
        self.store.write().unwrap().clear();
    }

    pub fn insert(&self, data: MockRow) -> Result<(), DbError> {
        let key_val = data
            .get(data.key())
            .expect("Designated key column doesn't exist in row!")
            .clone();
        if self.store.read().unwrap().contains_key(&key_val) {
            Err(DbError::Conflict)
        } else {
            self.store.write().unwrap().insert(key_val, data);
            Ok(())
        }
    }

    pub fn update(&self, data: MockRow) -> Result<MockRow, DbError> {
        let key_val = data
            .get(data.key())
            .expect("Designated key column doesn't exist in row!")
            .clone();
        if self.store.read().unwrap().contains_key(&key_val) {
            self.store
                .write()
                .unwrap()
                .insert(key_val, data)
                .ok_or(DbError::CorruptedData)
        } else {
            Err(DbError::RecordNotFound)
        }
    }
    #[allow(dead_code)]
    pub fn remove<S: ToString>(&self, key: S) -> Result<MockRow, DbError> {
        self.store
            .write()
            .unwrap()
            .remove(&key.to_string())
            .ok_or(DbError::RecordNotFound)
    }
    #[allow(dead_code)]
    pub fn get<S: ToString>(&self, key: S) -> Result<MockRow, DbError> {
        self.store
            .read()
            .unwrap()
            .get(&key.to_string())
            .cloned()
            .ok_or(DbError::RecordNotFound)
    }
}
