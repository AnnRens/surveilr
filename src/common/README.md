# Common Module

The `common` module serves as the foundation layer for the Resource Surveillance (`surveilr`) system. It provides core utilities, abstractions, and helper functions used throughout the entire application.

## Overview

This module implements several critical functionalities:

1. **Device identification and system information** - Unified interface for device details
2. **SQLite extensions and helpers** - Utilities for database operations
3. **Version management** - Tracking of internal dependency versions 
4. **Cross-platform support** - Abstraction over OS-specific implementations

## Core Components

### Device Management

The `Device` struct represents a system device with a name and optional boundary:

```rust
pub struct Device {
    pub name: String,
    pub boundary: Option<String>,
}
```

A global singleton `DEVICE` is initialized once and used throughout the application:

```rust
lazy_static! {
    pub static ref DEVICE: Device = Device::new(None);
}
```

Key capabilities:
- Obtaining device hostname
- Generating system information in JSON format
- Setting device boundaries for categorization

### SQLite Helpers

The module provides several macros to simplify SQLite database operations:

- `execute_sql!` - For executing non-query SQL commands with type-safe parameters
- `execute_sql_no_args!` - For executing non-query SQL commands without parameters
- `execute_sql_batch!` - For executing multiple SQL statements in batch
- `query_sql_single!` - For executing queries that return a single row
- `query_sql_multiple!` - For executing queries that return multiple rows

These macros enable a consistent, type-safe approach to database operations across the codebase.

### Dependency Version Management

The module manages internal dependency versions through:

- The `SurveilrInternalDeps` struct which tracks version information
- The `internal_dependencies_versions()` function which returns formatted version info
- Support for both string and JSON format output

### Dynamic Extension Loading

The `fetch_dynamic_extensions()` function handles SQLite dynamic extension loading with the following features:

- Cross-platform extension discovery (Windows, macOS, Linux)
- Support for custom extension directories
- Deduplication of extension paths

## Usage Examples

### Device Information

```rust
use common::DEVICE;

// Get device name
let device_name = DEVICE.name();
println!("Device name: {}", device_name);

// Get system information as JSON
let system_info = DEVICE.state_sysinfo_json();
println!("System info: {}", system_info);
```

### SQLite Helper Macros

```rust
use rusqlite::Connection;
use common::execute_sql;

// Define a function to insert data with the macro
execute_sql!(
    insert_user, 
    "INSERT INTO users (name, age) VALUES (?, ?)", 
    name: &str, 
    age: i32
);

// Use the generated function
fn example_usage(conn: &Connection) -> Result<(), rusqlite::Error> {
    insert_user(conn, "John Doe", 30)?;
    Ok(())
}
```

### Version Information

```rust
use common::internal_dependencies_versions;

// Get version information as string and JSON
let (version_string, version_json) = internal_dependencies_versions();
println!("Versions:\n{}", version_string);
```

## Integration with Other Modules

The common module is used by virtually all other modules in the system:

- **resource** uses device information for resource attribution
- **resource_serde** relies on SQLite helpers for database operations
- **surveilr_ux_cli** uses version information for reporting
- All modules benefit from the standardized approach to database operations

## Technical Details

### Dependencies

The module has several key dependencies:

- `sysinfo` - For system information gathering
- `hostname` - For device name detection
- `rusqlite` - For SQLite database operations
- `lazy_static` - For singleton initialization
- `serde_json` - For JSON serialization

### Cross-Platform Considerations

The module handles platform-specific behavior:

- Extension loading adapts to the host OS (`.dll`, `.so`, or `.dylib`)
- System information gathering is platform-agnostic through `sysinfo`

### Thread Safety

The `DEVICE` singleton is thread-safe through the use of `lazy_static`.