# Chapter 1: Device Information (`Device` struct / `DEVICE` singleton)

Welcome to the `common` module tutorial! This module provides essential tools used across the entire Resource Surveillance (`surveilr`) system.

Imagine you have software running on many different computers. How does the software know *which* computer it's currently on? How can it get basic details about that computer? This is where our first concept comes in!

## What's the Problem?

Think about needing to track resource usage (like CPU or memory) on several servers. You need a way to label the information coming from each server. If Server A sends its CPU usage, you need to know it came from "Server A," not Server B.

This chapter introduces how the `common` module helps identify the specific computer (or "device") the software is running on.

## The Solution: An ID Card for Your Computer

The `common` module provides a digital "ID card" for the computer it's running on. This ID card comes in two parts:

1.  **`Device` Struct:** This is like the template or structure for the ID card. It defines *what* information is stored. For us, it primarily holds the computer's name (its "hostname") and optionally a "boundary" name, which can be used to group similar devices (like all servers in the "production" boundary).
2.  **`DEVICE` Singleton:** This is the *actual*, filled-out ID card for the specific computer the code is running on right now. The cool part is that there's only *one* instance of this ID card created automatically (`singleton` means there's only one). It's stored in a globally accessible place called `DEVICE`. Any part of our application can easily ask this `DEVICE` instance, "Hey, what's the name of the computer we're on?"

## How to Use It: Asking "Who Am I?"

Let's see how simple it is to get the computer's name.

1.  **Import `DEVICE`:** First, you need to tell your Rust code you want to use the shared `DEVICE` instance from the `common` crate.

    ```rust
    // Import the global DEVICE instance
    use common::DEVICE;
    ```

    *Explanation:* This line makes the `DEVICE` "ID card" available in your current code file.

2.  **Get the Name:** Now, you can ask `DEVICE` for the computer's name.

    ```rust
    // Get the device name
    let computer_name = DEVICE.name();

    // Print the name
    println!("This software is running on: {}", computer_name);
    ```

    *Explanation:* We call the `.name()` method on our `DEVICE` instance. This method returns the computer's hostname (its network name). The `println!` macro then displays this name.

    *Example Output (will vary based on your computer):*
    ```
    This software is running on: my-laptop
    ```
    or
    ```
    This software is running on: web-server-01
    ```

## Getting More Details: System Information

Besides just the name, `DEVICE` can also provide more detailed system information, like CPU details, memory usage, disk information, etc. It fetches this information and formats it nicely as JSON (a common text format for data).

```rust
use common::DEVICE; // Make sure DEVICE is imported

// Get detailed system information as a JSON string
let system_info_json = DEVICE.state_sysinfo_json();

// Print the JSON string
println!("System Information:\n{}", system_info_json);
```

*Explanation:* We call the `.state_sysinfo_json()` method on `DEVICE`. This gathers lots of system details and converts them into a structured JSON string.

*Example Output (simplified snippet):*
```json
System Information:
{
  "hostname": "my-laptop",
  "kernel_version": "...",
  "os_version": "...",
  "cpus": [
    {
      "name": "cpu0",
      "frequency": 3000,
      "cpu_usage": 10.5,
      "vendor_id": "GenuineIntel",
      "brand": "Intel(R) Core(TM) i7-..."
    }
    // ... more CPUs ...
  ],
  "total_memory": 16777216, // in KB
  "used_memory": 8388608, // in KB
  // ... disks, network, components, etc. ...
}
```
*Note:* This JSON output contains a lot of useful information about the hardware and operating system, gathered using a library called `sysinfo`.

## How It Works Under the Hood (Simplified)

You might wonder, "How is this `DEVICE` created? And how does it know the computer's name?"

1.  **Lazy Creation:** The `DEVICE` instance isn't created immediately when the program starts. Instead, it's created *the very first time* any part of the code tries to access it. This is done using a technique called `lazy_static!`. Think of it like a light switch – the light (our `DEVICE` instance) only turns on when you flip the switch (access `DEVICE` for the first time). After that, it stays on and everyone uses the same light.

2.  **Finding the Name:** When `DEVICE` is created for the first time, it calls the `Device::new()` function. Inside `Device::new()`, the code asks the operating system for the computer's hostname using the `hostname` crate. If it can't find a name, it defaults to "unknown".

