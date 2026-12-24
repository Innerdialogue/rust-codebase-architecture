use std::cell::{Ref, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub user: String,
    pub expires_at: u64,
}

/// Speculative single-adapter trait that adds indirection without hiding invariants.
pub trait SessionBackend {
    fn put(&self, id: String, entry: Entry);
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool;
}

pub struct MemoryBackend {
    pub store: Rc<RefCell<HashMap<String, Entry>>>,
    pub max_entries: usize,
}

impl MemoryBackend {
    pub fn new(max_entries: usize) -> Self {
        Self {
            store: Rc::new(RefCell::new(HashMap::new())),
            max_entries,
        }
    }

    /// Leaks `Ref<'_, _>` across the public seam: callers holding this while
    /// calling `put` or mutating `self.store` trigger a runtime BorrowMutError panic.
    pub fn get_ref(&self, id: &str) -> Option<Ref<'_, Entry>> {
        let guard = self.store.borrow();
        Ref::filter_map(guard, |map| map.get(id)).ok()
    }
}

impl SessionBackend for MemoryBackend {
    fn put(&self, id: String, entry: Entry) {
        self.store.borrow_mut().insert(id, entry);
    }

    fn len(&self) -> usize {
        self.store.borrow().len()
    }

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_reads_live_session() {
        let cache = MemoryBackend::new(2);
        cache.put(
            "s1".to_string(),
            Entry {
                user: "alpha".to_string(),
                expires_at: 100,
            },
        );
        // Caller must manually check expiry and quota invariants.
        let entry = cache.get_ref("s1").unwrap();
        assert_eq!(entry.user, "alpha");
        assert!(entry.expires_at >= 50);
        drop(entry);
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn caller_evicts_expired_directly_through_refcell() {
        let cache = MemoryBackend::new(2);
        cache.put(
            "old".to_string(),
            Entry {
                user: "alpha".to_string(),
                expires_at: 10,
            },
        );
        cache.put(
            "new".to_string(),
            Entry {
                user: "beta".to_string(),
                expires_at: 100,
            },
        );
        cache.store.borrow_mut().retain(|_, v| v.expires_at > 50);
        assert_eq!(cache.len(), 1);
        assert!(cache.get_ref("old").is_none());
        assert!(cache.get_ref("new").is_some());
    }
}
