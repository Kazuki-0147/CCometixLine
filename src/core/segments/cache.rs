use super::{Segment, SegmentData};
use crate::config::{InputData, SegmentId};
use crate::core::segments::context_window::parse_transcript_normalized_usage;
use std::collections::HashMap;

#[derive(Default)]
pub struct CacheSegment;

impl CacheSegment {
    pub fn new() -> Self {
        Self
    }
}

fn format_tokens(tokens: u32) -> String {
    if tokens >= 1000 {
        let k = tokens as f64 / 1000.0;
        if k.fract() == 0.0 {
            format!("{}k", k as u32)
        } else {
            format!("{:.1}k", k)
        }
    } else {
        tokens.to_string()
    }
}

impl Segment for CacheSegment {
    fn collect(&self, input: &InputData) -> Option<SegmentData> {
        let normalized = parse_transcript_normalized_usage(&input.transcript_path)?;

        let cache_read = normalized.cache_read_input_tokens;
        let cache_creation = normalized.cache_creation_input_tokens;
        let total_cached = cache_read + cache_creation;

        // Only show if there's cache activity
        if total_cached == 0 {
            return None;
        }

        let hit_rate = (cache_read as f64 / total_cached as f64) * 100.0;

        let hit_rate_str = if hit_rate.fract() == 0.0 {
            format!("{:.0}%", hit_rate)
        } else {
            format!("{:.1}%", hit_rate)
        };

        // Determine TTL label from creation breakdown
        let cache_5m = normalized.cache_creation_5m_tokens;
        let cache_1h = normalized.cache_creation_1h_tokens;
        let ttl_label = if cache_5m > 0 && cache_1h > 0 {
            // Both TTLs active
            "5m+1h"
        } else if cache_1h > 0 {
            "1h"
        } else if cache_5m > 0 {
            "5m"
        } else {
            // No TTL breakdown available, don't show label
            ""
        };

        let primary = if ttl_label.is_empty() {
            format!(
                "{} · \u{2191}{} \u{2193}{}",
                hit_rate_str,
                format_tokens(cache_read),
                format_tokens(cache_creation)
            )
        } else {
            format!(
                "{} · \u{2191}{} \u{2193}{}({})",
                hit_rate_str,
                format_tokens(cache_read),
                format_tokens(cache_creation),
                ttl_label
            )
        };

        let mut metadata = HashMap::new();
        metadata.insert("cache_read".to_string(), cache_read.to_string());
        metadata.insert("cache_creation".to_string(), cache_creation.to_string());
        metadata.insert("hit_rate".to_string(), hit_rate.to_string());
        metadata.insert("cache_5m".to_string(), cache_5m.to_string());
        metadata.insert("cache_1h".to_string(), cache_1h.to_string());

        Some(SegmentData {
            primary,
            secondary: String::new(),
            metadata,
        })
    }

    fn id(&self) -> SegmentId {
        SegmentId::Cache
    }
}
