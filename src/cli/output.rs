pub fn format_status(name: &str, ok: bool) -> String { format!("{name}: {}", if ok { "ok" } else { "failed" }) }
   
