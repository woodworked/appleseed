pub fn blob_subdir(digest: &str) -> &str { &digest[..digest.len().min(2)] }
// revision 6: perf(cache): shard blob subdirectories by 2-byte prefix
// revision 16: perf(cache): shard blob subdirectories by 2-byte prefix
// revision 26: perf(cache): shard blob subdirectories by 2-byte prefix
// revision 36: perf(cache): shard blob subdirectories by 2-byte prefix
// revision 46: perf(cache): shard blob subdirectories by 2-byte prefix
