# Chapter 5: Internal Dependency Version Management

In the [previous chapter](04_sqlite_helper_macros_.md), we saw how helper macros simplify interacting with our SQLite database. Now, let's zoom out a bit. Our `surveilr` application isn't built entirely from scratch; it relies on other important software components developed internally, like `sqlpage` (for web interfaces) and `pgwire` (for database protocol handling). How do we keep track of *which specific versions* of these building blocks we are actually using?

## What's the Problem? Knowing Your Ingredients

Imagine baking a cake using a recipe. The recipe might call for "flour," "sugar," and "eggs." But what *kind* of flour? Which brand of sugar? Knowing the exact ingredients and their versions can be crucial if something goes wrong (was the cake too dry because of the flour type?) or if you want to bake the exact same cake again later.

Similarly, when building software like `surveilr`, knowing the precise versions of its internal dependencies (`sqlpage`, `pgwire`, etc.) is important for:

*   **Troubleshooting:** If there's a bug, knowing the versions helps identify if it's related to a specific version of a component.
*   **Compatibility:** Ensuring different parts of the system work well together.
*   **Reproducibility:** Being able to recreate the exact software environment.
*   **Information:** Simply knowing "what's inside" the application.

We need a simple way for `surveilr` to report the versions of these key internal parts.

## The Solution: A Built-in "About" Section for Components

The `common` module provides a system that acts like an internal "About" section specifically for these dependencies. It works like this:

1.  **Version File:** There's a simple text file (`surveilr_internal_dependencies_versions.json`) that lists the names and versions of the key internal dependencies used during the build. Think of this as the "ingredients list" written down.
2.  **Data Structure:** A Rust struct (`SurveilrInternalDeps`) defines how to understand the information in the file. It's like the template for reading the ingredients list.
3.  **Access Function:** A function (`internal_dependencies_versions()`) reads this information and presents it in two convenient formats:
    *   A simple, human-readable string.
    *   A structured JSON object, useful for programs or detailed logs.

This makes it easy for any part of `surveilr` (or even an administrator) to quickly check which versions of its internal components are currently running.

## How to Use It: Asking "What Versions Are We Using?"

Getting the version information is straightforward.

1.  **Import the function:** First, import the `internal_dependencies_versions` function from the `common` crate.

    ```rust
    // Import the function to get dependency versions
    use common::internal_dependencies_versions;
    ```
    *Explanation:* This line makes the `internal_dependencies_versions` function available in your code.

2.  **Call the function:** Call the function to get the version information. It returns two things at once: a formatted string and a JSON value.

    ```rust
    // Call the function to get both the string and JSON versions
    let (version_string, version_json) = internal_dependencies_versions();

    // Print the human-readable string
    println!("Internal Dependency Versions (String):\n{}", version_string);

    // Print the JSON data (using pretty-printing for readability)
    // Note: You might need to add `serde_json` to your project's dependencies
    //       and import `serde_json::to_string_pretty` to run this specific print.
    match serde_json::to_string_pretty(&version_json) {
       Ok(pretty_json) => {
           println!("\nInternal Dependency Versions (JSON):\n{}", pretty_json);
       }
       Err(_) => {
           println!("\nCould not format JSON nicely.");
           println!("{:?}", version_json); // Fallback to debug print
       }
    }
    ```
    *Explanation:*
    *   We call `internal_dependencies_versions()`. It returns a *tuple* containing two values.
    *   We use pattern matching (`let (version_string, version_json) = ...`) to assign the first value (the string) to `version_string` and the second value (the JSON object) to `version_json`.
    *   We then print both the simple string and the formatted JSON data.

    *Example Output:*

    ```text
    Internal Dependency Versions (String):
    sqlpage: v0.15.0
    udi_pgp: v1.2.3 // This line might or might not appear, depending on the build
    pgwire: v0.8.1
    rusqlite: v0.29.0
    sqlean: 0.27.1

    Internal Dependency Versions (JSON):
    {
      "pgwire": "v0.8.1",
      "rusqlite": "v0.29.0",
      "sqlean": "0.27.1",
      "sqlpage": "v0.15.0",
      "udi_pgp": "v1.2.3" // This field might or might not be present
    }
    ```
    As you can see, you get the same information in two different formats, ready to be displayed or processed further.

## How It Works Under the Hood

Let's peek behind the scenes to see how this information is retrieved.

### Non-Code Walkthrough

1.  **Compile-Time Inclusion:** When the `common` module is compiled, the Rust compiler reads the entire content of the `src/surveilr_internal_dependencies_versions.json` file and embeds it directly into the program as a string. This is done using a special Rust command called `include_str!`. The version information becomes part of the application itself.
2.  **Function Call:** Your code calls `internal_dependencies_versions()`.
3.  **Parsing:** Inside the function, the code uses a library called `serde_json` to parse the embedded JSON string (from step 1) into a structured Rust object (`SurveilrInternalDeps`).
4.  **Formatting:** The function then iterates through the fields of this Rust object.
    *   It builds a simple string by concatenating lines like `"name: version\n"`.
    *   It builds a JSON object by adding key-value pairs like `"name": "version"`.
    *   *Note:* Some versions, like `sqlean`, might be hardcoded directly in the function if they aren't part of the main JSON file but are still important internal dependencies.
5.  **Return Values:** The function returns both the constructed string and the constructed JSON object together in a tuple.

### Sequence Diagram

