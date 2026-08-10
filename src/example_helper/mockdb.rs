use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use crate::example_helper::DbError;
use crate::fx;

#[derive(Clone)]
pub struct MockRow {
    inner: Arc<RwLock<HashMap<String, String>>>,
    key: String,
}

impl MockRow {
    pub fn new(key: &str) -> Self {
        MockRow {
            inner: Arc::new(RwLock::new(HashMap::new())),
            key: key.to_string(),
        }
    }
    pub fn key(&self) -> &String {
        &self.key
    }

    pub fn add(self, key: &str, value: &str) -> Self {
        self.inner
            .write()
            .unwrap()
            .insert(key.to_string(), value.to_string());
        self
    }
    pub fn remove(self, key: &str) -> Self {
        self.inner.write().unwrap().remove(&key.to_string());
        self
    }
    pub fn get(&self, key: &str) -> Option<String> {
        self.inner.read().unwrap().get(&key.to_string()).cloned()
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
    pub fn remove(&self, key: &str) -> Result<MockRow, DbError> {
        self.store
            .write()
            .unwrap()
            .remove(&key.to_string())
            .ok_or(DbError::RecordNotFound)
    }
    #[allow(dead_code)]
    pub fn get(&self, key: &str) -> Result<MockRow, DbError> {
        self.store
            .read()
            .unwrap()
            .get(&key.to_string())
            .cloned()
            .ok_or(DbError::RecordNotFound)
    }
}
