pub fn validate_ipv4(ip: &str) -> bool {
    let parts: Vec<&str> = ip.split('.').collect();
    if parts.len() != 4 {
        return false;
    }

    for part in parts {
        if part.parse::<u8>().is_err() {
            return false;
        }
    }

    true
}

pub fn validate_ipv6(ip: &str) -> bool {
    if ip.contains('.') {
        return false;
    }

    let parts: Vec<&str> = ip.split(':').collect();
    if parts.len() < 3 || parts.len() > 8 {
        return false;
    }

    for part in parts {
        if part.is_empty() {
            continue;
        }
        if part.len() > 4 {
            return false;
        }
        if !part.chars().all(|c| c.is_ascii_hexdigit()) {
            return false;
        }
    }

    true
}

pub fn validate_hostname(hostname: &str) -> bool {
    if hostname.is_empty() || hostname.len() > 253 {
        return false;
    }

    let labels: Vec<&str> = hostname.split('.').collect();
    if labels.is_empty() {
        return false;
    }

    for label in labels {
        if label.is_empty() || label.len() > 63 {
            return false;
        }

        if !label.chars().all(|c| {
            c.is_alphanumeric() || c == '-' || c == '_'
        }) {
            return false;
        }

        if label.starts_with('-') || label.ends_with('-') {
            return false;
        }
    }

    true
}

pub fn validate_hosts_entry(entry: &super::parser::HostsEntry) -> Result<(), String> {
    if !validate_ipv4(&entry.ip) && !validate_ipv6(&entry.ip) {
        return Err(format!("Invalid IP address: {}", entry.ip));
    }

    for hostname in &entry.hostnames {
        if !validate_hostname(hostname) {
            return Err(format!("Invalid hostname: {}", hostname));
        }
    }

    Ok(())
}
