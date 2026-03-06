// ---------- disk cache: CACacheManager (cache flag) ----------

#[cfg(all(feature = "cache_request", feature = "cache", not(feature = "cache_mem")))]
use http_cache_reqwest::CACacheManager;

#[cfg(all(feature = "cache_request", feature = "cache", not(feature = "cache_mem")))]
type RequestCacheManager = CACacheManager;

// ---------- in-memory cache: MokaManager (cache_mem flag) ----------

#[cfg(all(feature = "cache_request", feature = "cache_mem", not(feature = "cache")))]
use http_cache_reqwest::MokaManager;

#[cfg(all(feature = "cache_request", feature = "cache_mem", not(feature = "cache")))]
type RequestCacheManager = MokaManager;

// ---------- both enabled: prefer in-memory manager ----------
//
// Cargo feature unification can enable both flags in workspace `--all-features` builds.
// Pick Moka deterministically so these builds remain valid and runtime behavior is explicit.
#[cfg(all(feature = "cache_request", feature = "cache", feature = "cache_mem"))]
use http_cache_reqwest::MokaManager;

#[cfg(all(feature = "cache_request", feature = "cache", feature = "cache_mem"))]
type RequestCacheManager = MokaManager;

// ---------- default: CACacheManager when neither cache nor cache_mem is set ----------

#[cfg(all(feature = "cache_request", not(feature = "cache"), not(feature = "cache_mem")))]
use http_cache_reqwest::CACacheManager;

#[cfg(all(feature = "cache_request", not(feature = "cache"), not(feature = "cache_mem")))]
type RequestCacheManager = CACacheManager;

// ---------- global cache manager ----------

// CACacheManager no longer implements Default in http-cache 1.x.
// We provide a helper that picks the right constructor per manager type.

#[cfg(all(
    feature = "cache_request",
    any(
        all(feature = "cache", not(feature = "cache_mem")),
        all(not(feature = "cache"), not(feature = "cache_mem"))
    )
))]
fn make_manager() -> RequestCacheManager {
    CACacheManager::new(
        std::env::temp_dir().join("spider-http-cache"),
        false,
    )
}

#[cfg(all(
    feature = "cache_request",
    any(
        feature = "cache_mem",
    )
))]
fn make_manager() -> RequestCacheManager {
    RequestCacheManager::default()
}

#[cfg(feature = "cache_request")]
lazy_static::lazy_static! {
    /// Cache manager for requests.
    pub static ref CACACHE_MANAGER: RequestCacheManager = make_manager();
}

#[cfg(test)]
mod tests {
    #[cfg(all(feature = "cache_request", feature = "cache", feature = "cache_mem"))]
    #[test]
    fn test_both_cache_features_prefer_memory_manager() {
        fn manager_type_name<T>(_: &T) -> &'static str {
            std::any::type_name::<T>()
        }

        let ty = manager_type_name(&*super::CACACHE_MANAGER);
        assert!(
            ty.contains("MokaManager"),
            "expected MokaManager when both cache and cache_mem are enabled, got {ty}"
        );
    }
}
