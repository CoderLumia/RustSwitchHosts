use rust_switch_hosts::storage::DataManager;
use rust_switch_hosts::config::hosts_scheme::HostsScheme;
use tempfile::TempDir;
use std::fs;

#[test]
fn test_full_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let data_path = temp_dir.path().join("data.json");
    
    let manager = DataManager::with_path(data_path.clone());
    
    let create_scheme = |id: &str, name: &str, enabled: bool| -> HostsScheme {
        HostsScheme {
            id: id.to_string(),
            name: name.to_string(),
            description: None,
            content: format!("127.0.0.1 {}.local", id),
            enabled,
            order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    };
    
    let scheme1 = create_scheme("scheme-1", "Local Development", true);
    let scheme2 = create_scheme("scheme-2", "Staging", false);
    let scheme3 = create_scheme("scheme-3", "Production", false);
    
    manager.save_schemes(&[scheme1.clone(), scheme2.clone(), scheme3.clone()]).unwrap();
    
    let schemes = manager.load_schemes().unwrap();
    assert_eq!(schemes.len(), 3);
    
    let mut updated_scheme1 = scheme1.clone();
    updated_scheme1.content = "127.0.0.1 dev.local\n127.0.0.1 api.local".to_string();
    updated_scheme1.updated_at = chrono::Utc::now();
    
    let updated_schemes = vec![
        updated_scheme1,
        scheme2.clone(),
        scheme3.clone(),
    ];
    
    manager.save_schemes(&updated_schemes).unwrap();
    
    let loaded = manager.load_schemes().unwrap();
    let scheme1_loaded = loaded.iter().find(|s| s.id == "scheme-1").unwrap();
    assert_eq!(scheme1_loaded.content.lines().count(), 2);
    
    let schemes_after_removal: Vec<HostsScheme> = loaded
        .into_iter()
        .filter(|s| s.id != "scheme-2")
        .collect();
    
    manager.save_schemes(&schemes_after_removal).unwrap();
    
    let final_schemes = manager.load_schemes().unwrap();
    assert_eq!(final_schemes.len(), 2);
    assert!(!final_schemes.iter().any(|s| s.id == "scheme-2"));
}

#[test]
fn test_scheme_toggle_workflow() {
    let temp_dir = TempDir::new().unwrap();
    let data_path = temp_dir.path().join("data.json");
    
    let manager = DataManager::with_path(data_path.clone());
    
    let create_scheme = |id: &str, name: &str| -> HostsScheme {
        HostsScheme {
            id: id.to_string(),
            name: name.to_string(),
            description: None,
            content: format!("127.0.0.1 {}.local", id),
            enabled: false,
            order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    };
    
    let schemes = vec![
        create_scheme("scheme-1", "Scheme 1"),
        create_scheme("scheme-2", "Scheme 2"),
        create_scheme("scheme-3", "Scheme 3"),
    ];
    
    manager.save_schemes(&schemes).unwrap();
    
    let loaded = manager.load_schemes().unwrap();
    assert_eq!(loaded.iter().filter(|s| s.enabled).count(), 0);
    
    let mut toggled_schemes = loaded;
    toggled_schemes[0].enabled = true;
    toggled_schemes[2].enabled = true;
    
    manager.save_schemes(&toggled_schemes).unwrap();
    
    let final_schemes = manager.load_schemes().unwrap();
    assert_eq!(final_schemes.iter().filter(|s| s.enabled).count(), 2);
    assert!(final_schemes[0].enabled);
    assert!(!final_schemes[1].enabled);
    assert!(final_schemes[2].enabled);
}

#[test]
fn test_persistence_across_instances() {
    let temp_dir = TempDir::new().unwrap();
    let data_path = temp_dir.path().join("data.json");
    
    let manager1 = DataManager::with_path(data_path.clone());
    
    let scheme = HostsScheme {
        id: "persistent-scheme".to_string(),
        name: "Persistent Scheme".to_string(),
        description: None,
        content: "127.0.0.1 persistent.local".to_string(),
        enabled: true,
        order: 0,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };
    
    manager1.save_schemes(&[scheme]).unwrap();
    
    let manager2 = DataManager::with_path(data_path.clone());
    
    let loaded = manager2.load_schemes().unwrap();
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].name, "Persistent Scheme");
}

#[test]
fn test_data_file_format() {
    let temp_dir = TempDir::new().unwrap();
    let data_path = temp_dir.path().join("data.json");
    
    let manager = DataManager::with_path(data_path.clone());
    
    let schemes = vec![
        HostsScheme {
            id: "scheme-1".to_string(),
            name: "Test Scheme".to_string(),
            description: None,
            content: "127.0.0.1 test.local".to_string(),
            enabled: true,
            order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
    ];
    
    manager.save_schemes(&schemes).unwrap();
    
    let content = fs::read_to_string(&data_path).unwrap();
    
    assert!(content.contains("\"version\""));
    assert!(content.contains("\"schemes\""));
    assert!(content.contains("\"active_scheme_ids\""));
    assert!(content.contains("Test Scheme"));
}

#[test]
fn test_concurrent_operations() {
    let temp_dir = TempDir::new().unwrap();
    let data_path = temp_dir.path().join("data.json");
    
    let manager = DataManager::with_path(data_path.clone());
    
    let create_scheme = |i: usize| -> HostsScheme {
        HostsScheme {
            id: format!("scheme-{}", i),
            name: format!("Scheme {}", i),
            description: None,
            content: format!("127.0.0.1 scheme{}.local", i),
            enabled: i % 2 == 0,
            order: 0,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    };
    
    let schemes: Vec<HostsScheme> = (0..10).map(create_scheme).collect();
    manager.save_schemes(&schemes).unwrap();
    
    let loaded = manager.load_schemes().unwrap();
    assert_eq!(loaded.len(), 10);
    
    let modified: Vec<HostsScheme> = loaded
        .into_iter()
        .map(|mut s| {
            s.name = format!("Updated {}", s.name);
            s
        })
        .collect();
    
    manager.save_schemes(&modified).unwrap();
    
    let final_loaded = manager.load_schemes().unwrap();
    assert!(final_loaded.iter().all(|s| s.name.starts_with("Updated")));
}
