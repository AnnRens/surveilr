# Chapter 2: Output Formatting Utilities

In the [previous chapter](01_device_information___device__struct____device__singleton__.md), we learned how our software can identify the computer it's running on using the `DEVICE` singleton. That's great for knowing *where* the information comes from, but what about making the information itself easy to read?

Imagine our software collects data, like CPU usage per application, or maybe a list of files in a directory. Just printing lines of text can quickly become messy and hard to understand.

## What's the Problem?

How do we present data clearly in a text format? If you have rows and columns of information, just printing them one after another isn't very helpful. Similarly, if you need to use some text (maybe user input) as a name for something technical, like a database table, you need to make sure that name follows the rules (no spaces, no weird characters!).

This chapter introduces tools from the `common` module that act like styling tools for text, helping us solve these problems.

## The Solutions: Pretty Tables and Safe Names

The `common` module provides utilities for two main formatting tasks:

1.  **Generating Text Tables:** A function that takes your data (headers and rows) and turns it into a nicely formatted table made of text characters (like `|`, `-`, `+`). This is perfect for displaying structured data in logs or on the command line. Think of it like creating a simple spreadsheet table, but using only text.
2.  **Creating Safe SQL Identifiers:** A function that takes any piece of text and converts it into a "safe" format that can be used as a name for things in SQL databases (like table names or column names). It removes or replaces problematic characters and ensures the name follows common SQL naming rules. Think of it like creating a valid, simple filename from a complex document title.

Let's see how to use these tools!

## How to Use It: Making Text Readable

### 1. Creating Neat Tables

Let's say we have some data about users: their ID, name, and email. We want to display this in a clear table format.

1.  **Import the Function:** First, we need to import the `as_ascii_table` function from the `common::format` module.

    ```rust
    // Import the table formatting function
    use common::format::as_ascii_table;
    ```
    *Explanation:* This line makes the `as_ascii_table` function available in our code.

2.  **Prepare Your Data:** You need your data organized as headers (the column titles) and rows (the actual data).

    ```rust
    // Define the table headers (column titles)
    let headers = vec!["ID", "Username", "Email"];

    // Define the rows of data
    let rows = vec![
        vec!["1", "alice", "alice@example.com"],
        vec!["2", "bob", "bob@example.com"],
        vec!["3", "charlie", "charlie@example.com"],
    ];
    ```
    *Explanation:* We create two variables: `headers` holds a list of strings for the column titles, and `rows` holds a list of lists, where each inner list represents one row of data.

3.  **Generate the Table:** Now, call `as_ascii_table` with your headers and rows.

    ```rust
    // Generate the formatted table string
    let table_string = as_ascii_table(headers, rows);

    // Print the result
    println!("User Data:\n{}", table_string);
    ```
    *Explanation:* We pass our `headers` and `rows` to `as_ascii_table`. It returns a single `String` containing the fully formatted table. We then print this string.

    *Example Output:*

    ```text
    User Data:
    ╭────┬──────────┬───────────────────────╮
    │ ID │ Username │ Email                 │
    ╞════╪══════════╪═══════════════════════╡
    │ 1  │ alice    │ alice@example.com     │
    ├╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
    │ 2  │ bob      │ bob@example.com       │
    ├╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌┼╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌╌┤
    │ 3  │ charlie  │ charlie@example.com   │
    ╰────┴──────────┴───────────────────────╯
    ```
    Isn't that much clearer than just printing the lines one by one?

### 2. Creating Safe SQL Names

Imagine you want to create a database table based on user input, maybe a project name like "My Project! (Alpha)". You can't use that directly as a table name in SQL. Let's clean it up.

1.  **Import the Function:** Import the `to_sql_friendly_identifier` function.

    ```rust
    // Import the SQL identifier conversion function
    use common::format::to_sql_friendly_identifier;
    ```

2.  **Convert the Text:** Call the function with the input string.

    ```rust
    let user_input = "My Project! (Alpha)";
    let table_name = to_sql_friendly_identifier(user_input);
    println!("Original: '{}'\nSQL-safe: '{}'", user_input, table_name);

    let another_input = "2024 Report";
    let column_name = to_sql_friendly_identifier(another_input);
    println!("Original: '{}'\nSQL-safe: '{}'", another_input, column_name);
    ```
    *Explanation:* We pass the potentially "unsafe" strings to `to_sql_friendly_identifier`. It returns a cleaned-up version suitable for SQL.

    *Example Output:*
    ```text
    Original: 'My Project! (Alpha)'
    SQL-safe: 'my_project_alpha'
    Original: '2024 Report'
    SQL-safe: '_2024_report'
    ```
    Notice how spaces and special characters (`!`, `(`, `)`) were replaced with underscores (`_`), everything was converted to lowercase, and the name starting with a number (`2024`) had an underscore added at the beginning.

## How It Works Under the Hood

Let's peek behind the curtain to see how these functions work.

### Making Tables (Simplified)

The `as_ascii_table` function doesn't draw the table itself from scratch. It uses another specialized Rust library called `comfy-table`.

