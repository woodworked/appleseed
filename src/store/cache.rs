pub fn blob_subdir(digest: &str) -> &str { &digest[..digest.len().min(2)] }
