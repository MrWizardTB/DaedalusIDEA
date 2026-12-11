//! Name matching for stub queries: exact > prefix > word starts
//! (camelCase / snake_case humps) > substring > subsequence.

fn is_start(prev: Option<char>, c: char) -> bool {
    match prev {
        None => true,
        Some(p) => !p.is_alphanumeric() || (p.is_lowercase() && c.is_uppercase()),
    }
}

/// Score `name` against `query` (higher is better), `None` when the query
/// is not a case-insensitive subsequence of the name. An empty query
/// matches everything with 0.
pub fn score(query: &str, name: &str) -> Option<i32> {
    if query.is_empty() {
        return Some(0);
    }
    let q = query.to_lowercase();
    let n = name.to_lowercase();
    let extra = (name.chars().count() as i32 - query.chars().count() as i32).max(0);
    if name == query {
        return Some(1000);
    }
    if n == q {
        return Some(950);
    }
    if n.starts_with(&q) {
        return Some(800 - extra.min(100));
    }
    if humps(&q, name) {
        return Some(600 - extra.min(100));
    }
    if let Some(at) = n.find(&q) {
        return Some(400 - (at as i32).min(100) - extra.min(50));
    }
    // Subsequence, fewer gaps first.
    let mut gaps = 0;
    let mut it = n.chars().peekable();
    for qc in q.chars() {
        let mut skipped = 0;
        loop {
            let c = it.next()?;
            if c == qc {
                break;
            }
            skipped += 1;
        }
        if skipped > 0 {
            gaps += 1;
        }
    }
    Some(200 - (gaps * 10).min(150) - extra.min(40))
}

/// Whether every query char lands on a word start or continues the
/// previous match (`"tS"` / `"ts"` in `ThreadSolver`, `"pq"` in `parse_query`).
fn humps(q: &str, name: &str) -> bool {
    let chars: Vec<char> = name.chars().collect();
    let q: Vec<char> = q.chars().collect();
    fn go(q: &[char], chars: &[char], from: usize, prev_hit: Option<usize>) -> bool {
        let Some(&qc) = q.first() else {
            return true;
        };
        for j in from..chars.len() {
            let c = chars[j].to_lowercase().next().unwrap_or(chars[j]);
            if c != qc {
                continue;
            }
            let start = is_start(j.checked_sub(1).map(|k| chars[k]), chars[j]);
            let next = prev_hit.is_some_and(|p| p + 1 == j);
            if (start || next) && go(&q[1..], chars, j + 1, Some(j)) {
                return true;
            }
        }
        false
    }
    q.len() <= 16 && go(&q, &chars, 0, None)
}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn ordering() {
        let s = |q, n| score(q, n).unwrap_or(i32::MIN);
        assert!(s("Maze", "Maze") > s("maze", "Maze"));
        assert!(s("maze", "Maze") > s("maz", "Maze"));
        assert!(s("ma", "Maze") > s("ts", "ThreadSolver"));
        assert!(s("ts", "ThreadSolver") > s("ts", "attests"));
        assert!(s("pq", "parse_query") > s("pq", "deeppq_x"));
        assert!(s("ery", "parse_query") > s("pry", "parse_query"));
        assert_eq!(score("xyz", "Maze"), None);
        assert_eq!(score("", "Maze"), Some(0));
    }
}