1.  **Input:** You provide the headers and rows.
2.  **Setup:** `as_ascii_table` creates a new `Table` object from `comfy-table`.
3.  **Styling:** It tells `comfy-table` how the table should look using predefined styles (`UTF8_FULL_CONDENSED` for compact lines, `UTF8_ROUND_CORNERS` for rounded corners). It also sets the headers.
4.  **Adding Data:** It adds all your rows to the `comfy-table` object.
5.  **Calculation & Drawing:** `comfy-table` then does the hard work: it calculates the required width for each column based on the content, figures out where all the lines (`|`, `-`, `+`, etc.) should go, and draws the table.
6.  **Output:** Finally, `as_ascii_table` asks `comfy-table` for the final result as a single text `String`.

Here's a simplified diagram:

```mermaid
sequenceDiagram
    participant App as Your Application Code
    participant Format as common::format
    participant ComfyTable as comfy_table Library

    App->>Format: Call as_ascii_table(headers, rows)
    Format->>ComfyTable: Create Table object
    Format->>ComfyTable: Set style (presets, modifiers)
    Format->>ComfyTable: Set headers
    Format->>ComfyTable: Add rows
    Format->>ComfyTable: Request final string (.to_string())
    ComfyTable->>ComfyTable: Calculate column widths
    ComfyTable->>ComfyTable: Draw table structure & content
    ComfyTable-->>Format: Return formatted table String
    Format-->>App: Return formatted table String
```

*   **Code Peek (`src/format.rs` - Simplified `as_ascii_table`):**

    ```rust
    // Import items from the comfy_table library
    use comfy_table::modifiers::UTF8_ROUND_CORNERS;
    use comfy_table::presets::UTF8_FULL_CONDENSED;
    use comfy_table::*; // Import Table, ContentArrangement, etc.
    use std::fmt::Display; // Needed for generics

    // Function definition (simplified generics)
    pub fn as_ascii_table<T, U>(headers: T, rows: U) -> String
    where
        T: IntoIterator, T::Item: Display, // Headers are displayable items
        U: IntoIterator, // Rows is an iterator of items (which are iterators themselves)
        // ... (more detailed generic bounds omitted for simplicity)
    {
        // 1. Create a new table object
        let mut table = Table::new();

        // 2. Apply styling and set headers
        table
            .load_preset(UTF8_FULL_CONDENSED) // Use a predefined compact style
            .apply_modifier(UTF8_ROUND_CORNERS) // Make corners rounded
            .set_content_arrangement(ContentArrangement::Dynamic) // Auto-adjust width
            .set_header(headers); // Add the column titles

        // 3. Add the data rows
        table.add_rows(rows);

        // 4. Get the final table as a string
        table.to_string()
    }
    ```
    *Explanation:* The code directly translates the steps: create a table, set its style and headers, add the data, and convert it to a string using `comfy-table`'s methods.

### Making SQL Identifiers Safe (Simplified)

The `to_sql_friendly_identifier` function uses another powerful tool: Regular Expressions (often called "regex"). A regex is like a pattern for finding text.

1.  **Input:** You provide the string you want to clean up.
2.  **Define Pattern:** The function defines a regex pattern: `[^a-zA-Z0-9_]+`. This pattern means "find one or more characters that are *not* (`^`) a lowercase letter (`a-z`), an uppercase letter (`A-Z`), a digit (`0-9`), or an underscore (`_`)."
3.  **Replace:** It uses this pattern to find all matches in your input string and replaces them with a single underscore `_`.
4.  **Lowercase:** The entire result is converted to lowercase.
5.  **Check Start:** It checks if the resulting string starts with a digit (0-9).
6.  **Prepend Underscore (If Needed):** If it *does* start with a digit, it adds an underscore `_` to the very beginning.
7.  **Output:** The final, cleaned-up string is returned.

*   **Code Peek (`src/format.rs` - `to_sql_friendly_identifier`):**

    ```rust
    // Import the regex library
    use regex::Regex;

    pub fn to_sql_friendly_identifier(input: &str) -> String {
        // 1. Define the regex pattern to find unwanted characters
        //    unwrap() is used here for simplicity; real code might handle errors.
        let re = Regex::new(r"[^a-zA-Z0-9_]+").unwrap();

        // 2. Replace all matches of the pattern with "_" and convert to lowercase
        let result = re.replace_all(input, "_").to_lowercase();

        // 3. Check if the result starts with a digit
        if let Some(c) = result.chars().next() { // Get the first character, if any
            if c.is_ascii_digit() { // Check if it's 0-9
                // 4. If it starts with a digit, prepend "_"
                return format!("_{}", result);
            }
        }

        // 5. Otherwise, return the result as is (converted to String)
        result.to_string()
    }
    ```
    *Explanation:* This code uses the `regex` crate to perform the find-and-replace operation. It then handles the lowercase conversion and the special case where the identifier might start with a number.

## Conclusion

You've now learned about the output formatting utilities in the `common` module. These tools help make data presentation cleaner and safer:

1.  `as_ascii_table`: Creates easy-to-read text tables from your data, perfect for console output or logs.
2.  `to_sql_friendly_identifier`: Converts arbitrary text into a safe format suitable for use as names (identifiers) in SQL databases.

These utilities are essential for displaying information clearly and interacting reliably with other systems like databases.

In the next chapter, we'll dive into how the `surveilr` system interacts with SQLite databases, specifically focusing on how it can load extensions dynamically.

**Next:** [Chapter 3: SQLite Dynamic Extension Loading](03_sqlite_dynamic_extension_loading_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)