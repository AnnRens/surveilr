// Importing required modules

// Fetch environment variable for port
const PORT = Deno.env.get("PORT") || "8080";

// Function to read and serve file content
async function handler(_req: Request): Promise<Response> {
  try {
    // Read content from a file
    const content = await Deno.readTextFile("message.txt");
    return new Response(content, { status: 200 });
  } catch (err) {
    return new Response("Error reading file: " + err.message, { status: 500 });
  }
}

// Start server and listen on specified port
console.log(`HTTP server is running on http://localhost:${PORT}`);
Deno.serve((req) => handler(req));
