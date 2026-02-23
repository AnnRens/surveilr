use serde_json::json;
use sysinfo::System;

#[derive(Debug, PartialEq)]
pub struct Device {
    pub name: String,
    pub boundary: Option<String>,
}

impl Device {
    pub fn new(boundary: Option<String>) -> Device {
        // Check SURVEILR_DEVICE_NAME environment variable first
        // This allows explicit device naming in Docker containers and production environments
        let name = std::env::var("SURVEILR_DEVICE_NAME")
            .ok()
            .and_then(|s| if s.trim().is_empty() { None } else { Some(s) })
            .unwrap_or_else(|| {
                // Fall back to hostname if env var not set
                hostname::get()
                    .map(|os_str| {
                        os_str
                            .into_string()
                            .unwrap_or_else(|_| "unknown".to_owned())
                    })
                    .unwrap_or_else(|_| "unknown".to_owned())
            });

        Device { name, boundary }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn state_json(&self) -> String {
        // TODO: support other states (meaning devices with multiple "versions")
        serde_json::to_string_pretty(&json!("SINGLETON")).unwrap()
    }

    pub fn state_sysinfo_json(&self) -> String {
        let mut sys = System::new_all();
        sys.refresh_all();

        serde_json::to_string_pretty(&sys).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::Device;

    #[test]
    fn test_device() {
        let name = hostname::get().unwrap().into_string().unwrap();
        let boundary = Some("boundary".to_string());
        let expected = Device {
            name,
            boundary: boundary.clone(),
        };
        let actual = Device::new(boundary);

        assert_eq!(actual, expected);
    }

    #[test]
    fn test_state_info() {
        let device = Device::new(None);
        let info = device.state_json();
        assert_eq!(
            info,
            serde_json::to_string_pretty("SINGLETON").expect("failed to convert to pretty string")
        );
    }
}
