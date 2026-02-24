//! AI响应缓存系统
//! 使用LRU缓存减少重复API调用

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::time::{Duration, Instant};

use super::provider::{AiRequest, AiResponse};

/// 缓存键
#[derive(Clone, Debug)]
struct CacheKey {
    prompt: String,
    request_type: String,
}

impl Hash for CacheKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.prompt.hash(state);
        self.request_type.hash(state);
    }
}

impl PartialEq for CacheKey {
    fn eq(&self, other: &Self) -> bool {
        self.prompt == other.prompt && self.request_type == other.request_type
    }
}

impl Eq for CacheKey {}

/// 缓存条目
#[derive(Clone, Debug)]
struct CacheEntry {
    response: AiResponse,
    created_at: Instant,
    last_accessed: Instant,
    access_count: u32,
}

impl CacheEntry {
    fn new(response: AiResponse) -> Self {
        let now = Instant::now();
        Self {
            response,
            created_at: now,
            last_accessed: now,
            access_count: 1,
        }
    }

    fn is_expired(&self, ttl: Duration) -> bool {
        self.created_at.elapsed() > ttl
    }

    fn touch(&mut self) {
        self.last_accessed = Instant::now();
        self.access_count += 1;
    }
}

/// AI缓存
pub struct AiCache {
    entries: HashMap<CacheKey, CacheEntry>,
    max_size: usize,
    ttl: Duration,
    enabled: bool,
    hits: u64,
    misses: u64,
}

impl AiCache {
    pub fn new(max_size: usize) -> Self {
        Self {
            entries: HashMap::new(),
            max_size,
            ttl: Duration::from_secs(3600), // 1小时默认TTL
            enabled: true,
            hits: 0,
            misses: 0,
        }
    }

    /// 设置TTL
    pub fn set_ttl(&mut self, ttl: Duration) {
        self.ttl = ttl;
    }

    /// 启用/禁用缓存
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// 是否启用
    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// 获取缓存
    pub fn get(&mut self, request: &AiRequest) -> Option<AiResponse> {
        if !self.enabled {
            return None;
        }

        let key = self.make_key(request);

        // 先清理过期条目
        self.cleanup_expired();

        if let Some(entry) = self.entries.get_mut(&key) {
            if !entry.is_expired(self.ttl) {
                entry.touch();
                self.hits += 1;
                let mut response = entry.response.clone();
                response.from_cache = true;
                return Some(response);
            } else {
                // 过期了，移除
                self.entries.remove(&key);
            }
        }

        self.misses += 1;
        None
    }

    /// 存入缓存
    pub fn put(&mut self, request: &AiRequest, response: AiResponse) {
        if !self.enabled {
            return;
        }

        let key = self.make_key(request);

        // 如果超过大小限制，使用LRU策略驱逐
        if self.entries.len() >= self.max_size {
            self.evict_lru();
        }

        self.entries.insert(key, CacheEntry::new(response));
    }

    /// 创建缓存键
    fn make_key(&self, request: &AiRequest) -> CacheKey {
        CacheKey {
            prompt: request.prompt.clone(),
            request_type: format!("{:?}", request.request_type),
        }
    }

    /// 清理过期条目
    fn cleanup_expired(&mut self) {
        let ttl = self.ttl;
        self.entries.retain(|_, entry| !entry.is_expired(ttl));
    }

    /// LRU驱逐
    fn evict_lru(&mut self) {
        if let Some(key) = self.find_lru_key() {
            self.entries.remove(&key);
        }
    }

    /// 查找LRU键
    fn find_lru_key(&self) -> Option<CacheKey> {
        self.entries
            .iter()
            .min_by_key(|(_, entry)| entry.last_accessed)
            .map(|(key, _)| key.clone())
    }

    /// 清空缓存
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// 获取缓存大小
    pub fn size(&self) -> usize {
        self.entries.len()
    }

    /// 获取命中率
    pub fn hit_rate(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 {
            0.0
        } else {
            self.hits as f64 / total as f64
        }
    }

    /// 获取统计信息
    pub fn stats(&self) -> CacheStats {
        CacheStats {
            size: self.entries.len(),
            max_size: self.max_size,
            hits: self.hits,
            misses: self.misses,
            hit_rate: self.hit_rate(),
        }
    }
}

impl Default for AiCache {
    fn default() -> Self {
        Self::new(100)
    }
}

/// 缓存统计信息
#[derive(Clone, Debug)]
pub struct CacheStats {
    pub size: usize,
    pub max_size: usize,
    pub hits: u64,
    pub misses: u64,
    pub hit_rate: f64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::provider::AiRequestType;

    #[test]
    fn test_cache_put_get() {
        let mut cache = AiCache::new(10);

        let request = AiRequest::new(AiRequestType::Chat, "hello");
        let response = AiResponse::new("world".to_string());

        cache.put(&request, response.clone());

        let cached = cache.get(&request).unwrap();
        assert_eq!(cached.text, "world");
        assert!(cached.from_cache);
    }

    #[test]
    fn test_cache_miss() {
        let mut cache = AiCache::new(10);
        let request = AiRequest::new(AiRequestType::Chat, "hello");

        let result = cache.get(&request);
        assert!(result.is_none());
    }

    #[test]
    fn test_cache_lru_eviction() {
        let mut cache = AiCache::new(2);

        let req1 = AiRequest::new(AiRequestType::Chat, "one");
        let req2 = AiRequest::new(AiRequestType::Chat, "two");
        let req3 = AiRequest::new(AiRequestType::Chat, "three");

        cache.put(&req1, AiResponse::new("1".to_string()));
        cache.put(&req2, AiResponse::new("2".to_string()));

        // 访问req1使其最近被使用
        let _ = cache.get(&req1);

        // 添加req3应该驱逐req2
        cache.put(&req3, AiResponse::new("3".to_string()));

        assert!(cache.get(&req1).is_some());
        assert!(cache.get(&req2).is_none());
        assert!(cache.get(&req3).is_some());
    }

    #[test]
    fn test_cache_stats() {
        let mut cache = AiCache::new(10);

        let request = AiRequest::new(AiRequestType::Chat, "hello");
        let response = AiResponse::new("world".to_string());

        cache.put(&request, response);

        // 1 hit
        let _ = cache.get(&request);
        // 1 miss
        let _ = cache.get(&AiRequest::new(AiRequestType::Chat, "other"));

        let stats = cache.stats();
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hit_rate, 0.5);
    }
}