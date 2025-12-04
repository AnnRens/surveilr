#!/usr/bin/env -S deno run -A

// Quick test script that outputs large amount of data but finishes quickly

for (let i = 0; i < 100; i++) {
  console.log(`{"line": ${i}, "data": "${'x'.repeat(100)}", "timestamp": "${new Date().toISOString()}"}`);
}

console.log('{"event": "completed", "total_lines": 100}');