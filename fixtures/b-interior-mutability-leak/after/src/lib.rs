use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionSnapshot {
    user: String,
    expires_at: u64,
}

impl SessionSnapshot {
    pub fn user(&self) -> &str {
        &self.user
    }

    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CacheError {
    CapacityFull,
}

struct Entry {
    user: String,
    expires_at: u64,
}

/// Owned state behind `&self` / `&mut self` — no leaked `Rc<RefCell<_>>` or `Ref`.
pub struct SessionCache {
    store: HashMap<String, Entry>,
    max_entries: usize,
}

impl SessionCache {
    pub fn new(max_entries: usize) -> Self {
        Self {
            store: HashMap::new(),
            max_entries,
        }
    }

    pub fn insert(
        &mut self,
        id: impl Into<String>,
        user: impl Into<String>,
        expires_at: u64,
        now: u64,
    ) -> Result<(), CacheError> {
        self.evict_expired(now);
        let id = id.into();
        if !self.store.contains_key(&id) && self.store.len() >= self.max_entries {
            return Err(CacheError::CapacityFull);
        }
        self.store.insert(
            id,
            Entry {
                user: user.into(),
                expires_at,
            },
        );
        Ok(())
    }

    pub fn get(&self, id: &str, now: u64) -> Option<SessionSnapshot> {
        let entry = self.store.get(id)?;
        if entry.expires_at <= now {
            return None;
        }
        Some(SessionSnapshot {
            user: entry.user.clone(),
            expires_at: entry.expires_at,
        })
    }

    pub fn evict_expired(&mut self, now: u64) {
        self.store.retain(|_, v| v.expires_at > now);
    }

    pub fn len(&self) -> usize {
        self.store.len()
    }

    pub fn is_empty(&self) -> bool {
        self.store.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_reads_live_session() {
        let mut cache = SessionCache::new(2);
        cache.insert("s1", "alpha", 100, 0).unwrap();
        let entry = cache.get("s1", 50).unwrap();
        assert_eq!(entry.user(), "alpha");
        assert_eq!(entry.expires_at(), 100);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn evicts_expired_and_enforces_capacity() {
        let mut cache = SessionCache::new(2);
        cache.insert("old", "alpha", 10, 0).unwrap();
        cache.insert("new", "beta", 100, 0).unwrap();
        assert!(cache.get("old", 50).is_none());
        assert!(cache.get("new", 50).is_some());
        cache.evict_expired(50);
        assert_eq!(cache.len(), 1);
        cache.insert("third", "gamma", 120, 50).unwrap();
        assert_eq!(cache.insert("fourth", "delta", 120, 50), Err(CacheError::CapacityFull));
    }
}
