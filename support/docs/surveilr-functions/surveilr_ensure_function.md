 # surveilr_ensure_function
 ## Description
 Ensures that specific SQLite functions are registered and returns error messages if not found.
 ## Parameters
 - `func1`: `String` - The name of the first function to check.
 - `msg1`: `String` - The error message if `func1` is not found.
 - `func2`: `String` (optional) - The name of the second function to check.
 - `msg2`: `String` (optional) - The error message if `func2` is not found.
 ## Returns
 `bool` - Returns `true` if all functions are present, otherwise throws an error.
 ## Version
 `1.0.0`