3.  **Storing the Info:** The found hostname (and the optional boundary, if provided) are stored inside the newly created `Device` struct.

4.  **Sharing:** This single `Device` instance is then stored in the static `DEVICE` variable, ready to be used by anyone who imports it.

Here's a simplified diagram showing the first time `DEVICE` is used:

```mermaid
sequenceDiagram
    participant App as Your Application Code
    participant DEVICE as Global DEVICE Instance
    participant lazy_static as Initialization Helper
    participant Device_new as Device::new() Function
    participant OS as Operating System

    App->>DEVICE: Access .name() (first time)
    DEVICE->>lazy_static: Needs initialization
    lazy_static->>Device_new: Create a new Device
    Device_new->>OS: Get hostname
    OS-->>Device_new: Return hostname ("my-laptop")
    Device_new-->>lazy_static: Return created Device{ name: "my-laptop", boundary: None }
    lazy_static-->>DEVICE: Store the instance
    DEVICE-->>App: Return name ("my-laptop")

    Note right of App: Subsequent calls to DEVICE.name()<br/>will directly return the stored name.
```

### Code Peek

Let's look at simplified versions of the relevant code:

*   **`src/device.rs` - The `Device` struct:**

    ```rust
    // Defines the structure for device information
    #[derive(Debug)] // Allows printing for debugging
    pub struct Device {
        pub name: String,       // The computer's hostname
        pub boundary: Option<String>, // Optional grouping name
    }
    ```
    *Explanation:* This defines our "ID card" template with a `name` field (always a `String`) and an optional `boundary` field.

*   **`src/device.rs` - Creating a `Device`:**

    ```rust
    // Function to create a new Device instance
    impl Device {
        pub fn new(boundary: Option<String>) -> Device {
            // Ask the 'hostname' crate for the computer's name
            let name = hostname::get()
                // Convert the OS-specific name to a Rust String
                .map(|os_str| os_str.into_string().unwrap_or("unknown".to_owned()))
                // If getting the hostname failed, use "unknown"
                .unwrap_or("unknown".to_owned());

            // Create and return the Device struct
            Device { name, boundary }
        }

        // Function to return the stored name
        pub fn name(&self) -> &str {
            &self.name
        }

        // Function to get system info (simplified view)
        pub fn state_sysinfo_json(&self) -> String {
            let mut sys = sysinfo::System::new_all(); // Create sysinfo object
            sys.refresh_all(); // Get latest system data
            serde_json::to_string_pretty(&sys).unwrap() // Format as JSON
        }
    }
    ```
    *Explanation:* The `new` function uses the `hostname` crate to get the name. The `name` method simply returns the stored name. `state_sysinfo_json` uses the `sysinfo` crate to gather detailed system stats and `serde_json` to format it.

*   **`src/lib.rs` - Creating the `DEVICE` Singleton:**

    ```rust
    // Import necessary items
    use crate::device::Device;
    #[macro_use]
    extern crate lazy_static; // Import the lazy_static macro

    lazy_static! {
        // Define the global, static DEVICE instance.
        // It will be created by calling Device::new(None) the first time
        // it's accessed. 'None' means no boundary is set by default.
        pub static ref DEVICE: Device = Device::new(None);
    }
    ```
    *Explanation:* The `lazy_static!` macro wraps the definition of `DEVICE`. This ensures `Device::new(None)` is called only once, the first time `DEVICE` is needed, and the result is stored in `DEVICE` for everyone to use.

## Conclusion

You've learned about the `Device` struct and the `DEVICE` singleton in the `common` module. Think of them as the computer's ID card (`Device` is the template, `DEVICE` is the actual, shared card).

This allows any part of the `surveilr` application to easily:

1.  Identify the computer it's running on using `DEVICE.name()`.
2.  Get detailed system information using `DEVICE.state_sysinfo_json()`.

This basic identification is crucial for tracking resources and managing multiple systems.

In the next chapter, we'll explore utilities that help format output nicely, making information easier to read.

**Next:** [Chapter 2: Output Formatting Utilities](02_output_formatting_utilities_.md)

---

Generated by [AI Codebase Knowledge Builder](https://github.com/The-Pocket/Tutorial-Codebase-Knowledge)