```mermaid
sequenceDiagram
    participant App as Your Application Code
    participant Common as common::internal_dependencies_versions()
    participant IncludeStr as Compile-Time Inclusion
    participant SerdeJson as JSON Parser (serde_json)
    participant DepsStruct as SurveilrInternalDeps

    App->>Common: Call internal_dependencies_versions()
    Common->>IncludeStr: Get embedded JSON string
    IncludeStr-->>Common: Return JSON string ("{...}")
    Common->>SerdeJson: Parse JSON string into DepsStruct
    SerdeJson-->>Common: Return populated DepsStruct instance
    Common->>DepsStruct: Access version fields (sqlpage, pgwire, etc.)
    DepsStruct-->>Common: Return version strings
    Common->>Common: Format output string
    Common->>Common: Format output JSON object
    Common-->>App: Return (output_string, output_json)
```

### Code Peek

Let's look at the relevant code pieces in `src/lib.rs`.

*   **Including the JSON file:**

    ```rust
    // At the top level of src/lib.rs
    const SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS: &str =
        include_str!("surveilr_internal_dependencies_versions.json");
    ```
    *Explanation:* The `include_str!` macro reads the content of the specified file *at compile time* and makes it available as a constant string slice (`&str`) named `SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS`.

*   **The Data Structure (`SurveilrInternalDeps`):**

    ```rust
    use serde::Deserialize; // To enable parsing from JSON

    // This struct defines the expected structure of the JSON file
    #[derive(Deserialize, Debug)] // Deserialize: Allow creating from JSON; Debug: Allow printing
    pub struct SurveilrInternalDeps {
        // Use 'rename' if the JSON key name is different from the Rust field name
        #[serde(rename = "SURVEILR_PGWIRE_VERSION")]
        pub pgwire: String,
        #[serde(rename = "SURVEILR_SQLPAGE_VERSION")]
        pub sqlpage: String,
        #[serde(rename = "SURVEILR_RUSQLITE_VERSION")]
        pub rusqlite: String,
        // 'default' makes this field optional in the JSON file
        #[serde(rename = "SURVEILR_UDI_PGP_VERSION", default)]
        pub udi_pgp: Option<String>, // Option means it might be present or absent
    }
    ```
    *Explanation:*
    *   `#[derive(Deserialize, Debug)]`: Tells Rust to automatically generate code to parse this struct from JSON (`Deserialize`) and to allow printing it for debugging (`Debug`).
    *   `#[serde(rename = "...")]`: Maps the JSON key (e.g., `"SURVEILR_PGWIRE_VERSION"`) to the Rust field name (e.g., `pgwire`).
    *   `#[serde(default)]`: Combined with `Option<String>`, this means if the `"SURVEILR_UDI_PGP_VERSION"` key is missing in the JSON, the `udi_pgp` field will be set to `None` instead of causing an error.

*   **Loading the Structure:**

    ```rust
    // Inside the SurveilrInternalDeps impl block
    impl SurveilrInternalDeps {
        pub fn load() -> Self {
            // Parse the embedded JSON string into the struct
            serde_json::from_str(SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS)
                .expect("Failed to parse surveilr_internal_dependencies_versions.json")
        }
    }
    ```
    *Explanation:* The `load` function uses `serde_json::from_str` to convert the compile-time string `SURVEILR_INTERNAL_DEPENDENCIES_VERSIONS` into an instance of the `SurveilrInternalDeps` struct. `.expect` is a simple way to handle errors here; if parsing fails, the program will stop.

*   **The `internal_dependencies_versions` Function (Simplified View):**

    ```rust
    use serde_json::{json, Value}; // For creating JSON values

    pub fn internal_dependencies_versions() -> (String, Value) {
        let deps = SurveilrInternalDeps::load(); // Load data from JSON
        let mut result_string = String::new();   // Initialize empty string
        let mut result_json = json!({});         // Initialize empty JSON object

        // Add sqlpage version
        result_string.push_str(&format!("sqlpage: {}\n", deps.sqlpage));
        result_json["sqlpage"] = json!(deps.sqlpage);

        // Add udi_pgp version ONLY if it exists (it's optional)
        if let Some(version) = deps.udi_pgp {
            result_string.push_str(&format!("udi_pgp: {}\n", version));
            result_json["udi_pgp"] = json!(version);
        }

        // Add pgwire version
        result_string.push_str(&format!("pgwire: {}\n", deps.pgwire));
        result_json["pgwire"] = json!(deps.pgwire);

        // Add rusqlite version
        result_string.push_str(&format!("rusqlite: {}\n", deps.rusqlite));
        result_json["rusqlite"] = json!(deps.rusqlite);

        // Add a hardcoded version (example: sqlean)
        let sqlean_version = "0.27.1";
        result_string.push_str(&format!("sqlean: {}\n", sqlean_version));
        result_json["sqlean"] = json!(sqlean_version);

        // Return the final string (trimmed) and JSON object
        (result_string.trim_end().to_string(), result_json)
    }
    ```
    *Explanation:* This function first loads the `deps` structure. Then, it systematically builds the `result_string` and `result_json` object by appending information for each dependency (`sqlpage`, optional `udi_pgp`, `pgwire`, `rusqlite`). It also demonstrates adding a hardcoded version (`sqlean`). Finally, it returns the completed string and JSON object as a tuple.

## Conclusion

You've now learned about the Internal Dependency Version Management system within the `common` module. This system provides a simple and reliable way to:

1.  **Store** version information for key internal components in a dedicated JSON file.
2.  **Access** this information easily using the `internal_dependencies_versions()` function.
3.  **Retrieve** the information in both human-readable string format and structured JSON format.

This capability is crucial for maintaining transparency, aiding troubleshooting, and ensuring the stability of the `surveilr` application by clearly documenting the versions of its internal building blocks.

This concludes our tutorial on the `common` module! We've covered identifying devices, formatting output, loading database extensions, simplifying database queries with macros, and managing internal dependency versions. These core utilities provide a solid foundation for the rest of the `surveilr` system.

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)