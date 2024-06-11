use std::fmt::Display;

use super::UdiPgpSshTarget;
pub mod key;

#[derive(Debug)]
pub enum SshConnection {
    ConnectionString(String),
    Parameters(UdiPgpSshTarget),
}

impl Display for SshConnection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ConnectionString(s) => write!(f, "{s}"),
            Self::Parameters(UdiPgpSshTarget {
                host, port, user, ..
            }) => {
                write!(f, "ssh://{user}@{host}")?;
                if let Some(port) = port {
                    write!(f, ":{port}")?;
                }
                Ok(())
            }
        }
    }
}

impl SshConnection {
    pub fn connection_string(&self) -> String {
        format!("{self}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_connection_string() {
        let conn_str = SshConnection::ConnectionString("ssh://prod@127.0.0.1:5432".to_string())
            .connection_string();
        assert_eq!(&conn_str, "ssh://prod@127.0.0.1:5432");

        let conn_str = SshConnection::Parameters(UdiPgpSshTarget {
            host: "127.0.0.1".to_string(),
            port: Some(5432),
            user: "prod".to_string(),
            id: "prod".to_string(),
            atc_file_path: None,
            status: None,
        });
        let conn_str = conn_str.connection_string();
        assert_eq!(&conn_str, "ssh://prod@127.0.0.1:5432");

        // Missing port.
        let conn_str = SshConnection::Parameters(UdiPgpSshTarget {
            host: "127.0.0.1".to_string(),
            port: None,
            user: "prod".to_string(),
            id: "prod".to_string(),
            atc_file_path: None,
            status: None,
        });
        let conn_str = conn_str.connection_string();
        assert_eq!(&conn_str, "ssh://prod@127.0.0.1");
    }

    #[test]
    fn parse_connection_string() {
        // Valid
        let test_cases = vec![
            (
                "user@host.com,prod",
                UdiPgpSshTarget {
                    host: "host.com".to_string(),
                    port: None,
                    user: "user".to_string(),
                    id: "prod".to_string(),
                    atc_file_path: None,
                    status: None,
                },
            ),
            (
                "user@host.com:1234,prod",
                UdiPgpSshTarget {
                    host: "host.com".to_string(),
                    port: Some(1234),
                    user: "user".to_string(),
                    id: "prod".to_string(),
                    atc_file_path: None,
                    status: None,
                },
            ),
            (
                "user@127.0.0.1:1234,prod",
                UdiPgpSshTarget {
                    host: "127.0.0.1".to_string(),
                    port: Some(1234),
                    user: "user".to_string(),
                    id: "prod".to_string(),
                    atc_file_path: None,
                    status: None,
                },
            ),
        ];
        for (s, v) in test_cases {
            let s: UdiPgpSshTarget = s.parse().unwrap();
            assert_eq!(s, v);
        }

        // Invalid
        let test_cases = vec![
            "random string",
            "user@host.com",          // doesn't start with `ssh://`
            "ssh://user_at_host.com", // missing `@`
            "ssh://@host.com",        // empty user
            "ssh://user@",            // empty address
            "ssh://user@:1234",       // empty host
            "ssh://host.com:abc",     // invalid port
        ];
        for s in test_cases {
            s.parse::<UdiPgpSshTarget>()
                .expect_err("invalid ssh connection string should error");
        }
    }
}
