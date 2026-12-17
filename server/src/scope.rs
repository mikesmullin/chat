use serde_json::Value;

/// Team->activity scope carried by a request. Listings carry it as query
/// params (`?team=&activity=`); creations carry it in the JSON body.
pub fn from_query(query: &str) -> (String, String) {
    let mut team = String::new();
    let mut activity = String::new();
    for pair in query.split('&') {
        let mut it = pair.splitn(2, '=');
        match (it.next(), it.next()) {
            (Some("team"), Some(v)) => team = pct_decode(v),
            (Some("activity"), Some(v)) => activity = pct_decode(v),
            _ => {}
        }
    }
    (team, activity)
}

pub fn from_body(body: &Value) -> (String, String) {
    let team = body.get("team").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let activity = body.get("activity").and_then(Value::as_str).unwrap_or("").trim().to_string();
    (team, activity)
}

/// True when the scope names both a team and an activity.
pub fn is_set(team: &str, activity: &str) -> bool {
    !team.is_empty() && !activity.is_empty()
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}
