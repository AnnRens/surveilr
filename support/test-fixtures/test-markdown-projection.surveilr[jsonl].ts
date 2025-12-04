#!/usr/bin/env -S deno run -A

// Test script that mimics the problematic markdown projection behavior
// but with simpler logic to isolate the issue

try {
  console.log('{"event": "starting", "timestamp": "' + new Date().toISOString() + '"}');
  
  // Simulate finding markdown files
  const testFiles = ["README.md", "CHANGELOG.md"]; // hardcoded instead of reading directory
  
  console.log('{"event": "found_files", "files": ' + JSON.stringify(testFiles) + '}');
  
  // Simulate CLI projection without actually calling it
  for (const file of testFiles) {
    console.log('{"event": "processing", "file": "' + file + '", "type": "markdown"}');
    // Add a small delay to simulate processing
    await new Promise(resolve => setTimeout(resolve, 100));
  }
  
  console.log('{"event": "completed", "processed_count": ' + testFiles.length + '}');
  
} catch (error) {
  console.log('{"event": "error", "message": "' + error.message + '"}');
}