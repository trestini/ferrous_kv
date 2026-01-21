use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

use dashmap::DashMap;

#[derive(Debug, Clone)]
struct KvStoreValue(String, Option<Instant>);

#[derive(Debug, Clone, Default)]
pub struct KvStore {
    items: Arc<DashMap<String, KvStoreValue>>,
}

impl KvStore {
    pub fn new() -> Self {
        let instance = KvStore {
            items: Arc::new(DashMap::new()),
        };

        let items = instance.items.clone();

        thread::spawn(move || {
            loop {
                items.retain(|_, v| {
                    if let Some(vl) = v.1 {
                        Instant::now() <= vl
                    } else {
                        true
                    }
                });
                thread::sleep(Duration::from_secs(3));
            }
        });

        instance
    }

    pub fn set(&self, key: String, value: String, ttl: Option<Duration>) {
        let vl = if let Some(inst) = ttl {
            KvStoreValue(value, Some(Instant::now() + inst))
        } else {
            KvStoreValue(value, None)
        };

        self.items.insert(key, vl);
    }

    pub fn get(&self, key: &str) -> Option<String> {
        if let Some(vl) = self.items.get(key) {
            let ret = vl.clone();
            if let Some(exp) = ret.1 {
                if Instant::now() > exp {
                    println!("{} was lazy removed", key);
                    None
                } else {
                    Some(ret.0)
                }
            } else {
                Some(ret.0)
            }
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use crate::KvStore;

    fn test_base() {
        let store = KvStore::new();
        let c1 = store.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            c1.set("key".to_string(), "value1".to_string(), None);
        });

        let actual = store.get("key");
        assert_eq!(actual, None);

        thread::sleep(Duration::from_millis(200));

        let actual = store.get("key");
        assert_eq!(actual, Some("value1".to_string()));
    }

    #[test]
    fn test_ttl() {
        let store = KvStore::new();
        store.set("no expiry".to_string(), "no expiry".to_string(), None);

        store.set(
            "1s".to_string(),
            "1 segundo".to_string(),
            Some(Duration::from_secs(1)),
        );

        store.set(
            "5s".to_string(),
            "5 segundos".to_string(),
            Some(Duration::from_secs(5)),
        );

        store.set(
            "10s".to_string(),
            "10 segundos".to_string(),
            Some(Duration::from_secs(10)),
        );

        thread::sleep(Duration::from_secs(9));

        assert_eq!(store.get("no expiry"), Some("no expiry".to_string()));
        assert_eq!(store.get("1s"), None);
        assert_eq!(store.get("5s"), None);
        assert_eq!(store.get("10s"), Some("10 segundos".to_string()));
    }
}
