pub struct HostsEntry {
    pub ip: String,
    pub hostnames: Vec<String>,
    pub comment: Option<String>,
}

pub fn parse_hosts(content: &str) -> Result<Vec<HostsEntry>, String> {
    let mut entries = Vec::new();

    for line in content.lines() {
        let line = line.trim();

        if line.is_empty() {
            continue;
        }

        let (line, comment) = if let Some(pos) = line.find('#') {
            let (line_part, comment_part) = line.split_at(pos);
            (line_part.trim(), Some(comment_part.trim().to_string()))
        } else {
            (line, None)
        };

        if line.is_empty() {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        let ip = parts[0].to_string();
        let hostnames: Vec<String> = parts[1..].iter().map(|s| s.to_string()).collect();

        if !hostnames.is_empty() {
            entries.push(HostsEntry {
                ip,
                hostnames,
                comment,
            });
        }
    }

    Ok(entries)
}

pub fn format_hosts(entries: &[HostsEntry]) -> String {
    let mut lines = Vec::new();

    for entry in entries {
        let mut line = format!("{} {}", entry.ip, entry.hostnames.join(" "));
        if let Some(comment) = &entry.comment {
            line.push_str(&format!(" {}", comment));
        }
        lines.push(line);
    }

    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_hosts_valid_entry() {
        let content = "127.0.0.1 localhost";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].ip, "127.0.0.1");
        assert_eq!(entries[0].hostnames, vec!["localhost"]);
        assert!(entries[0].comment.is_none());
    }

    #[test]
    fn test_parse_hosts_with_comment() {
        let content = "127.0.0.1 localhost # Localhost mapping";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].ip, "127.0.0.1");
        assert_eq!(entries[0].hostnames, vec!["localhost"]);
        assert_eq!(entries[0].comment, Some("# Localhost mapping".to_string()));
    }

    #[test]
    fn test_parse_hosts_multiple_hostnames() {
        let content = "127.0.0.1 localhost localhost.localdomain";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].hostnames, vec!["localhost", "localhost.localdomain"]);
    }

    #[test]
    fn test_parse_hosts_multiple_entries() {
        let content = "127.0.0.1 localhost\n192.168.1.1 router.local";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].ip, "127.0.0.1");
        assert_eq!(entries[1].ip, "192.168.1.1");
    }

    #[test]
    fn test_parse_hosts_empty_lines() {
        let content = "127.0.0.1 localhost\n\n192.168.1.1 router.local";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 2);
    }

    #[test]
    fn test_parse_hosts_only_comment() {
        let content = "# This is a comment";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 0);
    }

    #[test]
    fn test_parse_hosts_empty_content() {
        let content = "";
        let entries = parse_hosts(content).unwrap();
        assert_eq!(entries.len(), 0);
    }

    #[test]
    fn test_format_hosts() {
        let entries = vec![
            HostsEntry {
                ip: "127.0.0.1".to_string(),
                hostnames: vec!["localhost".to_string()],
                comment: None,
            },
            HostsEntry {
                ip: "192.168.1.1".to_string(),
                hostnames: vec!["router.local".to_string()],
                comment: Some("# Router".to_string()),
            },
        ];
        let formatted = format_hosts(&entries);
        assert!(formatted.contains("127.0.0.1 localhost"));
        assert!(formatted.contains("192.168.1.1 router.local # Router"));
    }

    #[test]
    fn test_parse_and_format_roundtrip() {
        let original = "127.0.0.1 localhost\n192.168.1.1 router.local";
        let entries = parse_hosts(original).unwrap();
        let formatted = format_hosts(&entries);
        let entries2 = parse_hosts(&formatted).unwrap();
        assert_eq!(entries.len(), entries2.len());
        assert_eq!(entries[0].ip, entries2[0].ip);
        assert_eq!(entries[1].ip, entries2[1].ip);
    }
}
