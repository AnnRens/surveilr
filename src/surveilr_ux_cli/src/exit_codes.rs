/// Standard exit codes for surveilr CLI to make it agent-friendly.
///
/// AI agents can check exit codes to determine what went wrong and how to recover,
/// instead of parsing error messages.
///
/// # Exit Code Reference
///
/// - `0` - Success
/// - `1` - General error (catch-all for unclassified errors)
/// - `2` - Invalid arguments or command usage error
/// - `3` - Resource not found (file, directory, database, etc.)
/// - `4` - Permission denied or insufficient privileges
/// - `5` - Database operation failed
/// - `6` - Network operation failed
/// - `64` - Configuration error
/// - `65` - Data format error (invalid JSON, CSV, etc.)
/// - `66` - I/O error (read/write failures)
/// - `78` - Invalid state or precondition not met

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i32)]
pub enum ExitCode {
    /// Success - command completed without errors
    #[default]
    Success = 0,

    /// General error - unclassified error condition
    GeneralError = 1,

    /// Invalid arguments or command usage error
    /// Example: Missing required argument, invalid flag combination
    UsageError = 2,

    /// Resource not found
    /// Example: File doesn't exist, database not found, path invalid
    NotFound = 3,

    /// Permission denied or insufficient privileges
    /// Example: Cannot read file, cannot write to directory
    PermissionDenied = 4,

    /// Database operation failed
    /// Example: SQL error, connection failed, schema mismatch
    DatabaseError = 5,

    /// Network operation failed
    /// Example: HTTP request failed, connection timeout
    NetworkError = 6,

    /// Configuration error
    /// Example: Invalid config file, missing required configuration
    ConfigError = 64,

    /// Data format error
    /// Example: Invalid JSON, malformed CSV, unparseable data
    DataFormatError = 65,

    /// I/O error
    /// Example: Read failure, write failure, disk full
    IoError = 66,

    /// Invalid state or precondition not met
    /// Example: Database not initialized, service not running
    InvalidState = 78,
}

impl ExitCode {
    /// Get the numeric exit code value
    pub fn code(self) -> i32 {
        self as i32
    }

    /// Convert from an i32 to ExitCode
    pub fn from_code(code: i32) -> Option<Self> {
        match code {
            0 => Some(ExitCode::Success),
            1 => Some(ExitCode::GeneralError),
            2 => Some(ExitCode::UsageError),
            3 => Some(ExitCode::NotFound),
            4 => Some(ExitCode::PermissionDenied),
            5 => Some(ExitCode::DatabaseError),
            6 => Some(ExitCode::NetworkError),
            64 => Some(ExitCode::ConfigError),
            65 => Some(ExitCode::DataFormatError),
            66 => Some(ExitCode::IoError),
            78 => Some(ExitCode::InvalidState),
            _ => None,
        }
    }

    /// Get a human-readable description of the exit code
    pub fn description(self) -> &'static str {
        match self {
            ExitCode::Success => "Success",
            ExitCode::GeneralError => "General error",
            ExitCode::UsageError => "Invalid arguments or command usage",
            ExitCode::NotFound => "Resource not found",
            ExitCode::PermissionDenied => "Permission denied",
            ExitCode::DatabaseError => "Database operation failed",
            ExitCode::NetworkError => "Network operation failed",
            ExitCode::ConfigError => "Configuration error",
            ExitCode::DataFormatError => "Data format error",
            ExitCode::IoError => "I/O error",
            ExitCode::InvalidState => "Invalid state or precondition not met",
        }
    }
}

impl std::fmt::Display for ExitCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} (exit code {})", self.description(), self.code())
    }
}

/// Extension trait for anyhow::Error to classify errors into exit codes
pub trait ErrorExt {
    /// Determine the appropriate exit code for this error
    fn exit_code(&self) -> ExitCode;
}

