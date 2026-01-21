use std::{
    collections::HashMap,
    sync::{Arc, RwLock},
};

type KvShard = Vec<RwLock<HashMap<String, String>>>;
type KvItem = Arc<KvShard>;

#[derive(Debug, Clone)]
pub struct KvStore {
    items: KvItem,
}

pub struct ShardCount(u8);
impl ShardCount {
    pub fn new(count: u8) -> Option<Self> {
        if count > 0 {
            Some(ShardCount(count))
        } else {
            None
        }
    }
}

impl KvStore {
    pub fn new(shard_count: ShardCount) -> Self {
        let shards: KvShard = (0..shard_count.0)
            .map(|_| RwLock::new(HashMap::new()))
            .collect();

        KvStore {
            items: Arc::new(shards),
        }
    }

    pub fn set(&self, key: String, value: String) {
        let shard_index = self.get_shard_index(&key);
        if let Some(shard) = self.items.get(shard_index) {
            let mut writer = shard.write().unwrap();
            writer.insert(key, value);
        }
    }

    pub fn get(&self, key: &str) -> Option<String> {
        let shard_index = self.get_shard_index(key);
        if let Some(shard) = self.items.get(shard_index) {
            let reader = shard.read().unwrap();
            if let Some(ret) = reader.get(key) {
                Some(ret.clone())
            } else {
                None
            }
        } else {
            None
        }
    }

    pub fn get_shard_index(&self, key: &str) -> usize {
        let hash = crc32fast::hash(key.as_bytes());
        (hash as usize) % self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use std::thread;
    use std::time::Duration;

    use crate::{KvStore, ShardCount};

    #[test]
    fn test_base() {
        let store = KvStore::new(ShardCount::new(3).unwrap());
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

    #[test]
    fn test_shard() {
        let kv = KvStore::new(ShardCount::new(2).unwrap());
        println!(
            "usuario1: {}, usuario2: {}",
            kv.get_shard_index("usuario1"),
            kv.get_shard_index("usuario2")
        );
    }
}
