 # surveilr_ensure_extension
 ## Description
 Ensures that specific SQLite extensions are loaded into the current connection.
 Dynamically loads extensions if they are not already available.
 ## Parameters
 - `ext1`: `String` - The name or path of the first extension to load.
 - `ext2`: `String` (optional) - The name or path of the second extension to load.
 ## Returns
 `bool` - Returns `true` if all extensions are successfully loaded.
 ## Version
 `1.0.0`