impl ErrorExt for anyhow::Error {
    fn exit_code(&self) -> ExitCode {
        // Try to downcast to specific error types and map to exit codes
        let error_string = format!("{:?}", self);
        let error_lower = error_string.to_lowercase();

        // Check for specific error patterns
        // IMPORTANT: Check more specific errors before generic ones

        if error_lower.contains("no such file")
            || error_lower.contains("not found")
            || error_lower.contains("does not exist") {
            return ExitCode::NotFound;
        }

        if error_lower.contains("permission denied")
            || error_lower.contains("access denied")
            || error_lower.contains("insufficient") {
            return ExitCode::PermissionDenied;
        }

        // Check I/O errors BEFORE database errors
        // (disk full, write failures should be classified as I/O errors, not database errors)
        if error_lower.contains("io error")
            || error_lower.contains("disk full")
            || error_lower.contains("no space left")
            || error_lower.contains("read error")
            || error_lower.contains("write error")
            || error_lower.contains("write failed")
            || error_lower.contains("read failed")
            || error_lower.contains("unable to open database file")
            || error_lower.contains("error code 14") // SQLITE_CANTOPEN
            || error_lower.contains("error code 10") // SQLITE_IOERR
            || error_lower.contains("error code 11") { // SQLITE_CORRUPT (I/O related)
            return ExitCode::IoError;
        }

        // Check usage errors BEFORE database errors
        // (error messages may contain "sql" in flag names but should be classified as usage errors)
        if error_lower.contains("invalid argument")
            || error_lower.contains("usage")
            || error_lower.contains("required")
            || error_lower.contains("requires") {
            return ExitCode::UsageError;
        }

        // Check data format errors BEFORE database errors
        // (CSV errors may contain "SQL" but should be classified as format errors)
        if error_lower.contains("parse")
            || error_lower.contains("invalid json")
            || error_lower.contains("invalid csv")
            || error_lower.contains("csv")
            || error_lower.contains("malformed")
            || error_lower.contains("column")
            || error_lower.contains("schema mismatch") {
            return ExitCode::DataFormatError;
        }

        if error_lower.contains("database")
            || error_lower.contains("sqlite")
            || error_lower.contains("sql") {
            return ExitCode::DatabaseError;
        }

        if error_lower.contains("network")
            || error_lower.contains("connection")
            || error_lower.contains("timeout")
            || error_lower.contains("http") {
            return ExitCode::NetworkError;
        }

        if error_lower.contains("config") {
            return ExitCode::ConfigError;
        }

        // Check for std::io::Error
        if let Some(io_err) = self.downcast_ref::<std::io::Error>() {
            return match io_err.kind() {
                std::io::ErrorKind::NotFound => ExitCode::NotFound,
                std::io::ErrorKind::PermissionDenied => ExitCode::PermissionDenied,
                _ => ExitCode::IoError,
            };
        }

        // Default to general error
        ExitCode::GeneralError
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_exit_code_values() {
        assert_eq!(ExitCode::Success.code(), 0);
        assert_eq!(ExitCode::GeneralError.code(), 1);
        assert_eq!(ExitCode::UsageError.code(), 2);
        assert_eq!(ExitCode::NotFound.code(), 3);
    }

    #[test]
    fn test_exit_code_from_code() {
        assert_eq!(ExitCode::from_code(0), Some(ExitCode::Success));
        assert_eq!(ExitCode::from_code(3), Some(ExitCode::NotFound));
        assert_eq!(ExitCode::from_code(999), None);
    }

    #[test]
    fn test_error_classification() {
        let not_found_err = anyhow::anyhow!("No such file or directory");
        assert_eq!(not_found_err.exit_code(), ExitCode::NotFound);

        let perm_err = anyhow::anyhow!("Permission denied");
        assert_eq!(perm_err.exit_code(), ExitCode::PermissionDenied);

        let db_err = anyhow::anyhow!("Database error: connection failed");
        assert_eq!(db_err.exit_code(), ExitCode::DatabaseError);
    }
}
