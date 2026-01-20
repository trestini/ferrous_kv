use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

type KvItem = Arc<RwLock<HashMap<String, String>>>;

pub struct KvStore {
    items: KvItem,
}

impl KvStore {
    pub fn new() -> Self {
        KvStore {
            items: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn set(&self, key: String, value: String) {
        let mut writer = self.items.write().unwrap();
        writer.insert(key, value);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let reader = self.items.read().unwrap();
        let value = reader.get(key);
        if let Some(vl) = value {
            Some(vl.clone())
        } else {
            None
        }
    }
}

impl Clone for KvStore {
    fn clone(&self) -> Self {
        KvStore {
            items: self.items.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use crate::KvStore;

    #[test]
    fn test_base() {
        let store = KvStore::new();
        let c1 = store.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            c1.set("key".to_string(), "value1".to_string());
        });

        let actual = store.get("key");
        assert_eq!(actual, None);

        thread::sleep(Duration::from_millis(200));

        let actual = store.get("key");
        assert_eq!(actual, Some("value1".to_string()));
    }
}
